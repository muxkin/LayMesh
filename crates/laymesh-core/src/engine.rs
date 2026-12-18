use crate::{
    Diagnostic, Loc, Result,
    model::*,
    parser::{self, Expr, ExprKind, Stmt, StmtKind},
};
use serde_json::{Value as Json, json};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
    sync::LazyLock,
};

pub static API: LazyLock<Json> =
    LazyLock::new(|| serde_json::from_str(include_str!("../api.json")).unwrap());
/// Builtin string variables are fallback bindings, so user scopes retain priority.
pub fn predefined_variables() -> &'static Vec<Json> {
    API["predefinedVariables"].as_array().unwrap()
}
pub fn predefined_value(name: &str) -> Option<&'static str> {
    predefined_variables().iter().find(|v| v["name"] == name)?["value"].as_str()
}
/// Interactive compilation reuses pure geometry without changing the asset
/// lifetime contract of the returned scene or caching diagnostics and IDs.
pub fn compile_preview_source(source: &str, file: &str, host: Host) -> Result<Scene> {
    crate::geometry_cache::interactive(|| compile_source(source, file, host))
}
pub struct Engine {
    speaker_notes: Option<String>,
    pub host: Host,
    pub warnings: Vec<Diagnostic>,
    pub(crate) css_warnings: RefCell<BTreeMap<(String, usize, String), Diagnostic>>,
    pub(crate) css_viewport: [f64; 2],
    pub(crate) css_entry_file: Option<String>,
    pub fonts: crate::text::FontSystem,
    pub(crate) art_cache: BTreeMap<String, Json>,
    pub unit: String,
    pub dpi: f64,
    pub canvas: Option<Rc<RefCell<Object>>>,
    pub(crate) document_mode: bool,
    pub(crate) page_transition_override: Option<crate::document::TransitionSpec>,
    pub(crate) page_context: PageContext,
    pub(crate) ctx_reads: std::cell::Cell<u32>,
    pub(crate) document: Option<Rc<RefCell<Object>>>,
    pub modules: BTreeMap<String, Scope>,
    pub loading: BTreeSet<String>,
    pub objects: BTreeMap<usize, Rc<RefCell<Object>>>,
    pub styles: Vec<crate::style::StyleRule>,
    pub(crate) style_cache: RefCell<crate::style::StyleCache>,
    pub animation_sheets: Vec<crate::animation::css::Sheet>,
    pub animation_steps: Vec<crate::animation::StepSpec>,
    pub media: crate::media::Media,
    pub file: String,
    pub steps: usize,
    pub calls: usize,
    pub serial: usize,
    pub(crate) unnamed_instances: usize,
    pub(crate) instance_names: BTreeMap<String, usize>,
    // Successful image reads are a snapshot for one preview compilation only.
    preview_images: BTreeMap<String, Json>,
    session_fonts: Option<Rc<RefCell<crate::session::State>>>,
    pub(crate) current_site: u64,
    pub(crate) query_path: Vec<u64>,
    call_origins: BTreeMap<(String, usize), (V, V)>,
    cyclic_scopes: Vec<std::rc::Weak<RefCell<Environment>>>,
}
impl Drop for Engine {
    fn drop(&mut self) {
        let _profile = crate::session::profile("engine_drop");
        if let Some(state) = &self.session_fonts {
            let mut state = state.borrow_mut();
            state.fonts = Some(std::mem::replace(
                &mut self.fonts,
                crate::text::FontSystem::new(false),
            ));
            state.fonts_borrowed = false;
        }
        // User functions close over their defining environment, and layer
        // handles point back to plots. Break these deliberate Rc cycles at
        // compilation end so repeated WASM editor requests remain bounded.
        for scope in &self.cyclic_scopes {
            if let Some(scope) = scope.upgrade() {
                scope.borrow_mut().values.clear();
            }
        }
        for object in self.objects.values() {
            let mut o = object.borrow_mut();
            o.args = Default::default();
            o.layers = Default::default();
        }
    }
}
enum Flow {
    Normal,
    Return(V),
    Break,
    Continue,
}
enum PreparedCall {
    Done(V, bool),
    UserFn(V, Vec<V>, Args, Loc),
}
impl Engine {
    pub(crate) fn load_image(&mut self, path: &str, file: &str, loc: Loc) -> Result<Json> {
        let preview = crate::asset_cache::is_preview();
        if preview {
            if let Some(asset) = self.preview_images.get(path) {
                return Ok(asset.clone());
            }
        }
        let bytes = self.host.read(path, file, loc)?;
        let asset =
            crate::assets::load_with_limit(&bytes, path, file, loc, self.host.max_image_pixels)?;
        if preview {
            self.preview_images.insert(path.into(), asset.clone());
        }
        Ok(asset)
    }

