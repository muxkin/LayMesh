//! Offline export codecs. No filesystem, source execution, or system font access.
use laymesh_render::{DisplayList, ExportOptions};
use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap},
};
use wasm_bindgen::prelude::*;
fn err(e: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&e.to_string())
}
fn options(raw: &str, format: &str) -> Result<ExportOptions, JsValue> {
    let options: ExportOptions = serde_json::from_str(raw).map_err(err)?;
    options.validate(format).map_err(err)?;
    Ok(options)
}
thread_local! { static RESOURCES: RefCell<BTreeMap<String, Vec<u8>>> = RefCell::new(BTreeMap::new()); }
#[wasm_bindgen]
pub fn clear_resources() {
    RESOURCES.with(|r| r.borrow_mut().clear());
}
#[wasm_bindgen]
pub fn register_resource(id: &str, bytes: &[u8]) {
    RESOURCES.with(|r| r.borrow_mut().insert(id.into(), bytes.into()));
}
#[wasm_bindgen]
pub fn dimensions(width: f64, height: f64, format: &str, raw: &str) -> Result<Vec<u32>, JsValue> {
    let options = options(raw, format)?;
    let (w, h) =
        laymesh_render::raster_dimensions(width, height, options.dpi.unwrap_or(1200.), format)
            .map_err(err)?;
    Ok(vec![w, h])
}
#[wasm_bindgen]
pub fn encode_pixels(
    w: u32,
    h: u32,
    pixels: &[u8],
    format: &str,
    raw: &str,
) -> Result<Vec<u8>, JsValue> {
    let options = options(raw, format)?;
    laymesh_render::encode_rgba(w, h, pixels, options.dpi.unwrap_or(1200.), format, &options)
        .map_err(err)
}
fn hydrated_list(raw: &str) -> Result<DisplayList, JsValue> {
    let mut list: DisplayList = serde_json::from_str(raw).map_err(err)?;
    RESOURCES.with(|resources| {
        let resources = resources.borrow();
        for (id, r) in &mut list.resources {
            if let Some(bytes) = resources.get(id) {
                r.data = bytes.clone().into();
            }
        }
    });
    Ok(list)
}
/// Assemble vector output on demand from the same retained commands used for
/// playback. Unsupported gradient fills need pixels in both SVG and PDF;
/// PDF also rasterizes effect layers while SVG retains its native filters.
#[wasm_bindgen]
pub struct VectorJob {
    list: DisplayList,
    dpi: f64,
    pdf: bool,
    requests: Vec<Value>,
    raster_nodes: Vec<Value>,
    images: Vec<Vec<u8>>,
}
#[wasm_bindgen]
impl VectorJob {
    #[wasm_bindgen(constructor)]
    pub fn new(raw_list: &str, raw_options: &str, pdf: bool) -> Result<VectorJob, JsValue> {
        let options = options(raw_options, if pdf { "pdf" } else { "svg" })?;
        let dpi = options.dpi.unwrap_or(1200.);
        let list = hydrated_list(raw_list)?;
        let mut requests = Vec::new();
        let mut raster_nodes = Vec::new();
        let mut node_ids = BTreeMap::new();
        {
            laymesh_render::portable_svg::render_with_mode(&list,dpi,Some(&mut |node,rect,width,height,effects_only| {
                let key = serde_json::to_string(node).unwrap();
                let index = *node_ids.entry(key).or_insert_with(|| {
                    let index=raster_nodes.len();raster_nodes.push(json!(node));index
                });
                requests.push(json!({"node":index,"rect":[rect.x0,rect.y0,rect.x1,rect.y1],"width":width,"height":height,"effectsOnly":effects_only}));
                Ok(Vec::new())
            }),pdf).map_err(err)?;
        }
        Ok(Self {
            list,
            dpi,
            pdf,
            images: vec![Vec::new(); requests.len()],
            requests,
            raster_nodes,
        })
    }
    pub fn request_count(&self) -> usize {
        self.requests.len()
    }
    pub fn request(&self, index: usize) -> Result<String, JsValue> {
        let mut r = self
            .requests
            .get(index)
            .cloned()
            .ok_or_else(|| err("Invalid vector effect index"))?;
        let node_index = r["node"].as_u64().unwrap() as usize;
        r.as_object_mut().unwrap().remove("node");
        let resources: BTreeMap<_, _> = self
            .list
            .resources
            .iter()
            .map(|(id, r)| {
                (
                    id,
                    json!({"mime":r.mime,"data":[],"fontIndex":r.font_index,"family":r.family}),
                )
            })
            .collect();
        let list = json!({"schemaVersion":self.list.schema_version,"width":self.list.width,
            "height":self.list.height,"nodes":[self.raster_nodes[node_index]],"resources":resources});
        r["list"] = list;
        Ok(r.to_string())
    }
    pub fn requests(&self) -> String {
        let requests: Vec<Value> = (0..self.requests.len())
            .map(|i| serde_json::from_str(&self.request(i).unwrap()).unwrap())
            .collect();
        serde_json::to_string(&requests).unwrap()
    }
    pub fn set_image(&mut self, index: usize, bytes: &[u8]) -> Result<(), JsValue> {
        *self
            .images
            .get_mut(index)
            .ok_or_else(|| err("Invalid vector effect index"))? = bytes.into();
        Ok(())
    }
    pub fn finish(&self) -> Result<String, JsValue> {
        if self.images.iter().any(Vec::is_empty) {
            return Err(err("Vector effect image missing"));
        }
        let mut index = 0;
        let mut raster = |_: &laymesh_render::display_list::DrawNode, _, _, _, _| {
            let bytes = self.images[index].clone();
            index += 1;
            Ok(bytes)
        };
        laymesh_render::portable_svg::render_with_mode(
            &self.list,
            self.dpi,
            Some(&mut raster),
            self.pdf,
        )
        .map_err(err)
    }
}
/// Incremental full PDF converter. Each SVG tree is dropped after adding its
/// compressed PDF objects, rather than retaining and parsing a whole deck.
#[wasm_bindgen]
pub struct PdfJob {
    pdf: Option<Pdf>,
    alloc: Ref,
    root: Ref,
    ids: Vec<Ref>,
    dpi: f64,
}
#[wasm_bindgen]
impl PdfJob {
    #[wasm_bindgen(constructor)]
    pub fn new(raw: &str) -> Result<PdfJob, JsValue> {
        let options = options(raw, "pdf")?;
        let mut pdf = Pdf::new();
        let mut alloc = Ref::new(1);
        let catalog = alloc.bump();
        let root = alloc.bump();
        pdf.catalog(catalog).pages(root);
        Ok(Self {
            pdf: Some(pdf),
            alloc,
            root,
            ids: Vec::new(),
            dpi: options.dpi.unwrap_or(1200.),
        })
    }
    pub fn add_page(&mut self, svg: &str, width: f64, height: f64) -> Result<(), JsValue> {
        let pdf = self
            .pdf
            .as_mut()
            .ok_or_else(|| err("PDF already finished"))?;
        if svg.contains("<filter") {
            return Err(err("PDF effects must be prepared by the shared renderer"));
        }
        if ![width, height].iter().all(|v| v.is_finite() && *v > 0.) {
            return Err(err("Invalid PDF page dimensions"));
        }
        let tree =
            svg2pdf::usvg::Tree::from_str(svg, &svg2pdf::usvg::Options::default()).map_err(err)?;
        let (chunk, form) = svg2pdf::to_chunk(
            &tree,
            svg2pdf::ConversionOptions {
                embed_text: false,
                raster_scale: (self.dpi / 96.) as f32,
                ..Default::default()
            },
        )
        .map_err(err)?;
        let mut map = HashMap::new();
        let alloc = &mut self.alloc;
        let chunk = chunk.renumber(|old| *map.entry(old).or_insert_with(|| alloc.bump()));
        let form = map[&form];
        let id = alloc.bump();
        let content_id = alloc.bump();
        self.ids.push(id);
        let (w, h) = ((width * 72. / 25.4) as f32, (height * 72. / 25.4) as f32);
        let mut page = pdf.page(id);
        page.parent(self.root)
            .media_box(Rect::new(0., 0., w, h))
            .contents(content_id);
        page.resources().x_objects().pair(Name(b"Page"), form);
        page.finish();
        let mut content = Content::new();
        content
            .transform([w, 0., 0., h, 0., 0.])
            .x_object(Name(b"Page"));
        pdf.stream(content_id, &content.finish());
        pdf.extend(&chunk);
        Ok(())
    }
    pub fn finish(&mut self) -> Result<Vec<u8>, JsValue> {
        if self.ids.is_empty() {
            return Err(err("PDF has no pages"));
        }
        let mut pdf = self.pdf.take().ok_or_else(|| err("PDF already finished"))?;
        pdf.pages(self.root)
            .kids(self.ids.iter().copied())
            .count(self.ids.len() as i32);
        Ok(pdf.finish())
    }
}
#[wasm_bindgen]
pub fn export_pdf(pages: &str, raw: &str) -> Result<Vec<u8>, JsValue> {
    let pages: Vec<Value> = serde_json::from_str(pages).map_err(err)?;
    let mut job = PdfJob::new(raw)?;
    for page in pages {
        job.add_page(
            page["svg"]
                .as_str()
                .ok_or_else(|| err("Missing assembled vector page"))?,
            page["width"]
                .as_f64()
                .ok_or_else(|| err("Missing page width"))?,
            page["height"]
                .as_f64()
                .ok_or_else(|| err("Missing page height"))?,
        )?;
    }
    PdfJob::finish(&mut job)
}
#[wasm_bindgen]
pub struct PptxJob {
    list: DisplayList,
    dpi: f64,
    requests: Vec<Value>,
    images: Vec<Vec<u8>>,
}
#[wasm_bindgen]
impl PptxJob {
    #[wasm_bindgen(constructor)]
    pub fn new(raw_list: &str, raw_options: &str) -> Result<PptxJob, JsValue> {
        let options = options(raw_options, "pptx")?;
        let dpi = options.dpi.unwrap_or(1200.);
        let list = hydrated_list(raw_list)?;
        let mut requests = Vec::new();
        laymesh_render::pptx::render_pptx_list(&list, dpi, &mut |list, rect, width, height| {
            let mut list = list.clone(); for r in list.resources.values_mut() { r.data=Default::default(); }
            requests.push(json!({"list":list,"rect":[rect.x0,rect.y0,rect.x1,rect.y1],"width":width,"height":height}));
            Ok(Vec::new())
        }).map_err(err)?;
        Ok(Self {
            list,
            dpi,
            images: vec![Vec::new(); requests.len()],
            requests,
        })
    }
    pub fn requests(&self) -> String {
        serde_json::to_string(&self.requests).unwrap()
    }
    pub fn set_image(&mut self, index: usize, bytes: &[u8]) -> Result<(), JsValue> {
        let image = self
            .images
            .get_mut(index)
            .ok_or_else(|| err("Invalid PPTX fallback index"))?;
        *image = bytes.into();
        Ok(())
    }
    pub fn finish(&self) -> Result<Vec<u8>, JsValue> {
        if self.images.iter().any(Vec::is_empty) {
            return Err(err("PPTX fallback image missing"));
        }
        let mut i = 0;
        let (bytes, _) =
            laymesh_render::pptx::render_pptx_list(&self.list, self.dpi, &mut |_, _, _, _| {
                let data = self.images[i].clone();
                i += 1;
                Ok(data)
            })
            .map_err(err)?;
        Ok(bytes)
    }
    pub fn warnings(&self) -> Result<String, JsValue> {
        let (_, warnings) =
            laymesh_render::pptx::render_pptx_list(&self.list, self.dpi, &mut |_, _, _, _| {
                Ok(Vec::new())
            })
            .map_err(err)?;
        Ok(serde_json::to_string(&warnings).unwrap())
    }
}

