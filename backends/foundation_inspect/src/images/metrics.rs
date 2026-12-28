//! Visual comparison metrics between a composition image and a build screenshot.
//!
//! Computes Structural Similarity Index Measure (SSIM), International
//! Commission on Illumination L*a*b* (CIELAB) color similarity, detail energy,
//! Red, Green, Blue (RGB) diff maps, and horizontal bands.

use serde::{Deserialize, Serialize};

use super::raster::{
    js_round, resize_auto, round_fixed, to_hex, ImageError, ImageLimits, RgbaImage,
};

/// Single-channel 32-bit float grayscale image.
#[derive(Clone, Debug, PartialEq)]
pub struct GrayImage {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Row-major 32-bit float luma values in `0.0..=255.0` or normalized `0.0..=1.0`.
    pub data: Vec<f32>,
}

/// One dominant color entry extracted by CIELAB clustering.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct PaletteEntry {
    /// Lowercase hexadecimal color string `#rrggbb`.
    pub hex: String,
    /// Relative share of kept palette coverage, rounded to 4 decimals.
    pub coverage: f64,
    /// Cluster center in CIELAB `[L, a, b]` coordinates.
    pub lab: [f64; 3],
}

/// Detailed color comparison scores.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct ColorScoreDetail {
    /// Combined color score: `0.35 * intersection + 0.65 * palette_match`.
    pub score: f64,
    /// Normalized 4096-bin RGB histogram intersection.
    pub intersection: f64,
    /// Dominant palette similarity under CIE76 distance.
    pub palette_match: f64,
}

/// Spatial gradient energy grid.
#[derive(Clone, Debug, PartialEq)]
pub struct DetailGrid {
    /// Grid column count.
    pub cols: usize,
    /// Grid row count.
    pub rows: usize,
    /// Row-major mean edge gradient per cell.
    pub cells: Vec<f32>,
}

/// Detailed gradient-energy comparison scores.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct DetailScoreDetail {
    /// Final detail score after penalizing added texture.
    pub score: f64,
    /// Unpenalized weighted detail match ratio.
    pub raw_score: f64,
    /// Fraction of cells with strong added detail in the build.
    pub added_fraction: f64,
}

/// One detected horizontal color-transition band.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct HorizontalBand {
    /// Normalized vertical position in `(0.0, 1.0)`.
    pub y: f64,
    /// Normalized edge strength in `(0.0, 1.0]`.
    pub strength: f64,
}

/// Complete visual comparison scores in `0.0..=1.0`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct VisualMetrics {
    /// Weighted overall similarity score in `0.0..=1.0`.
    pub overall: f64,
    /// Shifted SSIM structural similarity in `0.0..=1.0`.
    pub structure: f64,
    /// Combined color similarity in `0.0..=1.0`.
    pub color: f64,
    /// Histogram intersection component of `color`.
    #[serde(rename = "colorIntersection")]
    pub color_intersection: f64,
    /// Palette match component of `color`.
    #[serde(rename = "paletteMatch")]
    pub palette_match: f64,
    /// Penalized detail energy similarity in `0.0..=1.0`.
    pub detail: f64,
    /// Raw unpenalized detail similarity in `0.0..=1.0`.
    #[serde(rename = "detailRaw")]
    pub detail_raw: f64,
    /// Fraction of grid cells with excess build detail.
    #[serde(rename = "detailAdded")]
    pub detail_added: f64,
    /// Horizontal band alignment score in `0.0..=1.0`.
    pub bands: f64,
}