    pub fn new(host: Host) -> Self {
        let (fonts, session_fonts) = crate::session::take_fonts(&host);
        Self {
            speaker_notes: None,
            host,
            warnings: vec![],
            css_warnings: RefCell::new(BTreeMap::new()),
            css_viewport: [0.; 2],
            css_entry_file: None,
            fonts,
            art_cache: BTreeMap::new(),
            unit: "mm".into(),
            dpi: 96.,
            canvas: None,
            document_mode: false,
            page_transition_override: None,
            page_context: PageContext::default(),
            ctx_reads: std::cell::Cell::new(0),
            document: None,
            modules: BTreeMap::new(),
            loading: BTreeSet::new(),
            objects: BTreeMap::new(),
            styles: vec![],
            style_cache: RefCell::new(crate::style::StyleCache::default()),
            animation_sheets: vec![],
            animation_steps: vec![],
            media: crate::media::Media::default(),
            file: String::new(),
            steps: 0,
            calls: 0,
            serial: 0,
            unnamed_instances: 0,
            instance_names: BTreeMap::new(),
            preview_images: BTreeMap::new(),
            session_fonts,
            current_site: 0,
            query_path: vec![],
            call_origins: BTreeMap::new(),
            cyclic_scopes: vec![],
        }
    }
    pub fn error(&self, c: &str, m: impl Into<String>, l: Loc) -> Diagnostic {
        Diagnostic::new(c, m, &self.file, l)
    }
    pub fn warn(&mut self, c: &str, m: impl Into<String>, l: Loc) {
        crate::session::queries::effect();
        let d = self.error(c, m, l);
        if !self.warnings.iter().any(|w| {
            w.file == d.file && w.loc == d.loc && w.code == d.code && w.message == d.message
        }) {
            self.warnings.push(d);
        }
    }
    pub fn len(&self, v: &V, l: Loc) -> Result<f64> {
        value_length(v, &self.unit, self.dpi)
            .filter(|n| n.is_finite())
            .ok_or_else(|| self.error("E_UNIT", "需要有限的物理长度", l))
    }
    pub fn scalar(&self, v: &V, l: Loc) -> Result<f64> {
        match v.value() {
            V::Number(n, u) if u.is_empty() && n.is_finite() => Ok(*n),
            _ => Err(self.error("E_UNIT", "需要有限的无单位数值", l)),
        }
    }
    pub(crate) fn instance_identity(&self) -> Option<String> {
        if self.current_site == 0 || crate::session::active().is_none() {
            return None;
        }
        use std::hash::{Hash, Hasher};
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        self.query_path.hash(&mut hash);
        self.current_site.hash(&mut hash);
        Some(format!("{:016x}", hash.finish()))
    }
    pub fn object(&mut self, kind: &str, args: Args, loc: Loc) -> V {
        if kind == "group" {
            crate::session::queries::construction(self);
        } else if !crate::session::values::immutable_kind(kind) {
            crate::session::queries::effect();
        }
        self.serial += 1;
        {
            let object = Rc::new(RefCell::new(Object {
                syntax_site: self.current_site,
                cache_identity: 0,
                placed_key: None,
                origin_revision: 0,
                origin_dependencies: Default::default(),
                kind: kind.into(),
                args: args.into(),
                file: self.file.clone(),
                loc,
                id: self.serial,
                nodes: vec![],
                layers: Default::default(),
                sealed: false,
                width: 0.,
                height: 0.,
                node: None,
                parent: 0,
            }));
            self.objects.insert(self.serial, object.clone());
            V::Object(object)
        }
    }
    pub fn compile(&mut self, source: &str, file: &str) -> Result<Scene> {
        // Public Engine users can update Host buffers after construction.
        // Refresh the context at entry, reusing an unchanged snapshot.
        self.fonts.bind_host(&self.host);
        self.preview_images.clear();
        self.style_cache.borrow_mut().clear();
        self.ctx_reads.set(0);
        self.file = file.into();
        self.run_entry(source, file)?;
        let c = self.canvas.clone().ok_or_else(|| {
            self.error(
                "E_CANVAS",
                "入口文件需要声明 canvas(...) 或使用 add(...) 放置素材",
                Loc {
                    line: 1,
                    column: 1,
                    offset: 0,
                },
            )
        })?;
        self.finish_scene(c)
    }
    pub(crate) fn run_entry(&mut self, source: &str, file: &str) -> Result<()> {
        let _profile = crate::session::profile("run_entry");
        self.file = file.into();
        self.css_entry_file = Some(file.into());
        let stmts = crate::session::parse(source, file)?;
        let notes: Vec<_> = stmts
            .iter()
            .filter_map(|s| match &s.kind {
                StmtKind::Note(text) => Some(crate::parser::normalize_note(text)),
                _ => None,
            })
            .filter(|s| !s.is_empty())
            .collect();
        self.speaker_notes = (!notes.is_empty()).then(|| notes.join("\n\n"));
        let scope = Environment::root_entry();
        if !matches!(self.run(&stmts, &scope)?, Flow::Normal) {
            return Err(self.error(
                "E_STATEMENT",
                "入口顶层不能使用 return、break 或 continue",
                Loc {
                    line: 1,
                    column: 1,
                    offset: 0,
                },
            ));
        }
        Ok(())
    }
    fn finish_scene(&mut self, c: Rc<RefCell<Object>>) -> Result<Scene> {
        let _profile = crate::session::profile("finish_scene");
        let c = c.borrow();
        for node in &c.nodes {
            if let Some(b) = crate::session::nodes::decorated_bounds(node) {
                if b.x0 < -0.01 || b.y0 < -0.01 || b.x1 > c.width + 0.01 || b.y1 > c.height + 0.01 {
                    self.warn(
                        "W_EFFECT_OVERFLOW",
                        "Decorated content or effects extend beyond the canvas",
                        Loc::default(),
                    );
                }
            }
        }
        let canvas_style = self.styled("canvas", &c.args, &Args::new())?;
        let mut nodes = c.nodes.clone();
        self.prepare_media_posters(&mut nodes)?;
        crate::asset_cache::retain_nodes(&nodes);
        let mut animation = self.compile_animation(&nodes)?;
        if self.media.cues.iter().any(|cue| cue.scope == "page") {
            let mut a = animation.take().unwrap_or_default();
            for (reduced, print) in [(false, false), (true, false), (false, true), (true, true)] {
                let duration = crate::media::duration(&self.media, Some(&a), reduced, print)?;
                let timeline = if print {
                    if reduced {
                        &mut a.print_reduced
                    } else {
                        &mut a.print
                    }
                } else if reduced {
                    &mut a.reduced
                } else {
                    &mut a.normal
                };
                timeline.duration = duration;
                if timeline.steps.is_empty() && duration > 0. {
                    timeline.steps.push(crate::animation::Step {
                        name: "Media".into(),
                        trigger: "after-previous".into(),
                        start: 0.,
                        duration,
                        hold: 0.,
                        clips: vec![],
                    });
                }
            }
            animation = Some(a);
        }
        // Group measurement and placement can replay the same text recipe.
        // Retain distinct widths/heights and locations, suppress exact repeats.
        let mut overflows = BTreeSet::new();
        let scene = Scene {
            speaker_notes: self.speaker_notes.clone(),
            media: self.media.clone(),
            page_transition: if let Some(spec) = &self.page_transition_override {
                spec.compile(Some(&self.host))?
            } else {
                crate::page_transition::compile(&canvas_style, &self.file, c.loc)?
            },
            animation,
            schema_version: 8,
            width: c.width,
            height: c.height,
            background: canvas_style
                .get("background")
                .map(V::json)
                .unwrap_or(json!("none")),
            layout_dpi: self.dpi,
            canvas_unit: self.unit.clone(),
            export_dpi: 1200.,
            nodes,
            warnings: self
                .warnings
                .iter()
                .filter(|w| {
                    w.code != "W_TEXT_OVERFLOW"
                        || overflows.insert((&w.file, w.loc.offset, &w.message))
                })
                .cloned()
                .chain(self.css_diagnostics())
                .collect(),
            fonts: self.fonts.assets.clone(),
            font_requests: self.fonts.requests.values().cloned().collect(),
            ctx_reads: self.ctx_reads.get(),
        };
        if let Some(sources) = &self.host.object_sources {
            *sources.borrow_mut() = self.collect_object_sources(&scene);
        }
        Ok(scene)
    }
    fn collect_object_sources(&self, scene: &Scene) -> ObjectSources {
        fn collect_visible_keys(node: &SceneNode, keys: &mut BTreeSet<String>) {
            keys.insert(node.source_key());
            // Plot internals are generated drawing geometry. Only the placed
            // plot and any containing authored group have source locations.
            if node
                .details()
                .and_then(|d| d.plot_bounds.as_ref())
                .is_none()
            {
                for child in &node.children {
                    collect_visible_keys(child, keys);
                }
            }
        }
        let mut keys = BTreeSet::new();
        for node in &scene.nodes {
            collect_visible_keys(node, &mut keys);
        }
        let mut sources = ObjectSources::new();
        // Group layout may replay an instance with the same key. Its original
        // authored instance has the lower serial and carries the source site.
        for object in self.objects.values() {
            let object = object.borrow();
            if object.kind != "instance" || object.loc.line == 0 {
                continue;
            }
            let Some(key) = object.node.as_deref().map(SceneNode::source_key) else {
                continue;
            };
            if keys.remove(&key) {
                sources.insert(
                    key,
                    ObjectSource {
                        file: object.file.clone(),
                        line: object.loc.line,
                        column: object.loc.column,
                    },
                );
            }
            if keys.is_empty() {
                break;
            }
        }
        sources
    }
    fn module(&mut self, path: &str, l: Loc) -> Result<Scope> {
        if self.loading.contains(path) {
            return Err(self.error("E_IMPORT", format!("循环导入：{path}"), l));
        }
        if let Some(s) = self.modules.get(path) {
            return Ok(s.clone());
        }
        self.loading.insert(path.into());
        let input = self.host.read(path, &self.file, l)?;
        let source =
            String::from_utf8(input).map_err(|_| self.error("E_IMPORT", "模块不是 UTF-8", l))?;
        let stmts = crate::session::parse(&source, path)?;
        let scope = Environment::root_module();
        let old = std::mem::replace(&mut self.file, path.into());
        let result = self.run(&stmts, &scope);
        self.file = old;
        self.loading.remove(path);
        result?;
        let exports = Environment::root();
        for stmt in stmts.iter() {
            let n = match &stmt.kind {
                StmtKind::Bind(n, _, true) | StmtKind::Function(n, _, _, true) => Some(n),
                _ => None,
            };
            if let Some(n) = n {
                if let Some(v) = Environment::get(&scope, &n) {
                    exports.borrow_mut().values.insert(n.clone(), v);
                }
            }
        }
        self.modules.insert(path.into(), exports.clone());
        Ok(exports)
    }
    fn run(&mut self, stmts: &[Stmt], scope: &Scope) -> Result<Flow> {
        self.declare_functions(stmts, scope);
        for stmt in stmts {
            crate::session::checkpoint(&self.file, stmt.loc)?;
            self.steps += 1;
            if self.steps > 1_000_000 {
                return Err(self.error("E_LIMIT", "执行步骤超过 1,000,000", stmt.loc));
            }
            self.query_path.push(stmt.identity);
            let flow = self.run_statement(stmt, scope);
            self.query_path.pop();
            let flow = flow?;
            if !matches!(flow, Flow::Normal) {
                return Ok(flow);
            }
        }
        Ok(Flow::Normal)
    }
    #[inline(never)]
    fn run_statement(&mut self, stmt: &Stmt, scope: &Scope) -> Result<Flow> {
        // Keep recursive returns outside the large statement dispatch frame.
        match &stmt.kind {
            StmtKind::Return(e) => Ok(Flow::Return(self.eval(e, scope)?)),
            StmtKind::Bind(n, e, _) => {
                self.run_binding(n, e, scope, stmt.loc)?;
                Ok(Flow::Normal)
            }
            StmtKind::If(bs, other) => self.run_if(bs, other, scope),
            _ => self.run_other_statement(stmt, scope),
        }
    }
    #[inline(never)]
    fn run_binding(
        &mut self,
        name: &str,
        expression: &Expr,
        scope: &Scope,
        loc: Loc,
    ) -> Result<()> {
        let value = self.eval(expression, scope)?;
        self.bind_value(name, value, scope, loc)
    }
    #[inline(never)]
    fn declare_functions(&mut self, stmts: &[Stmt], scope: &Scope) {
        for stmt in stmts {
            if let StmtKind::Function(n, ps, body, _) = &stmt.kind {
                let (params, body) = crate::session::active()
                    .and_then(|s| s.borrow().syntax.function(stmt.identity))
                    .unwrap_or_else(|| (Rc::new(ps.clone()), Rc::new(body.clone())));
                self.cyclic_scopes.push(Rc::downgrade(scope));
                scope.borrow_mut().values.insert(
                    n.clone(),
                    V::Function {
                        revision: stmt.revision,
                        params,
                        body,
                        scope: scope.clone(),
                        file: self.file.clone(),
                    },
                );
            }
        }
    }
    #[inline(never)]
    fn run_if(
        &mut self,
        branches: &[(Expr, Vec<Stmt>)],
        other: &[Stmt],
        scope: &Scope,
    ) -> Result<Flow> {
        let mut branch = other;
        for (condition, body) in branches {
            if self.truth(condition, scope)? {
                branch = body;
                break;
            }
        }
        self.run(branch, &Environment::child(scope))
    }
    #[inline(never)]
    fn run_other_statement(&mut self, stmt: &Stmt, scope: &Scope) -> Result<Flow> {
        match &stmt.kind {
            StmtKind::Bind(..) | StmtKind::Return(..) | StmtKind::If(..) => unreachable!(),
            StmtKind::BindPattern(pat, expr) => {
                let value = self.eval(expr, scope)?;
                let bindings = self.bind_pattern(pat, value, stmt.loc)?;
                for (name, val) in bindings {
                    self.bind_value(&name, val, scope, stmt.loc)?;
                }
            }
            StmtKind::AssignPath {
                root,
                indices,
                op,
                value,
            } => {
                if Environment::is_readonly(scope, root) {
                    return Err(self.error("E_BINDING", "导入的名字不可赋值", stmt.loc));
                }
                let current = Environment::get(scope, root)
                    .ok_or_else(|| self.error("E_NAME", format!("未知名称 {root}"), stmt.loc))?;
                let mut eval_indices = Vec::with_capacity(indices.len());
                for idx_expr in indices {
                    eval_indices.push((self.eval(idx_expr, scope)?, idx_expr.loc));
                }
                let rhs = self.eval(value, scope)?;
                let updated = self.update_collection_path(
                    &current,
                    &eval_indices,
                    op.as_deref(),
                    rhs,
                    stmt.loc,
                )?;
                self.bind_value(root, updated, scope, stmt.loc)?;
            }
            StmtKind::Expr(e) => {
                if !matches!(
                    &e.kind,
                    ExprKind::Call(..) | ExprKind::Method(..) | ExprKind::Invoke(..)
                ) {
                    return Err(self.error(
                        "E_STATEMENT",
                        "独立语句只能调用画布/模板构造函数、add 或容器动作方法",
                        stmt.loc,
                    ));
                }
                let had_canvas = self.canvas.is_some();
                let (value, allowed_action) = self.eval_statement_call(e, scope)?;
                let created_canvas = !had_canvas
                    && self.canvas.is_some()
                    && value.object().is_some_and(|o| o.borrow().kind == "canvas");
                if !allowed_action && !created_canvas {
                    return Err(self.error(
                        "E_STATEMENT",
                        "独立语句可调用 canvas/页面模板、add 或容器动作方法；纯值函数请赋值给变量",
                        stmt.loc,
                    ));
                }
                if let Some(instance) = value.object().filter(|o| o.borrow().kind == "instance") {
                    self.unnamed_instances += 1;
                    let name = format!("@{}", self.unnamed_instances);
                    self.rename_instance(&mut instance.borrow_mut(), name);
                }
            }
            StmtKind::Function(..) | StmtKind::Note(_) => {}
            StmtKind::Break => return Ok(Flow::Break),
            StmtKind::Continue => return Ok(Flow::Continue),
            StmtKind::Import(ns, path) => {
                crate::session::queries::effect();
                let path = resolve_module(&self.file, path);
                let m = self.module(&path, stmt.loc)?;
                for (n, a) in ns {
                    let v = Environment::get(&m, n).ok_or_else(|| {
                        self.error("E_IMPORT", format!("模块没有导出 {n}"), stmt.loc)
                    })?;
                    scope.borrow_mut().values.insert(a.clone(), v);
                    scope.borrow_mut().readonly.push(a.clone());
                }
            }
            StmtKind::ImportModule(path, alias) => {
                crate::session::queries::effect();
                let path = resolve_module(&self.file, path);
                let m = self.module(&path, stmt.loc)?;
                let exports = m.borrow().values.clone().into();
                scope
                    .borrow_mut()
                    .values
                    .insert(alias.clone(), V::Module { path, exports });
                scope.borrow_mut().readonly.push(alias.clone());
            }
            StmtKind::Style(css) => {
                crate::session::queries::effect();
                self.stylesheet_scoped(css, &self.file.clone(), stmt.loc, Some(&self.file.clone()))?
            }
            StmtKind::For(n, seq, body) => {
                let v = self.eval(seq, scope)?;
                let vs = self.sequence(v, stmt.loc)?;
                if vs.len() > 10_000 {
                    return Err(self.error("E_LIMIT", "循环次数超过 10,000", stmt.loc));
                }
                for (iteration, v) in vs.into_iter().enumerate() {
                    let s = Environment::child(scope);
                    let bindings = self.bind_pattern(n, v, stmt.loc)?;
                    s.borrow_mut().values.extend(bindings);
                    self.query_path.push(iteration as u64);
                    let flow = self.run(body, &s);
                    self.query_path.pop();
                    match flow? {
                        Flow::Break => break,
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        _ => {}
                    }
                }
            }
            StmtKind::While(c, body) => {
                let mut count = 0;
                while self.truth(c, scope)? {
                    count += 1;
                    if count > 10_000 {
                        return Err(self.error("E_LIMIT", "循环次数超过 10,000", stmt.loc));
                    }
                    self.query_path.push(count as u64);
                    let flow = self.run(body, &Environment::child(scope));
                    self.query_path.pop();
                    match flow? {
                        Flow::Break => break,
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        _ => {}
                    }
                }
            }
        }
        Ok(Flow::Normal)
    }
    #[inline(never)]
    fn bind_value(&mut self, n: &str, v: V, scope: &Scope, l: Loc) -> Result<()> {
        if let Some(o) = v.object() {
            let mut o = o.borrow_mut();
            if o.node.is_some() {
                let count = self.instance_names.entry(n.to_string()).or_default();
                *count += 1;
                let name = if *count == 1 {
                    n.to_string()
                } else {
                    format!("{n}#{count}")
                };
                self.rename_instance(&mut o, name);
            }
        }
        if !Environment::set(scope, n.to_string(), v) {
            return Err(self.error("E_BINDING", "导入的名字不可赋值", l));
        }
        Ok(())
    }
    fn rename_instance(&self, instance: &mut Object, name: String) {
        let Some(mut node) = instance.node.take() else {
            return;
        };
        let old = node.id.clone();
        // Release the cache's duplicate handle before assigning a new binding
        // name. Other snapshots still retain normal copy-on-write protection.
        let detached = if old != name {
            instance
                .placed_key
                .as_deref()
                .and_then(|key| crate::session::nodes::detach_for_rename(key, &node))
        } else {
            None
        };
        if old != name {
            let mut renamed = false;
            if let Some(owner) = self.objects.get(&instance.parent) {
                let mut owner = owner.borrow_mut();
                if let Some(target) = owner.nodes.iter_mut().rev().find(|n| n.id == old) {
                    // Release the parent's duplicate handle before changing
                    // only the instance header. Immutable cached snapshots,
                    // when present, still trigger Arc's copy-on-write.
                    let previous = std::mem::replace(
                        target,
                        std::sync::Arc::new(SceneNode::new(NodeKind::Group, 0., 0.)),
                    );
                    drop(previous);
                    std::sync::Arc::make_mut(&mut node).id = name.clone();
                    *target = node.clone();
                    renamed = true;
                }
            }
            if !renamed {
                std::sync::Arc::make_mut(&mut node).id = name;
            }
        }
        if let Some(key) = &instance.placed_key {
            crate::session::nodes::renamed(key, &node, detached);
        }
        instance.node = Some(node);
    }
    fn truth(&mut self, e: &Expr, s: &Scope) -> Result<bool> {
        match self.eval(e, s)? {
            V::Bool(b) => Ok(b),
            _ => Err(self.error("E_TYPE", "条件必须为布尔值", e.loc)),
        }
    }
    pub fn eval(&mut self, e: &Expr, s: &Scope) -> Result<V> {
        crate::session::checkpoint(&self.file, e.loc)?;
        if e.site == 0 {
            return self.eval_uncached(e, s);
        }
        let old = std::mem::replace(&mut self.current_site, e.site);
        let result = self.eval_query(e, s);
        self.current_site = old;
        result
    }
    #[inline(never)]
    fn eval_query(&mut self, e: &Expr, s: &Scope) -> Result<V> {
        let session = e.identity != 0 && crate::session::active().is_some();
        let candidate = session
            && matches!(
                &e.kind,
                ExprKind::Call(..)
                    | ExprKind::Method(..)
                    | ExprKind::Invoke(..)
                    | ExprKind::List(_)
                    | ExprKind::Dict(_)
                    | ExprKind::ListComp(..)
                    | ExprKind::DictComp(..)
                    | ExprKind::Slice(..)
                    | ExprKind::Binary(..)
            );
        if !candidate {
            return self.eval_uncached(e, s);
        }
        // Container mutations cannot be replayed as pure queries. Preserve
        // their call path for child identities, while recording child reads
        // directly in any enclosing construction transaction.
        if matches!(&e.kind, ExprKind::Call(parts, _) if
            (parts.len() == 1 && parts[0] == "add"
                && !Self::has_authored_function(s, "add"))
            || (parts.len() >= 2 && matches!(parts.last().unwrap().as_str(), "add" | "fuse" | "animate" | "step" | "play")))
            || matches!(&e.kind, ExprKind::Method(_, m, _) if matches!(m.as_str(), "add" | "fuse" | "animate" | "step" | "play"))
        {
            self.query_path.push(e.site);
            let result = self.eval_uncached(e, s);
            self.query_path.pop();
            return result;
        }
        use std::hash::{Hash, Hasher};
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        self.query_path.hash(&mut hash);
        self.unit.hash(&mut hash);
        self.dpi.to_bits().hash(&mut hash);
        self.canvas.is_some().hash(&mut hash);
        let key = hash.finish();
        if let Some(value) = crate::session::queries::begin(self, e, s, key) {
            return Ok(value);
        }
        let steps = self.steps;
        let calls = self.calls;
        self.query_path.push(e.site);
        let mut result = self.eval_uncached(e, s);
        self.query_path.pop();
        crate::session::queries::end(self, e, key, steps, calls, &mut result);
        result
    }
    #[inline(never)]
    fn eval_uncached(&mut self, e: &Expr, s: &Scope) -> Result<V> {
        // Debug builds also need to honor the 64-call limit on small native stacks.
        // Drop the larger expression dispatch frame before entering user code.
        match &e.kind {
            ExprKind::Call(..) | ExprKind::Method(..) | ExprKind::Invoke(..) => {
                self.eval_call_expr(e, s).map(|(v, _)| v)
            }
            ExprKind::Binary(op, a, b) => self.eval_binary(op, a, b, s, e.loc),
            _ => self.eval_other(e, s),
        }
    }
    fn eval_statement_call(&mut self, e: &Expr, s: &Scope) -> Result<(V, bool)> {
        let old = std::mem::replace(&mut self.current_site, e.site);
        self.query_path.push(e.site);
        let result = self.eval_call_expr(e, s);
        self.query_path.pop();
        self.current_site = old;
        result
    }
    fn eval_call_expr(&mut self, e: &Expr, s: &Scope) -> Result<(V, bool)> {
        match self.prepare_call_expr(e, s)? {
            PreparedCall::Done(v, allowed) => Ok((v, allowed)),
            PreparedCall::UserFn(callee, pos, named, loc) => {
                Ok((self.invoke_function(callee, pos, named, loc)?, false))
            }
        }
    }
    #[inline(never)]
    fn prepare_call_expr(&mut self, e: &Expr, s: &Scope) -> Result<PreparedCall> {
        crate::session::checkpoint(&self.file, e.loc)?;
        match &e.kind {
            ExprKind::Call(parts, args) => {
                if parts.len() == 1 {
                    let name = parts[0].as_str();
                    if let Some(func @ V::Function { .. }) = Environment::get(s, name) {
                        let (pos, named) =
                            self.eval_call_arguments_for_api(None, args, s, e.loc)?;
                        return Ok(PreparedCall::UserFn(func, pos, named, e.loc));
                    }
                    if name == "add" && self.canvas.is_none() {
                        self.ensure_implicit_canvas(s, e.loc)?;
                    }
                    let (pos, named) =
                        self.eval_call_arguments_for_api(Some(name), args, s, e.loc)?;
                    let allowed_stmt = matches!(name, "add" | "canvas");
                    return Ok(PreparedCall::Done(
                        self.call_builtin(parts, pos, named, s, e.loc)?,
                        allowed_stmt,
                    ));
                }
                if parts.len() == 2
                    && crate::arrows::is_arrow(&parts.join("."))
                    && Environment::get(s, &parts[0]).is_none()
                {
                    let qualified = parts.join(".");
                    let (pos, named) =
                        self.eval_call_arguments_for_api(Some(&qualified), args, s, e.loc)?;
                    return Ok(PreparedCall::Done(
                        self.call_builtin(parts, pos, named, s, e.loc)?,
                        false,
                    ));
                }
                let mut receiver = self.resolve_root_ref(&parts[0], s, e.loc)?;
                for member in &parts[1..parts.len() - 1] {
                    receiver = self.member(receiver, member, e.loc)?;
                }
                let method = parts.last().unwrap();
                self.eval_and_dispatch_member(receiver, method, args, s, e.loc)
            }
            ExprKind::Method(receiver_expr, method, args) => {
                let receiver = self.eval(receiver_expr, s)?;
                self.eval_and_dispatch_member(receiver, method, args, s, e.loc)
            }
            ExprKind::Invoke(callee_expr, args) => {
                let callee = self.eval(callee_expr, s)?;
                let (pos, named) = self.eval_call_arguments_for_api(None, args, s, e.loc)?;
                Ok(PreparedCall::UserFn(callee, pos, named, e.loc))
            }
            _ => unreachable!(),
        }
    }
    fn resolve_root_ref(&self, name: &str, s: &Scope, l: Loc) -> Result<V> {
        if let Some(v) = Environment::get(s, name) {
            Ok(v)
        } else if name == "self" {
            Ok(crate::geometry_query::root(None))
        } else if name == "ctx" {
            Ok(V::Context(ContextView::Root {
                is_main: Environment::is_main(s),
            }))
        } else if name == "null" {
            Ok(V::Null)
        } else {
            Err(self.error("E_NAME", format!("未知名称 {name}"), l))
        }
    }
    #[inline(never)]
    fn has_authored_function(scope: &Scope, name: &str) -> bool {
        matches!(Environment::get(scope, name), Some(V::Function { .. }))
    }
    #[inline(never)]
    fn ensure_implicit_canvas(&mut self, s: &Scope, loc: Loc) -> Result<()> {
        if self.document_mode || Self::has_authored_function(s, "add") {
            return Ok(());
        }
        // Establish layout DPI and the CSS viewport before evaluating the material.
        let args = Args::from([
            (
                "size".into(),
                V::List(vec![V::num(160.), V::num(90.)].into()),
            ),
            ("layout_dpi".into(), V::num(96.)),
        ]);
        self.call_builtin(&["canvas".into()], vec![], args, s, loc)?;
        Ok(())
    }
    #[inline(never)]
    fn eval_binary(&mut self, op: &str, a: &Expr, b: &Expr, s: &Scope, l: Loc) -> Result<V> {
        let left = self.eval(a, s)?;
        if op == "and" && matches!(left, V::Bool(false)) {
            Ok(V::Bool(false))
        } else if op == "or" && matches!(left, V::Bool(true)) {
            Ok(V::Bool(true))
        } else {
            let right = self.eval(b, s)?;
            self.binary(op, &left, &right, l).map_err(|error| {
                crate::unit_diagnostics::annotate(
                    op,
                    a,
                    b,
                    &left,
                    &right,
                    error,
                    |op, a, b, loc| self.binary(op, &a, &b, loc),
                )
            })
        }
    }
    #[inline(never)]
    fn eval_other(&mut self, e: &Expr, s: &Scope) -> Result<V> {
        let l = e.loc;
        Ok(match &e.kind {
            ExprKind::Number(n, u) => {
                if !n.is_finite() {
                    return Err(self.error("E_UNIT", "数值不是有限值", l));
                }
                if u == "px" && self.canvas.is_none() {
                    return Err(self.error("E_UNIT", "px 需要先定义画布的 layout_dpi", l));
                }
                if !matches!(
                    u.as_str(),
                    "" | "mm"
                        | "cm"
                        | "in"
                        | "inch"
                        | "pt"
                        | "px"
                        | "deg"
                        | "rad"
                        | "grad"
                        | "turn"
                        | "s"
                        | "ms"
                ) {
                    return Err(self.error("E_UNIT", format!("未知单位 {u}"), l));
                }
                if matches!(u.as_str(), "rad" | "grad" | "turn") {
                    V::Number(
                        match u.as_str() {
                            "rad" => n.to_degrees(),
                            "grad" => n * 0.9,
                            _ => n * 360.,
                        },
                        "deg".into(),
                    )
                } else {
                    V::Number(*n, u.clone())
                }
            }
            ExprKind::Bool(b) => V::Bool(*b),
            ExprKind::String(text, raw, fmt) => V::Text(
                if *fmt {
                    self.interpolate(text, s, l)?
                } else {
                    text.clone()
                },
                *raw,
            ),
            ExprKind::List(es) => {
                let mut out = Vec::with_capacity(es.len());
                for item in es {
                    if let ExprKind::Spread(inner) = &item.kind {
                        match self.eval(inner, s)?.value() {
                            V::List(xs) => {
                                if out.len() + xs.len() > 100_000 {
                                    return Err(self.error(
                                        "E_LIMIT",
                                        "列表长度超过 100,000 上限",
                                        item.loc,
                                    ));
                                }
                                out.extend(xs.iter().cloned());
                            }
                            _ => {
                                return Err(self.error(
                                    "E_TYPE",
                                    "列表展开 ... 需要列表值",
                                    item.loc,
                                ));
                            }
                        }
                    } else {
                        out.push(self.eval(item, s)?);
                    }
                }
                V::List(out.into())
            }
            ExprKind::Spread(_) => {
                return Err(self.error(
                    "E_SYNTAX",
                    "... 展开只能用于列表 [...] 或字典 {...} 字面量",
                    l,
                ));
            }
            ExprKind::Dict(es) => {
                let mut d = indexmap::IndexMap::new();
                for (key, value) in es {
                    if let Some(key) = key {
                        let k = self.eval(key, s)?;
                        let k = self.key(&k, key.loc)?;
                        d.insert(k, self.eval(value, s)?);
                    } else {
                        match self.eval(value, s)?.value() {
                            V::Dict(map) => {
                                for (k, v) in map.iter() {
                                    d.insert(k.clone(), v.clone());
                                }
                            }
                            V::Map(map) => {
                                for (k, v) in map.iter() {
                                    d.insert(k.clone(), v.clone());
                                }
                            }
                            _ => {
                                return Err(self.error(
                                    "E_TYPE",
                                    "字典展开 ... 需要字典或数据表值",
                                    value.loc,
                                ));
                            }
                        }
                    }
                }
                V::Dict(d.into())
            }
            ExprKind::ListComp(body, clauses) => self.eval_list_comp(body, clauses, s, l)?,
            ExprKind::DictComp(k, v, clauses) => self.eval_dict_comp(k, v, clauses, s, l)?,
            ExprKind::Ref(parts) => {
                let mut v = self.resolve_root_ref(&parts[0], s, l)?;
                for p in &parts[1..] {
                    v = self.member(v, p, l)?;
                }
                v
            }
            ExprKind::Index(a, b) => {
                let a = self.eval(a, s)?;
                let b = self.eval(b, s)?;
                match a {
                    V::Measured(q, _) | V::Geometry(q) => {
                        self.geometry_step(&q, crate::geometry_query::Step::Index(b), l)?
                    }
                    V::List(vs) => {
                        let idx = self.resolve_list_index(&b, vs.len(), l)?;
                        vs[idx].clone()
                    }
                    V::Text(text, raw) => {
                        let chars: Vec<char> = text.chars().collect();
                        let idx = self.resolve_list_index(&b, chars.len(), l)?;
                        V::Text(chars[idx].to_string(), raw)
                    }
                    V::Dict(m) => {
                        let key = self.key(&b, l)?;
                        m.get(&key).cloned().ok_or_else(|| {
                            self.error("E_INDEX", format!("不存在数据列或字典键 {key}"), l)
                        })?
                    }
                    V::Map(m) => m.get(&b.as_str()).cloned().ok_or_else(|| {
                        self.error("E_DATA", format!("不存在数据列 {}", b.as_str()), l)
                    })?,
                    _ => return Err(self.error("E_INDEX", "对象不支持索引", l)),
                }
            }
            ExprKind::Slice(target, start, stop, step) => {
                let target_v = self.eval(target, s)?;
                let start_v = start.as_ref().map(|e| self.eval(e, s)).transpose()?;
                let stop_v = stop.as_ref().map(|e| self.eval(e, s)).transpose()?;
                let step_v = step.as_ref().map(|e| self.eval(e, s)).transpose()?;
                self.eval_slice(target_v, start_v, stop_v, step_v, l)?
            }
            ExprKind::Unary(op, a) => {
                let v = self.eval(a, s)?;
                match (op.as_str(), v.value().clone()) {
                    ("-", V::Number(n, u)) => V::Number(-n, u),
                    ("not", V::Bool(b)) => V::Bool(!b),
                    _ => return Err(self.error("E_TYPE", "无效的一元运算", l)),
                }
            }
            ExprKind::Member(receiver, name) => {
                let receiver = self.eval(receiver, s)?;
                self.member(receiver, name, l)?
            }
            ExprKind::Call(..)
            | ExprKind::Method(..)
            | ExprKind::Invoke(..)
            | ExprKind::Binary(..) => unreachable!(),
        })
    }
    pub fn param_accepts_bare_word(p: &Json, word: &str) -> bool {
        let Some(mapped) = predefined_value(word) else {
            return false;
        };
        if let Some(vals) = p["values"].as_array() {
            if vals
                .iter()
                .any(|v| v.as_str() == Some(mapped) || v.as_str() == Some(word))
            {
                return true;
            }
        }
        let pname = p["name"].as_str().unwrap_or("");
        let ptype = p["type"].as_str().unwrap_or("");
        if pname == "fill_rule" && matches!(mapped, "nonzero" | "evenodd") {
            return true;
        }
        if pname == "junction" && matches!(mapped, "miter" | "bevel" | "round") {
            return true;
        }
        if pname == "theta_zero" && matches!(mapped, "east" | "north" | "west" | "south") {
            return true;
        }
        if pname == "theta_direction" && matches!(mapped, "ccw" | "cw") {
            return true;
        }
        if pname == "radar_frame" && matches!(mapped, "polygon" | "circle") {
            return true;
        }
        if matches!(pname, "x_axis" | "y_axis") && matches!(mapped, "x" | "y" | "x2" | "y2") {
            return true;
        }
        if pname == "hatch" && matches!(mapped, "slash" | "cross" | "dots" | "none") {
            return true;
        }
        if pname == "width_unit" && matches!(mapped, "deg" | "rad") {
            return true;
        }
        if pname == "direction"
            && matches!(
                mapped,
                "normal" | "reverse" | "alternate" | "alternate-reverse"
            )
        {
            return true;
        }
        if pname == "play_state" && matches!(mapped, "running" | "paused") {
            return true;
        }
        if pname == "fill" && matches!(mapped, "forwards" | "backwards" | "both") {
            return true;
        }
        if pname == "math_font" && matches!(mapped, "ratex-katex" | "mathjax-newcm" | "mathjax-tex")
        {
            return true;
        }
        if pname.ends_with("style")
            && matches!(
                mapped,
                "none"
                    | "solid"
                    | "dashed"
                    | "dotted"
                    | "dash_dot"
                    | "double"
                    | "triple"
                    | "dash"
                    | "long_dash"
                    | "single"
            )
        {
            return true;
        }
        if mapped == "none"
            && (ptype.contains("color")
                || ptype.contains("paint")
                || ptype.contains("transition")
                || matches!(
                    pname,
                    "background"
                        | "fill"
                        | "marker_fill"
                        | "outlier_fill"
                        | "three_d"
                        | "under"
                        | "over"
                ))
        {
            return true;
        }
        if mapped == "auto" && (ptype.contains("auto") || pname == "size") {
            return true;
        }
        false
    }
    fn eval_arg_with_enum(&mut self, e: &Expr, param: Option<&Json>, s: &Scope) -> Result<V> {
        if let Some(p) = param {
            if let ExprKind::Ref(parts) = &e.kind {
                if parts.len() == 1
                    && !matches!(parts[0].as_str(), "self" | "ctx" | "null")
                    && Environment::get(s, &parts[0]).is_none()
                    && Self::param_accepts_bare_word(p, &parts[0])
                {
                    let val = predefined_value(&parts[0]).unwrap_or(&parts[0]);
                    return Ok(V::text(val));
                }
            }
            if (p["name"] == "size" || p["type"].as_str().is_some_and(|t| t.contains("auto")))
                && let ExprKind::List(items) = &e.kind
            {
                let mut out = Vec::with_capacity(items.len());
                for item in items {
                    if let ExprKind::Ref(parts) = &item.kind
                        && parts.len() == 1
                        && parts[0] == "auto"
                        && Environment::get(s, "auto").is_none()
                    {
                        out.push(V::text("auto"));
                    } else {
                        out.push(self.eval(item, s)?);
                    }
                }
                return Ok(V::List(out.into()));
            }
        }
        self.eval(e, s)
    }
    fn method_api_name(receiver: &V, method: &str) -> Option<String> {
        if let V::Module { .. } = receiver {
            return None;
        }
        if let Some(slots) = receiver.slots() {
            if slots.contains_key(method) {
                return None;
            }
        }
        if let Some(o) = receiver.object() {
            let kind = o.borrow().kind.clone();
            return match (kind.as_str(), method) {
                ("document", "add") => Some("document.add".into()),
                ("canvas" | "group", "add") => Some("add".into()),
                ("canvas" | "group", "fuse") => Some("fuse".into()),
                ("canvas", "step") => Some("step".into()),
                ("canvas", "slots") => None,
                ("step", "animate") => Some("animate".into()),
                ("canvas", "play") => Some("canvas.play".into()),
                ("step", "play") => Some("step.play".into()),
                ("document", "play") => Some("document.play".into()),
                (_, "play") => None,
                ("instance" | "plot", "data" | "axis") => Some(format!("instance.{method}")),
                ("plot", m) => Some(format!("plot.{m}")),
                _ => None,
            };
        }
        match receiver.value() {
            V::Dict(_) | V::Map(_) => Some(format!("dict.{method}")),
            V::List(_) => Some(format!("list.{method}")),
            V::Cmap(_) => Some(format!("cmap.{method}")),
            V::Geometry(_) => API["api"]
                .as_array()
                .unwrap()
                .iter()
                .find(|e| {
                    e["geometryMethod"] == true
                        && e["name"].as_str().unwrap().rsplit('.').next() == Some(method)
                })
                .and_then(|e| e["name"].as_str().map(str::to_owned)),
            _ => None,
        }
    }
    // Drop argument provenance temporaries before entering a user function.
    // This keeps the 64-call budget safe on ordinary native/WASM stacks.
    #[inline(never)]
    fn eval_call_arguments_for_api(
        &mut self,
        api_name: Option<&str>,
        args: &[(Option<String>, Expr)],
        s: &Scope,
        l: Loc,
    ) -> Result<(Vec<V>, Args)> {
        let api_entry = api_name.and_then(|name| {
            API["api"]
                .as_array()
                .unwrap()
                .iter()
                .find(|v| v["name"] == name)
        });
        let mut pos = vec![];
        let mut named = Args::new();
        let mut origins = Args::new();
        let origin_key = (self.file.clone(), l.offset);
        let cached_origins = self.call_origins.get(&origin_key).cloned();
        let mut saw_named = false;
        for (n, e) in args {
            let param_schema = api_entry.and_then(|api| {
                let target_name = if let Some(name) = n.as_deref() {
                    Some(name)
                } else {
                    api["positional"]
                        .as_array()
                        .and_then(|p| p.get(pos.len()))
                        .and_then(Json::as_str)
                }?;
                api["parameters"]
                    .as_array()?
                    .iter()
                    .find(|p| p["name"].as_str() == Some(target_name))
            });
            let v = self.eval_arg_with_enum(e, param_schema, s)?;
            let mut loc = e.loc;
            if let ExprKind::String(_, raw, formatted) = &e.kind {
                let prefix = 1 + usize::from(*raw) + usize::from(*formatted);
                loc.column += prefix;
                loc.offset += prefix;
            }
            if cached_origins.is_none() {
                origins.insert(
                    n.clone().unwrap_or_else(|| format!("_{}", pos.len())),
                    V::from_json(&json!({"file":self.file,"loc":loc})),
                );
            }
            if let Some(n) = n {
                if named.insert(n.clone(), v).is_some() {
                    return Err(self.error("E_ARG", format!("重复参数 {n}"), l));
                }
                saw_named = true;
            } else {
                if saw_named {
                    return Err(self.error("E_ARG", "位置参数必须位于命名参数之前", l));
                }
                pos.push(v);
            }
        }
        let (locations, call) = cached_origins.unwrap_or_else(|| {
            let value = (
                V::Map(origins.into()),
                V::from_json(&json!({"file":self.file,"loc":l})),
            );
            self.call_origins.insert(origin_key, value.clone());
            value
        });
        if !args.is_empty() {
            named.insert("__arg_locations".into(), locations);
        }
        named.insert("__call_origin".into(), call);
        Ok((pos, named))
    }
    pub(crate) fn binary(&self, op: &str, a: &V, b: &V, l: Loc) -> Result<V> {
        let a = a.value().clone();
        let b = b.value().clone();
        if op == "+" {
            if matches!(&a, V::Text(..)) && matches!(&b, V::Text(..)) {
                return Ok(V::text(a.as_str() + &b.as_str()));
            }
            if let (V::List(xs), V::List(ys)) = (&a, &b) {
                if xs.len() + ys.len() > 100_000 {
                    return Err(self.error("E_LIMIT", "列表长度超过 100,000 上限", l));
                }
                let mut out = Vec::with_capacity(xs.len() + ys.len());
                out.extend(xs.iter().cloned());
                out.extend(ys.iter().cloned());
                return Ok(V::List(out.into()));
            }
            if let (V::Dict(da), V::Dict(db)) = (&a, &b) {
                let mut out = (**da).clone();
                for (k, v) in db.iter() {
                    out.insert(k.clone(), v.clone());
                }
                return Ok(V::Dict(out.into()));
            }
        }
        if op == "*" {
            if let (V::List(xs), num @ V::Number(..)) | (num @ V::Number(..), V::List(xs)) =
                (&a, &b)
            {
                let n = self.scalar(num, l)?;
                if n.fract() != 0. {
                    return Err(self.error("E_TYPE", "列表重复次数必须为整数", l));
                }
                if n <= 0. {
                    return Ok(V::List(Vec::new().into()));
                }
                let count = n as usize;
                if xs.len().saturating_mul(count) > 100_000 {
                    return Err(self.error("E_LIMIT", "列表长度超过 100,000 上限", l));
                }
                let mut out = Vec::with_capacity(xs.len() * count);
                for _ in 0..count {
                    out.extend(xs.iter().cloned());
                }
                return Ok(V::List(out.into()));
            }
        }
        if matches!(op, "and" | "or") {
            if let (V::Bool(a), V::Bool(b)) = (a, b) {
                return Ok(V::Bool(if op == "and" { a && b } else { a || b }));
            }
            return Err(self.error("E_TYPE", "逻辑运算需要布尔值", l));
        }
        if op == "in" || op == "not in" {
            let contains = match &b {
                V::Dict(d) => d.contains_key(&self.key(&a, l)?),
                V::Map(m) => m.contains_key(&self.key(&a, l)?),
                V::List(xs) => {
                    let mut found = false;
                    for item in xs.iter() {
                        if let Ok(V::Bool(true)) = self.binary("==", &a, item, l) {
                            found = true;
                            break;
                        }
                    }
                    found
                }
                V::Text(haystack, _) => {
                    let V::Text(needle, _) = &a else {
                        return Err(self.error("E_TYPE", "字符串的 in 查询需要字符串子串", l));
                    };
                    haystack.contains(needle)
                }
                _ => return Err(self.error("E_TYPE", "in 需要列表、字典、数据表或字符串", l)),
            };
            return Ok(V::Bool(if op == "in" { contains } else { !contains }));
        }
        if matches!(op, "==" | "!=") && !matches!((&a, &b), (V::Number(..), V::Number(..))) {
            let eq = match (&a, &b) {
                (V::Text(a, _), V::Text(b, _)) => a == b,
                (V::Context(a), V::Context(b)) => a == b,
                (V::Context(_), _) | (_, V::Context(_)) => false,
                _ => a.json() == b.json(),
            };
            return Ok(V::Bool(if op == "==" { eq } else { !eq }));
        }
        let (V::Number(mut x, mut u), V::Number(mut y, v)) = (a, b) else {
            return Err(self.error("E_TYPE", "数值运算需要数字", l));
        };
        let dim = |u: &str| {
            if u.is_empty() {
                0
            } else if matches!(u, "s" | "ms") {
                3
            } else if matches!(u, "deg" | "rad") {
                2
            } else {
                1
            }
        };
        let (da, db) = (dim(&u), dim(&v));
        if da == 1 {
            x = value_length(&V::Number(x, u.clone()), "mm", self.dpi).unwrap();
            u = "mm".into();
        } else if da == 3 {
            if u == "ms" {
                x *= 0.001;
            }
            u = "s".into();
        } else if u == "rad" {
            x = x.to_degrees();
            u = "deg".into();
        }
        if db == 1 {
            y = value_length(&V::Number(y, v.clone()), "mm", self.dpi).unwrap();
        } else if v == "ms" {
            y *= 0.001;
        } else if v == "rad" {
            y = y.to_degrees();
        }
        if matches!(op, "+" | "-" | "==" | "!=" | "<" | ">" | "<=" | ">=") && da != db {
            return Err(self.error("E_UNIT", "运算维度不匹配", l));
        }
        let n = match op {
            "+" => x + y,
            "-" => x - y,
            "*" => {
                if da != 0 && db != 0 {
                    return Err(self.error("E_UNIT", "不支持复合单位", l));
                }
                if da == 0 {
                    u = if db == 1 {
                        "mm".into()
                    } else if db == 3 {
                        "s".into()
                    } else {
                        v
                    };
                }
                x * y
            }
            "/" => {
                if y == 0. {
                    return Err(self.error("E_UNIT", "除数不能为零", l));
                }
                if da == db {
                    u.clear();
                } else if db != 0 {
                    return Err(self.error("E_UNIT", "不支持倒数或复合单位", l));
                }
                x / y
            }
            "==" => return Ok(V::Bool(x == y)),
            "!=" => return Ok(V::Bool(x != y)),
            "<" => return Ok(V::Bool(x < y)),
            ">" => return Ok(V::Bool(x > y)),
            "<=" => return Ok(V::Bool(x <= y)),
            ">=" => return Ok(V::Bool(x >= y)),
            _ => return Err(self.error("E_TYPE", "未知运算符", l)),
        };
        if !n.is_finite() {
            return Err(self.error("E_UNIT", "运算结果不是有限值", l));
        }
        Ok(V::Number(n, u))
    }
    pub(crate) fn record_ctx_read(&self, mask: u32) {
        if mask != 0 {
            self.ctx_reads.set(self.ctx_reads.get() | mask);
            crate::session::queries::record_ctx_read(mask);
        }
    }
    pub(crate) fn member(&self, v: V, p: &str, l: Loc) -> Result<V> {
        if let V::Context(view) = v {
            return match view {
                ContextView::Root { is_main } => match p {
                    "is_main" => {
                        self.record_ctx_read(CTX_IS_MAIN);
                        Ok(V::Bool(is_main))
                    }
                    "in_document" => {
                        self.record_ctx_read(CTX_IN_DOCUMENT);
                        Ok(V::Bool(self.page_context.in_document))
                    }
                    "page" => Ok(V::Context(ContextView::Page)),
                    "doc" => Ok(V::Context(ContextView::Doc)),
                    _ => Err(self.error("E_NAME", format!("未知 ctx 属性 {p}"), l)),
                },
                ContextView::Page => match p {
                    "number" => {
                        self.record_ctx_read(CTX_PAGE_NUMBER);
                        Ok(V::num(self.page_context.page_number as f64))
                    }
                    "index" => {
                        self.record_ctx_read(CTX_PAGE_INDEX);
                        Ok(V::num(self.page_context.page_index as f64))
                    }
                    "total" => {
                        self.record_ctx_read(CTX_PAGE_TOTAL);
                        Ok(V::num(self.page_context.page_total as f64))
                    }
                    "progress" => {
                        self.record_ctx_read(CTX_PAGE_PROGRESS);
                        Ok(V::num(self.page_context.progress()))
                    }
                    "is_first" => {
                        self.record_ctx_read(CTX_PAGE_IS_FIRST);
                        Ok(V::Bool(self.page_context.is_first()))
                    }
                    "is_last" => {
                        self.record_ctx_read(CTX_PAGE_IS_LAST);
                        Ok(V::Bool(self.page_context.is_last()))
                    }
                    "id" => {
                        self.record_ctx_read(CTX_PAGE_ID);
                        Ok(V::text(&self.page_context.page_id))
                    }
                    "name" => {
                        self.record_ctx_read(CTX_PAGE_NAME);
                        Ok(V::text(&self.page_context.page_name))
                    }
                    "meta" => {
                        self.record_ctx_read(CTX_PAGE_META);
                        Ok(MetaValue::dict_to_v(&self.page_context.page_meta))
                    }
                    _ => Err(self.error("E_NAME", format!("未知 ctx.page 属性 {p}"), l)),
                },
                ContextView::Doc => match p {
                    "name" => {
                        self.record_ctx_read(CTX_DOC_NAME);
                        Ok(V::text(&self.page_context.doc_name))
                    }
                    "meta" => {
                        self.record_ctx_read(CTX_DOC_META);
                        Ok(MetaValue::dict_to_v(&self.page_context.doc_meta))
                    }
                    _ => Err(self.error("E_NAME", format!("未知 ctx.doc 属性 {p}"), l)),
                },
            };
        }
        if let V::Module { path, exports } = &v {
            return exports
                .get(p)
                .cloned()
                .ok_or_else(|| self.error("E_IMPORT", format!("模块 {path} 没有导出 {p}"), l));
        }
        if let Some(slots) = v.slots() {
            if let Some(val) = slots.get(p) {
                return Ok(val.clone());
            }
        }
        if let V::Dict(entries) = &v {
            return entries
                .get(p)
                .cloned()
                .ok_or_else(|| self.error("E_NAME", format!("字典中没有属性 {p}"), l));
        }
        if let V::Cmap(cm) = &v {
            return match p {
                "name" => Ok(V::text(cm.name())),
                "category" => Ok(V::text(cm.category())),
                _ => Err(self.error("E_NAME", format!("未知 cmap 属性 {p}"), l)),
            };
        }
        if let V::Geometry(q) = &v {
            return self.geometry_step(q, crate::geometry_query::Step::Member(p.into()), l);
        }
        if let Some(o) = v.object() {
            let o = o.borrow();
            if o.kind == "document" && p == "pages" {
                return Ok(o.args["__pages"].clone());
            }
            if (o.kind == "document" || o.kind == "page") && p == "meta" {
                return Ok(o
                    .args
                    .get("meta")
                    .cloned()
                    .unwrap_or_else(|| V::Dict(indexmap::IndexMap::new().into())));
            }
            if (o.kind == "document" && p == "name")
                || (o.kind == "page" && matches!(p, "id" | "name" | "src"))
            {
                return Ok(o
                    .args
                    .get(p)
                    .cloned()
                    .unwrap_or_else(|| V::text("Untitled")));
            }
            if matches!(
                p,
                "bounds" | "path" | "centerline" | "ink" | "plot_area" | "axes"
            ) {
                let valid = if p == "bounds" {
                    matches!(o.kind.as_str(), "instance" | "canvas" | "group")
                } else {
                    matches!(o.kind.as_str(), "instance" | "canvas")
                };
                if !valid {
                    return Err(self.error("E_TYPE", "几何查询需要已放置实例", l));
                }
                let q = crate::geometry_query::Query {
                    instance: Some(o.id),
                    steps: vec![],
                };
                return self.geometry_step(&q, crate::geometry_query::Step::Member(p.into()), l);
            }
        }
        let o = v
            .object()
            .ok_or_else(|| self.error("E_NAME", "对象没有属性", l))?;
        let o = o.borrow();
        if yes(&o.args, "__consumed", false) {
            return Err(self.error("E_FUSE", "已融合的实例不能再次引用", l));
        }
        if matches!(p, "width" | "height" | "size") {
            if !matches!(o.kind.as_str(), "instance" | "canvas" | "group") {
                return Err(self.error("E_TYPE", "素材定义没有可读取的实例尺寸", l));
            }
            return Ok(match p {
                "width" => V::mm(o.width),
                "height" => V::mm(o.height),
                _ => V::List(vec![V::mm(o.width), V::mm(o.height)].into()),
            });
        }
        if matches!(p, "start" | "end") {
            let n = o
                .node
                .as_ref()
                .ok_or_else(|| self.error("E_LAYOUT", "端点需要线段或箭头实例", l))?;
            let q = n
                .extra("endpoints")
                .and_then(|e| e[if p == "start" { 0 } else { 1 }].as_array())
                .ok_or_else(|| self.error("E_LAYOUT", "端点需要线段或箭头实例", l))?;
            let xy =
                n.transform() * kurbo::Point::new(q[0].as_f64().unwrap(), q[1].as_f64().unwrap());
            return Ok(V::Anchor {
                owner: o.parent,
                x: xy.x,
                y: xy.y,
                reference: Some(AnchorReference {
                    instance: o.id,
                    name: p.into(),
                }),
            });
        }
        if let Some(f) = anchor(p) {
            if !matches!(o.kind.as_str(), "instance" | "canvas" | "group") {
                return Err(self.error("E_TYPE", "素材定义没有页面锚点", l));
            }
            if o.kind == "group" && p != "top_left" {
                return Err(self.error("E_LAYOUT", "组内定位只能以组的 top_left 原点为目标", l));
            }
            let xy = if let Some(n) = &o.node {
                n.anchor(p)
            } else {
                [f[0] * o.width, f[1] * o.height]
            };
            return Ok(V::Anchor {
                owner: if o.kind == "instance" { o.parent } else { o.id },
                x: xy[0],
                y: xy[1],
                reference: (o.kind == "instance").then(|| AnchorReference {
                    instance: o.id,
                    name: p.into(),
                }),
            });
        }
        if p.starts_with("plot_") {
            if let Some(n) = &o.node {
                let b = n
                    .details()
                    .and_then(|d| d.plot_bounds.as_deref())
                    .filter(|v| v.is_object());
                if let Some(f) = anchor(&p[5..]) {
                    let Some(b) = b else {
                        return Err(self.error("E_LAYOUT", "plot 锚点需要原生图表实例", l));
                    };
                    let xy = crate::plot::local_to_parent_node(
                        n,
                        [
                            jnum(b, "x", 0.) + f[0] * jnum(b, "width", 0.),
                            jnum(b, "y", 0.) + f[1] * jnum(b, "height", 0.),
                        ],
                    );
                    return Ok(V::Anchor {
                        owner: o.parent,
                        x: xy[0],
                        y: xy[1],
                        reference: Some(AnchorReference {
                            instance: o.id,
                            name: p.into(),
                        }),
                    });
                }
            }
        }
        Err(self.error("E_NAME", format!("未知属性 {p}"), l))
    }
    #[inline(never)]
    fn invoke_function(&mut self, callee: V, pos: Vec<V>, a: Args, l: Loc) -> Result<V> {
        let V::Function {
            revision: _,
            params,
            body,
            scope,
            file,
        } = callee
        else {
            return Err(self.error("E_CALL", "目标不是可调用函数", l));
        };
        if self.calls >= 64 {
            return Err(self.error("E_LIMIT", "函数调用深度超过 64", l));
        }
        let local = self.bind_call_arguments(&params, pos, a, &scope, l)?;
        let old = std::mem::replace(&mut self.file, file);
        self.calls += 1;
        crate::session::queries::call_depth(self.calls);
        let result = self.run(&body, &local);
        self.calls -= 1;
        self.file = old;
        // A bundled module has no editable source on disk. Point input errors
        // at the call in the importing document instead.
        let result = result.map_err(|mut err| {
            if err.code == "E_ARG" && err.file.starts_with("@laymesh/") {
                err.file = self.file.clone();
                err.loc = l;
            }
            err
        });
        Ok(match result? {
            Flow::Return(v) => v,
            _ => V::Null,
        })
    }
    #[inline(never)]
    fn eval_and_dispatch_member(
        &mut self,
        receiver: V,
        method: &str,
        args: &[(Option<String>, Expr)],
        s: &Scope,
        l: Loc,
    ) -> Result<PreparedCall> {
        let api_name = Self::method_api_name(&receiver, method);
        let (pos, mut a) = self.eval_call_arguments_for_api(api_name.as_deref(), args, s, l)?;
        if let V::Module { path, exports } = &receiver {
            let callee = exports.get(method).cloned().ok_or_else(|| {
                self.error("E_IMPORT", format!("模块 {path} 没有导出 {method}"), l)
            })?;
            return Ok(PreparedCall::UserFn(callee, pos, a, l));
        }
        if let Some(slots) = receiver.slots() {
            if let Some(slot_val) = slots.get(method) {
                return Ok(PreparedCall::UserFn(slot_val.clone(), pos, a, l));
            }
        }
        if let Some(state) = crate::session::active()
            && let Some(api) = &api_name
        {
            *state
                .borrow_mut()
                .metrics
                .evaluated_builtin_calls
                .entry(api.clone())
                .or_default() += 1;
        }
        if let Some(owner) = receiver.object() {
            let kind = owner.borrow().kind.clone();
            if method == "play" {
                return Ok(PreparedCall::Done(self.play_media(owner, pos, a, l)?, true));
            }
            if matches!(kind.as_str(), "document" | "page") {
                return Ok(PreparedCall::Done(
                    self.document_method(owner, method, &pos, &a, l)?,
                    method == "add",
                ));
            }
            if method == "slots" && kind == "canvas" {
                return Ok(PreparedCall::Done(
                    self.canvas_slots(receiver, pos, a, l)?,
                    false,
                ));
            }
            match method {
                "step" if kind == "canvas" => {
                    return Ok(PreparedCall::Done(
                        self.animation_method(owner, method, pos, a, l)?,
                        false,
                    ));
                }
                "animate" if kind == "step" => {
                    return Ok(PreparedCall::Done(
                        self.animation_method(owner, method, pos, a, l)?,
                        true,
                    ));
                }
                "add" if matches!(kind.as_str(), "canvas" | "group") => {
                    return Ok(PreparedCall::Done(self.add(owner, pos, a, l)?, true));
                }
                "fuse" if matches!(kind.as_str(), "canvas" | "group") => {
                    return Ok(PreparedCall::Done(self.fuse(owner, pos, a, l)?, true));
                }
                "data" | "axis" => {
                    return Ok(PreparedCall::Done(
                        self.data_anchor(owner, method, pos, a, l)?,
                        false,
                    ));
                }
                _ => {
                    if kind != "plot" {
                        return Err(self.error("E_NAME", format!("对象没有方法 {method}"), l));
                    }
                    if owner.borrow().sealed {
                        return Err(self.error("E_PLOT", "已经放置的图表不能再修改", l));
                    }
                    self.validate_args(&format!("plot.{method}"), &mut a, &pos, l)?;
                    crate::plot::validate_layer(self, &owner.borrow(), method, &a, l)?;
                    let mut handle = a.clone();
                    handle.insert("_type".into(), V::text(method));
                    handle.insert("_index".into(), V::num(owner.borrow().layers.len() as f64));
                    handle.insert("_owner".into(), V::Object(owner.clone()));
                    let item = self.object("plotLayer", handle, l);
                    if method == "add_axis" {
                        owner.borrow_mut().layers.push(("add_axis".into(), a));
                    } else {
                        for (i, v) in pos.into_iter().enumerate() {
                            a.insert(format!("_{i}"), v);
                        }
                        owner.borrow_mut().layers.push((method.into(), a));
                    }
                    return Ok(PreparedCall::Done(item, true));
                }
            }
        }
        let val = match receiver.value() {
            V::List(_) | V::Dict(_) | V::Map(_) | V::Cmap(_) => {
                self.value_method(receiver.value().clone(), method, pos, a, l)?
            }
            V::Geometry(_) => self.geometry_method(receiver, method, pos, a, l)?,
            _ => return Err(self.error("E_CALL", format!("对象不支持方法调用 .{method}()"), l)),
        };
        Ok(PreparedCall::Done(val, false))
    }
    fn canvas_slots(&self, receiver: V, pos: Vec<V>, mut a: Args, l: Loc) -> Result<V> {
        a.retain(|k, _| !k.starts_with("__"));
        if !pos.is_empty() || a.is_empty() {
            return Err(self.error(
                "E_ARG",
                "slots 需要至少一个命名插槽参数，如 p.slots(body=body)",
                l,
            ));
        }
        let owner = receiver.object().unwrap();
        let mut merged: BTreeMap<String, V> =
            receiver.slots().map(|s| (**s).clone()).unwrap_or_default();
        for (k, v) in a {
            if matches!(
                k.as_str(),
                "add"
                    | "fuse"
                    | "step"
                    | "play"
                    | "slots"
                    | "width"
                    | "height"
                    | "size"
                    | "bounds"
                    | "path"
                    | "ink"
                    | "centerline"
                    | "plot_area"
                    | "axes"
                    | "start"
                    | "end"
                    | "top_left"
                    | "top_center"
                    | "top_right"
                    | "middle_left"
                    | "center"
                    | "middle_right"
                    | "bottom_left"
                    | "bottom_center"
                    | "bottom_right"
            ) || k.starts_with("plot_")
            {
                return Err(self.error(
                    "E_NAME",
                    format!("插槽名 {k} 与画布内置属性或方法冲突"),
                    l,
                ));
            }
            if merged.contains_key(&k) {
                return Err(self.error(
                    "E_BINDING",
                    format!("画布插槽 {k} 已存在，不能覆盖已有插槽"),
                    l,
                ));
            }
            merged.insert(k, v);
        }
        Ok(V::Slotted(owner, merged.into()))
    }
    #[inline(never)]
    fn bind_call_arguments(
        &mut self,
        params: &[(String, Option<Expr>)],
        pos: Vec<V>,
        mut a: Args,
        scope: &Scope,
        l: Loc,
    ) -> Result<Scope> {
        a.remove("__arg_locations");
        a.remove("__call_origin");
        if pos.len() > params.len() {
            return Err(self.error("E_ARG", "位置参数过多", l));
        }
        let local = Environment::function_scope(scope);
        for (i, (n, d)) in params.iter().enumerate() {
            if i < pos.len() && a.contains_key(n) {
                return Err(self.error("E_ARG", format!("重复参数 {n}"), l));
            }
            let v = if let Some(v) = pos.get(i) {
                v.clone()
            } else if let Some(v) = a.remove(n) {
                v
            } else if let Some(d) = d {
                self.eval(d, scope)?
            } else {
                return Err(self.error("E_ARG", format!("缺少参数 {n}"), l));
            };
            local.borrow_mut().values.insert(n.clone(), v);
        }
        if !a.is_empty() {
            return Err(self.error("E_ARG", "函数收到未知参数", l));
        }
        Ok(local)
    }
    #[inline(never)]
    fn call_builtin(
        &mut self,
        parts: &[String],
        pos: Vec<V>,
        mut a: Args,
        s: &Scope,
        l: Loc,
    ) -> Result<V> {
        let qualified = parts.join(".");
        if let Some(state) = crate::session::active() {
            *state
                .borrow_mut()
                .metrics
                .evaluated_builtin_calls
                .entry(qualified.clone())
                .or_default() += 1;
        }
        if let Some(result) = self.document_call(parts, &pos, &a, s, l) {
            return result;
        }
        if parts.len() == 2
            && crate::arrows::is_arrow(&qualified)
            && Environment::get(s, &parts[0]).is_none()
        {
            self.validate_args(&qualified, &mut a, &pos, l)?;
            self.validate_definition(&qualified, &a, l)?;
            return Ok(self.object(&qualified, a, l));
        }
        if parts.len() == 1 && parts[0] == "ray" {
            a.retain(|k, _| !k.starts_with("__"));
            if !pos.is_empty()
                || a.len() != 2
                || !a.contains_key("origin")
                || !a.contains_key("direction")
            {
                return Err(self.error("E_ARG", "ray 需要 origin 与 direction", l));
            }
            let direction = a["direction"].list();
            if direction.len() != 2
                || self
                    .scalar(&direction[0], l)?
                    .hypot(self.scalar(&direction[1], l)?)
                    == 0.
            {
                return Err(self.error("E_ARG", "direction 需要非零无单位向量", l));
            }
            return Ok(V::Map(a.into()));
        }
        let name = parts[0].as_str();
        if let Some(result) = self.collection_builtin(name, &pos, a.clone(), l) {
            return result;
        }
        if name == "add" {
            let owner = self
                .canvas
                .clone()
                .ok_or_else(|| self.error("E_DOCUMENT", "add(...) 只能用于独立 .lay 页面", l))?;
            return self.add(owner, pos, a, l);
        }
        if name == "arrow"
            && a.keys()
                .any(|k| crate::migration::legacy_arrow_parameter(k))
        {
            return Err(self.error(
                "E_API_MIGRATION",
                "旧线条箭头参数请迁移到 line(..., end_head=head(...))；arrow 现在是闭合形状",
                l,
            ));
        }
        if name == "outline" {
            return Err(self.error(
                "E_API_MIGRATION",
                "outline 已移除，使用 border_* 或 line_*",
                l,
            ));
        }
        match name {
            "range" => {
                let vs = pos
                    .iter()
                    .map(|v| self.scalar(v, l))
                    .collect::<Result<Vec<_>>>()?;
                let (start, end, step) = match vs.as_slice() {
                    [end] => (0., *end, 1.),
                    [start, end] => (*start, *end, 1.),
                    [start, end, step] => (*start, *end, *step),
                    _ => return Err(self.error("E_ARG", "range 需要 1–3 个参数", l)),
                };
                if step == 0. || vs.iter().any(|x| x.fract() != 0.) {
                    return Err(self.error("E_ARG", "range 需要整数和非零步长", l));
                }
                let count = ((end - start) / step).ceil().max(0.) as usize;
                if count > 10_000 {
                    return Err(self.error("E_LIMIT", "range 元素超过 10,000", l));
                }
                return Ok(V::List(
                    (0..count)
                        .map(|i| V::num(start + i as f64 * step))
                        .collect(),
                ));
            }
            "fail" => {
                self.validate_args(name, &mut a, &pos, l)?;
                if !pos.is_empty() && a.contains_key("message") {
                    return Err(self.error("E_ARG", "重复参数 message", l));
                }
                let Some(V::Text(message, _)) = pos.first().or_else(|| a.get("message")) else {
                    return Err(self.error("E_ARG", "fail 需要字符串 message", l));
                };
                return Err(self.error("E_ARG", message, l));
            }
            "len" => {
                if pos.len() != 1 {
                    return Err(self.error("E_ARG", "len 需要一个参数", l));
                }
                return Ok(V::num(match &pos[0] {
                    V::List(a) => a.len(),
                    V::Dict(a) => a.len(),
                    V::Map(a) => a.len(),
                    V::Text(s, _) => s.chars().count(),
                    V::Geometry(q) => self.geometry_items(q, l)?.len(),
                    _ => return Err(self.error("E_TYPE", "len 需要列表、字典、数据表或字符串", l)),
                } as f64));
            }
            "append" => {
                if pos.len() != 2 {
                    return Err(self.error("E_ARG", "append 需要两个参数", l));
                }
                let mut iter = pos.into_iter();
                let first = iter.next().unwrap();
                let item = iter.next().unwrap();
                let V::List(mut v) = first else {
                    return Err(self.error("E_TYPE", "append 需要列表", l));
                };
                v.push(item);
                return Ok(V::List(v));
            }
            "str" => {
                if pos.len() != 1 {
                    return Err(self.error("E_ARG", "str 需要一个参数", l));
                }
                return match pos[0].value() {
                    V::Number(n, u) => Ok(V::text(if u.is_empty() {
                        n.to_string()
                    } else if matches!(u.as_str(), "s" | "ms") {
                        format!("{} s", if u == "ms" { n * 0.001 } else { *n })
                    } else if matches!(u.as_str(), "deg" | "rad") {
                        format!("{} deg", if u == "rad" { n.to_degrees() } else { *n })
                    } else {
                        format!("{} mm", self.len(&pos[0], l)?)
                    })),
                    V::Text(..) | V::Bool(..) => Ok(V::text(pos[0].as_str())),
                    _ => Err(self.error("E_TYPE", "str 不支持该类型", l)),
                };
            }
            "abs" => {
                if let Some(V::Number(n, u)) = pos.first().map(V::value) {
                    return Ok(V::Number(n.abs(), u.clone()));
                }
                return Err(self.error("E_TYPE", "abs 需要数字", l));
            }
            "min" | "max" => {
                let mut best = pos
                    .first()
                    .cloned()
                    .ok_or_else(|| self.error("E_ARG", "需要数值", l))?;
                for v in &pos[1..] {
                    if matches!(
                        self.binary(if name == "min" { "<" } else { ">" }, v, &best, l)?,
                        V::Bool(true)
                    ) {
                        best = v.clone();
                    }
                }
                return Ok(best);
            }
            _ => {}
        }
        self.validate_args(name, &mut a, &pos, l)?;
        let positional = API["api"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["name"] == name)
            .and_then(|v| v["positional"].as_array())
            .cloned()
            .unwrap_or_default();
        for (i, v) in pos.into_iter().enumerate() {
            let key = positional.get(i).and_then(Json::as_str).unwrap_or("");
            if a.insert(key.into(), v).is_some() {
                return Err(self.error("E_ARG", format!("重复参数 {key}"), l));
            }
        }
        self.validate_definition(name, &a, l)?;
        if name == "computed_style" {
            return self.computed_style(&a, l);
        }
        if name == "is_dict" {
            return Ok(V::Bool(matches!(a["value"].value(), V::Dict(_))));
        }
        if name == "md" {
            if !matches!(a.get("content").map(V::value), Some(V::Text(..))) {
                return Err(self.error("E_ARG", "md 需要 Markdown 字符串", l));
            }
            a.insert("__markdown".into(), V::Bool(true));
            return Ok(self.object("text", a, l));
        }
        crate::plot::validate_definition(self, name, &a, l)?;
        if matches!(name, "rgb" | "hsv" | "oklch") {
            let names = match name {
                "rgb" => ["r", "g", "b"],
                "hsv" => ["h", "s", "v"],
                _ => ["l", "c", "h"],
            };
            let mut channels = [0.; 3];
            for (i, key) in names.iter().enumerate() {
                let value = &a[*key];
                channels[i] = if (name == "hsv" && i == 0) || (name == "oklch" && i == 2) {
                    match value.value() {
                        V::Number(n, u) if u.is_empty() || u == "deg" => *n,
                        V::Number(n, u) if u == "rad" => n.to_degrees(),
                        _ => return Err(self.error("E_UNIT", "色相需要角度", l)),
                    }
                } else {
                    self.scalar(value, l)?
                };
            }
            let alpha = a
                .get("alpha")
                .map(|v| self.scalar(v, l))
                .transpose()?
                .unwrap_or(1.);
            return crate::color::Color::new(name, channels, alpha)
                .map(|c| V::Color(Rc::new(c)))
                .map_err(|m| self.error("E_COLOR", m, l));
        }
        if name == "canvas" {
            if self.document_mode {
                return Err(self.error("E_DOCUMENT", ".laydoc 使用 document() 和 page(src=...) 管理页面；canvas 请写在独立 .lay 文件", l));
            }
            if self.canvas.is_some() {
                return Err(self.error("E_CANVAS", "只能创建一个画布", l));
            }
            self.unit = string(&a, "unit", "mm");
            self.dpi = num(&a, "layout_dpi", 96.);
            self.css_viewport = pair(&a, "size", [0., 0.], &self.unit, self.dpi);
            if !matches!(
                self.unit.as_str(),
                "mm" | "cm" | "in" | "inch" | "pt" | "px"
            ) || self.dpi <= 0.
            {
                return Err(self.error("E_UNIT", "无效画布单位或 DPI", l));
            }
            if let Some(v) = a.get("stylesheet") {
                fn collect_sheets(v: &V, out: &mut Vec<String>) {
                    if let V::List(items) = v {
                        for item in items.iter() {
                            collect_sheets(item, out);
                        }
                    } else {
                        let s = v.as_str();
                        if !s.is_empty() {
                            out.push(s);
                        }
                    }
                }
                let mut files = Vec::new();
                collect_sheets(v, &mut files);
                for f in files {
                    let primary = resolve(&self.file, &f);
                    let (path, bytes) = match self.host.read(&primary, &self.file, l) {
                        Ok(bytes) => (primary, bytes),
                        Err(primary_err) => {
                            if let Some(entry) = self
                                .css_entry_file
                                .as_deref()
                                .filter(|entry| *entry != self.file && !f.starts_with("@laymesh/"))
                            {
                                let fallback = resolve(entry, &f);
                                match self.host.read(&fallback, entry, l) {
                                    Ok(bytes) => (fallback, bytes),
                                    Err(fallback_err) => {
                                        if self.file.starts_with("@laymesh/") {
                                            return Err(fallback_err);
                                        }
                                        return Err(primary_err);
                                    }
                                }
                            } else {
                                return Err(primary_err);
                            }
                        }
                    };
                    self.stylesheet(
                        &String::from_utf8_lossy(&bytes),
                        &path,
                        Loc {
                            line: 1,
                            column: 1,
                            offset: 0,
                        },
                    )?;
                }
            }
            let size = pair(&a, "size", [0., 0.], &self.unit, self.dpi);
            if size.iter().any(|v| *v <= 0.) {
                return Err(self.error("E_LAYOUT", "画布尺寸必须为正", l));
            }
            let v = self.object(name, a, l);
            let o = v.object().unwrap();
            o.borrow_mut().width = size[0];
            o.borrow_mut().height = size[1];
            self.canvas = Some(o);
            return Ok(v);
        }
        if matches!(name, "table" | "array") {
            let path = resolve(&self.file, &string(&a, "src", ""));
            let bytes = self
                .host
                .read(&path, &self.file, l)
                .map_err(|e| self.error("E_DATA", e.message, l))?;
            return crate::data::load(name, &path, &bytes, &self.file, l);
        }
        if matches!(name, "video" | "audio") {
            let path = resolve(&self.file, &string(&a, "src", ""));
            let poster = a.get("poster").map(|v| resolve(&self.file, &v.as_str()));
            let id = self.load_media(
                &path,
                name == "video",
                poster.as_deref(),
                &self.file.clone(),
                l,
            )?;
            a.insert("__media_id".into(), V::text(id));
        }
        if name == "conic_gradient" {
            if let Some(v) = a.get("angle") {
                let V::Number(n, u) = v.value() else {
                    return Err(self.error("E_PAINT", "angle requires an angle", l));
                };
                let text = if u.is_empty() {
                    format!("{n}deg")
                } else {
                    format!("{n}{u}")
                };
                let degrees = crate::animation::values::angle(&text)
                    .map_err(|m| self.error("E_PAINT", m, l))?
                    .to_degrees();
                a.insert("angle".into(), V::num(degrees));
            }
        }
        if name == "gradient" {
            let paint = crate::gradients::parse(
                &string(&a, "css", ""),
                self.css_context(&Args::new()),
                "#000000",
            )
            .map_err(|m| self.error("E_PAINT", m, l))?;
            return Ok(V::from_json(&paint));
        }
        if name == "image_fill" {
            let path = resolve(&self.file, &string(&a, "src", ""));
            let asset = self.load_image(&path, &self.file.clone(), l)?;
            for key in [
                "data",
                "mime",
                "width",
                "height",
                "rasterKey",
                "sourceJpegHash",
            ] {
                a.insert(key.into(), V::from_json(&asset[key]));
            }
        }
        if name == "hatch" {
            let spacing = length(&a, "spacing", 2., &self.unit, self.dpi);
            let width = length(&a, "line_width", 0.5 * 25.4 / 72., "pt", self.dpi);
            if spacing <= 0. || width <= 0. {
                return Err(self.error("E_PAINT", "纹理间距和线宽必须为正", l));
            }
            a.insert("spacing".into(), V::mm(spacing));
            a.insert("line_width".into(), V::mm(width));
        }
        Ok(self.object(name, a, l))
    }
    pub fn validate_args(&self, name: &str, a: &mut Args, pos: &[V], l: Loc) -> Result<()> {
        let api = API["api"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["name"] == name)
            .ok_or_else(|| self.error("E_CALL", format!("未知构造器 {name}"), l))?;
        let allowed = api["parameters"].as_array().unwrap();
        for (k, v) in a.iter_mut() {
            if k.starts_with("__") {
                continue;
            }
            let rename = match k.as_str() {
                "font" => Some("font_family"),
                "stroke" => Some("border_color"),
                "stroke_width" => Some("border_width"),
                "weight" => Some("font_weight"),
                "italic" => Some("font_style"),
                "width" | "height" => Some("size"),
                "classes" => Some("class"),
                "outline" => Some("border_* 或 line_*"),
                _ => None,
            };
            if let Some(new) = rename {
                return Err(self.error("E_API_MIGRATION", format!("{k} 已改为 {new}"), l));
            }
            let param = allowed
                .iter()
                .find(|p| p["name"] == k.as_str())
                .ok_or_else(|| self.error("E_ARG", format!("{name} 不支持参数 {k}"), l))?;
            if param["unit"] == "pt" {
                fn cv(v: &mut V) {
                    match v {
                        V::Number(n, u) if u.is_empty() => {
                            *n *= PT;
                            *u = "mm".into();
                        }
                        V::List(vs) => vs.iter_mut().for_each(cv),
                        _ => {}
                    }
                }
                cv(v);
            }
        }
        let count = if name == "fuse" {
            2
        } else {
            api["positional"].as_array().map(Vec::len).unwrap_or(0)
        };
        if pos.len() > count && !(name == "plot.colorbar" && pos.len() == 1) {
            return Err(self.error("E_ARG", format!("{name} 位置参数过多"), l));
        }
        Ok(())
    }
    fn interpolate(&mut self, text: &str, s: &Scope, l: Loc) -> Result<String> {
        let mut out = String::new();
        let mut i = 0;
        while i < text.len() {
            if text[i..].starts_with("{{") || text[i..].starts_with("}}") {
                out.push(text.as_bytes()[i] as char);
                i += 2;
                continue;
            }
            if text.as_bytes()[i] == b'}' {
                return Err(self.error("E_FORMAT", "字面花括号使用 }}", l));
            }
            if text.as_bytes()[i] != b'{' {
                let c = text[i..].chars().next().unwrap();
                out.push(c);
                i += c.len_utf8();
                continue;
            }
            let start = i + 1;
            i = start;
            let mut depth = 0usize;
            let mut end_expr = None;
            let mut conversion = None;
            let mut fmt = "";
            while i < text.len() {
                if let Some(end) = parser::string_end(text, i) {
                    i = end;
                    continue;
                }
                let c = text.as_bytes()[i];
                if depth == 0
                    && (c == b':' || (c == b'!' && text.as_bytes().get(i + 1) != Some(&b'=')))
                {
                    end_expr = Some(i);
                    if c == b'!' {
                        i += 1;
                        conversion = text.as_bytes().get(i).map(|c| *c as char);
                        if !matches!(conversion, Some('s' | 'r')) {
                            return Err(self.error("E_FORMAT", "转换仅支持 !s 或 !r", l));
                        }
                        i += 1;
                    }
                    if text.as_bytes().get(i) == Some(&b':') {
                        i += 1;
                        let from = i;
                        while i < text.len() && text.as_bytes()[i] != b'}' {
                            i += 1;
                        }
                        fmt = &text[from..i];
                    }
                    break;
                }
                if c == b'}' && depth == 0 {
                    break;
                }
                if matches!(c, b'(' | b'[' | b'{') {
                    depth += 1;
                }
                if matches!(c, b')' | b']' | b'}') {
                    depth = depth.saturating_sub(1);
                }
                i += 1;
            }
            if text.as_bytes().get(i) != Some(&b'}') {
                return Err(self.error("E_FORMAT", "插值缺少闭合花括号", l));
            }
            let expr = &text[start..end_expr.unwrap_or(i)];
            let expr = parser::expression(expr, &self.file)
                .map_err(|e| self.error("E_FORMAT", e.message, l))?;
            let v = self
                .eval(&expr, s)
                .map_err(|e| self.error("E_FORMAT", e.message, l))?;
            out.push_str(
                &crate::formatting::value(&v, fmt, conversion, self.dpi)
                    .map_err(|m| self.error("E_FORMAT", m, l))?,
            );
            i += 1;
        }
        Ok(out)
    }
}
pub fn compile_file(file: &str) -> Result<Scene> {
    if file.ends_with(".laydoc") {
        return Err(Diagnostic::new(
            "E_DOCUMENT",
            "多页文档请使用 compile_document_file 或显式选择页面",
            file,
            Loc::default(),
        ));
    }
    let p = std::fs::canonicalize(file).map_err(|e| {
        Diagnostic::new(
            "E_ASSET",
            e.to_string(),
            file,
            Loc {
                line: 1,
                column: 1,
                offset: 0,
            },
        )
    })?;
    let f = p.to_string_lossy();
    let source = std::fs::read_to_string(&p)
        .map_err(|e| Diagnostic::new("E_ASSET", e.to_string(), file, Loc::default()))?;
    compile_source(
        &source,
        &f,
        Host {
            native: true,
            ..Host::default()
        },
    )
}
pub fn compile_source(source: &str, file: &str, host: Host) -> Result<Scene> {
    let mut session = crate::session::CompileSession::uncached(host);
    let scene = session.evaluate(source, file, None)?;
    session.dispose();
    Ok(std::sync::Arc::unwrap_or_clone(scene))
}