/// Shared multi-slide packaging; page encoding remains in PptxJob.
#[wasm_bindgen]
pub struct PptxDocumentJob {
    inner: laymesh_render::pptx::PptxDocument,
}
#[wasm_bindgen]
impl PptxDocumentJob {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            inner: laymesh_render::pptx::PptxDocument::new(),
        }
    }
    pub fn add_page(&mut self, bytes: &[u8], width: f64, height: f64) -> Result<(), JsValue> {
        self.inner.add_page(bytes, width, height).map_err(err)
    }
    pub fn finish(self) -> Result<Vec<u8>, JsValue> {
        self.inner.finish().map_err(err)
    }
}

#[wasm_bindgen]
pub fn raster_surface3d(
    mesh: &str,
    texture: &[u8],
    tw: u32,
    th: u32,
    region: &[f64],
    width: u32,
    height: u32,
) -> Result<Vec<u8>, JsValue> {
    let mesh: laymesh_render::surface3d::Mesh = serde_json::from_str(mesh).map_err(err)?;
    let region: [f64; 4] = region
        .try_into()
        .map_err(|_| err("Invalid surface region"))?;
    laymesh_render::surface3d::raster(&mesh, texture, tw, th, region, width, height).map_err(err)
}

#[wasm_bindgen]
pub fn surface_texture_region(
    mesh: &str,
    region: &[f64],
    density: f64,
) -> Result<Vec<f64>, JsValue> {
    let mesh: laymesh_render::surface3d::Mesh = serde_json::from_str(mesh).map_err(err)?;
    let region: [f64; 4] = region
        .try_into()
        .map_err(|_| err("Invalid surface region"))?;
    Ok(
        laymesh_render::surface3d::texture_region(&mesh, region, density)
            .map_or_else(Vec::new, |r| r.to_vec()),
    )
}

