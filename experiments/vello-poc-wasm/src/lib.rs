#[cfg(feature = "cpu")]
#[unsafe(no_mangle)]
pub extern "C" fn render_cpu_demo(width: u16, height: u16) -> u32 {
    use kurbo::{Affine, BezPath, Point, Rect, Shape, Stroke};
    use vello_cpu::color::{AlphaColor, Srgb};
    use vello_cpu::peniko::{ColorStop, ColorStops, Extend, Fill, Gradient};
    use vello_cpu::{Pixmap, RenderContext, Resources};

    let mut ctx = RenderContext::new(width, height);
    let mut resources = Resources::new();
    let mut pixmap = Pixmap::new(width, height);

    ctx.set_transform(Affine::IDENTITY);
    ctx.set_paint(AlphaColor::<Srgb>::WHITE);
    ctx.fill_rect(&Rect::new(0.0, 0.0, width as f64, height as f64));

    let mut g = Gradient::new_linear(Point::new(0.0, 0.0), Point::new(width as f64, height as f64));
    g.extend = Extend::Pad;
    g.stops = ColorStops::from(
        &[
            ColorStop::from((0.0, AlphaColor::<Srgb>::from_rgba8(14, 116, 144, 255))),
            ColorStop::from((1.0, AlphaColor::<Srgb>::from_rgba8(217, 70, 239, 255))),
        ][..],
    );
    ctx.set_paint(g);

    let mut path = BezPath::new();
    path.move_to((10.0, 10.0));
    path.curve_to((80.0, 10.0), (120.0, 90.0), (200.0, 140.0));
    path.line_to((10.0, 140.0));
    path.close_path();

    ctx.push_clip_layer(&Rect::new(0.0, 0.0, width as f64, height as f64).to_path(0.1));
    ctx.push_opacity_layer(0.85);
    ctx.set_fill_rule(Fill::NonZero);
    ctx.fill_path(&path);
    ctx.set_stroke(Stroke::new(2.0).with_dashes(0.0, [4.0, 2.0]));
    ctx.set_paint(AlphaColor::<Srgb>::from_rgba8(15, 23, 42, 255));
    ctx.stroke_path(&path);
    ctx.fill_blurred_rounded_rect(&Rect::new(20.0, 20.0, 120.0, 80.0), 6.0, 3.0);
    ctx.pop_layer();
    ctx.pop_layer();

    ctx.flush();
    ctx.render(&mut pixmap, &mut resources);
    pixmap.data_as_u8_slice().first().copied().unwrap_or(0) as u32
}

#[cfg(feature = "hybrid-webgl")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn render_hybrid_webgl_demo(canvas: &web_sys::HtmlCanvasElement, width: u16, height: u16) -> Result<(), wasm_bindgen::JsValue> {
    use kurbo::{Affine, BezPath, Point, Rect, Shape, Stroke};
    use vello_hybrid::{RenderSize, Scene, WebGlRenderer, WebGlTextureBindings};
    use vello_common::color::{AlphaColor, Srgb};
    use vello_common::peniko::{ColorStop, ColorStops, Extend, Fill, Gradient};

    let (mut renderer, mut resources) = WebGlRenderer::new(canvas);
    let mut scene = Scene::new(width, height);
    scene.set_transform(Affine::IDENTITY);

    let mut g = Gradient::new_linear(Point::new(0.0, 0.0), Point::new(width as f64, height as f64));
    g.extend = Extend::Pad;
    g.stops = ColorStops::from(
        &[
            ColorStop::from((0.0, AlphaColor::<Srgb>::from_rgba8(14, 116, 144, 255))),
            ColorStop::from((1.0, AlphaColor::<Srgb>::from_rgba8(217, 70, 239, 255))),
        ][..],
    );
    scene.set_paint(g);

    let mut path = BezPath::new();
    path.move_to((10.0, 10.0));
    path.curve_to((80.0, 10.0), (120.0, 90.0), (200.0, 140.0));
    path.close_path();

    scene.push_clip_layer(&Rect::new(0.0, 0.0, width as f64, height as f64).to_path(0.1));
    scene.push_opacity_layer(0.85);
    scene.set_fill_rule(Fill::NonZero);
    scene.fill_path(&path);
    scene.set_stroke(Stroke::new(2.0).with_dashes(0.0, [4.0, 2.0]));
    scene.set_paint(AlphaColor::<Srgb>::from_rgba8(15, 23, 42, 255));
    scene.stroke_path(&path);
    scene.pop_layer();
    scene.pop_layer();

    let size = RenderSize {
        width: width as u32,
        height: height as u32,
    };
    renderer
        .render(&scene, &mut resources, &size, &WebGlTextureBindings::new())
        .map_err(|e| wasm_bindgen::JsValue::from_str(&format!("{e:?}")))
}