/// Configurable work widths and sampling parameters for visual metrics.
///
/// Defaults match the specification work widths (256, 512, 384, and 128).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct MetricsConfig {
    /// Work width for SSIM structure scoring.
    pub structure_work_width: u32,
    /// Work width for detail-grid scoring.
    pub detail_work_width: u32,
    /// Work width for RGB diff maps.
    pub diff_map_work_width: u32,
    /// Work width for horizontal band detection.
    pub bands_work_width: u32,
    /// Number of columns in the detail grid.
    pub detail_cols: usize,
    /// Number of rows in the detail grid.
    pub detail_rows: usize,
    /// Number of dominant palette colors to extract.
    pub palette_colors: usize,
    /// Pixel stride for histogram intersection.
    pub histogram_sample_step: usize,
    /// Pixel stride for dominant palette extraction.
    pub palette_sample_step: usize,
    /// Minimum normalized gap between merged horizontal bands.
    pub band_min_gap: f64,
    /// Normalized vertical tolerance when matching bands.
    pub band_tolerance: f64,
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self {
            structure_work_width: 256,
            detail_work_width: 512,
            diff_map_work_width: 384,
            bands_work_width: 128,
            detail_cols: 12,
            detail_rows: 8,
            palette_colors: 6,
            histogram_sample_step: 2,
            palette_sample_step: 3,
            band_min_gap: 0.02,
            band_tolerance: 0.04,
        }
    }
}

/// Composite an RGBA image over white and convert to Rec. 709 grayscale.
#[allow(
    clippy::cast_possible_truncation,
    reason = "Grayscale stages intentionally store f32 values to match Float32Array parity"
)]
#[must_use]
pub fn to_gray(img: &RgbaImage) -> GrayImage {
    let pixel_count = img.width as usize * img.height as usize;
    let mut data = Vec::with_capacity(pixel_count);
    let (chunks, _) = img.pixels.as_chunks::<4>();
    for chunk in chunks.iter().take(pixel_count) {
        let a = f64::from(chunk[3]) / 255.0;
        let inv = 255.0 * (1.0 - a);
        let r = f64::from(chunk[0]) * a + inv;
        let g = f64::from(chunk[1]) * a + inv;
        let b = f64::from(chunk[2]) * a + inv;
        let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        data.push(luma as f32);
    }
    GrayImage {
        width: img.width,
        height: img.height,
        data,
    }
}

fn clamp_index(v: i64, hi: i64) -> usize {
    usize::try_from(v.clamp(0, hi)).unwrap_or(0)
}

/// Apply a separable box blur with replicated edge taps.
#[allow(
    clippy::cast_possible_truncation,
    reason = "Grayscale blur intentionally stores f32 values per pass"
)]
#[must_use]
pub fn blur_gray(gray: &GrayImage, radius: u32) -> GrayImage {
    if radius == 0 || gray.width == 0 || gray.height == 0 {
        return gray.clone();
    }
    let r = i64::from(radius);
    let width = i64::from(gray.width);
    let height = i64::from(gray.height);
    let w_usize = gray.width as usize;
    let mut tmp = vec![0.0_f32; gray.data.len()];
    let mut out = vec![0.0_f32; gray.data.len()];
    let win = f64::from(2 * radius + 1);

    for y in 0..height {
        let row = usize::try_from(y).unwrap_or(0) * w_usize;
        let mut acc = 0.0_f64;
        for x in -r..=r {
            acc += f64::from(gray.data[row + clamp_index(x, width - 1)]);
        }
        for x in 0..width {
            tmp[row + usize::try_from(x).unwrap_or(0)] = (acc / win) as f32;
            acc += f64::from(gray.data[row + clamp_index(x + r + 1, width - 1)])
                - f64::from(gray.data[row + clamp_index(x - r, width - 1)]);
        }
    }

    for x in 0..width {
        let xu = usize::try_from(x).unwrap_or(0);
        let mut acc = 0.0_f64;
        for y in -r..=r {
            acc += f64::from(tmp[clamp_index(y, height - 1) * w_usize + xu]);
        }
        for y in 0..height {
            out[usize::try_from(y).unwrap_or(0) * w_usize + xu] = (acc / win) as f32;
            acc += f64::from(tmp[clamp_index(y + r + 1, height - 1) * w_usize + xu])
                - f64::from(tmp[clamp_index(y - r, height - 1) * w_usize + xu]);
        }
    }

    GrayImage {
        width: gray.width,
        height: gray.height,
        data: out,
    }
}

