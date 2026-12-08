//! Playback-only bindings. No source compiler, language service or font shaping exports.
use serde_json::json;
use std::{cell::RefCell, collections::BTreeMap};
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn rendering_memory_stats() -> Vec<f64> {
    laymesh_render::allocation_stats()
        .map(|v| v as f64)
        .to_vec()
}
thread_local! {
    static DRAW_RESOURCES: RefCell<BTreeMap<String, std::sync::Arc<Vec<u8>>>> = RefCell::new(BTreeMap::new());
}

#[wasm_bindgen]
pub fn register_render_resource(id: &str, bytes: &[u8]) {
    DRAW_RESOURCES.with(|resources| {
        resources
            .borrow_mut()
            .insert(id.into(), std::sync::Arc::new(bytes.to_vec()))
    });
}
#[wasm_bindgen]
pub fn retain_render_resources(ids: &str) -> Result<(), JsValue> {
    let ids: Vec<String> = serde_json::from_str(ids).map_err(js_error)?;
    DRAW_RESOURCES.with(|r| r.borrow_mut().retain(|id, _| ids.contains(id)));
    Ok(())
}
fn js_error(e: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&e.to_string())
}

#[wasm_bindgen]
pub struct DrawJob {
    scene: laymesh_render::retained::RetainedScene,
}
#[wasm_bindgen]
impl DrawJob {
    pub fn presentation_state(&self, time: f64, reduced: bool) -> Result<String, JsValue> {
        serde_json::to_string(
            &self
                .scene
                .sample_presentation(time, reduced)
                .map_err(js_error)?,
        )
        .map_err(js_error)
    }
    pub fn frame_state(&self, time: f64, reduced: bool) -> Result<String, JsValue> {
        serde_json::to_string(&self.scene.sample(time, reduced, false).map_err(js_error)?)
            .map_err(js_error)
    }
    pub fn transform_state(&self, time: f64, reduced: bool) -> Result<String, JsValue> {
        serde_json::to_string(
            &self
                .scene
                .sample_transforms(time, reduced, false)
                .map_err(js_error)?,
        )
        .map_err(js_error)
    }
    pub fn resource_bytes(&self, id: &str) -> Result<Vec<u8>, JsValue> {
        self.scene
            .base()
            .resources
            .get(id)
            .map(|r| r.data.as_ref().clone())
            .ok_or_else(|| js_error("Missing drawing resource"))
    }
    /// Workers already own the drawing; the UI only needs its resource headers.
    /// Keep display_list() available for consumers that need complete commands.
    pub fn animation_sample(&self, time: f64, reduced: bool) -> Result<String, JsValue> {
        if !time.is_finite() || time < 0. {
            return Err(js_error("Invalid animation time"));
        }
        serde_json::to_string(
            &self
                .scene
                .base()
                .animation
                .as_ref()
                .map(|a| a.timeline(reduced).sample(time)),
        )
        .map_err(js_error)
    }
    pub fn drawing_info(&self) -> Result<String, JsValue> {
        let list = self.scene.base();
        let resources: BTreeMap<_, _> = list
            .resources
            .iter()
            .map(|(id, r)| {
                (
                    id,
                    json!({"mime":r.mime,"fontIndex":r.font_index,"family":r.family}),
                )
            })
            .collect();
        serde_json::to_string(&json!({"schemaVersion":list.schema_version,"width":list.width,"height":list.height,"resources":resources,"media":list.media,"animation":list.animation,"pageTransition":list.page_transition})).map_err(js_error)
    }
    /// Updates are accepted only after the client validates their baseline ID.
    pub fn update_display_list(&mut self, json: &str) -> Result<(), JsValue> {
        let mut update: laymesh_render::display_update::DisplayUpdate =
            serde_json::from_str(json).map_err(js_error)?;
        if let Some(resources) = &mut update.resources {
            resolve_resources(resources)?;
        }
        self.scene.update(update).map_err(js_error)
    }
    pub fn display_list(&self) -> Result<String, JsValue> {
        let mut list = self.scene.base().clone();
        for resource in list.resources.values_mut() {
            resource.data = Default::default();
        }
        serde_json::to_string(&list).map_err(js_error)
    }
}
#[wasm_bindgen]
pub fn prepare_display_list(json: &str) -> Result<DrawJob, JsValue> {
    let mut list: laymesh_render::DisplayList = serde_json::from_str(json).map_err(js_error)?;
    if !laymesh_render::display_list::supported_version(list.schema_version) {
        return Err(js_error("Unsupported display list version"));
    }
    resolve_resources(&mut list.resources)?;
    Ok(DrawJob {
        scene: laymesh_render::retained::RetainedScene::new(list),
    })
}
fn resolve_resources(
    list: &mut BTreeMap<String, laymesh_render::display_list::Resource>,
) -> Result<(), JsValue> {
    DRAW_RESOURCES.with(|resources| {
        let resources = resources.borrow();
        for (id, resource) in list {
            if resource.data.is_empty() {
                resource.data = resources
                    .get(id)
                    .cloned()
                    .ok_or_else(|| js_error(format!("Missing drawing resource {id}")))?;
            }
        }
        Ok::<(), JsValue>(())
    })
}

