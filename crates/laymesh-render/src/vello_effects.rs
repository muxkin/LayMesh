//! Pure-Rust pixel-space image filters and projective warping shared by
//! native multi-threaded `vello_cpu` and WASM `vello_cpu`.
use kurbo::{Point, Rect};
use std::collections::VecDeque;
use vello_cpu::Pixmap;
use vello_cpu::peniko::color::PremulRgba8;

#[inline]
pub(crate) fn premul_u8(c: u8, a: u8) -> u8 {
    ((c as u16 * a as u16 + 127) / 255) as u8
}

#[allow(dead_code)]
#[inline]
pub(crate) fn premul_rgba(rgba: [f64; 4]) -> PremulRgba8 {
    let a = (rgba[3].clamp(0.0, 1.0) * 255.0).round() as u8;
    let r = (rgba[0].clamp(0.0, 1.0) * a as f64).round().clamp(0.0, 255.0) as u8;
    let g = (rgba[1].clamp(0.0, 1.0) * a as f64).round().clamp(0.0, 255.0) as u8;
    let b = (rgba[2].clamp(0.0, 1.0) * a as f64).round().clamp(0.0, 255.0) as u8;
    PremulRgba8 { r, g, b, a }
}

pub(crate) fn pixmap_from_unpremul_rgba(width: u16, height: u16, rgba: &[u8]) -> Pixmap {
    let mut pix = Pixmap::new(width, height);
    for (dst, px) in pix.data_mut().iter_mut().zip(rgba.chunks_exact(4)) {
        let a = px[3];
        if a == 255 {
            *dst = PremulRgba8 {
                r: px[0],
                g: px[1],
                b: px[2],
                a: 255,
            };
        } else if a == 0 {
            *dst = PremulRgba8 {
                r: 0,
                g: 0,
                b: 0,
                a: 0,
            };
        } else {
            *dst = PremulRgba8 {
                r: premul_u8(px[0], a),
                g: premul_u8(px[1], a),
                b: premul_u8(px[2], a),
                a,
            };
        }
    }
    pix
}

pub(crate) fn pixmap_to_unpremul_rgba(pixmap: &Pixmap) -> Vec<u8> {
    let mut out = vec![0u8; pixmap.width() as usize * pixmap.height() as usize * 4];
    for (dst, px) in out.chunks_exact_mut(4).zip(pixmap.data()) {
        let a = px.a;
        if a == 0 {
            // already zeroed
        } else if a == 255 {
            dst[0] = px.r;
            dst[1] = px.g;
            dst[2] = px.b;
            dst[3] = 255;
        } else {
            let inv = 255.0 / a as f32;
            dst[0] = ((px.r as f32 * inv).round() as u32).min(255) as u8;
            dst[1] = ((px.g as f32 * inv).round() as u32).min(255) as u8;
            dst[2] = ((px.b as f32 * inv).round() as u32).min(255) as u8;
            dst[3] = a;
        }
    }
    out
}

pub(crate) fn extract_alpha(pixmap: &Pixmap) -> Vec<u8> {
    pixmap.data().iter().map(|p| p.a).collect()
}

/// Separable O(W*H) 1D morphological dilate (max) or erode (min) with Decal=0 boundary.
pub(crate) fn morphology_alpha(src: &[u8], w: usize, h: usize, radius: f64, dilate: bool) -> Vec<u8> {
    let r = radius.round() as usize;
    if r == 0 || w == 0 || h == 0 {
        return src.to_vec();
    }
    let mut tmp = vec![0u8; w * h];
    let mut dst = vec![0u8; w * h];
    let mut dq: VecDeque<(usize, u8)> = VecDeque::with_capacity(r * 2 + 2);

    // Horizontal pass
    for y in 0..h {
        let row = &src[y * w..(y + 1) * w];
        let out = &mut tmp[y * w..(y + 1) * w];
        morph_1d(row, out, r, dilate, &mut dq);
    }

    // Vertical pass
    let mut col_in = vec![0u8; h];
    let mut col_out = vec![0u8; h];
    for x in 0..w {
        for y in 0..h {
            col_in[y] = tmp[y * w + x];
        }
        morph_1d(&col_in, &mut col_out, r, dilate, &mut dq);
        for y in 0..h {
            dst[y * w + x] = col_out[y];
        }
    }
    dst
}

