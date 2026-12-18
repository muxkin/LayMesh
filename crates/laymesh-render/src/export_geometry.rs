//! Allocation-free export validation, also used by the preview-only WASM build.
use super::{Result, error};
use std::cell::Cell;

/// Default pixel safety budget in interactive/library contexts (1 billion pixels; ~4 GB RGBA8).
/// Pass `Some(0)` (or run via CLI) to disable the pixel cap (`u64::MAX`).
pub const DEFAULT_MAX_PIXELS: u64 = 1_000_000_000;

thread_local! {
    static ACTIVE_MAX_PIXELS: Cell<u64> = const { Cell::new(DEFAULT_MAX_PIXELS) };
}

pub fn active_max_pixels() -> u64 {
    ACTIVE_MAX_PIXELS.with(Cell::get)
}

pub fn effective_max_pixels(max_pixels: Option<u64>) -> u64 {
    match max_pixels {
        None => active_max_pixels(),
        Some(0) => u64::MAX,
        Some(n) => n,
    }
}

pub fn with_max_pixels<T>(max_pixels: Option<u64>, f: impl FnOnce() -> T) -> T {
    struct Guard(u64);
    impl Drop for Guard {
        fn drop(&mut self) {
            ACTIVE_MAX_PIXELS.with(|c| c.set(self.0));
        }
    }
    let resolved = effective_max_pixels(max_pixels);
    let prev = ACTIVE_MAX_PIXELS.with(|c| {
        let old = c.get();
        c.set(resolved);
        old
    });
    let _guard = Guard(prev);
    f()
}

pub fn export_format(extension: &str) -> Result<&'static str> {
    Ok(match extension.to_ascii_lowercase().as_str() {
        "html" | "zip" => "html",
        "svg" => "svg",
        "pdf" => "pdf",
        "pptx" => "pptx",
        "png" => "png",
        "jpg" | "jpeg" => "jpeg",
        "tif" | "tiff" => "tiff",
        "webp" => "webp",
        "bmp" => "bmp",
        "gif" => "gif",
        "ico" => "ico",
        "tga" => "tga",
        "pnm" | "pam" => "pam",
        "ppm" => "ppm",
        "pgm" => "pgm",
        "pbm" => "pbm",
        _ => {
            return Err(error(
                "不支持的导出格式；可用 SVG/PDF/PPTX/PNG/JPEG/TIFF/WebP/BMP/GIF/ICO/PNM/TGA",
            ));
        }
    })
}

/// Validate physical export dimensions before any pixel allocation using the active pixel budget.
pub fn raster_dimensions(width: f64, height: f64, dpi: f64, extension: &str) -> Result<(u32, u32)> {
    raster_dimensions_with_limit(width, height, dpi, extension, None)
}

/// Validate physical export dimensions against an explicit pixel budget (`Some(0)` = unlimited).
pub fn raster_dimensions_with_limit(
    width: f64,
    height: f64,
    dpi: f64,
    extension: &str,
    max_pixels: Option<u64>,
) -> Result<(u32, u32)> {
    let format = export_format(extension)?;
    if ![width, height, dpi]
        .iter()
        .all(|v| v.is_finite() && *v > 0.)
    {
        return Err(error("Export size and DPI must be positive"));
    }
    let dimensions = (
        (width * dpi / 25.4).round().max(1.),
        (height * dpi / 25.4).round().max(1.),
    );
    let limit = match format {
        "ico" => 256.,
        "webp" => 16383.,
        "jpeg" | "gif" | "tga" => 65535.,
        _ => i32::MAX as f64,
    };
    if dimensions.0 > limit || dimensions.1 > limit {
        return Err(error(format!(
            "{format} 宽高不能超过 {limit} 像素；请在导出设置中减小 DPI 或画布尺寸"
        )));
    }
    if format == "bmp" && dimensions.0 * dimensions.1 * 4. + 138. > u32::MAX as f64 {
        return Err(error(
            "bmp 格式单文件不能超过 4 GiB（约 10.7 亿像素）；请改用 PNG 或压缩 TIFF",
        ));
    }
    let budget = effective_max_pixels(max_pixels);
    if budget < u64::MAX && dimensions.0 * dimensions.1 > budget as f64 {
        return Err(error(format!(
            "导出超过 {budget} 像素安全上限；请在导出设置中减小 DPI/画布尺寸，或调大 max_pixels（设为 0 不限）"
        )));
    }
    Ok((dimensions.0 as u32, dimensions.1 as u32))
}
