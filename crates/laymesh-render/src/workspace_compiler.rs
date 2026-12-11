//! Shared multi-core incremental native compiler pool for LayMesh hosts
//! (LayMesh Desktop, CLI/preview servers, and native tooling).
//!
//! Combines:
//! - Persistent per-worker `laymesh_core::session::CompileSession::new(true)` (warm AST,
//!   query, geometry, node-bound, and font-layout caches; zero font DB duplication).
//! - Incremental display-list lowering (`to_display_list_reusing`).
//! - Sticky page-to-worker affinity with dependency-fingerprinted O(1) unchanged-page reuse.
//! - Multi-core parallel fan-out for `.laydoc` documents.
//! - Cooperative `AtomicU64` cancellation via `CompileSession::set_cancellation`.

use crate::{
    DisplayList,
    display_list::{to_display_list, to_display_list_reusing},
    retained::RetainedScene,
};
use laymesh_core::{
    document::PageSpec,
    model::{Host, ObjectSources, Scene},
    session::CompileSession,
};
use serde::{Deserialize, Serialize};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet, HashMap, hash_map::DefaultHasher},
    fs,
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    thread,
    time::{Instant, UNIX_EPOCH},
};

static NEXT_CONTENT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticDto {
    pub code: String,
    pub message: String,
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub offset: usize,
}