fn morph_1d(src: &[u8], dst: &mut [u8], r: usize, dilate: bool, dq: &mut VecDeque<(usize, u8)>) {
    let n = src.len();
    dq.clear();
    // Window for index i is [i - r, i + r] with out-of-bounds treated as 0 (Decal).
    if !dilate {
        // For erode (min), any index within `r` of either edge sees an out-of-bounds 0!
        for i in 0..n {
            let v = src[i];
            while dq.back().is_some_and(|&(_, back)| back >= v) {
                dq.pop_back();
            }
            dq.push_back((i, v));
            if i >= r {
                let center = i - r;
                let left = center.saturating_sub(r);
                while dq.front().is_some_and(|&(idx, _)| idx < left) {
                    dq.pop_front();
                }
                dst[center] = if center < r || center + r >= n {
                    0
                } else {
                    dq.front().map_or(0, |&(_, m)| m)
                };
            }
        }
        for center in n.saturating_sub(r)..n {
            dst[center] = 0;
        }
        return;
    }

    // Dilate (max): out-of-bounds 0 never increases the max.
    for i in 0..n + r {
        if i < n {
            let v = src[i];
            while dq.back().is_some_and(|&(_, back)| back <= v) {
                dq.pop_back();
            }
            dq.push_back((i, v));
        }
        if i >= r {
            let center = i - r;
            let left = center.saturating_sub(r);
            while dq.front().is_some_and(|&(idx, _)| idx < left) {
                dq.pop_front();
            }
            dst[center] = dq.front().map_or(0, |&(_, m)| m);
        }
    }
}

fn gaussian_kernel(sigma: f64) -> Vec<f32> {
    let r = (sigma * 3.0).ceil().max(1.0) as usize;
    let mut k = Vec::with_capacity(r * 2 + 1);
    let denom = 2.0 * sigma * sigma;
    let mut sum = 0.0f64;
    for i in 0..=r * 2 {
        let d = i as f64 - r as f64;
        let w = (-d * d / denom).exp();
        k.push(w as f32);
        sum += w;
    }
    let inv = (1.0 / sum) as f32;
    for v in &mut k {
        *v *= inv;
    }
    k
}

/// Exact separable Gaussian blur on a single-channel f32 buffer with Decal=0 boundary.
/// Uses exact kernel for sigma <= 14 px and 3-pass box blur for huge sigma (> 14 px).
pub(crate) fn gaussian_blur_alpha(src: &[u8], w: usize, h: usize, sigma: f64) -> Vec<u8> {
    if !sigma.is_finite() || sigma <= 0.05 || w == 0 || h == 0 {
        return src.to_vec();
    }
    let mut buf: Vec<f32> = src.iter().map(|&v| v as f32).collect();
    blur_f32_channel(&mut buf, w, h, sigma);
    buf.into_iter()
        .map(|v| v.round().clamp(0.0, 255.0) as u8)
        .collect()
}

pub(crate) fn gaussian_blur_pixmap(pixmap: &mut Pixmap, sigma: f64) {
    let w = pixmap.width() as usize;
    let h = pixmap.height() as usize;
    if !sigma.is_finite() || sigma <= 0.05 || w == 0 || h == 0 {
        return;
    }
    let n = w * h;
    let mut r = Vec::with_capacity(n);
    let mut g = Vec::with_capacity(n);
    let mut b = Vec::with_capacity(n);
    let mut a = Vec::with_capacity(n);
    for px in pixmap.data() {
        r.push(px.r as f32);
        g.push(px.g as f32);
        b.push(px.b as f32);
        a.push(px.a as f32);
    }
    blur_f32_channel(&mut r, w, h, sigma);
    blur_f32_channel(&mut g, w, h, sigma);
    blur_f32_channel(&mut b, w, h, sigma);
    blur_f32_channel(&mut a, w, h, sigma);
    for (i, px) in pixmap.data_mut().iter_mut().enumerate() {
        let av = a[i].round().clamp(0.0, 255.0) as u8;
        px.a = av;
        px.r = (r[i].round().clamp(0.0, av as f32)) as u8;
        px.g = (g[i].round().clamp(0.0, av as f32)) as u8;
        px.b = (b[i].round().clamp(0.0, av as f32)) as u8;
    }
}

