#![cfg(all(not(feature = "native"), feature = "vello-cpu"))]
use base64::Engine as _;
use laymesh_core::{engine::Engine, model::Host};
#[test]
fn synchronous_svg_api_rasterizes_only_the_projected_subject() {
    let mut scene=Engine::new(Host::default()).compile("p=canvas(size=(60mm,45mm))\np.add(rect(size=(20mm,15mm),fill=\"#33aabb\",three_d=three_d(depth=3mm,rotation=(20deg,-30deg,0deg)),effects=[reflection(length=0.5)]),offset=(10mm,8mm))\np.add(ellipse(size=(5mm,5mm),fill=\"#ff0000\"),offset=(45mm,30mm))","/surface.lay").unwrap();
    scene.export_dpi = 80.;
    let svg = laymesh_render::render_svg(&scene).unwrap();
    let marker = "data:image/png;base64,";
    let start = svg.find(marker).expect("embedded 3D PNG") + marker.len();
    let end = svg[start..].find(['"', '\'']).unwrap() + start;
    let png = base64::engine::general_purpose::STANDARD
        .decode(&svg[start..end])
        .unwrap();
    let rgba = image::load_from_memory(&png).unwrap().to_rgba8();
    assert!(rgba.pixels().filter(|p| p[3] > 0).count() > 500);
    assert!(svg.contains("<path"));
    assert!(svg.contains("rgb(255,0,0)"));
    assert_eq!(svg.matches(marker).count(), 2);
    let tree = usvg::Tree::from_str(&svg, &usvg::Options::default()).unwrap();
    assert!(tree.size().width() > 0. && tree.size().height() > 0.);
}
