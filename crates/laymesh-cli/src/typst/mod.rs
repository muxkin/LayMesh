//! The CLI owns native compilation. Typst only discovers requests and verifies
//! finished PDFs. No daemon state or cache manifest is stored in the project.
mod package;
mod record;

use crate::{documents, export::write_atomic};
use laymesh_core::{
    asset_cache::digest,
    engine::compile_source,
    model::{canonical_host_path_key, host_path_key},
};
use laymesh_render::{config, render_export};
use serde::Deserialize;
use serde_json::json;
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::{Component, Path, PathBuf},
    process::Command,
    rc::Rc,
    thread,
    time::{Duration, SystemTime},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn typst() -> Command {
    Command::new("typst")
}

#[derive(Debug, Deserialize, PartialEq)]
struct Request {
    id: String,
    path: String,
    code: Option<String>,
    // Earlier local packages read all staged SVGs from a single directory.
    #[serde(default)]
    scoped: bool,
}

fn relative(name: &str) -> Result<&Path> {
    let p = Path::new(name);
    if name.is_empty()
        || name.contains(['\\', ':'])
        || p.components().any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err(format!("Expected a project-relative path: {name}").into());
    }
    Ok(p)
}

impl Request {
    fn cache(&self, src: &Path) -> PathBuf {
        src.with_file_name(format!("lay_cache_{}.pdf", self.id))
    }

    fn source(&self, root: &Path) -> Result<PathBuf> {
        if self.id.is_empty()
            || self.id.len() > 70
            || !self
                .id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
        {
            return Err(format!("Invalid LayMesh figure ID: {}", self.id).into());
        }
        if self.code.is_some() {
            return Ok(root.join(format!("inline-{}.lay", self.id)));
        }
        let file = relative(&self.path)?;
        if file.file_name().and_then(|f| f.to_str()) != Some(&format!("{}.lay", self.id)) {
            return Err(format!("Mismatched figure ID and file: {}", self.path).into());
        }
        let path = root.join(file);
        if path.exists() && !Path::new(&canonical_host_path_key(&path)).starts_with(root) {
            return Err("Source outside document directory".into());
        }
        Ok(path)
    }
}

fn discover(file: &Path) -> Result<Vec<Request>> {
    let out = typst()
        .args(["query", "--input", "laymesh-discover=1"])
        .arg(file)
        .args(["<laymesh-request>", "--field", "value"])
        .output()?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned().into());
    }
    let mut requests = BTreeMap::new();
    for req in serde_json::from_slice::<Vec<Request>>(&out.stdout)? {
        let root = file.parent().unwrap();
        let src = req.source(root)?;
        let cache = req.cache(&src);
        // Resolve directory aliases before comparing targets. Two chapters can
        // both have a figure.lay, but two different inputs must never share a PDF.
        let parent = PathBuf::from(canonical_host_path_key(cache.parent().unwrap()));
        if !parent.starts_with(root) {
            return Err("Cache outside document directory".into());
        }
        let key = (parent, req.id.to_ascii_lowercase());
        if let Some(prev) = requests.get(&key)
            && prev != &req
        {
            return Err(format!("Conflicting figure ID: {} at {}", req.id, cache.display()).into());
        }
        requests.insert(key, req);
    }
    Ok(requests.into_values().collect())
}

#[derive(Clone, PartialEq)]
struct Stamp(Option<SystemTime>, u64, #[cfg(unix)] (u64, i64, i64));
fn stamp(path: &Path) -> Option<Stamp> {
    let meta = path.metadata().ok()?;
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;
    Some(Stamp(
        meta.modified().ok(),
        meta.len(),
        #[cfg(unix)]
        (meta.ino(), meta.ctime(), meta.ctime_nsec()),
    ))
}

#[derive(Default)]
struct Snapshot(BTreeMap<PathBuf, Option<Stamp>>);
impl Snapshot {
    fn track(&mut self, p: &Path) {
        self.0.entry(p.to_owned()).or_insert_with(|| stamp(p));
    }
    fn changed(&self) -> bool {
        self.0.iter().any(|(p, s)| stamp(p) != *s)
    }
    fn document(&mut self, dir: &Path) {
        if let Ok(entries) = dir.read_dir() {
            for item in entries.flatten() {
                let path = item.path();
                if item.file_type().is_ok_and(|t| t.is_dir()) {
                    if !matches!(
                        item.file_name().to_str(),
                        Some(".git" | "target" | "node_modules" | ".venv")
                    ) {
                        self.document(&path);
                    }
                } else if path.extension().is_some_and(|s| s == "typ") {
                    self.track(&path);
                }
            }
        }
    }
}

struct Build<'a> {
    root: &'a Path,
    engine: &'a str,
    files: Snapshot,
}

