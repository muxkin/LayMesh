use laymesh_language::LanguageService;
use laymesh_render::raster::PreparedRaster;
pub use laymesh_render::workspace_compiler::{
    CompiledPage, DiagnosticDto, HitBox, PageMeta, WorkspaceCompiler,
};
use notify::RecommendedWatcher;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::{
        Arc, Mutex, RwLock,
        atomic::{AtomicBool, AtomicU64},
    },
    time::Instant,
};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompileSummary {
    pub revision: u64,
    pub entry_path: Option<String>,
    pub is_document: bool,
    pub doc_name: String,
    pub compile_ms: f64,
    pub active_page: usize,
    pub pages: Vec<PageMeta>,
    pub warnings: Vec<DiagnosticDto>,
    pub error: Option<DiagnosticDto>,
}

pub struct CompiledDoc {
    pub revision: u64,
    pub entry_path: Option<String>,
    pub is_document: bool,
    pub doc_name: String,
    pub compile_ms: f64,
    pub pages: Vec<Arc<CompiledPage>>,
    pub warnings: Vec<DiagnosticDto>,
    pub error: Option<DiagnosticDto>,
}

impl CompiledDoc {
    pub fn empty() -> Self {
        Self {
            revision: 0,
            entry_path: None,
            is_document: false,
            doc_name: String::new(),
            compile_ms: 0.0,
            pages: Vec::new(),
            warnings: Vec::new(),
            error: None,
        }
    }

    pub fn summary(&self, active_page: usize) -> CompileSummary {
        let clamped = if self.pages.is_empty() {
            0
        } else {
            active_page.min(self.pages.len() - 1)
        };
        CompileSummary {
            revision: self.revision,
            entry_path: self.entry_path.clone(),
            is_document: self.is_document,
            doc_name: self.doc_name.clone(),
            compile_ms: self.compile_ms,
            active_page: clamped,
            pages: self.pages.iter().map(|p| p.meta.clone()).collect(),
            warnings: self.warnings.clone(),
            error: self.error.clone(),
        }
    }
}

pub struct EngineState {
    pub doc: Arc<CompiledDoc>,
    pub active_page: usize,
    pub next_revision: u64,
}

impl Default for EngineState {
    fn default() -> Self {
        Self {
            doc: Arc::new(CompiledDoc::empty()),
            active_page: 0,
            next_revision: 1,
        }
    }
}

pub struct WorkspaceState {
    pub root_dir: Option<PathBuf>,
    pub entry_file: Option<PathBuf>,
    /// If opened from a `.lmpk` archive, tracks the archive path so Save/Close repacks it.
    pub active_lmpk: Option<PathBuf>,
    /// If opened as an unarchived template/blank draft under `app_data_dir()/drafts/`.
    pub active_draft: Option<PathBuf>,
    /// True when `.lmpk` shadow session has autosaved edits not yet repacked into the archive.
    pub dirty_since_pack: bool,
    /// True when the active `.lmpk` recovered unsaved shadow edits from an unexpected exit.
    pub recovered_autosave: bool,
    /// Unix timestamp (seconds) of the last shadow autosave (Draft or `.lmpk` only).
    pub last_autosave_unix: Option<u64>,
    /// Unsaved in-memory editor buffers keyed by canonicalized absolute path.
    pub buffers: HashMap<PathBuf, String>,
    pub dirty: HashSet<PathBuf>,
    pub dependencies: HashSet<PathBuf>,
    pub recent_paths: Vec<String>,
    pub last_internal_save: HashMap<PathBuf, Instant>,
    pub watcher: Option<RecommendedWatcher>,
}

impl Default for WorkspaceState {
    fn default() -> Self {
        Self {
            root_dir: None,
            entry_file: None,
            active_lmpk: None,
            active_draft: None,
            dirty_since_pack: false,
            recovered_autosave: false,
            last_autosave_unix: None,
            buffers: HashMap::new(),
            dirty: HashSet::new(),
            dependencies: HashSet::new(),
            recent_paths: Vec::new(),
            last_internal_save: HashMap::new(),
            watcher: None,
        }
    }
}

pub struct WindowRaster {
    pub content_id: u64,
    pub page_index: usize,
    pub raster: PreparedRaster,
}