#[cfg(test)]
mod preview_image_tests {
    use super::*;

    #[test]
    fn preview_image_snapshot_is_reused_only_within_one_compilation() {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                crate::asset_cache::preview_mode(false);
            }
        }
        crate::asset_cache::preview_mode(true);
        let _reset = Reset;
        let png = |color| {
            let image = image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
                2,
                2,
                image::Rgb(color),
            ));
            let mut out = std::io::Cursor::new(Vec::new());
            image.write_to(&mut out, image::ImageFormat::Png).unwrap();
            out.into_inner()
        };
        let dependencies = Rc::new(RefCell::new(BTreeSet::new()));
        let mut host = Host {
            dependencies: Some(dependencies.clone()),
            ..Host::default()
        };
        host.files.insert("/image.png".into(), png([255, 0, 0]));
        let mut engine = Engine::new(host);
        let first = engine
            .load_image("/image.png", "/main.lay", Loc::default())
            .unwrap();
        assert!(dependencies.borrow().contains("/image.png"));
        engine.host.files.clear();
        let mut reused = engine
            .load_image("/image.png", "/main.lay", Loc::default())
            .unwrap();
        assert_eq!(first, reused);
        reused["width"] = json!(999);
        assert_eq!(
            engine
                .load_image("/image.png", "/main.lay", Loc::default())
                .unwrap()["width"],
            2
        );

        let source = "page=canvas(size=(20,20))\npage.add(image(src=\"image.png\"),size=(10,10))";
        // A new compile must observe deletion, and then recover with new pixels.
        let error = engine.compile(source, "/main.lay").unwrap_err();
        assert_eq!(error.code, "E_ASSET");
        engine
            .host
            .files
            .insert("/image.png".into(), png([0, 0, 255]));
        let scene = compile_source(source, "/main.lay", engine.host.clone()).unwrap();
        assert_ne!(scene.nodes[0].extra("rasterKey"), Some(&first["rasterKey"]));
    }
}