fn blur_f32_channel(buf: &mut Vec<f32>, w: usize, h: usize, sigma: f64) {
    if sigma <= 14.0 {
        let kernel = gaussian_kernel(sigma);
        let r = kernel.len() / 2;
        let mut tmp = vec![0.0f32; w * h];
        // Horizontal
        for y in 0..h {
            let row = &buf[y * w..(y + 1) * w];
            let out = &mut tmp[y * w..(y + 1) * w];
            for x in 0..w {
                let x_start = x.saturating_sub(r);
                let x_end = (x + r + 1).min(w);
                let k_offset = r + x_start - x;
                let mut acc = 0.0f32;
                for (i, &val) in row[x_start..x_end].iter().enumerate() {
                    acc += val * kernel[k_offset + i];
                }
                out[x] = acc;
            }
        }
        // Vertical
        for y in 0..h {
            let y_start = y.saturating_sub(r);
            let y_end = (y + r + 1).min(h);
            let k_offset = r + y_start - y;
            let dst_row = &mut buf[y * w..(y + 1) * w];
            dst_row.fill(0.0);
            for (i, sy) in (y_start..y_end).enumerate() {
                let kw = kernel[k_offset + i];
                let src_row = &tmp[sy * w..(sy + 1) * w];
                for x in 0..w {
                    dst_row[x] += src_row[x] * kw;
                }
            }
        }
    } else {
        // 3-pass box blur (Kovesi boxesForGauss) with Decal=0 boundary.
        let boxes = boxes_for_gauss(sigma, 3);
        let mut tmp = vec![0.0f32; w * h];
        for b in boxes {
            let r = (b - 1) / 2;
            if r == 0 {
                continue;
            }
            box_blur_h(buf, &mut tmp, w, h, r);
            box_blur_v(&tmp, buf, w, h, r);
        }
    }
}

fn boxes_for_gauss(sigma: f64, n: usize) -> Vec<usize> {
    let w_ideal = ((12.0 * sigma * sigma / n as f64) + 1.0).sqrt();
    let mut wl = w_ideal.floor() as usize;
    if wl % 2 == 0 {
        wl = wl.saturating_sub(1);
    }
    let wu = wl + 2;
    let m_ideal = (12.0 * sigma * sigma
        - (n * wl * wl) as f64
        - (4 * n * wl) as f64
        - (3 * n) as f64)
        / (-4.0 * wl as f64 - 4.0);
    let m = m_ideal.round().clamp(0.0, n as f64) as usize;
    (0..n).map(|i| if i < m { wl } else { wu }).collect()
}

fn box_blur_h(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: usize) {
    let scale = 1.0 / (2 * r + 1) as f32;
    for y in 0..h {
        let row = &src[y * w..(y + 1) * w];
        let out = &mut dst[y * w..(y + 1) * w];
        let mut acc = 0.0f32;
        for i in 0..=r.min(w - 1) {
            acc += row[i];
        }
        for x in 0..w {
            out[x] = acc * scale;
            if x + r + 1 < w {
                acc += row[x + r + 1];
            }
            if x >= r {
                acc -= row[x - r];
            }
        }
    }
}

fn box_blur_v(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: usize) {
    let scale = 1.0 / (2 * r + 1) as f32;
    let mut acc = vec![0.0f32; w];
    for y in 0..=r.min(h - 1) {
        let row = &src[y * w..(y + 1) * w];
        for x in 0..w {
            acc[x] += row[x];
        }
    }
    for y in 0..h {
        let out = &mut dst[y * w..(y + 1) * w];
        for x in 0..w {
            out[x] = acc[x] * scale;
        }
        if y + r + 1 < h {
            let add_row = &src[(y + r + 1) * w..(y + r + 2) * w];
            for x in 0..w {
                acc[x] += add_row[x];
            }
        }
        if y >= r {
            let sub_row = &src[(y - r) * w..(y - r + 1) * w];
            for x in 0..w {
                acc[x] -= sub_row[x];
            }
        }
    }
}