impl Build<'_> {
    fn fields(
        &mut self,
        req: &Request,
        source: &str,
        defaults: &serde_json::Value,
        paths: &BTreeSet<PathBuf>,
    ) -> Result<String> {
        let mode = if req.code.is_some() {
            "inline"
        } else {
            "external"
        };
        let mut inputs = vec![
            self.engine.to_string(),
            config::fingerprint(defaults),
            req.path.clone(),
            mode.into(),
            digest(source.as_bytes()),
        ];
        let mut checks = String::new();
        for p in paths {
            self.files.track(p);
            let name = host_path_key(
                p.strip_prefix(self.root)
                    .map_err(|_| format!("Use project-local assets: {}", p.display()))?,
            );
            relative(&name)?;
            if !Path::new(&canonical_host_path_key(p)).starts_with(self.root) {
                return Err("Asset outside project".into());
            }
            let bytes = fs::read(p)?;
            checks.push_str(&format!(
                "|{}:{}",
                crc32fast::hash(&bytes),
                record::encode(&name)?
            ));
            inputs.extend([name, digest(&bytes)]);
        }
        Ok(format!(
            "{}|{mode}|{}|{}{checks}",
            req.id,
            crc32fast::hash(source.as_bytes()),
            digest(&serde_json::to_vec(&inputs)?)
        ))
    }

    fn figure(&mut self, req: &Request, force: bool) -> Result<(PathBuf, bool)> {
        let src = req.source(self.root)?;
        let target = req.cache(&src);
        self.files.track(&target);
        if target.is_symlink() {
            return Err("Refusing to overwrite a PDF symlink".into());
        }
        let source = match &req.code {
            Some(text) => text.clone(),
            None => {
                self.files.track(&src);
                fs::read_to_string(&src).map_err(|e| format!("{}: {e}", src.display()))?
            }
        };
        let (defaults, configs) =
            config::resolve(&src, None, &json!({}), &json!({})).inspect_err(|_| {
                // Track even a malformed config so fixing it unblocks a running watcher.
                if let Some(path) = config::global_path() {
                    self.files.track(&path);
                }
                for dir in src.parent().unwrap().ancestors() {
                    self.files.track(&dir.join(".laymesh.json"));
                }
            })?;
        for p in configs {
            self.files.track(Path::new(&p));
        }
        if target.try_exists()? {
            let cached = record::read(fs::read(&target)?)?;
            if !force && let Some(old) = cached {
                let mut paths = BTreeSet::new();
                for item in old.split('|').skip(4) {
                    let (_, name) = item.split_once(':').ok_or("Invalid dependency record")?;
                    paths.insert(self.root.join(relative(&record::decode(name))?));
                }
                if self
                    .fields(req, &source, &defaults, &paths)
                    .is_ok_and(|f| f == old)
                {
                    return Ok((target, false));
                }
            }
        }
        let opts = config::export_options(&defaults, "pdf", &Default::default())?;
        let mut host = documents::configured_host(defaults.clone(), src.clone());
        let journal = Rc::new(RefCell::new(BTreeSet::new()));
        host.dependencies = Some(journal.clone());
        // A newly discovered dependency wasn't observed before compilation.
        // Repeat layout with its stamp recorded before publishing any result.
        for _ in 0..3 {
            journal.borrow_mut().clear();
            let scene = compile_source(&source, &host_path_key(&src), host.clone());
            let paths: BTreeSet<_> = journal
                .borrow()
                .iter()
                .map(PathBuf::from)
                .filter(|p| p != &src)
                .collect();
            let new = paths.iter().any(|p| !self.files.0.contains_key(p));
            for p in &paths {
                self.files.track(p);
            }
            let scene = scene?;
            if new {
                continue;
            }
            documents::scene_warnings(&scene, "show");
            let fields = self.fields(req, &source, &defaults, &paths)?;
            let data = record::embed(&render_export(&scene, "pdf", &opts)?, &fields)?;
            if self.files.changed() {
                return Err("Inputs changed during export".into());
            }
            write_atomic(&target, &data)?;
            self.files.0.insert(target.clone(), stamp(&target));
            return Ok((target, true));
        }
        Err("Unstable dependency list".into())
    }

    fn sync(&mut self, file: &Path, mode: &str, requests: &[Request]) -> Result<()> {
        let mut changed = 0;
        let mut outputs = vec![];
        let mut errors = vec![];
        for req in requests {
            match self.figure(req, mode == "rebuild") {
                Ok((path, updated)) => {
                    if updated {
                        changed += 1;
                        println!("Updated {}", path.display());
                    }
                    outputs.push((req, path));
                }
                Err(e) => errors.push(format!("{}: {e}", req.path)),
            }
        }
        if !errors.is_empty() {
            return Err(errors.join("\n").into());
        }
        println!(
            "LayMesh: {changed} rendered, {} cached",
            outputs.len() - changed
        );
        if !matches!(mode, "build" | "rebuild" | "archive") {
            return Ok(());
        }
        let mut cmd = typst();
        cmd.arg("compile");
        let mut target = file.with_extension("pdf");
        let mut stage = None;
        if mode == "archive" {
            let name = format!(".laymesh-svg-{}", std::process::id());
            let dir = self.root.join(&name);
            fs::create_dir(&dir)?;
            stage = Some(Archive(dir.clone()));
            for (req, path) in outputs {
                let parent = if req.scoped {
                    dir.join(path.parent().unwrap().strip_prefix(self.root)?)
                } else {
                    dir.clone()
                };
                fs::create_dir_all(&parent)?;
                let svg = parent.join(format!("{}.svg", req.id));
                if svg.try_exists()? {
                    return Err(format!(
                        "Conflicting archive path for {}. Update the @local/laymesh import.",
                        req.path
                    )
                    .into());
                }
                if !Command::new("pdftocairo")
                    .arg("-svg")
                    .arg(&path)
                    .arg(&svg)
                    .status()?
                    .success()
                {
                    return Err("pdftocairo conversion failed".into());
                }
            }
            cmd.args([
                "--pdf-standard",
                "a-2b",
                "--input",
                &format!("laymesh-svg={name}"),
            ]);
            target = file.with_file_name(format!(
                "{}-a2b.pdf",
                file.file_stem().unwrap().to_string_lossy()
            ));
        }
        let out = cmd.arg(file).args(["-", "--format", "pdf"]).output()?;
        drop(stage);
        eprint!("{}", String::from_utf8_lossy(&out.stderr));
        if !out.status.success() || !out.stdout.starts_with(b"%PDF-") {
            return Err("Typst compilation failed".into());
        }
        if self.files.changed() {
            return Err("Inputs changed during compilation".into());
        }
        write_atomic(&target, &out.stdout)?;
        println!("Wrote {}", target.display());
        Ok(())
    }
}
struct Archive(PathBuf);
impl Drop for Archive {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(unix)]
fn lock(root: &Path) -> Result<fs::File> {
    let f = fs::File::open(root)?;
    f.try_lock()
        .map_err(|e| format!("LayMesh writer already running or lock unavailable: {e}"))?;
    Ok(f)
}
#[cfg(windows)]
struct Mutex(*mut std::ffi::c_void);
#[cfg(windows)]
impl Drop for Mutex {
    fn drop(&mut self) {
        unsafe extern "system" {
            fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
        }
        // SAFETY: This type owns exactly one successful CreateMutexW handle.
        unsafe {
            CloseHandle(self.0);
        }
    }
}
#[cfg(windows)]
fn lock(root: &Path) -> Result<Mutex> {
    unsafe extern "system" {
        fn CreateMutexW(
            attr: *mut std::ffi::c_void,
            owner: i32,
            name: *const u16,
        ) -> *mut std::ffi::c_void;
    }
    let name: Vec<u16> = format!(
        "Local\\LayMesh-{}\0",
        digest(root.to_string_lossy().to_lowercase().as_bytes())
    )
    .encode_utf16()
    .collect();
    // SAFETY: name is NUL-terminated, lpMutexAttributes may be null.
    let ptr = unsafe { CreateMutexW(std::ptr::null_mut(), 0, name.as_ptr()) };
    let err = std::io::Error::last_os_error();
    if ptr.is_null() {
        return Err(err.into());
    }
    let handle = Mutex(ptr);
    if err.raw_os_error() == Some(183) {
        return Err("LayMesh writer already running".into());
    }
    Ok(handle)
}