/// Compute non-overlapping window SSIM over two equal-size grayscale images.
#[allow(
    clippy::cast_precision_loss,
    clippy::many_single_char_names,
    reason = "Window area, coordinates, and SSIM terms follow standard notation"
)]
#[must_use]
pub fn ssim(a: &GrayImage, b: &GrayImage, win: usize) -> f64 {
    if a.width != b.width || a.height != b.height || win < 2 {
        return 0.0;
    }
    let c1 = (0.01 * 255.0_f64).powi(2);
    let c2 = (0.03 * 255.0_f64).powi(2);
    let w = a.width as usize;
    let h = a.height as usize;
    let winf = (win * win) as f64;
    let mut total = 0.0_f64;
    let mut count = 0.0_f64;

    let mut y = 0;
    while y + win <= h {
        let mut x = 0;
        while x + win <= w {
            let (mut ma, mut mb) = (0.0_f64, 0.0_f64);
            for yy in 0..win {
                for xx in 0..win {
                    let i = (y + yy) * w + x + xx;
                    ma += f64::from(a.data[i]);
                    mb += f64::from(b.data[i]);
                }
            }
            ma /= winf;
            mb /= winf;

            let (mut va, mut vb, mut cov) = (0.0_f64, 0.0_f64, 0.0_f64);
            for yy in 0..win {
                for xx in 0..win {
                    let i = (y + yy) * w + x + xx;
                    let da = f64::from(a.data[i]) - ma;
                    let db = f64::from(b.data[i]) - mb;
                    va += da * da;
                    vb += db * db;
                    cov += da * db;
                }
            }
            va /= winf - 1.0;
            vb /= winf - 1.0;
            cov /= winf - 1.0;

            total += ((2.0 * ma * mb + c1) * (2.0 * cov + c2))
                / ((ma * ma + mb * mb + c1) * (va + vb + c2));
            count += 1.0;
            x += win;
        }
        y += win;
    }

    if count == 0.0 {
        1.0
    } else {
        total / count
    }
}

/// Crop the shifted overlap of two grayscale images and recompute SSIM.
#[must_use]
pub fn ssim_shifted(a: &GrayImage, b: &GrayImage, dx: i64, dy: i64, win: usize) -> f64 {
    let w = i64::from(a.width) - dx.abs();
    let h = i64::from(a.height) - dy.abs();
    let win_i64 = i64::try_from(win).unwrap_or(i64::MAX);
    if w < win_i64 || h < win_i64 {
        return 0.0;
    }
    let w_u32 = u32::try_from(w).unwrap_or(0);
    let h_u32 = u32::try_from(h).unwrap_or(0);
    let w_usize = w_u32 as usize;
    let h_usize = h_u32 as usize;
    let mut sa = vec![0.0_f32; w_usize * h_usize];
    let mut sb = vec![0.0_f32; w_usize * h_usize];

    let ax = usize::try_from(0_i64.max(-dx)).unwrap_or(0);
    let ay = usize::try_from(0_i64.max(-dy)).unwrap_or(0);
    let bx = usize::try_from(0_i64.max(dx)).unwrap_or(0);
    let by = usize::try_from(0_i64.max(dy)).unwrap_or(0);
    let stride = a.width as usize;

    for y in 0..h_usize {
        let sao = (y + ay) * stride + ax;
        let sbo = (y + by) * stride + bx;
        sa[y * w_usize..y * w_usize + w_usize].copy_from_slice(&a.data[sao..sao + w_usize]);
        sb[y * w_usize..y * w_usize + w_usize].copy_from_slice(&b.data[sbo..sbo + w_usize]);
    }
    let ga = GrayImage {
        width: w_u32,
        height: h_u32,
        data: sa,
    };
    let gb = GrayImage {
        width: w_u32,
        height: h_u32,
        data: sb,
    };
    ssim(&ga, &gb, win)
}

/// Compute shifted SSIM structure similarity in `0.0..=1.0`.
///
/// # Errors
/// Returns [`ImageError`] when either image is invalid or resizing exceeds `limits`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Work height, window size, and shift offsets are bounded small values"
)]
pub fn compute_ssim_structure(
    comp: &RgbaImage,
    build: &RgbaImage,
    limits: &ImageLimits,
) -> Result<f64, ImageError> {
    compute_ssim_structure_with_width(
        comp,
        build,
        MetricsConfig::default().structure_work_width,
        limits,
    )
}

