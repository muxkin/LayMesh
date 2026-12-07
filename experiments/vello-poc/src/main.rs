mod krilla_pdf;
mod vello_cpu_backend;
mod vello_gpu;

use std::fs;
use std::path::PathBuf;
use std::time::Instant;

fn write_rgba_png(path: &PathBuf, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    let file = fs::File::create(path).map_err(|e| format!("create {}: {e}", path.display()))?;
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|e| format!("png header: {e}"))?;
    writer
        .write_image_data(rgba)
        .map_err(|e| format!("png write: {e}"))?;
    Ok(())
}

fn run_case(name: &str, source: &str, out_dir: &PathBuf, widths: &[u32]) {
    println!("\n=== CASE: {name} ({source}) ===");
    let t_comp = Instant::now();
    let scene = laymesh_core::engine::compile_file(source).expect("compile_file failed");
    let comp_ms = t_comp.elapsed().as_secs_f64() * 1000.0;

    let t_dl = Instant::now();
    let dl = laymesh_render::to_display_list(&scene).expect("to_display_list failed");
    let dl_ms = t_dl.elapsed().as_secs_f64() * 1000.0;
    println!(
        "  compile: {comp_ms:.2} ms | display_list: {dl_ms:.2} ms | page: {:.1}×{:.1} mm | top_nodes: {}",
        dl.width,
        dl.height,
        dl.nodes.len()
    );

    // Pure-Rust PDF via krilla
    match krilla_pdf::export_krilla_pdf(&dl) {
        Ok(pdf) => {
            let pdf_path = out_dir.join(format!("{name}-krilla.pdf"));
            fs::write(&pdf_path, &pdf.bytes).unwrap();
            println!(
                "  [krilla PDF]  {:.2} ms | {:.1} KiB -> {}",
                pdf.export_ms,
                pdf.bytes.len() as f64 / 1024.0,
                pdf_path.display()
            );
        }
        Err(e) => println!("  [krilla PDF]  ERROR: {e}"),
    }

    for &w in widths {
        // Vello CPU (SIMD + multithreaded)
        match vello_cpu_backend::render_vello_cpu(&dl, w as u16, 5) {
            Ok(cpu) => {
                let png_path = out_dir.join(format!("{name}-vello-cpu-{w}.png"));
                fs::write(&png_path, &cpu.png_bytes).unwrap();
                println!(
                    "  [vello_cpu {w}px ({}×{}, {} threads)] encode={:.2} ms | render_p50={:.2} ms | total_p50={:.2} ms -> {}",
                    cpu.width,
                    cpu.height,
                    cpu.threads,
                    cpu.encode_ms,
                    cpu.render_p50_ms,
                    cpu.total_p50_ms,
                    png_path.display()
                );
            }
            Err(e) => println!("  [vello_cpu {w}px] ERROR: {e}"),
        }

        // Vello GPU (wgpu hardware Vulkan)
        match vello_gpu::render_vello_gpu(&dl, w, 10) {
            Ok(gpu) => {
                let png_path = out_dir.join(format!("{name}-vello-gpu-{w}.png"));
                write_rgba_png(&png_path, gpu.width, gpu.height, &gpu.rgba).unwrap();
                println!(
                    "  [vello GPU {w}px ({}×{}, {} / {})] encode={:.2} ms | cold={:.2} ms | warm_p50={:.2} ms | warm_min={:.2} ms ({:.1} fps) -> {}",
                    gpu.width,
                    gpu.height,
                    gpu.adapter_name,
                    gpu.backend,
                    gpu.encode_ms,
                    gpu.cold_gpu_ms,
                    gpu.warm_gpu_p50_ms,
                    gpu.warm_gpu_min_ms,
                    1000.0 / gpu.warm_gpu_p50_ms.max(0.01),
                    png_path.display()
                );
            }
            Err(e) => println!("  [vello GPU {w}px] ERROR: {e}"),
        }
    }
}

fn main() {
    let out_dir = PathBuf::from(
        "/home/keqing/.gemini/antigravity/brain/1b9cedc6-b387-46a3-8c48-16bead0f5b21/scratch/vello-poc",
    );
    fs::create_dir_all(&out_dir).unwrap();

    run_case("showcase", "examples/showcase.lay", &out_dir, &[1920, 3840]);
    run_case(
        "schematic",
        "examples/recipes/schematic/figure.lay",
        &out_dir,
        &[1920],
    );
    run_case(
        "complex-dashboard",
        "examples/animation/complex-dashboard.lay",
        &out_dir,
        &[1920, 3840],
    );
}