pub fn run(args: &[String]) -> Result<()> {
    let mode = args.first().map(String::as_str).unwrap_or("--help");
    const HELP: &str =
        "laymesh typst install | init | sync | watch | build | rebuild | archive [main.typ]";
    match mode {
        "--help" | "-h" => {
            println!("{HELP}");
            return Ok(());
        }
        "install" if args.len() == 1 => {
            println!("Installed {}", package::install()?.display());
            return Ok(());
        }
        "init" | "sync" | "watch" | "build" | "rebuild" | "archive" if args.len() <= 2 => {}
        _ => return Err(HELP.into()),
    }
    let file = Path::new(args.get(1).map(String::as_str).unwrap_or("main.typ"));
    if file.extension().is_none_or(|s| s != "typ")
        || file
            .file_stem()
            .unwrap()
            .to_string_lossy()
            .starts_with("lay_cache_")
    {
        return Err("Expected a .typ entry file outside the lay_cache_ namespace".into());
    }
    package::install()?;
    if mode == "init" {
        package::init(file)?;
    }
    let file = PathBuf::from(canonical_host_path_key(&fs::canonicalize(file)?));
    let root = file.parent().ok_or("Missing document directory")?;
    let _guard = lock(root)?;
    if mode == "watch" && env::var_os("LAYMESH_WATCH_STDIN").is_some() {
        // The extension keeps the pipe open. Release the directory lock even
        // when the host crashes or a Python launcher is terminated separately.
        thread::spawn(|| {
            let _ = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink());
            std::process::exit(0);
        });
    }
    let engine = digest(&fs::read(env::current_exe()?)?);
    // Keep query results in memory only. An asset save can go straight to
    // native layout. Re-evaluate the Typst document when a chapter changes.
    let mut query: Option<(Snapshot, Vec<Request>)> = None;
    let mut retries = 0u32;
    loop {
        let mut build = Build {
            root,
            engine: &engine,
            files: Snapshot::default(),
        };
        let result = (|| -> Result<()> {
            if query.as_ref().is_none_or(|(docs, _)| docs.changed()) {
                query = None;
                build.files.track(&file);
                if mode == "watch" {
                    build.files.document(root);
                }
                let requests = discover(&file)?;
                query = Some((Snapshot(build.files.0.clone()), requests));
            }
            let (docs, requests) = query.as_ref().unwrap();
            build.files.0.clone_from(&docs.0);
            build.sync(&file, mode, requests)
        })();
        if build.files.changed() {
            if retries >= 3 && mode != "watch" {
                return Err("Inputs did not settle. Please retry.".into());
            }
            retries = retries.saturating_add(1u32);
            thread::sleep(Duration::from_millis(80));
            continue;
        }
        if mode != "watch" {
            return result;
        }
        if let Err(e) = result {
            eprintln!("LayMesh: {e}")
        }
        retries = 0;
        while !build.files.changed() {
            thread::sleep(Duration::from_millis(100));
            // Failed query may depend on a file that does not yet exist.
            if query.is_none() {
                let mut current = Snapshot::default();
                current.document(root);
                if current.0.keys().any(|p| !build.files.0.contains_key(p)) {
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restrict_generated_paths() {
        for path in [
            "../plot.lay",
            "/tmp/plot.lay",
            "a/../plot.lay",
            "C:/plot.lay",
            "a\\plot.lay",
        ] {
            assert!(relative(path).is_err(), "{path}");
        }
        assert!(relative("figs/plot.lay").is_ok());
    }
    #[test]
    fn typst_package_matches_engine() {
        let version = env!("CARGO_PKG_VERSION");
        assert!(
            include_str!("../../../../typst/typst.toml")
                .contains(&format!("version = \"{version}\""))
        );
        for example in [
            include_str!("../../../../examples/typst/inline.typ"),
            include_str!("../../../../examples/typst/main.typ"),
        ] {
            assert!(example.contains(&format!("@local/laymesh:{version}")));
        }
    }
}