/// Compute shifted SSIM structure similarity at a caller-selected work width.
///
/// # Errors
/// Returns [`ImageError`] when either image is invalid or resizing exceeds `limits`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Work height, window size, and shift offsets are bounded small values"
)]
pub fn compute_ssim_structure_with_width(
    comp: &RgbaImage,
    build: &RgbaImage,
    work_width: u32,
    limits: &ImageLimits,
) -> Result<f64, ImageError> {
    comp.validate(limits)?;
    build.validate(limits)?;
    let ww = f64::from(work_width.max(8));
    let h = 8.0_f64.max(js_round(
        (f64::from(comp.height) / f64::from(comp.width)) * ww,
    )) as u32;
    let (ra, _) = resize_auto(comp, work_width.max(8), h, limits)?;
    let (rb, _) = resize_auto(build, work_width.max(8), h, limits)?;
    let a = blur_gray(&to_gray(&ra), 2);
    let b = blur_gray(&to_gray(&rb), 2);
    let win = (f64::from(work_width.max(8).min(h)) / 8.0)
        .floor()
        .clamp(2.0, 8.0) as usize;

    let mut best = ssim(&a, &b, win);
    let max_shift = 2.0_f64.max(js_round(ww * 0.04));
    let steps = [
        -max_shift,
        -max_shift / 2.0,
        0.0,
        max_shift / 2.0,
        max_shift,
    ];
    for &dy in &steps {
        for &dx in &steps {
            if dx == 0.0 && dy == 0.0 {
                continue;
            }
            best = best.max(ssim_shifted(
                &a,
                &b,
                js_round(dx) as i64,
                js_round(dy) as i64,
                win,
            ));
        }
    }
    Ok(best.clamp(0.0, 1.0))
}

/// Convert 8-bit standard RGB channels to CIELAB `[L, a, b]` using D65 white point.
#[allow(
    clippy::many_single_char_names,
    reason = "Standard sRGB (r, g, b) to CIE XYZ (x, y, z) formula names"
)]
#[must_use]
pub fn rgb_to_lab(r: f64, g: f64, b: f64) -> [f64; 3] {
    let linearize = |c: f64| {
        let s = c / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    let (rr, gg, bb) = (linearize(r), linearize(g), linearize(b));
    let x = (rr * 0.4124 + gg * 0.3576 + bb * 0.1805) / 0.95047;
    let y = rr * 0.2126 + gg * 0.7152 + bb * 0.0722;
    let z = (rr * 0.0193 + gg * 0.1192 + bb * 0.9505) / 1.08883;
    let transfer = |t: f64| {
        if t > 0.008_856 {
            t.cbrt()
        } else {
            7.787 * t + 16.0 / 116.0
        }
    };
    let (fx, fy, fz) = (transfer(x), transfer(y), transfer(z));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// Compute CIE76 Euclidean distance between two CIELAB colors.
#[must_use]
pub fn delta_e(l1: [f64; 3], l2: [f64; 3]) -> f64 {
    ((l1[0] - l2[0]).powi(2) + (l1[1] - l2[1]).powi(2) + (l1[2] - l2[2]).powi(2)).sqrt()
}

/// Build a normalized 4096-bin RGB histogram (4 bits per channel, alpha >= 16).
#[allow(
    clippy::cast_possible_truncation,
    reason = "Histogram bins store f32 weights to match specification parity"
)]
#[must_use]
pub fn color_histogram(img: &RgbaImage, sample_step: usize) -> Vec<f32> {
    let step = sample_step.max(1);
    let mut bins = vec![0.0_f32; 4096];
    let mut total = 0.0_f64;
    let width = img.width as usize;
    let height = img.height as usize;

    let mut y = 0;
    while y < height {
        let mut x = 0;
        while x < width {
            let p = (y * width + x) * 4;
            if p + 3 < img.pixels.len() && img.pixels[p + 3] >= 16 {
                let key = (usize::from(img.pixels[p] >> 4) << 8)
                    | (usize::from(img.pixels[p + 1] >> 4) << 4)
                    | usize::from(img.pixels[p + 2] >> 4);
                bins[key] = (f64::from(bins[key]) + 1.0) as f32;
                total += 1.0;
            }
            x += step;
        }
        y += step;
    }

    if total != 0.0 {
        for bin in &mut bins {
            *bin = (f64::from(*bin) / total) as f32;
        }
    }
    bins
}