/// Shift a single-channel buffer by (dx, dy) pixels with bilinear resampling and Decal=0 edge.
pub(crate) fn shift_alpha(src: &[u8], w: usize, h: usize, dx: f64, dy: f64) -> Vec<u8> {
    if dx.abs() < 1e-6 && dy.abs() < 1e-6 {
        return src.to_vec();
    }
    let mut out = vec![0u8; w * h];
    let sample = |ix: isize, iy: isize| -> f64 {
        if ix < 0 || iy < 0 || ix >= w as isize || iy >= h as isize {
            0.0
        } else {
            src[iy as usize * w + ix as usize] as f64
        }
    };
    for y in 0..h {
        let sy = y as f64 - dy;
        let y0 = sy.floor() as isize;
        let fy = sy - y0 as f64;
        for x in 0..w {
            let sx = x as f64 - dx;
            let x0 = sx.floor() as isize;
            let fx = sx - x0 as f64;
            let v00 = sample(x0, y0);
            let v10 = sample(x0 + 1, y0);
            let v01 = sample(x0, y0 + 1);
            let v11 = sample(x0 + 1, y0 + 1);
            let v = (v00 * (1.0 - fx) + v10 * fx) * (1.0 - fy)
                + (v01 * (1.0 - fx) + v11 * fx) * fy;
            out[y * w + x] = v.round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

/// Tint a single-channel alpha mask into a premultiplied Pixmap using `rgba`.
pub(crate) fn tint_alpha_to_pixmap(alpha: &[u8], width: u16, height: u16, rgba: [f64; 4]) -> Pixmap {
    let r = rgba[0].clamp(0.0, 1.0);
    let g = rgba[1].clamp(0.0, 1.0);
    let b = rgba[2].clamp(0.0, 1.0);
    let base_a = rgba[3].clamp(0.0, 1.0);
    let mut pix = Pixmap::new(width, height);
    for (dst, &m) in pix.data_mut().iter_mut().zip(alpha) {
        if m == 0 {
            *dst = PremulRgba8 {
                r: 0,
                g: 0,
                b: 0,
                a: 0,
            };
        } else {
            let a_f = (m as f64 / 255.0) * base_a;
            let a = (a_f * 255.0).round().clamp(0.0, 255.0) as u8;
            *dst = PremulRgba8 {
                r: (r * a as f64).round().clamp(0.0, a as f64) as u8,
                g: (g * a as f64).round().clamp(0.0, a as f64) as u8,
                b: (b * a as f64).round().clamp(0.0, a as f64) as u8,
                a,
            };
        }
    }
    pix
}

/// Apply DstIn alpha mask `mask_alpha` in-place to a premultiplied Pixmap.
pub(crate) fn apply_alpha_mask_in_place(pixmap: &mut Pixmap, mask_alpha: &[u8]) {
    for (px, &m) in pixmap.data_mut().iter_mut().zip(mask_alpha) {
        if m == 0 {
            *px = PremulRgba8 {
                r: 0,
                g: 0,
                b: 0,
                a: 0,
            };
        } else if m < 255 {
            let mf = m as u16;
            px.r = ((px.r as u16 * mf + 127) / 255) as u8;
            px.g = ((px.g as u16 * mf + 127) / 255) as u8;
            px.b = ((px.b as u16 * mf + 127) / 255) as u8;
            px.a = ((px.a as u16 * mf + 127) / 255) as u8;
        }
    }
}

/// Invert 3×3 row-major matrix.
pub(crate) fn invert_3x3(m: [f64; 9]) -> Option<[f64; 9]> {
    let c00 = m[4] * m[8] - m[5] * m[7];
    let c01 = m[5] * m[6] - m[3] * m[8];
    let c02 = m[3] * m[7] - m[4] * m[6];
    let det = m[0] * c00 + m[1] * c01 + m[2] * c02;
    if !det.is_finite() || det.abs() < 1e-18 {
        return None;
    }
    let inv = 1.0 / det;
    Some([
        c00 * inv,
        (m[2] * m[7] - m[1] * m[8]) * inv,
        (m[1] * m[5] - m[2] * m[4]) * inv,
        c01 * inv,
        (m[0] * m[8] - m[2] * m[6]) * inv,
        (m[2] * m[3] - m[0] * m[5]) * inv,
        c02 * inv,
        (m[1] * m[6] - m[0] * m[7]) * inv,
        (m[0] * m[4] - m[1] * m[3]) * inv,
    ])
}

/// Multiply two 3×3 row-major matrices.
pub(crate) fn mul_3x3(a: [f64; 9], b: [f64; 9]) -> [f64; 9] {
    let mut out = [0.0; 9];
    for r in 0..3 {
        for c in 0..3 {
            out[r * 3 + c] =
                a[r * 3] * b[c] + a[r * 3 + 1] * b[3 + c] + a[r * 3 + 2] * b[6 + c];
        }
    }
    out
}

pub(crate) fn affine_to_3x3(a: kurbo::Affine) -> [f64; 9] {
    let [a0, b0, c0, d0, e0, f0] = a.as_coeffs();
    [a0, c0, e0, b0, d0, f0, 0.0, 0.0, 1.0]
}

pub(crate) fn project_rect(m: [f64; 9], r: Rect) -> Option<Rect> {
    let corners = [
        (r.x0, r.y0),
        (r.x1, r.y0),
        (r.x0, r.y1),
        (r.x1, r.y1),
    ];
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for (x, y) in corners {
        let w = m[6] * x + m[7] * y + m[8];
        if !w.is_finite() || w <= 1e-6 {
            return None;
        }
        let px = (m[0] * x + m[1] * y + m[2]) / w;
        let py = (m[3] * x + m[4] * y + m[5]) / w;
        min_x = min_x.min(px);
        min_y = min_y.min(py);
        max_x = max_x.max(px);
        max_y = max_y.max(py);
    }
    if min_x.is_finite() && max_x > min_x && max_y > min_y {
        Some(Rect::new(min_x, min_y, max_x, max_y))
    } else {
        None
    }
}

/// Warp a local-space `src` pixmap (representing `src_rect`) by a 3×3 projective matrix `h`
/// (mapping local coords -> device pixel coords) into a tight device-pixel Pixmap covering `dst_px_rect`.
pub(crate) fn warp_projective_pixmap(
    src: &Pixmap,
    src_rect: Rect,
    h_local_to_dev: [f64; 9],
    dst_x0: i32,
    dst_y0: i32,
    dst_w: u16,
    dst_h: u16,
) -> Option<Pixmap> {
    let inv = invert_3x3(h_local_to_dev)?;
    let sw = src.width() as usize;
    let sh = src.height() as usize;
    if sw == 0 || sh == 0 || src_rect.width() <= 0.0 || src_rect.height() <= 0.0 {
        return None;
    }
    let sx_scale = sw as f64 / src_rect.width();
    let sy_scale = sh as f64 / src_rect.height();
    let src_data = src.data();

    let mut pix = Pixmap::new(dst_w, dst_h);
    let out = pix.data_mut();

    let sample = |ix: isize, iy: isize| -> [f64; 4] {
        if ix < 0 || iy < 0 || ix >= sw as isize || iy >= sh as isize {
            [0.0; 4]
        } else {
            let p = src_data[iy as usize * sw + ix as usize];
            [p.r as f64, p.g as f64, p.b as f64, p.a as f64]
        }
    };

    for py in 0..dst_h as usize {
        let dy = dst_y0 as f64 + py as f64 + 0.5;
        for px in 0..dst_w as usize {
            let dx = dst_x0 as f64 + px as f64 + 0.5;
            let w = inv[6] * dx + inv[7] * dy + inv[8];
            if w.abs() < 1e-12 {
                continue;
            }
            let lx = (inv[0] * dx + inv[1] * dy + inv[2]) / w;
            let ly = (inv[3] * dx + inv[4] * dy + inv[5]) / w;
            let u = (lx - src_rect.x0) * sx_scale - 0.5;
            let v = (ly - src_rect.y0) * sy_scale - 0.5;
            if u < -1.0 || v < -1.0 || u > sw as f64 || v > sh as f64 {
                continue;
            }
            let x0 = u.floor() as isize;
            let y0 = v.floor() as isize;
            let fx = u - x0 as f64;
            let fy = v - y0 as f64;
            let c00 = sample(x0, y0);
            let c10 = sample(x0 + 1, y0);
            let c01 = sample(x0, y0 + 1);
            let c11 = sample(x0 + 1, y0 + 1);
            let mut ch = [0u8; 4];
            for k in 0..4 {
                let val = (c00[k] * (1.0 - fx) + c10[k] * fx) * (1.0 - fy)
                    + (c01[k] * (1.0 - fx) + c11[k] * fx) * fy;
                ch[k] = val.round().clamp(0.0, 255.0) as u8;
            }
            let a = ch[3];
            out[py * dst_w as usize + px] = PremulRgba8 {
                r: ch[0].min(a),
                g: ch[1].min(a),
                b: ch[2].min(a),
                a,
            };
        }
    }
    let _ = Point::ZERO;
    Some(pix)
}
