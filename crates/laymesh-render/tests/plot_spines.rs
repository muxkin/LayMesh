#![cfg(feature = "native")]
mod plot_support;

use laymesh_core::{
    engine::compile_source,
    model::{Host, Scene},
};
use plot_support::*;

fn plot(options: &str, x: &str, y: &str, extra: &str) -> Scene {
    let source = format!(
        r##"
page=canvas(size=(60mm,50mm),background="#ffffff",color="#111111")
p=plot(size=(60mm,50mm),plot_area=box(offset=(10mm,10mm),size=(40mm,30mm)),
 style=plot_style(line_width=2mm),{options}
 x=axis(range=(0,10),ticks=[]{x}),y=axis(range=(0,10),ticks=[]{y}))
{extra}
p.line(x=[3,7],y=[3,7])
page.add(p)
"##
    );
    compile_source(&source, "spines.lay", Host::default()).unwrap()
}

fn check(s: &Scene, ink: &[(f64, f64)], white: &[(f64, f64)]) {
    for r in [raster(s, 254.), pdf_raster(s, 254.)] {
        for &(x, y) in ink {
            assert_ne!(r.pixel(x, y), [255; 3], "missing ink at ({x}, {y})");
        }
        for &(x, y) in white {
            assert_eq!(r.pixel(x, y), [255; 3], "unexpected ink at ({x}, {y})");
        }
    }
}

#[test]
fn default_axes_join_but_free_ends_stay_flat() {
    let s = plot("", "", "", "");
    check(&s, &[(9.5, 40.5)], &[(9.5, 9.5), (50.5, 40.5)]);
    let root = s.nodes[0].to_json();
    let spines = root["children"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|n| n["kind"] == "path")
        .collect::<Vec<_>>();
    assert_eq!(spines.len(), 1);
    assert_eq!(vertices(spines[0]).len(), 3);
    assert!(!spines[0]["d"].as_str().unwrap().contains('Z'));
}

#[test]
fn box_closes_all_corners_and_none_hides_spines() {
    let corners = [(9.5, 9.5), (50.5, 9.5), (9.5, 40.5), (50.5, 40.5)];
    let s = plot("frame=box,", "", "", "");
    check(&s, &corners, &[]);
    let svg = laymesh_render::render_svg(&s).unwrap();
    assert!(svg.contains(" Z\""), "expected a closed frame");
    check(
        &plot("frame=none,", "", "", ""),
        &[],
        &[(10., 20.), (20., 40.)],
    );
}

#[test]
fn broken_reversed_and_extra_axes_join_only_at_shared_ends() {
    let s = plot(
        "",
        ",reverse=true,breaks=[(4,6)],break_gap=6mm",
        ",reverse=true",
        "p.add_axis(name=\"r\",side=right,axis=axis(range=(0,10),ticks=[]))",
    );
    check(&s, &[(9.5, 40.5), (50.5, 40.5)], &[(30., 40.), (50., 9.5)]);
    let s = plot(
        "",
        "",
        ",spine=false",
        "p.add_axis(name=\"r\",side=right,offset=4mm,axis=axis(range=(0,10),ticks=[]))",
    );
    check(&s, &[(54., 20.)], &[(9.5, 40.), (50.5, 40.), (54., 40.5)]);
}

#[test]
fn different_strokes_meet_using_the_other_spines_half_width() {
    let s = plot("", ",line_width=1mm", ",line_color=\"#008866\"", "");
    check(&s, &[(9.2, 40.3)], &[(8.7, 40.3), (9.2, 40.7)]);
}

#[test]
fn joined_spines_paint_once_and_respect_the_selected_join() {
    let style = ",line_opacity=0.5,line_join=round";
    let s = plot("", style, style, "");
    for r in [raster(&s, 254.), pdf_raster(&s, 254.)] {
        let mid = r.pixel(20., 40.);
        assert!((130..=140).contains(&mid[0]));
        assert_eq!(
            r.pixel(10.4, 39.6),
            mid,
            "overlapping strokes darken the inside corner"
        );
        assert_eq!(
            r.pixel(9.7, 40.3),
            mid,
            "the round join should fill the inner arc"
        );
        assert_eq!(r.pixel(9.1, 40.9), [255; 3]);
    }
}

#[test]
fn dashed_axes_keep_independent_directions_and_phases() {
    let style = ",line_dash=[3mm,2mm],line_dash_offset=1mm";
    let s = plot("", style, style, "");
    check(&s, &[(11., 40.), (10., 39.)], &[(13., 40.), (10., 37.)]);
}