/// Compute histogram intersection over two normalized histograms.
#[must_use]
pub fn histogram_intersection(h1: &[f32], h2: &[f32]) -> f64 {
    h1.iter()
        .zip(h2.iter())
        .map(|(&a, &b)| f64::from(a.min(b)))
        .sum::<f64>()
        .clamp(0.0, 1.0)
}

struct PaletteCluster {
    rgb: [f64; 3],
    lab: [f64; 3],
    weight: f64,
}

/// Extract up to `k` dominant colors using CIELAB clustering (join threshold 14.0).
#[allow(
    clippy::cast_precision_loss,
    reason = "4-bit channel nibbles are 0..=15"
)]
#[must_use]
pub fn extract_palette(img: &RgbaImage, k: usize, sample_step: usize) -> Vec<PaletteEntry> {
    let hist = color_histogram(img, sample_step);
    let mut entries: Vec<(usize, f64)> = hist
        .iter()
        .enumerate()
        .filter_map(|(idx, &weight)| {
            let w = f64::from(weight);
            (w > 0.0005).then_some((idx, w))
        })
        .collect();
    entries.sort_by(|a, b| b.1.total_cmp(&a.1));

    let mut clusters: Vec<PaletteCluster> = Vec::new();
    for (key, ew) in entries {
        let r = ((key >> 8) & 15) as f64 * 16.0 + 8.0;
        let g = ((key >> 4) & 15) as f64 * 16.0 + 8.0;
        let b = (key & 15) as f64 * 16.0 + 8.0;
        let lab = rgb_to_lab(r, g, b);

        let mut best_idx = None;
        let mut best_dist = f64::INFINITY;
        for (ci, cluster) in clusters.iter().enumerate() {
            let dist = delta_e(cluster.lab, lab);
            if dist < best_dist {
                best_dist = dist;
                best_idx = Some(ci);
            }
        }

        if let (Some(ci), true) = (best_idx, best_dist < 14.0) {
            let cluster = &mut clusters[ci];
            let total_w = cluster.weight + ew;
            cluster.rgb = [
                (cluster.rgb[0] * cluster.weight + r * ew) / total_w,
                (cluster.rgb[1] * cluster.weight + g * ew) / total_w,
                (cluster.rgb[2] * cluster.weight + b * ew) / total_w,
            ];
            cluster.lab = rgb_to_lab(cluster.rgb[0], cluster.rgb[1], cluster.rgb[2]);
            cluster.weight = total_w;
        } else {
            clusters.push(PaletteCluster {
                rgb: [r, g, b],
                lab,
                weight: ew,
            });
        }
    }

    clusters.sort_by(|a, b| b.weight.total_cmp(&a.weight));
    let top: Vec<&PaletteCluster> = clusters.iter().take(k).collect();
    let covered_sum: f64 = top.iter().map(|c| c.weight).sum();
    let covered = if covered_sum == 0.0 { 1.0 } else { covered_sum };

    top.into_iter()
        .map(|cluster| PaletteEntry {
            hex: to_hex(cluster.rgb),
            coverage: round_fixed(cluster.weight / covered, 4),
            lab: cluster.lab,
        })
        .collect()
}

/// Score dominant palette match from `comp_colors` to `build_colors`.
#[must_use]
pub fn palette_match(comp_colors: &[PaletteEntry], build_colors: &[PaletteEntry]) -> f64 {
    if comp_colors.is_empty() {
        return 1.0;
    }
    let mut sum = 0.0_f64;
    for comp_color in comp_colors {
        let best = build_colors
            .iter()
            .map(|build_color| delta_e(comp_color.lab, build_color.lab))
            .fold(f64::INFINITY, f64::min);
        let term = if best.is_finite() {
            (1.0 - best / 25.0).max(0.0)
        } else {
            0.0
        };
        sum += comp_color.coverage * term;
    }
    sum.clamp(0.0, 1.0)
}