/// Rebuild curved object geometry for the actual projected pixel density.
#[wasm_bindgen]
pub fn refine_surface3d(mesh: &str, density: f64) -> Result<String, JsValue> {
    let mesh: laymesh_render::surface3d::Mesh = serde_json::from_str(mesh).map_err(err)?;
    let mesh = laymesh_render::surface3d::refine(&mesh, density).map_err(err)?;
    serde_json::to_string(&mesh).map_err(err)
}
#[wasm_bindgen]
pub fn surface_material_texture(
    texture: &[u8],
    coverage: &[u8],
    width: u32,
    height: u32,
    material_alpha: Option<f64>,
) -> Result<Vec<u8>, JsValue> {
    laymesh_render::surface3d::material_texture(texture, coverage, width, height, material_alpha)
        .map_err(err)
}

#[wasm_bindgen]
pub fn register_render_resource(id: &str, bytes: &[u8]) {
    register_resource(id, bytes);
}

#[wasm_bindgen]
pub struct VelloSurface {
    raster: laymesh_render::raster::PreparedRaster,
}

#[wasm_bindgen]
impl VelloSurface {
    #[wasm_bindgen(constructor)]
    pub fn new(json: &str) -> Result<VelloSurface, JsValue> {
        let list = hydrated_list(json)?;
        let raster = laymesh_render::raster::PreparedRaster::new(list).map_err(err)?;
        Ok(Self { raster })
    }