#[derive(Default)]
pub struct RenderPool {
    pub windows: Mutex<HashMap<(String, usize), Arc<Mutex<Option<WindowRaster>>>>>,
    /// Tracks the last `(page_index, content_id)` rendered onto each WebGL2 canvas
    /// so switching pages on a shared compositor always re-uploads evicted textures.
    pub last_rendered: Mutex<HashMap<String, (usize, u64)>>,
}

impl RenderPool {
    pub fn window_slot(&self, label: &str, page_index: usize) -> Arc<Mutex<Option<WindowRaster>>> {
        let mut guard = self.windows.lock().unwrap();
        let count_for_label = guard.keys().filter(|(l, _)| l == label).count();
        if count_for_label >= 16 && !guard.contains_key(&(label.to_string(), page_index)) {
            if let Some(evict_key) = guard
                .keys()
                .find(|(l, p)| l == label && *p != page_index)
                .cloned()
            {
                guard.remove(&evict_key);
            }
        }
        guard
            .entry((label.to_string(), page_index))
            .or_insert_with(|| Arc::new(Mutex::new(None)))
            .clone()
    }

    /// Returns `true` if `label` was previously rendering a different `(page_index, content_id)`.
    pub fn mark_rendered(&self, label: &str, page_index: usize, content_id: u64) -> bool {
        let mut guard = self.last_rendered.lock().unwrap();
        let prev = guard.insert(label.to_string(), (page_index, content_id));
        prev != Some((page_index, content_id))
    }

    pub fn remove(&self, label: &str) {
        self.windows.lock().unwrap().retain(|(l, _), _| l != label);
        self.last_rendered.lock().unwrap().remove(label);
    }
}

pub struct AppConfig {
    pub repo_root: PathBuf,
    pub verify_m1: bool,
    pub verify_m2: bool,
    pub verify_m3: bool,
    pub verify_m4: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InkStroke {
    pub page_index: usize,
    pub color: String,
    pub width: f64,
    pub points: Vec<[f64; 2]>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentationState {
    pub active: bool,
    pub page_index: usize,
    pub page_count: usize,
    pub direction: i8,
    pub time_sec: f64,
    pub playing: bool,
    pub blackout: Option<String>,
    pub timer_paused: bool,
    pub target_minutes: u32,
    pub laser: Option<[f64; 2]>,
    pub ink_strokes: Vec<InkStroke>,
    pub monitor_index: usize,
    pub fullscreen: bool,
    #[serde(skip)]
    pub presenter_was_fullscreen: bool,
    pub sequence: u64,
}

impl Default for PresentationState {
    fn default() -> Self {
        Self {
            active: false,
            page_index: 0,
            page_count: 0,
            direction: 1,
            time_sec: 0.0,
            playing: false,
            blackout: None,
            timer_paused: false,
            target_minutes: 15,
            laser: None,
            ink_strokes: Vec::new(),
            monitor_index: 0,
            fullscreen: true,
            presenter_was_fullscreen: false,
            sequence: 0,
        }
    }
}

pub struct AppState {
    pub config: AppConfig,
    pub workspace: RwLock<WorkspaceState>,
    pub engine: RwLock<EngineState>,
    pub compiler: WorkspaceCompiler,
    pub compile_gen: Arc<AtomicU64>,
    pub renders: RenderPool,
    /// Cached thumbnail PNG bytes keyed by `(page.content_id, target_width)`.
    pub thumbnails: Mutex<HashMap<(u64, u32), Vec<u8>>>,
    pub language: Mutex<LanguageService>,
    pub presentation: Mutex<PresentationState>,
    pub export_seq: AtomicU64,
    pub export_cancels: Mutex<HashMap<u64, Arc<AtomicBool>>>,
}

impl AppState {
    pub fn new(config: AppConfig) -> Self {
        Self {
            config,
            workspace: RwLock::new(WorkspaceState::default()),
            engine: RwLock::new(EngineState::default()),
            compiler: WorkspaceCompiler::new(),
            compile_gen: Arc::new(AtomicU64::new(0)),
            renders: RenderPool::default(),
            thumbnails: Mutex::new(HashMap::new()),
            language: Mutex::new(LanguageService::new("zh")),
            presentation: Mutex::new(PresentationState::default()),
            export_seq: AtomicU64::new(1),
            export_cancels: Mutex::new(HashMap::new()),
        }
    }
}