/// Compute combined color similarity (`0.35 * intersection + 0.65 * palette_match`).
#[must_use]
pub fn compute_color_similarity(comp: &RgbaImage, build: &RgbaImage) -> ColorScoreDetail {
    let cfg = MetricsConfig::default();
    let h1 = color_histogram(comp, cfg.histogram_sample_step);
    let h2 = color_histogram(build, cfg.histogram_sample_step);
    let intersection = histogram_intersection(&h1, &h2);
    let p1 = extract_palette(comp, cfg.palette_colors, cfg.palette_sample_step);
    let p2 = extract_palette(build, cfg.palette_colors, cfg.palette_sample_step);
    let pal = palette_match(&p1, &p2);
    let score = (0.35 * intersection + 0.65 * pal).clamp(0.0, 1.0);
    ColorScoreDetail {
        score,
        intersection,
        palette_match: pal,
    }
}

/// Compute a spatial edge-gradient detail grid for `img`.
///
/// # Errors
/// Returns [`ImageError`] when `img` is invalid or resizing exceeds `limits`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "Grid cell indexing and f32 accumulators follow specification parity"
)]
pub fn detail_grid(
    img: &RgbaImage,
    cols: usize,
    rows: usize,
    work_width: u32,
    limits: &ImageLimits,
) -> Result<DetailGrid, ImageError> {
    img.validate(limits)?;
    let cols = cols.max(1);
    let rows = rows.max(1);
    let ww = work_width.max(cols as u32);
    let h = (rows as f64).max(js_round(
        (f64::from(img.height) / f64::from(img.width)) * f64::from(ww),
    )) as u32;
    let (resized, _) = resize_auto(img, ww, h, limits)?;
    let gray = to_gray(&resized);
    let gw = gray.width as usize;
    let gh = gray.height as usize;

    let mut grid = vec![0.0_f32; cols * rows];
    let mut counts = vec![0.0_f32; cols * rows];

    if gw >= 3 && gh >= 3 {
        for y in 1..gh - 1 {
            let cy = (rows - 1).min(((y as f64 / gh as f64) * rows as f64).floor() as usize);
            for x in 1..gw - 1 {
                let cx = (cols - 1).min(((x as f64 / gw as f64) * cols as f64).floor() as usize);
                let idx = y * gw + x;
                let gx = (f64::from(gray.data[idx + 1]) - f64::from(gray.data[idx - 1])).abs();
                let gy = (f64::from(gray.data[idx + gw]) - f64::from(gray.data[idx - gw])).abs();
                let cell = cy * cols + cx;
                grid[cell] = (f64::from(grid[cell]) + gx + gy) as f32;
                counts[cell] = (f64::from(counts[cell]) + 1.0) as f32;
            }
        }
    }

    for i in 0..grid.len() {
        grid[i] = if counts[i] == 0.0 {
            0.0
        } else {
            (f64::from(grid[i]) / f64::from(counts[i])) as f32
        };
    }

    Ok(DetailGrid {
        cols,
        rows,
        cells: grid,
    })
}

/// Compute detail energy similarity with added-detail penalty.
///
/// # Errors
/// Returns [`ImageError`] when either image is invalid or resizing exceeds `limits`.
#[allow(
    clippy::cast_precision_loss,
    reason = "Cell count is a small integer (default 96)"
)]
pub fn compute_detail_energy(
    comp: &RgbaImage,
    build: &RgbaImage,
    limits: &ImageLimits,
) -> Result<DetailScoreDetail, ImageError> {
    let cfg = MetricsConfig::default();
    let a = detail_grid(
        comp,
        cfg.detail_cols,
        cfg.detail_rows,
        cfg.detail_work_width,
        limits,
    )?;
    let b = detail_grid(
        build,
        cfg.detail_cols,
        cfg.detail_rows,
        cfg.detail_work_width,
        limits,
    )?;

    let floor = 1.5_f64;
    let mut weighted_sum = 0.0_f64;
    let mut weight_total = 0.0_f64;
    let mut added_cells = 0.0_f64;

    for (&ca_f32, &cb_f32) in a.cells.iter().zip(b.cells.iter()) {
        let ca = f64::from(ca_f32);
        let cb = f64::from(cb_f32);
        if ca > floor {
            let ratio = if cb > 0.0 {
                (cb / ca).min(ca / cb)
            } else {
                0.0
            };
            weighted_sum += ratio * ca;
            weight_total += ca;
        }
        if cb > ca * 1.8 && cb > floor * 2.0 {
            added_cells += 1.0;
        }
    }

    let raw_score = if weight_total == 0.0 {
        1.0
    } else {
        (weighted_sum / weight_total).clamp(0.0, 1.0)
    };
    let added_fraction = if a.cells.is_empty() {
        0.0
    } else {
        added_cells / a.cells.len() as f64
    };
    let score = (raw_score - 0.5 * added_fraction).clamp(0.0, 1.0);
    Ok(DetailScoreDetail {
        score,
        raw_score,
        added_fraction,
    })
}