    pub fn update(&mut self, json: &str) -> Result<(), JsValue> {
        let mut update: laymesh_render::display_update::DisplayUpdate =
            serde_json::from_str(json).map_err(err)?;
        if let Some(resources) = &mut update.resources {
            RESOURCES.with(|store| {
                let store = store.borrow();
                for (id, r) in resources {
                    if r.data.is_empty() {
                        if let Some(bytes) = store.get(id) {
                            r.data = bytes.clone().into();
                        }
                    }
                }
            });
        }
        self.raster.update(update).map_err(err)
    }

    pub fn set_media_frame(
        &mut self,
        resource: &str,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<(), JsValue> {
        self.raster
            .set_media_frame(resource, width, height, rgba)
            .map_err(err)
    }

    pub fn render(
        &self,
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
        width: u32,
        height: u32,
        states_json: &str,
    ) -> Result<Vec<u8>, JsValue> {
        let states: BTreeMap<String, laymesh_render::retained::NodeFrame> =
            if states_json.is_empty() || states_json == "{}" {
                BTreeMap::new()
            } else {
                serde_json::from_str(states_json).map_err(err)?
            };
        let frame = self
            .raster
            .render_states(kurbo::Rect::new(x0, y0, x1, y1), width, height, &states)
            .map_err(err)?;
        Ok(frame.rgba)
    }

    pub fn render_effects_only(
        &self,
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
        width: u32,
        height: u32,
        inner: bool,
    ) -> Result<Vec<u8>, JsValue> {
        let frame = self
            .raster
            .render_effects_only(kurbo::Rect::new(x0, y0, x1, y1), width, height, inner)
            .map_err(err)?;
        Ok(frame.rgba)
    }

    pub fn reset_gpu_textures(&self) {
        self.raster.reset_gpu_textures();
    }

    pub fn plan_gpu_frame(
        &self,
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
        width: u32,
        height: u32,
        states_json: &str,
    ) -> Result<String, JsValue> {
        let states: BTreeMap<String, laymesh_render::retained::NodeFrame> =
            if states_json.is_empty() || states_json == "{}" {
                BTreeMap::new()
            } else {
                serde_json::from_str(states_json).map_err(err)?
            };
        self.raster
            .plan_gpu_frame_json(kurbo::Rect::new(x0, y0, x1, y1), width, height, &states)
            .map_err(err)
    }

    pub fn gpu_upload_bytes(&self, index: usize) -> Result<Vec<u8>, JsValue> {
        self.raster
            .gpu_upload_premul_rgba(index)
            .ok_or_else(|| err("Invalid GPU upload index"))
    }

    pub fn clear_gpu_uploads(&self) {
        self.raster.clear_gpu_uploads();
    }
}

#[wasm_bindgen]
pub fn encode_png_bytes(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, JsValue> {
    laymesh_render::raster::encode_png_rgba(width, height, rgba).map_err(err)
}

#[wasm_bindgen]
pub fn node_local_bounds(node_json: &str) -> Result<Vec<f64>, JsValue> {
    let node: laymesh_render::display_list::DrawNode =
        serde_json::from_str(node_json).map_err(err)?;
    let b = node.local_bounds();
    Ok(vec![b.x0, b.y0, b.x1, b.y1])
}