impl From<&laymesh_core::Diagnostic> for DiagnosticDto {
    fn from(d: &laymesh_core::Diagnostic) -> Self {
        Self {
            code: d.code.clone(),
            message: d.message.clone(),
            file: d.file.clone(),
            line: d.loc.line,
            column: d.loc.column,
            offset: d.loc.offset,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageMeta {
    pub index: usize,
    pub id: String,
    pub name: String,
    pub src: String,
    pub width: f64,
    pub height: f64,
    pub duration: f64,
    pub has_animation: bool,
    pub has_video: bool,
    pub speaker_notes: Option<String>,
    pub page_transition: Option<serde_json::Value>,
    pub warning_count: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HitBox {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub kind: String,
    pub label: String,
    pub file: String,
    pub line: usize,
    pub column: usize,
}

pub struct CompiledPage {
    pub content_id: u64,
    pub meta: PageMeta,
    pub scene: Arc<Scene>,
    pub list: DisplayList,
    pub retained: RetainedScene,
    pub warnings: Vec<DiagnosticDto>,
    pub hit_boxes: Vec<HitBox>,
}

impl CompiledPage {
    pub fn clone_with_meta(&self, index: usize, name: String) -> Self {
        let mut meta = self.meta.clone();
        meta.index = index;
        meta.name = name;
        Self {
            content_id: self.content_id,
            meta,
            scene: Arc::clone(&self.scene),
            list: self.list.clone(),
            retained: RetainedScene::new(self.list.clone()),
            warnings: self.warnings.clone(),
            hit_boxes: self.hit_boxes.clone(),
        }
    }
}

pub struct CompileOutput {
    pub doc_name: String,
    pub is_document: bool,
    pub pages: Vec<Arc<CompiledPage>>,
    pub dependencies: BTreeSet<String>,
    pub compile_ms: f64,
    pub cache_hits: usize,
    pub error: Option<DiagnosticDto>,
}

pub enum CompileOutcome {
    Ready(CompileOutput),
    Cancelled,
}

type SharedOverlay = Arc<BTreeMap<String, Arc<Vec<u8>>>>;

struct PageBaseline {
    compiled: Arc<CompiledPage>,
    deps: BTreeSet<String>,
    fingerprint: u64,
    ctx_reads: u32,
    ctx_fingerprint: u64,
}

enum EvalResult {
    Ready {
        page: Arc<CompiledPage>,
        deps: BTreeSet<String>,
        cache_hit: bool,
    },
    Error {
        diag: DiagnosticDto,
        deps: BTreeSet<String>,
    },
    Cancelled,
}

struct OwnedPageSpec {
    media_key: String,
    background_media: laymesh_core::media::Media,
    id: String,
    name: String,
    src: String,
    file: String,
    loc: laymesh_core::Loc,
    transition: Option<laymesh_core::document::TransitionSpec>,
    context: laymesh_core::model::PageContext,
}

impl From<PageSpec> for OwnedPageSpec {
    fn from(p: PageSpec) -> Self {
        Self {
            media_key: p.media_key,
            background_media: (*p.background_media).clone(),
            id: p.id,
            name: p.name,
            src: p.src,
            file: p.file,
            loc: p.loc,
            transition: p.transition,
            context: p.context,
        }
    }
}

impl OwnedPageSpec {
    fn into_page_spec(self) -> PageSpec {
        PageSpec {
            media_key: self.media_key,
            background_media: Rc::new(self.background_media),
            id: self.id,
            name: self.name,
            src: self.src,
            file: self.file,
            loc: self.loc,
            transition: self.transition,
            context: self.context,
        }
    }
}

struct OwnedPlan {
    name: String,
    pages: Vec<OwnedPageSpec>,
}

enum PlanResult {
    Ready {
        plan: OwnedPlan,
        deps: BTreeSet<String>,
    },
    Error {
        diag: DiagnosticDto,
        deps: BTreeSet<String>,
    },
    Cancelled,
}

enum WorkerJob {
    Plan {
        source: String,
        entry_str: String,
        overlay: SharedOverlay,
        latest_gen: Arc<AtomicU64>,
        expected_gen: u64,
        reply: mpsc::Sender<PlanResult>,
    },
    EvalSingle {
        source: String,
        entry_str: String,
        name: String,
        overlay: SharedOverlay,
        latest_gen: Arc<AtomicU64>,
        expected_gen: u64,
        reply: mpsc::Sender<EvalResult>,
    },
    EvalPage {
        page_index: usize,
        page_spec: OwnedPageSpec,
        overlay: SharedOverlay,
        latest_gen: Arc<AtomicU64>,
        expected_gen: u64,
        reply: mpsc::Sender<EvalResult>,
    },
    Reset,
}

pub struct WorkspaceCompiler {
    workers: Vec<mpsc::Sender<WorkerJob>>,
    owners: Mutex<HashMap<String, usize>>,
    next_rr: AtomicU64,
    last_root: Mutex<Option<PathBuf>>,
}

impl Default for WorkspaceCompiler {
    fn default() -> Self {
        Self::new()
    }
}

impl WorkspaceCompiler {
    pub fn new() -> Self {
        let count = thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .clamp(2, 8);
        Self::with_workers(count)
    }

    pub fn with_workers(count: usize) -> Self {
        let count = count.max(1);
        let mut workers = Vec::with_capacity(count);
        for idx in 0..count {
            let (tx, rx) = mpsc::channel::<WorkerJob>();
            let _ = thread::Builder::new()
                .name(format!("laymesh-compiler-{idx}"))
                .spawn(move || worker_loop(rx));
            workers.push(tx);
        }
        Self {
            workers,
            owners: Mutex::new(HashMap::new()),
            next_rr: AtomicU64::new(0),
            last_root: Mutex::new(None),
        }
    }

    pub fn worker_count(&self) -> usize {
        self.workers.len()
    }

    pub fn notify_root(&self, root: Option<&Path>) {
        let mut guard = self.last_root.lock().unwrap();
        let incoming = root.map(|p| p.to_path_buf());
        if *guard != incoming {
            *guard = incoming;
            self.owners.lock().unwrap().clear();
            for tx in &self.workers {
                let _ = tx.send(WorkerJob::Reset);
            }
        }
    }

    fn owner_for(&self, key: &str) -> usize {
        let mut owners = self.owners.lock().unwrap();
        if let Some(&idx) = owners.get(key) {
            return idx;
        }
        let idx = (self.next_rr.fetch_add(1, Ordering::Relaxed) as usize) % self.workers.len();
        owners.insert(key.to_string(), idx);
        idx
    }

    pub fn compile_entry(
        &self,
        entry_path: &Path,
        overlay_files: BTreeMap<String, Arc<Vec<u8>>>,
        latest_gen: Arc<AtomicU64>,
        expected_gen: u64,
    ) -> Result<CompileOutcome, String> {
        if latest_gen.load(Ordering::Relaxed) != expected_gen {
            return Ok(CompileOutcome::Cancelled);
        }

        let entry_str = laymesh_core::model::canonical_host_path_key(entry_path);
        let mut normalized_overlay = BTreeMap::new();
        for (k, v) in overlay_files {
            let p = Path::new(&k);
            let canon = laymesh_core::model::canonical_host_path_key(p);
            let logical = laymesh_core::model::host_path_key(p);
            normalized_overlay.insert(canon, Arc::clone(&v));
            normalized_overlay.entry(logical).or_insert(v);
        }
        let source = if let Some(bytes) = normalized_overlay.get(&entry_str) {
            String::from_utf8_lossy(bytes).to_string()
        } else {
            fs::read_to_string(entry_path)
                .map_err(|e| format!("读取入口文件失败 {}: {e}", entry_path.display()))?
        };

        let is_document = entry_path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("laydoc"));

        let overlay = Arc::new(normalized_overlay);
        let t0 = Instant::now();

        if !is_document {
            let name = entry_path
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "Scene".into());
            let worker_idx = self.owner_for(&entry_str);
            let (tx, rx) = mpsc::channel();
            self.workers[worker_idx]
                .send(WorkerJob::EvalSingle {
                    source,
                    entry_str: entry_str.clone(),
                    name: name.clone(),
                    overlay,
                    latest_gen: latest_gen.clone(),
                    expected_gen,
                    reply: tx,
                })
                .map_err(|_| "编译器工作线程不可用".to_string())?;

            return match rx.recv().map_err(|_| "编译器工作线程异常中断".to_string())? {
                EvalResult::Cancelled => Ok(CompileOutcome::Cancelled),
                EvalResult::Ready {
                    page,
                    deps,
                    cache_hit,
                } => Ok(CompileOutcome::Ready(CompileOutput {
                    doc_name: name,
                    is_document: false,
                    pages: vec![page],
                    dependencies: deps,
                    compile_ms: t0.elapsed().as_secs_f64() * 1000.0,
                    cache_hits: usize::from(cache_hit),
                    error: None,
                })),
                EvalResult::Error { diag, deps } => Ok(CompileOutcome::Ready(CompileOutput {
                    doc_name: name,
                    is_document: false,
                    pages: Vec::new(),
                    dependencies: deps,
                    compile_ms: t0.elapsed().as_secs_f64() * 1000.0,
                    cache_hits: 0,
                    error: Some(diag),
                })),
            };
        }

        // Multi-page `.laydoc`: plan on worker 0, then fan out pages across sticky workers in parallel.
        let (plan_tx, plan_rx) = mpsc::channel();
        self.workers[0]
            .send(WorkerJob::Plan {
                source,
                entry_str: entry_str.clone(),
                overlay: overlay.clone(),
                latest_gen: latest_gen.clone(),
                expected_gen,
                reply: plan_tx,
            })
            .map_err(|_| "编译器工作线程不可用".to_string())?;

        let (plan, mut all_deps) = match plan_rx
            .recv()
            .map_err(|_| "编译器工作线程异常中断".to_string())?
        {
            PlanResult::Cancelled => return Ok(CompileOutcome::Cancelled),
            PlanResult::Error { diag, deps } => {
                return Ok(CompileOutcome::Ready(CompileOutput {
                    doc_name: entry_path
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_else(|| "Document".into()),
                    is_document: true,
                    pages: Vec::new(),
                    dependencies: deps,
                    compile_ms: t0.elapsed().as_secs_f64() * 1000.0,
                    cache_hits: 0,
                    error: Some(diag),
                }));
            }
            PlanResult::Ready { plan, deps } => (plan, deps),
        };

        if latest_gen.load(Ordering::Relaxed) != expected_gen {
            return Ok(CompileOutcome::Cancelled);
        }

        let doc_name = if plan.name.is_empty() {
            entry_path
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "Document".into())
        } else {
            plan.name.clone()
        };

        // Fan out all pages across persistent sticky worker threads in parallel.
        let mut receivers = Vec::with_capacity(plan.pages.len());
        for (i, page_spec) in plan.pages.into_iter().enumerate() {
            let worker_idx = self.owner_for(&page_spec.src);
            let (tx, rx) = mpsc::channel();
            self.workers[worker_idx]
                .send(WorkerJob::EvalPage {
                    page_index: i,
                    page_spec,
                    overlay: overlay.clone(),
                    latest_gen: latest_gen.clone(),
                    expected_gen,
                    reply: tx,
                })
                .map_err(|_| "编译器工作线程不可用".to_string())?;
            receivers.push(rx);
        }

        let mut pages = Vec::with_capacity(receivers.len());
        let mut first_error: Option<DiagnosticDto> = None;
        let mut cache_hits = 0usize;

        for rx in receivers {
            match rx.recv().map_err(|_| "编译器工作线程异常中断".to_string())? {
                EvalResult::Cancelled => return Ok(CompileOutcome::Cancelled),
                EvalResult::Ready {
                    page,
                    deps,
                    cache_hit,
                } => {
                    all_deps.extend(deps);
                    if cache_hit {
                        cache_hits += 1;
                    }
                    pages.push(page);
                }
                EvalResult::Error { diag, deps } => {
                    all_deps.extend(deps);
                    if first_error.is_none() {
                        first_error = Some(diag);
                    }
                }
            }
        }

        if latest_gen.load(Ordering::Relaxed) != expected_gen {
            return Ok(CompileOutcome::Cancelled);
        }

        let compile_ms = t0.elapsed().as_secs_f64() * 1000.0;
        if let Some(diag) = first_error {
            Ok(CompileOutcome::Ready(CompileOutput {
                doc_name,
                is_document: true,
                pages: Vec::new(),
                dependencies: all_deps,
                compile_ms,
                cache_hits,
                error: Some(diag),
            }))
        } else {
            Ok(CompileOutcome::Ready(CompileOutput {
                doc_name,
                is_document: true,
                pages,
                dependencies: all_deps,
                compile_ms,
                cache_hits,
                error: None,
            }))
        }
    }
}

fn worker_loop(rx: mpsc::Receiver<WorkerJob>) {
    let mut session = CompileSession::new(true);
    let mut local_rev: u64 = 0;
    let mut baselines: HashMap<String, PageBaseline> = HashMap::new();

    for job in rx {
        match job {
            WorkerJob::Reset => {
                session = CompileSession::new(true);
                local_rev = 0;
                baselines.clear();
            }
            WorkerJob::Plan {
                source,
                entry_str,
                overlay,
                latest_gen,
                expected_gen,
                reply,
            } => {
                if latest_gen.load(Ordering::Relaxed) != expected_gen {
                    let _ = reply.send(PlanResult::Cancelled);
                    continue;
                }
                let deps_rc = Rc::new(RefCell::new(BTreeSet::<String>::new()));
                sync_session(&mut session, &mut local_rev, &overlay, deps_rc.clone(), None);
                session.set_cancellation(latest_gen, expected_gen);
                let res = session.plan(&source, &entry_str);
                let mut deps = std::mem::take(&mut *deps_rc.borrow_mut());
                deps.insert(entry_str);
                let out = match res {
                    Ok(plan) => PlanResult::Ready {
                        plan: OwnedPlan {
                            name: plan.name,
                            pages: plan.pages.into_iter().map(OwnedPageSpec::from).collect(),
                        },
                        deps,
                    },
                    Err(diag) if diag.code == "E_CANCELLED" => PlanResult::Cancelled,
                    Err(diag) => PlanResult::Error {
                        diag: DiagnosticDto::from(&diag),
                        deps,
                    },
                };
                let _ = reply.send(out);
            }
            WorkerJob::EvalSingle {
                source,
                entry_str,
                name,
                overlay,
                latest_gen,
                expected_gen,
                reply,
            } => {
                if latest_gen.load(Ordering::Relaxed) != expected_gen {
                    let _ = reply.send(EvalResult::Cancelled);
                    continue;
                }
                let meta_tag = hash_pair("single", &entry_str);
                if let Some(base) = baselines.get(&entry_str) {
                    let fp = compute_deps_fingerprint(meta_tag, &base.deps, &overlay, Some(&source));
                    if fp == base.fingerprint {
                        let _ = reply.send(EvalResult::Ready {
                            page: Arc::clone(&base.compiled),
                            deps: base.deps.clone(),
                            cache_hit: true,
                        });
                        continue;
                    }
                }

                let deps_rc = Rc::new(RefCell::new(BTreeSet::<String>::new()));
                let sources_rc = Rc::new(RefCell::new(ObjectSources::new()));
                sync_session(
                    &mut session,
                    &mut local_rev,
                    &overlay,
                    deps_rc.clone(),
                    Some(sources_rc.clone()),
                );
                session.set_cancellation(latest_gen, expected_gen);

                let eval = session.evaluate(&source, &entry_str, None);
                let mut deps = std::mem::take(&mut *deps_rc.borrow_mut());
                deps.insert(entry_str.clone());

                match eval {
                    Ok(scene) => {
                        let page_sources = std::mem::take(&mut *sources_rc.borrow_mut());
                        let prev = baselines.get(&entry_str).map(|b| &b.compiled);
                        match build_compiled_page(
                            0,
                            "page-1".into(),
                            name,
                            entry_str.clone(),
                            scene,
                            &page_sources,
                            prev.map(|p| p.as_ref()),
                        ) {
                            Ok(cp) => {
                                let arc = Arc::new(cp);
                                let fp = compute_deps_fingerprint(
                                    meta_tag,
                                    &deps,
                                    &overlay,
                                    Some(&source),
                                );
                                baselines.insert(
                                    entry_str,
                                    PageBaseline {
                                        compiled: Arc::clone(&arc),
                                        deps: deps.clone(),
                                        fingerprint: fp,
                                        ctx_reads: 0,
                                        ctx_fingerprint: 0,
                                    },
                                );
                                let _ = reply.send(EvalResult::Ready {
                                    page: arc,
                                    deps,
                                    cache_hit: false,
                                });
                            }
                            Err(msg) => {
                                let _ = reply.send(EvalResult::Error {
                                    diag: DiagnosticDto {
                                        code: "E_RENDER".into(),
                                        message: msg,
                                        file: entry_str,
                                        line: 1,
                                        column: 1,
                                        offset: 0,
                                    },
                                    deps,
                                });
                            }
                        }
                    }
                    Err(diag) if diag.code == "E_CANCELLED" => {
                        let _ = reply.send(EvalResult::Cancelled);
                    }
                    Err(diag) => {
                        let _ = reply.send(EvalResult::Error {
                            diag: DiagnosticDto::from(&diag),
                            deps,
                        });
                    }
                }
            }
            WorkerJob::EvalPage {
                page_index,
                page_spec,
                overlay,
                latest_gen,
                expected_gen,
                reply,
            } => {
                if latest_gen.load(Ordering::Relaxed) != expected_gen {
                    let _ = reply.send(EvalResult::Cancelled);
                    continue;
                }
                let page_spec = page_spec.into_page_spec();
                let label = if page_spec.name.is_empty() {
                    format!("第 {} 页", page_index + 1)
                } else {
                    page_spec.name.clone()
                };
                let cache_key = format!("{}::{}", page_spec.id, page_spec.src);
                let meta_tag = hash_page_spec(&page_spec);

                if let Some(base) = baselines.get(&cache_key) {
                    let fp = compute_deps_fingerprint(meta_tag, &base.deps, &overlay, None);
                    if fp == base.fingerprint
                        && page_spec.context.fingerprint(base.ctx_reads) == base.ctx_fingerprint
                    {
                        let page = if base.compiled.meta.index == page_index
                            && base.compiled.meta.name == label
                        {
                            Arc::clone(&base.compiled)
                        } else {
                            Arc::new(base.compiled.clone_with_meta(page_index, label))
                        };
                        let _ = reply.send(EvalResult::Ready {
                            page,
                            deps: base.deps.clone(),
                            cache_hit: true,
                        });
                        continue;
                    }
                }

                let deps_rc = Rc::new(RefCell::new(BTreeSet::<String>::new()));
                let sources_rc = Rc::new(RefCell::new(ObjectSources::new()));
                sync_session(
                    &mut session,
                    &mut local_rev,
                    &overlay,
                    deps_rc.clone(),
                    Some(sources_rc.clone()),
                );
                session.set_cancellation(latest_gen, expected_gen);

                let eval = session.evaluate_page(&page_spec);
                let mut deps = std::mem::take(&mut *deps_rc.borrow_mut());
                deps.insert(page_spec.src.clone());

                match eval {
                    Ok(scene) => {
                        let ctx_reads = scene.ctx_reads;
                        let ctx_fingerprint = page_spec.context.fingerprint(ctx_reads);
                        let page_sources = std::mem::take(&mut *sources_rc.borrow_mut());
                        let prev = baselines.get(&cache_key).map(|b| &b.compiled);
                        match build_compiled_page(
                            page_index,
                            page_spec.id.clone(),
                            label,
                            page_spec.src.clone(),
                            scene,
                            &page_sources,
                            prev.map(|p| p.as_ref()),
                        ) {
                            Ok(cp) => {
                                let arc = Arc::new(cp);
                                let fp =
                                    compute_deps_fingerprint(meta_tag, &deps, &overlay, None);
                                baselines.insert(
                                    cache_key,
                                    PageBaseline {
                                        compiled: Arc::clone(&arc),
                                        deps: deps.clone(),
                                        fingerprint: fp,
                                        ctx_reads,
                                        ctx_fingerprint,
                                    },
                                );
                                let _ = reply.send(EvalResult::Ready {
                                    page: arc,
                                    deps,
                                    cache_hit: false,
                                });
                            }
                            Err(msg) => {
                                let _ = reply.send(EvalResult::Error {
                                    diag: DiagnosticDto {
                                        code: "E_RENDER".into(),
                                        message: msg,
                                        file: page_spec.src,
                                        line: 1,
                                        column: 1,
                                        offset: 0,
                                    },
                                    deps,
                                });
                            }
                        }
                    }
                    Err(diag) if diag.code == "E_CANCELLED" => {
                        let _ = reply.send(EvalResult::Cancelled);
                    }
                    Err(diag) => {
                        let _ = reply.send(EvalResult::Error {
                            diag: DiagnosticDto::from(&diag),
                            deps,
                        });
                    }
                }
            }
        }
    }
}

fn sync_session(
    session: &mut CompileSession,
    local_rev: &mut u64,
    overlay: &SharedOverlay,
    deps_rc: Rc<RefCell<BTreeSet<String>>>,
    sources_rc: Option<Rc<RefCell<ObjectSources>>>,
) {
    *local_rev += 1;
    let host = Host {
        native: true,
        shared_files: (**overlay).clone(),
        dependencies: Some(deps_rc),
        object_sources: sources_rc.clone(),
        ..Host::default()
    };
    let _ = session.sync_host(&host, *local_rev);
    session.set_object_sources(sources_rc);
}

fn hash_pair(a: &str, b: &str) -> u64 {
    let mut h = DefaultHasher::new();
    a.hash(&mut h);
    b.hash(&mut h);
    h.finish()
}

fn hash_page_spec(spec: &PageSpec) -> u64 {
    let mut h = DefaultHasher::new();
    spec.id.hash(&mut h);
    spec.src.hash(&mut h);
    if let Ok(tr) = serde_json::to_string(&spec.transition) {
        tr.hash(&mut h);
    }
    spec.background_media.assets.len().hash(&mut h);
    for (k, v) in &spec.background_media.assets {
        k.hash(&mut h);
        v.src.hash(&mut h);
    }
    h.finish()
}

fn compute_deps_fingerprint(
    meta_tag: u64,
    deps: &BTreeSet<String>,
    overlay: &SharedOverlay,
    inline_source: Option<&str>,
) -> u64 {
    let mut h = DefaultHasher::new();
    meta_tag.hash(&mut h);
    if let Some(src) = inline_source {
        src.hash(&mut h);
    }
    for dep in deps {
        dep.hash(&mut h);
        if let Some(bytes) = overlay.get(dep) {
            1u8.hash(&mut h);
            bytes.as_slice().hash(&mut h);
        } else if let Ok(meta) = fs::metadata(dep) {
            2u8.hash(&mut h);
            meta.len().hash(&mut h);
            if let Ok(mtime) = meta.modified() {
                if let Ok(dur) = mtime.duration_since(UNIX_EPOCH) {
                    dur.as_nanos().hash(&mut h);
                }
            }
        } else {
            0u8.hash(&mut h);
        }
    }
    h.finish()
}

pub fn extract_hit_boxes(scene: &Scene, sources: &ObjectSources) -> Vec<HitBox> {
    fn walk(
        node: &laymesh_core::model::SceneNode,
        ox: f64,
        oy: f64,
        sources: &ObjectSources,
        out: &mut Vec<HitBox>,
    ) {
        let x = ox + node.x;
        let y = oy + node.y;
        let w = node.width;
        let h = node.height;
        let key = node.source_key();
        if let Some(src) = sources.get(&key) {
            if w > 0.0 && h > 0.0 && src.line > 0 {
                let kind = node.kind.as_str();
                out.push(HitBox {
                    x,
                    y,
                    width: w,
                    height: h,
                    kind: kind.to_string(),
                    label: if !node.id.is_empty() {
                        node.id.clone()
                    } else {
                        kind.to_string()
                    },
                    file: src.file.clone(),
                    line: src.line,
                    column: src.column,
                });
            }
        }
        if node.details().and_then(|d| d.plot_bounds.as_ref()).is_none() {
            for child in &node.children {
                walk(child, x, y, sources, out);
            }
        }
    }
    let mut out = Vec::new();
    for node in &scene.nodes {
        walk(node, 0.0, 0.0, sources, &mut out);
    }
    out
}

fn build_compiled_page(
    index: usize,
    id: String,
    name: String,
    src: String,
    scene: Arc<Scene>,
    sources: &ObjectSources,
    previous: Option<&CompiledPage>,
) -> Result<CompiledPage, String> {
    let list: DisplayList = if let Some(prev) = previous {
        to_display_list_reusing(&scene, &prev.scene, &prev.list, false)
            .or_else(|_| to_display_list(&scene))
            .map_err(|e| e.to_string())?
    } else {
        to_display_list(&scene).map_err(|e| e.to_string())?
    };

    let has_animation = list.animation.is_some();
    let duration = list
        .animation
        .as_ref()
        .map(|a| a.normal.duration)
        .unwrap_or(0.0);
    let warnings: Vec<DiagnosticDto> = scene.warnings.iter().map(DiagnosticDto::from).collect();
    let has_video = !list.media.is_empty();
    let page_transition = list
        .page_transition
        .as_ref()
        .and_then(|pt| serde_json::to_value(pt).ok());
    let meta = PageMeta {
        index,
        id,
        name,
        src,
        width: list.width,
        height: list.height,
        duration,
        has_animation,
        has_video,
        speaker_notes: scene.speaker_notes.clone(),
        page_transition,
        warning_count: warnings.len(),
    };
    let hit_boxes = extract_hit_boxes(&scene, sources);
    let retained = RetainedScene::new(list.clone());
    let content_id = NEXT_CONTENT_ID.fetch_add(1, Ordering::Relaxed);
    Ok(CompiledPage {
        content_id,
        meta,
        scene,
        list,
        retained,
        warnings,
        hit_boxes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multipage_unchanged_pages_reuse_content_id_and_cancel_works() {
        let root = std::env::temp_dir().join(format!("laymesh-wsc-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let p1 = root.join("p1.lay");
        let p2 = root.join("p2.lay");
        let doc = root.join("deck.laydoc");
        fs::write(&p1, "p = canvas(size=(160mm, 90mm))\np.add(text(\"Page 1\"))\n").unwrap();
        fs::write(&p2, "p = canvas(size=(160mm, 90mm))\np.add(text(\"Page 2\"))\n").unwrap();
        fs::write(
            &doc,
            "d = document(name=\"Demo\")\nd.add(page(src=\"p1.lay\", id=\"p1\", name=\"One\"))\nd.add(page(src=\"p2.lay\", id=\"p2\", name=\"Two\"))\n",
        )
        .unwrap();

        let compiler = WorkspaceCompiler::new();
        let latest_gen = Arc::new(AtomicU64::new(1));

        // Cold compile
        let CompileOutcome::Ready(first) = compiler
            .compile_entry(&doc, BTreeMap::new(), latest_gen.clone(), 1)
            .unwrap()
        else {
            panic!("expected ready");
        };
        assert!(first.error.is_none());
        assert_eq!(first.pages.len(), 2);
        let p1_id = first.pages[0].content_id;
        let p2_id = first.pages[1].content_id;

        // Edit ONLY page 2 via overlay buffer -> page 1 MUST be an instant cache hit with identical content_id!
        let mut overlay = BTreeMap::new();
        let p2_canon = fs::canonicalize(&p2).unwrap_or(p2.clone());
        overlay.insert(
            p2_canon.to_string_lossy().to_string(),
            Arc::new(b"p = canvas(size=(160mm, 90mm))\np.add(text(\"Page 2 Edited\"))\n".to_vec()),
        );
        latest_gen.store(2, Ordering::SeqCst);
        let CompileOutcome::Ready(second) = compiler
            .compile_entry(&doc, overlay, latest_gen.clone(), 2)
            .unwrap()
        else {
            panic!("expected ready");
        };
        assert!(second.error.is_none());
        assert_eq!(second.pages.len(), 2);
        assert_eq!(second.cache_hits, 1);
        assert_eq!(second.pages[0].content_id, p1_id);
        assert_ne!(second.pages[1].content_id, p2_id);

        // Stale generation immediately cancels
        latest_gen.store(99, Ordering::SeqCst);
        let outcome = compiler
            .compile_entry(&doc, BTreeMap::new(), latest_gen, 2)
            .unwrap();
        assert!(matches!(outcome, CompileOutcome::Cancelled));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ctx_reads_fine_grained_cache_invalidation() {
        let root = std::env::temp_dir().join(format!("laymesh-ctx-wsc-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();

        let p1 = root.join("p1.lay");
        let p2 = root.join("p2.lay");
        let p3 = root.join("p3.lay");
        let p4 = root.join("p4.lay");
        let doc = root.join("deck.laydoc");

        // p1 reads no ctx; p2 reads only page.number; p3 reads page.total & doc.meta; p4 static.
        fs::write(&p1, "p = canvas(size=(100mm, 50mm))\np.add(text(\"Static\"))\n").unwrap();
        fs::write(
            &p2,
            "p = canvas(size=(100mm, 50mm))\np.add(text(f\"No {ctx.page.number}\"))\n",
        )
        .unwrap();
        fs::write(
            &p3,
            "p = canvas(size=(100mm, 50mm))\np.add(text(f\"{ctx.page.total}:{ctx.doc.meta.get('author', '')}\"))\n",
        )
        .unwrap();
        fs::write(&p4, "p = canvas(size=(100mm, 50mm))\np.add(text(\"Extra\"))\n").unwrap();

        let doc_v1 = r#"
d = document(name="CtxDeck", meta={"author": "Alice"})
d.add(page(src="p1.lay", id="p1"))
d.add(page(src="p2.lay", id="p2"))
d.add(page(src="p3.lay", id="p3"))
"#;
        fs::write(&doc, doc_v1).unwrap();

        let compiler = WorkspaceCompiler::new();
        let latest_gen = Arc::new(AtomicU64::new(1));
        let CompileOutcome::Ready(r1) = compiler
            .compile_entry(&doc, BTreeMap::new(), latest_gen.clone(), 1)
            .unwrap()
        else {
            panic!("expected ready");
        };
        assert!(r1.error.is_none());
        assert_eq!(r1.pages.len(), 3);
        let id1 = r1.pages[0].content_id;
        let id2 = r1.pages[1].content_id;
        let id3 = r1.pages[2].content_id;

        // Append page 4: total changes 3 -> 4, but p1 (no ctx) & p2 (only page.number=2) MUST stay cached!
        let doc_v2 = r#"
d = document(name="CtxDeck", meta={"author": "Alice"})
d.add(page(src="p1.lay", id="p1"))
d.add(page(src="p2.lay", id="p2"))
d.add(page(src="p3.lay", id="p3"))
d.add(page(src="p4.lay", id="p4"))
"#;
        let doc_canon = fs::canonicalize(&doc).unwrap_or(doc.clone());
        let mut overlay = BTreeMap::new();
        overlay.insert(
            doc_canon.to_string_lossy().to_string(),
            Arc::new(doc_v2.as_bytes().to_vec()),
        );
        latest_gen.store(2, Ordering::SeqCst);
        let CompileOutcome::Ready(r2) = compiler
            .compile_entry(&doc, overlay, latest_gen.clone(), 2)
            .unwrap()
        else {
            panic!("expected ready");
        };
        assert!(r2.error.is_none());
        assert_eq!(r2.pages.len(), 4);
        assert_eq!(r2.cache_hits, 2, "p1 and p2 must be cache hits");
        assert_eq!(r2.pages[0].content_id, id1);
        assert_eq!(r2.pages[1].content_id, id2);
        assert_ne!(r2.pages[2].content_id, id3, "p3 reads ctx.page.total and must recompile");
        let id3_v2 = r2.pages[2].content_id;
        let id4_v2 = r2.pages[3].content_id;

        // Change doc.meta["author"] ONLY: p1, p2, p4 MUST hit cache; ONLY p3 recompiles!
        let doc_v3 = r#"
d = document(name="CtxDeck", meta={"author": "Bob"})
d.add(page(src="p1.lay", id="p1"))
d.add(page(src="p2.lay", id="p2"))
d.add(page(src="p3.lay", id="p3"))
d.add(page(src="p4.lay", id="p4"))
"#;
        let mut overlay = BTreeMap::new();
        overlay.insert(
            doc_canon.to_string_lossy().to_string(),
            Arc::new(doc_v3.as_bytes().to_vec()),
        );
        latest_gen.store(3, Ordering::SeqCst);
        let CompileOutcome::Ready(r3) = compiler
            .compile_entry(&doc, overlay, latest_gen, 3)
            .unwrap()
        else {
            panic!("expected ready");
        };
        assert!(r3.error.is_none());
        assert_eq!(r3.cache_hits, 3, "p1, p2, p4 must stay cached on doc.meta edit");
        assert_eq!(r3.pages[0].content_id, id1);
        assert_eq!(r3.pages[1].content_id, id2);
        assert_ne!(r3.pages[2].content_id, id3_v2);
        assert_eq!(r3.pages[3].content_id, id4_v2);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn multicore_scaling_on_heavy_8page_deck() {
        let root = std::env::temp_dir().join(format!("laymesh-scale-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();

        let mut doc_src = String::from("d = document(name=\"ScaleBench\")\n");
        for i in 0..8 {
            let page_src = format!(
                r##"p = canvas(size=(240mm, 140mm), background="#fbfaf6")
p.add(text("Slide {i} · Multi-core Scaling", font_size=14pt, font_weight=700), offset=(10mm, 8mm))
xs = [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19]
ys1 = [0.1,0.3,0.7,0.9,0.6,0.4,0.8,1.0,0.5,0.2,0.4,0.8,0.9,0.6,0.3,0.5,0.7,0.8,0.4,0.2]
ys2 = [0.2,0.5,0.6,0.4,0.8,0.9,0.5,0.3,0.7,0.8,0.6,0.4,0.2,0.5,0.9,0.8,0.6,0.3,0.5,0.7]
oxs = [10mm, 120mm, 10mm, 120mm]
oys = [22mm, 22mm, 72mm, 72mm]
for k in [0, 1, 2, 3] {{
    plt = plot(size=(100mm, 44mm), x=axis(range=(0, 19), label="x"), y=axis(range=(0, 1.1), label="y"))
    plt.line(x=xs, y=ys1, color="#10a47f")
    plt.line(x=xs, y=ys2, color="#d4ab73")
    p.add(plt, offset=(oxs[k], oys[k]))
}}
p.add(formula(r"\int_0^\infty e^{{-x^2}} dx = \frac{{\sqrt{{\pi}}}}{{2}}, \quad E_{{k={i}}} = \sum_{{n=1}}^\infty \frac{{1}}{{n^2}}"), offset=(10mm, 124mm))
"##
            );
            fs::write(root.join(format!("p{i}.lay")), page_src).unwrap();
            doc_src.push_str(&format!(
                "d.add(page(src=\"p{i}.lay\", id=\"p{i}\", name=\"Slide {i}\"))\n"
            ));
        }
        let doc = root.join("deck.laydoc");
        fs::write(&doc, doc_src).unwrap();

        // Warm up global SYSTEM_FONTS OnceLock first so scaling reflects real steady-state compile
        let _warm = laymesh_core::text::FontSystem::new(true);

        let mut results = Vec::new();
        for workers in [1usize, 2, 4, 8] {
            let compiler = WorkspaceCompiler::with_workers(workers);
            let latest_gen = Arc::new(AtomicU64::new(1));
            let CompileOutcome::Ready(out) = compiler
                .compile_entry(&doc, BTreeMap::new(), latest_gen, 1)
                .unwrap()
            else {
                panic!("unexpected cancel");
            };
            assert!(out.error.is_none(), "err: {:?}", out.error);
            assert_eq!(out.pages.len(), 8);
            results.push((workers, out.compile_ms));
        }
        let t1 = results[0].1;
        for (w, ms) in &results {
            println!(
                "[scale-bench] 8 heavy pages (32 plots + 8 formulas), workers={w}: {ms:.1} ms ({:.2}x)",
                t1 / ms.max(0.1)
            );
        }
        let _ = fs::remove_dir_all(&root);
    }
}