/// Detect horizontal row-edge bands and merge adjacent edges closer than `min_gap`.
///
/// # Errors
/// Returns [`ImageError`] when `img` is invalid or resizing exceeds `limits`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::many_single_char_names,
    reason = "Row indices and RGB channel accumulators operate on small work-image dimensions"
)]
pub fn horizontal_bands(
    img: &RgbaImage,
    work_width: u32,
    min_gap: f64,
    limits: &ImageLimits,
) -> Result<Vec<HorizontalBand>, ImageError> {
    img.validate(limits)?;
    let ww = work_width.max(16);
    let h = 16.0_f64.max(js_round(
        (f64::from(img.height) / f64::from(img.width)) * f64::from(ww),
    )) as u32;
    let (resized, _) = resize_auto(img, ww, h, limits)?;
    let w_usize = resized.width as usize;
    let h_usize = resized.height as usize;

    let mut row_means = Vec::with_capacity(h_usize);
    for y in 0..h_usize {
        let (mut r, mut g, mut b) = (0.0_f64, 0.0_f64, 0.0_f64);
        for x in 0..w_usize {
            let p = (y * w_usize + x) * 4;
            r += f64::from(resized.pixels[p]);
            g += f64::from(resized.pixels[p + 1]);
            b += f64::from(resized.pixels[p + 2]);
        }
        let denom = w_usize as f64;
        row_means.push([r / denom, g / denom, b / denom]);
    }

    let mut bands: Vec<HorizontalBand> = Vec::new();
    for y in 1..h_usize {
        let prev = row_means[y - 1];
        let curr = row_means[y];
        let dist = ((curr[0] - prev[0]).powi(2)
            + (curr[1] - prev[1]).powi(2)
            + (curr[2] - prev[2]).powi(2))
        .sqrt();
        if dist > 18.0 {
            let candidate = HorizontalBand {
                y: y as f64 / h_usize as f64,
                strength: (dist / 120.0).min(1.0),
            };
            if let Some(last) = bands.last_mut() {
                if candidate.y - last.y < min_gap {
                    if candidate.strength > last.strength {
                        *last = candidate;
                    }
                    continue;
                }
            }
            bands.push(candidate);
        }
    }
    Ok(bands)
}

/// Score horizontal band alignment using `0.6 * recall + 0.4 * precision`.
#[allow(
    clippy::cast_precision_loss,
    reason = "Band list lengths are bounded by work height"
)]
#[must_use]
pub fn band_score(comp_bands: &[HorizontalBand], build_bands: &[HorizontalBand], tol: f64) -> f64 {
    if comp_bands.is_empty() && build_bands.is_empty() {
        return 1.0;
    }
    let recall = if comp_bands.is_empty() {
        1.0
    } else {
        let matched = comp_bands
            .iter()
            .filter(|a| build_bands.iter().any(|b| (a.y - b.y).abs() <= tol))
            .count();
        matched as f64 / comp_bands.len() as f64
    };
    let precision = if build_bands.is_empty() {
        1.0
    } else {
        let matched = build_bands
            .iter()
            .filter(|b| comp_bands.iter().any(|a| (a.y - b.y).abs() <= tol))
            .count();
        matched as f64 / build_bands.len() as f64
    };
    (0.6 * recall + 0.4 * precision).clamp(0.0, 1.0)
}

