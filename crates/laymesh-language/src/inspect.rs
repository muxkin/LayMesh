//! Stable public scene inspection, with plot-local to page transforms in mm.
use laymesh_core::model::{NodeKind, Scene, SceneNode, jnum, jstr};
use serde_json::{Value as J, json};
fn multiply(a: [f64; 6], b: [f64; 6]) -> [f64; 6] {
    [
        a[0] * b[0] + a[2] * b[1],
        a[1] * b[0] + a[3] * b[1],
        a[0] * b[2] + a[2] * b[3],
        a[1] * b[2] + a[3] * b[3],
        a[0] * b[4] + a[2] * b[5] + a[4],
        a[1] * b[4] + a[3] * b[5] + a[5],
    ]
}
pub fn inspect_scene(scene: &Scene) -> J {
    fn visit(
        n: &SceneNode,
        parent: [f64; 6],
        path: String,
        inherited_clips: &[J],
        plots: &mut Vec<J>,
    ) {
        if n.opacity <= 0. {
            return;
        }
        let angle = n.rotation.to_radians();
        let (c, s) = (angle.cos(), angle.sin());
        let (cx, cy) = (n.width / 2., n.height / 2.);
        let mut m = multiply(
            parent,
            [
                c,
                s,
                -s,
                c,
                n.x + cx - c * cx + s * cy,
                n.y + cy - s * cx - c * cy,
            ],
        );
        if n.kind != NodeKind::Group {
            return;
        }
        let det = n.details();
        let cw = det.and_then(|d| d.content_width).unwrap_or(n.width);
        let ch = det.and_then(|d| d.content_height).unwrap_or(n.height);
        m = multiply(
            m,
            [
                n.width / cw.max(1e-20),
                0.,
                0.,
                n.height / ch.max(1e-20),
                0.,
                0.,
            ],
        );
        let children = n.children.as_slice();
        let mut clips = inherited_clips.to_vec();
        if let Some(cp) = det
            .and_then(|d| d.clip_path.as_deref())
            .filter(|v| v.is_object())
        {
            clips.push(json!({"transform":m,"path":cp}));
        } else if let Some(clip) = det.and_then(|d| d.clip.as_deref()) {
            clips.push(json!({"transform":m,"rect":{"x":clip.x,"y":clip.y,"width":clip.width,"height":clip.height}}));
        }
        if let Some(b) = det
            .and_then(|d| d.plot_bounds.as_deref())
            .filter(|v| v.is_object())
        {
            let mut axes = serde_json::Map::new();
            if let Some(am) = n.extra("plotAxes").and_then(J::as_object) {
                for (name, axis) in am {
                    let side = jstr(axis, "side", if name == "x" { "bottom" } else { "left" });
                    let horizontal = side == "top" || side == "bottom";
                    let range = if horizontal {
                        [0., jnum(b, "width", 0.)]
                    } else {
                        [jnum(b, "height", 0.), 0.]
                    };
                    let reverse = axis["reverse"].as_bool().unwrap_or(false);
                    let segments=axis["segments"].as_array().cloned().unwrap_or_else(||vec![json!({"domain":axis["domain"],"range":if reverse{[range[1],range[0]]}else{range}})]);
                    let offset = jnum(axis, "offset", 0.);
                    let position = if horizontal {
                        if side == "top" {
                            jnum(b, "y", 0.) - offset
                        } else {
                            jnum(b, "y", 0.) + jnum(b, "height", 0.) + offset
                        }
                    } else if side == "left" {
                        jnum(b, "x", 0.) - offset
                    } else {
                        jnum(b, "x", 0.) + jnum(b, "width", 0.) + offset
                    };
                    let coord = |v: f64| {
                        if horizontal {
                            [jnum(b, "x", 0.) + v, position]
                        } else {
                            [position, jnum(b, "y", 0.) + v]
                        }
                    };
                    let segs: Vec<J> = segments
                        .iter()
                        .map(|v| {
                            let mut v = v.clone();
                            let (a, z) = (
                                v["range"][0].as_f64().unwrap_or(0.),
                                v["range"][1].as_f64().unwrap_or(0.),
                            );
                            v["start"] = json!(coord(a));
                            v["end"] = json!(coord(z));
                            v["length"] = json!((z - a).abs());
                            v
                        })
                        .collect();
                    let gaps:Vec<J>=segments.windows(2).map(|vs|{let(a,z)=(vs[0]["range"][1].as_f64().unwrap_or(0.),vs[1]["range"][0].as_f64().unwrap_or(0.));json!({"domain":[vs[0]["domain"][1],vs[1]["domain"][0]],"start":coord(a),"end":coord(z),"width":(z-a).abs()})}).collect();
                    let mut a = axis.clone();
                    a["side"] = json!(side);
                    a["offset"] = json!(offset);
                    a["segments"] = json!(segs);
                    a["gaps"] = json!(gaps);
                    axes.insert(name.clone(), a);
                }
            }
            let mut plot = json!({"id":n.id,"path":path,"plot_area":b,"axes":axes,"decorations":n.extra("plotDecorations").cloned().unwrap_or(json!([])),"page_transform":m,"clips":clips});
            if let Some(proj) = n.extra("plotProjection").filter(|v| v.is_object()) {
                plot["projection"] = proj.clone();
                if let Some(boundary) = children
                    .iter()
                    .find(|c| c.id == "plot-data")
                    .and_then(|c| c.details())
                    .and_then(|d| d.clip_path.as_deref())
                {
                    plot["clip_boundary"] = boundary.clone();
                }
            }
            plots.push(plot);
        }
        for (i, child) in children.iter().enumerate() {
            visit(child, m, format!("{path}/{i}"), &clips, plots)
        }
    }
    let mut plots = vec![];
    for (i, n) in scene.nodes.iter().enumerate() {
        visit(n, [1., 0., 0., 1., 0., 0.], i.to_string(), &[], &mut plots)
    }
    fn decorations(n: &SceneNode, parent: [f64; 6], path: String, out: &mut Vec<J>) {
        let tr = multiply(parent, n.transform().as_coeffs());
        if n.extra("subjectBounds").is_some() || n.extra("effectsBounds").is_some() {
            out.push(json!({
                "id": n.id,
                "path": path,
                "layout_bounds": {"x": 0, "y": 0, "width": n.width, "height": n.height},
                "subject_bounds": n.extra("subjectBounds").cloned().unwrap_or(json!({"x": 0, "y": 0, "width": n.width, "height": n.height})),
                "effect_bounds": n.extra("effectsBounds").cloned().unwrap_or(J::Null),
                "page_transform": tr
            }));
        }
        let det = n.details();
        let cw = det.and_then(|d| d.content_width).unwrap_or(n.width);
        let ch = det.and_then(|d| d.content_height).unwrap_or(n.height);
        let sx = n.width / cw.max(1e-12);
        let sy = n.height / ch.max(1e-12);
        for (i, c) in n.children.iter().enumerate() {
            decorations(
                c,
                multiply(tr, [sx, 0., 0., sy, 0., 0.]),
                format!("{path}/{i}"),
                out,
            );
        }
    }
    let mut result = json!({"schema_version":scene.schema_version,"units":"mm","page":{"width":scene.width,"height":scene.height,"unit":scene.canvas_unit,"layout_dpi":scene.layout_dpi},"plots":plots,"warnings":scene.warnings});
    if let Some(notes) = &scene.speaker_notes {
        result["speakerNotes"] = json!(notes);
    }
    if let Some(transition) = &scene.page_transition {
        let mut transition = transition.clone();
        transition.assets.clear();
        result["pageTransition"] = json!(transition);
    }
    if !scene.media.is_empty() {
        let mut media = scene.media.clone();
        for a in media.assets.values_mut() {
            a.data = Default::default();
            a.poster = Default::default();
            a.preview_audio = Default::default();
        }
        result["media"] = json!(media);
        result["mediaDuration"] = json!(
            laymesh_core::media::duration(&scene.media, scene.animation.as_ref(), false, false)
                .ok()
        );
    }
    if let Some(animation) = &scene.animation {
        result["animation"] = json!({"duration":animation.normal.duration,"steps":animation.normal.steps.iter().enumerate().map(|(i,s)|json!({"number":i+1,"name":s.name,"trigger":s.trigger,"start":s.start,"duration":s.duration,"hold":s.hold,"animations":s.clips.iter().map(|c|json!({"name":c.name,"target":c.target,"delay":c.delay,"duration":c.duration,"properties":c.tracks.iter().map(|t|&t.property).collect::<Vec<_>>(),"compatibility":if c.tracks.iter().any(|t|t.property.starts_with("-laymesh-")){"laymesh-extension"}else{"css-animation-subset"}})).collect::<Vec<_>>()})).collect::<Vec<_>>(),"printDuration":animation.print.duration,"reducedDuration":animation.reduced.duration,"reducedSteps":animation.reduced.steps.iter().enumerate().map(|(i,s)|json!({"number":i+1,"name":s.name,"trigger":s.trigger,"start":s.start,"duration":s.duration,"hold":s.hold})).collect::<Vec<_>>()});
    }
    let mut items = Vec::new();
    for (i, n) in scene.nodes.iter().enumerate() {
        decorations(n, [1., 0., 0., 1., 0., 0.], i.to_string(), &mut items);
    }
    if !items.is_empty() {
        result["decorations"] = json!(items);
    }
    result
}