/// Shared object-local 3D rasterizer; the host supplies its 2D subject texture.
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
    let mesh: laymesh_render::surface3d::Mesh = serde_json::from_str(mesh).map_err(js_error)?;
    let region: [f64; 4] = region
        .try_into()
        .map_err(|_| js_error("Invalid surface region"))?;
    laymesh_render::surface3d::raster(&mesh, texture, tw, th, region, width, height)
        .map_err(js_error)
}

#[wasm_bindgen]
pub fn surface_texture_region(
    mesh: &str,
    region: &[f64],
    density: f64,
) -> Result<Vec<f64>, JsValue> {
    let mesh: laymesh_render::surface3d::Mesh = serde_json::from_str(mesh).map_err(js_error)?;
    let region: [f64; 4] = region
        .try_into()
        .map_err(|_| js_error("Invalid surface region"))?;
    Ok(
        laymesh_render::surface3d::texture_region(&mesh, region, density)
            .map_or_else(Vec::new, |r| r.to_vec()),
    )
}

/// Rebuild curved object geometry for the actual projected pixel density.
#[wasm_bindgen]
pub fn refine_surface3d(mesh: &str, density: f64) -> Result<String, JsValue> {
    let mesh: laymesh_render::surface3d::Mesh = serde_json::from_str(mesh).map_err(js_error)?;
    let mesh = laymesh_render::surface3d::refine(&mesh, density).map_err(js_error)?;
    serde_json::to_string(&mesh).map_err(js_error)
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
        .map_err(js_error)
}

/// Pure-Rust Vello CPU raster surface shared identically with native CLI exports.
#[wasm_bindgen]
pub struct VelloSurface {
    raster: laymesh_render::raster::PreparedRaster,
}

#[wasm_bindgen]
impl VelloSurface {
    #[wasm_bindgen(constructor)]
    pub fn new(json: &str) -> Result<VelloSurface, JsValue> {
        let mut list: laymesh_render::DisplayList =
            serde_json::from_str(json).map_err(js_error)?;
        if !laymesh_render::display_list::supported_version(list.schema_version) {
            return Err(js_error("Unsupported display list version"));
        }
        resolve_resources(&mut list.resources)?;
        let raster = laymesh_render::raster::PreparedRaster::new(list).map_err(js_error)?;
        Ok(Self { raster })
    }

    pub fn update(&mut self, json: &str) -> Result<(), JsValue> {
        let mut update: laymesh_render::display_update::DisplayUpdate =
            serde_json::from_str(json).map_err(js_error)?;
        if let Some(resources) = &mut update.resources {
            resolve_resources(resources)?;
        }
        self.raster.update(update).map_err(js_error)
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
            .map_err(js_error)
    }

    pub fn set_cache_budget(&mut self, mib: usize) {
        self.raster.set_cache_budget(mib);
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
                serde_json::from_str(states_json).map_err(js_error)?
            };
        let frame = self
            .raster
            .render_states(kurbo::Rect::new(x0, y0, x1, y1), width, height, &states)
            .map_err(js_error)?;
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
            .map_err(js_error)?;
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
                serde_json::from_str(states_json).map_err(js_error)?
            };
        self.raster
            .plan_gpu_frame_json(kurbo::Rect::new(x0, y0, x1, y1), width, height, &states)
            .map_err(js_error)
    }

    pub fn gpu_upload_bytes(&self, index: usize) -> Result<Vec<u8>, JsValue> {
        self.raster
            .gpu_upload_premul_rgba(index)
            .ok_or_else(|| js_error("Invalid GPU upload index"))
    }

    pub fn clear_gpu_uploads(&self) {
        self.raster.clear_gpu_uploads();
    }
}

#[wasm_bindgen]
pub fn encode_png_bytes(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, JsValue> {
    laymesh_render::raster::encode_png_rgba(width, height, rgba).map_err(js_error)
}

#[wasm_bindgen]
pub fn node_local_bounds(node_json: &str) -> Result<Vec<f64>, JsValue> {
    let node: laymesh_render::display_list::DrawNode =
        serde_json::from_str(node_json).map_err(js_error)?;
    let b = node.local_bounds();
    Ok(vec![b.x0, b.y0, b.x1, b.y1])
}

// Re-export laymesh-tiff-export's #[wasm_bindgen] `encode_tiff` into the playback WASM.
pub use laymesh_tiff_export::encode_tiff;