#[cfg(test)]
mod canvas_shorthand_tests {
    use super::*;

    #[test]
    fn shorthand_matches_explicit_canvas_placement() {
        let placements = r##"
first = add(rect(size=(40mm, 24mm), fill="#2563eb"), offset=(10mm, 10mm))
add(rect(size=(96px, 20mm)), target=first.bottom_right)
"##;
        let explicit = format!(
            "page = canvas(size=(160mm, 90mm))\n{}",
            placements.replace("add(", "page.add(")
        );
        let explicit = compile_source(&explicit, "/main.lay", Host::default()).unwrap();

        assert_eq!([explicit.width, explicit.height], [160., 90.]);
        assert_eq!(explicit.layout_dpi, 96.);

        let mut session = crate::session::CompileSession::new(false);
        for header in ["", "canvas(size=(160mm, 90mm))\n", ""] {
            let scene = session
                .evaluate(&format!("{header}{placements}"), "/main.lay", None)
                .unwrap();
            assert_eq!(
                [scene.width, scene.height],
                [explicit.width, explicit.height]
            );
            assert_eq!(scene.layout_dpi, explicit.layout_dpi);
            assert_eq!(scene.background, explicit.background);
            assert_eq!(scene.nodes.len(), explicit.nodes.len());
            for (actual, expected) in scene.nodes.iter().zip(&explicit.nodes) {
                let mut actual = actual.as_ref().clone();
                actual.identity = None;
                assert_eq!(&actual, expected.as_ref());
            }
        }
    }

    #[test]
    fn add_does_not_shadow_an_authored_function() {
        let source = r#"
function add(x) { return x + 1 }
width = add(29)
page = canvas(size=(width, 20))
page.add(rect(size=(10, 10)))
"#;
        let scene = compile_source(source, "/main.lay", Host::default()).unwrap();
        assert_eq!(scene.width, 30.);
    }
}