/// Compute horizontal band similarity between `comp` and `build`.
///
/// # Errors
/// Returns [`ImageError`] when either image is invalid or resizing exceeds `limits`.
pub fn compute_band_similarity(
    comp: &RgbaImage,
    build: &RgbaImage,
    limits: &ImageLimits,
) -> Result<f64, ImageError> {
    let cfg = MetricsConfig::default();
    let a = horizontal_bands(comp, cfg.bands_work_width, cfg.band_min_gap, limits)?;
    let b = horizontal_bands(build, cfg.bands_work_width, cfg.band_min_gap, limits)?;
    Ok(band_score(&a, &b, cfg.band_tolerance))
}

/// Compute the normalized RGB difference map blurred with radius 1.
///
/// # Errors
/// Returns [`ImageError`] when either image is invalid or resizing exceeds `limits`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Diff map stores normalized f32 values at work width"
)]
pub fn diff_map(
    comp: &RgbaImage,
    build: &RgbaImage,
    work_width: u32,
    limits: &ImageLimits,
) -> Result<GrayImage, ImageError> {
    comp.validate(limits)?;
    build.validate(limits)?;
    let ww = work_width.max(8);
    let h = 8.0_f64.max(js_round(
        (f64::from(comp.height) / f64::from(comp.width)) * f64::from(ww),
    )) as u32;
    let (ra, _) = resize_auto(comp, ww, h, limits)?;
    let (rb, _) = resize_auto(build, ww, h, limits)?;
    let pixel_count = ww as usize * h as usize;
    let mut data = Vec::with_capacity(pixel_count);
    for i in 0..pixel_count {
        let p = i * 4;
        let dr = f64::from(ra.pixels[p]) - f64::from(rb.pixels[p]);
        let dg = f64::from(ra.pixels[p + 1]) - f64::from(rb.pixels[p + 1]);
        let db = f64::from(ra.pixels[p + 2]) - f64::from(rb.pixels[p + 2]);
        let dist = (dr * dr + dg * dg + db * db).sqrt();
        data.push((dist / 200.0).min(1.0) as f32);
    }
    let raw = GrayImage {
        width: ww,
        height: h,
        data,
    };
    Ok(blur_gray(&raw, 1))
}

/// Compare `comp` and `build` and return all visual metrics in `0.0..=1.0`.
///
/// Uses the default whole-page weights: 0.35 structure, 0.25 color, 0.25 detail,
/// and 0.15 bands.
///
/// # Errors
/// Returns [`ImageError`] when either image fails validation or exceeds `limits`.
pub fn compare_images(
    comp: &RgbaImage,
    build: &RgbaImage,
    limits: &ImageLimits,
) -> Result<VisualMetrics, ImageError> {
    compare_images_weighted(comp, build, [0.35, 0.25, 0.25, 0.15], limits)
}

/// Compare `comp` and `build` with explicit `[structure, color, detail, bands]` weights.
///
/// # Errors
/// Returns [`ImageError`] when either image fails validation or exceeds `limits`.
pub fn compare_images_weighted(
    comp: &RgbaImage,
    build: &RgbaImage,
    weights: [f64; 4],
    limits: &ImageLimits,
) -> Result<VisualMetrics, ImageError> {
    comp.validate(limits)?;
    build.validate(limits)?;
    let structure = compute_ssim_structure(comp, build, limits)?;
    let color = compute_color_similarity(comp, build);
    let detail = compute_detail_energy(comp, build, limits)?;
    let bands = compute_band_similarity(comp, build, limits)?;
    let overall = (weights[0] * structure
        + weights[1] * color.score
        + weights[2] * detail.score
        + weights[3] * bands)
        .clamp(0.0, 1.0);

    Ok(VisualMetrics {
        overall: round_fixed(overall, 4),
        structure: round_fixed(structure, 4),
        color: round_fixed(color.score, 4),
        color_intersection: round_fixed(color.intersection, 4),
        palette_match: round_fixed(color.palette_match, 4),
        detail: round_fixed(detail.score, 4),
        detail_raw: round_fixed(detail.raw_score, 4),
        detail_added: round_fixed(detail.added_fraction, 4),
        bands: round_fixed(bands, 4),
    })
}
