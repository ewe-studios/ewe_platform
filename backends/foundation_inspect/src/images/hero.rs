//! Hero gate image checks and source-pixel reused-crop detection.
//!
//! Provides ink box bounds, dominant ink color, chrome strip rule detection,
//! invented ink detection, plate clip detection, and sub-pixel transformed-copy
//! detection.

use serde::{Deserialize, Serialize};

use crate::shared::Status;

use super::metrics::{delta_e, detail_grid, extract_palette, to_gray, PaletteEntry};
use super::raster::{
    crop, js_round, resize_area_average, resize_bilinear, round_fixed, ImageError, ImageLimits,
    PixelRect, RgbaImage,
};

/// Whole-pixel bounding box of non-ground ink pixels inside a crop.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct InkBox {
    /// Left column in crop pixels.
    pub x: u32,
    /// Top row in crop pixels.
    pub y: u32,
    /// Inclusive width in crop pixels.
    pub width: u32,
    /// Inclusive height in crop pixels.
    pub height: u32,
}

/// Dominant ground color and first distinct ink color in CIELAB space.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct InkColor {
    /// Heaviest dominant color in the crop.
    pub ground: PaletteEntry,
    /// First non-ground color whose CIE76 distance from `ground` exceeds the threshold.
    pub ink: Option<PaletteEntry>,
}

/// Side of a plate crop that is flush against the frame while the comp keeps a margin.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ClippedSide {
    Left,
    Top,
    Right,
    Bottom,
}

/// One cell flagged as invented ink on calm comp ground.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct InventedInkCell {
    /// Zero-based column index.
    pub col: usize,
    /// Zero-based row index.
    pub row: usize,
    /// Grid label such as `"A0"` or `"J9"`.
    pub label: String,
    /// Comp detail energy rounded to 1 decimal.
    pub comp: f64,
    /// Build detail energy rounded to 1 decimal.
    pub build: f64,
}

/// Result of scanning the hero grid for invented ink.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct InventedInkReport {
    /// Calm comp cells that gained excess detail in the build.
    pub cells: Vec<InventedInkCell>,
    /// Fraction of grid cells flagged as invented ink.
    pub fraction: f64,
}

/// Result of checking a narrow chrome strip for horizontal rules or ink-box height drift.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ChromeStripReport {
    /// Whether the crop meets the strip aspect ratio (`height <= width * chrome_max_aspect`).
    pub is_strip: bool,
    /// Detected horizontal rule row indices in the comp crop.
    pub comp_rule_rows: Vec<u32>,
    /// Detected horizontal rule row indices in the build crop.
    pub build_rule_rows: Vec<u32>,
    /// Human-readable chrome strip findings.
    pub findings: Vec<String>,
}

/// Configurable thresholds for hero image checks.
///
/// Defaults match the specification constants (`48.0` ink luma, `20.0` CIELAB
/// ink color distance, `0.35` strip aspect, `10x10` invented-ink grid, and `6px`
/// plate clip margin).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct HeroCheckConfig {
    /// Grayscale delta from median ground required to classify a pixel as ink.
    pub ink_luma_threshold: f64,
    /// Minimum CIELAB `deltaE` from ground for [`ink_color`].
    pub ink_color_delta_e: f64,
    /// Maximum `height / width` ratio for a crop to qualify as a chrome strip.
    pub chrome_max_aspect: f64,
    /// Minimum row fraction of strong-edge pixels for a horizontal rule.
    pub chrome_rule_span: f64,
    /// Minimum vertical gray step for a strong horizontal rule pixel.
    pub chrome_rule_step: f64,
    /// Minimum row separation between kept horizontal rule rows.
    pub chrome_rule_min_gap: u32,
    /// Columns in the invented-ink detail grid.
    pub invented_grid_cols: usize,
    /// Rows in the invented-ink detail grid.
    pub invented_grid_rows: usize,
    /// Work width for invented-ink detail grids.
    pub invented_work_width: u32,
    /// Maximum comp cell detail considered calm ground.
    pub invented_floor: f64,
    /// Minimum absolute build detail required for invented ink.
    pub invented_added: f64,
    /// Minimum build-to-comp detail multiplier for invented ink.
    pub invented_ratio: f64,
    /// Minimum invented-ink cell fraction that fails the hero gate.
    pub invented_fraction_bar: f64,
    /// Minimum count of high-spike invented cells that fails the hero gate.
    pub invented_spike_count: usize,
    /// Build detail level counted as a high-spike invented cell.
    pub invented_spike_level: f64,
    /// Minimum margin in pixels on a comp side to test plate clipping.
    pub plate_clip_comp_margin: u32,
    /// Maximum margin in pixels on a build side considered flush/clipped.
    pub plate_clip_build_flush: u32,
    /// Raster dimension and pixel caps.
    pub limits: ImageLimits,
}

impl Default for HeroCheckConfig {
    fn default() -> Self {
        Self {
            ink_luma_threshold: 48.0,
            ink_color_delta_e: 20.0,
            chrome_max_aspect: 0.35,
            chrome_rule_span: 0.50,
            chrome_rule_step: 28.0,
            chrome_rule_min_gap: 3,
            invented_grid_cols: 10,
            invented_grid_rows: 10,
            invented_work_width: 512,
            invented_floor: 10.0,
            invented_added: 12.0,
            invented_ratio: 2.5,
            invented_fraction_bar: 0.04,
            invented_spike_count: 2,
            invented_spike_level: 22.0,
            plate_clip_comp_margin: 6,
            plate_clip_build_flush: 1,
            limits: ImageLimits::default(),
        }
    }
}

/// Aggregated report from all hero sub-checks.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct HeroCheckReport {
    /// `Status::Pass` when no findings fire, else `Status::Fail`.
    pub status: Status,
    /// Ink bounding box in the comp crop.
    pub comp_ink_box: Option<InkBox>,
    /// Ink bounding box in the build crop.
    pub build_ink_box: Option<InkBox>,
    /// Ground and ink colors in the comp crop.
    pub comp_ink_color: Option<InkColor>,
    /// Ground and ink colors in the build crop.
    pub build_ink_color: Option<InkColor>,
    /// Chrome strip rule and height check report.
    pub chrome_strip: ChromeStripReport,
    /// Invented ink grid scan report.
    pub invented_ink: InventedInkReport,
    /// Clipped plate sides detected between comp and build.
    pub clipped_sides: Vec<ClippedSide>,
    /// Combined list of hero check findings.
    pub findings: Vec<String>,
}

/// Compute the bounding box of ink pixels differing from median ground gray.
#[must_use]
pub fn ink_box(img: &RgbaImage, luma_threshold: f64) -> Option<InkBox> {
    if img.width == 0 || img.height == 0 {
        return None;
    }
    let gray = to_gray(img);
    let len = gray.data.len();
    if len == 0 {
        return None;
    }
    let step = (len / 4000).max(1);
    let mut sample: Vec<f64> = Vec::with_capacity((len / step) + 1);
    let mut i = 0;
    while i < len {
        sample.push(f64::from(gray.data[i]));
        i += step;
    }
    sample.sort_by(f64::total_cmp);
    let ground = match sample.get(sample.len() / 2) {
        Some(&v) if v != 0.0 => v,
        _ => 255.0,
    };

    let w = img.width;
    let h = img.height;
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0_u32, 0_u32);
    let mut found = false;

    for y in 0..h {
        let row = y as usize * w as usize;
        for x in 0..w {
            let val = f64::from(gray.data[row + x as usize]);
            if (val - ground).abs() > luma_threshold {
                found = true;
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }

    if !found {
        return None;
    }
    Some(InkBox {
        x: x0,
        y: y0,
        width: x1 - x0 + 1,
        height: y1 - y0 + 1,
    })
}

/// Extract the dominant ground color and the first distinct ink color.
#[must_use]
pub fn ink_color(img: &RgbaImage, delta_e_threshold: f64) -> Option<InkColor> {
    let palette = extract_palette(img, 4, 3);
    let ground = palette.first()?.clone();
    let ink = palette
        .iter()
        .skip(1)
        .find(|candidate| delta_e(candidate.lab, ground.lab) > delta_e_threshold)
        .cloned();
    Some(InkColor { ground, ink })
}

/// Detect horizontal rule rows where at least `span` fraction of pixels jump by more than `step`.
#[allow(
    clippy::cast_precision_loss,
    reason = "Row strong-pixel counts are bounded by image width"
)]
#[must_use]
pub fn rule_rows(img: &RgbaImage, span: f64, step: f64, min_gap: u32) -> Vec<u32> {
    if img.width == 0 || img.height < 3 {
        return Vec::new();
    }
    let w = img.width as usize;
    let h = img.height as usize;
    let gray_at = |x: usize, y: usize| {
        let p = (y * w + x) * 4;
        0.299 * f64::from(img.pixels[p])
            + 0.587 * f64::from(img.pixels[p + 1])
            + 0.114 * f64::from(img.pixels[p + 2])
    };

    let mut rows = Vec::new();
    for y in 1..h - 1 {
        let mut strong = 0usize;
        for x in 0..w {
            let cur = gray_at(x, y);
            let up = (cur - gray_at(x, y - 1)).abs();
            let down = (cur - gray_at(x, y + 1)).abs();
            if up.max(down) > step {
                strong += 1;
            }
        }
        if strong as f64 / w as f64 >= span {
            let y_u32 = u32::try_from(y).unwrap_or(0);
            if rows
                .last()
                .is_none_or(|&prev| y_u32.saturating_sub(prev) > min_gap)
            {
                rows.push(y_u32);
            }
        }
    }
    rows
}

/// Check a narrow chrome strip for horizontal rule drift or ink-box height drift.
#[must_use]
pub fn chrome_strip_check(
    comp: &RgbaImage,
    build: &RgbaImage,
    config: &HeroCheckConfig,
) -> ChromeStripReport {
    let is_strip = comp.width > 0
        && f64::from(comp.height) <= f64::from(comp.width) * config.chrome_max_aspect;
    if !is_strip {
        return ChromeStripReport {
            is_strip: false,
            comp_rule_rows: Vec::new(),
            build_rule_rows: Vec::new(),
            findings: Vec::new(),
        };
    }

    let comp_rules = rule_rows(
        comp,
        config.chrome_rule_span,
        config.chrome_rule_step,
        config.chrome_rule_min_gap,
    );
    let build_rules = rule_rows(
        build,
        config.chrome_rule_span,
        config.chrome_rule_step,
        config.chrome_rule_min_gap,
    );
    let mut findings = Vec::new();

    if let (Some(&cr), Some(&br)) = (comp_rules.first(), build_rules.first()) {
        let diff = f64::from(cr.abs_diff(br));
        let tol = 5.0_f64.max(f64::from(comp.height) * 0.06);
        if diff > tol {
            findings.push(format!(
                "chrome strip rule shifted from row {cr} to row {br} (delta {diff:.0}px > {tol:.1}px)"
            ));
        }
    } else if !comp_rules.is_empty() && build_rules.is_empty() {
        findings.push(format!(
            "chrome strip rule at row {} is missing in build",
            comp_rules[0]
        ));
    } else if comp_rules.is_empty() && !build_rules.is_empty() {
        findings.push(format!(
            "chrome strip build added an unexpected horizontal rule at row {}",
            build_rules[0]
        ));
    } else if let (Some(cb), Some(bb)) = (
        ink_box(comp, config.ink_luma_threshold),
        ink_box(build, config.ink_luma_threshold),
    ) {
        let diff = f64::from(cb.height.abs_diff(bb.height));
        let tol = 10.0_f64.max(f64::from(cb.height) * 0.25);
        if diff > tol {
            findings.push(format!(
                "chrome strip ink height changed from {}px to {}px (tolerance {:.1}px)",
                cb.height, bb.height, tol
            ));
        }
    }

    ChromeStripReport {
        is_strip,
        comp_rule_rows: comp_rules,
        build_rule_rows: build_rules,
        findings,
    }
}

/// Detect detail invented on calm comp ground across the configured grid.
///
/// # Errors
/// Returns [`ImageError`] when either image is invalid or resizing exceeds `config.limits`.
#[allow(
    clippy::cast_precision_loss,
    reason = "Grid cell counts and neighborhood counts are small integers"
)]
pub fn invented_ink(
    comp: &RgbaImage,
    build: &RgbaImage,
    config: &HeroCheckConfig,
) -> Result<InventedInkReport, ImageError> {
    let cols = config.invented_grid_cols.max(1);
    let rows = config.invented_grid_rows.max(1);
    let a = detail_grid(comp, cols, rows, config.invented_work_width, &config.limits)?;
    let b = detail_grid(
        build,
        cols,
        rows,
        config.invented_work_width,
        &config.limits,
    )?;

    let mut cells = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            let idx = r * cols + c;
            let ai = f64::from(a.cells[idx]);
            let bi = f64::from(b.cells[idx]);
            if !(ai < config.invented_floor
                && bi > config.invented_added.max(ai * config.invented_ratio))
            {
                continue;
            }
            let mut neighborhood = 0.0_f64;
            let mut count = 0.0_f64;
            for dr in -1_i64..=1 {
                for dc in -1_i64..=1 {
                    let rr = i64::try_from(r).unwrap_or(0) + dr;
                    let cc = i64::try_from(c).unwrap_or(0) + dc;
                    if rr < 0
                        || cc < 0
                        || rr >= i64::try_from(rows).unwrap_or(0)
                        || cc >= i64::try_from(cols).unwrap_or(0)
                    {
                        continue;
                    }
                    let n_idx =
                        usize::try_from(rr).unwrap_or(0) * cols + usize::try_from(cc).unwrap_or(0);
                    neighborhood += f64::from(a.cells[n_idx]);
                    count += 1.0;
                }
            }
            if count > 0.0 && neighborhood / count >= config.invented_floor * 2.0 {
                continue;
            }
            let col_letter = char::from(b'A'.saturating_add(u8::try_from(c).unwrap_or(25)));
            cells.push(InventedInkCell {
                col: c,
                row: r,
                label: format!("{col_letter}{r}"),
                comp: round_fixed(ai, 1),
                build: round_fixed(bi, 1),
            });
        }
    }

    let fraction = cells.len() as f64 / (cols * rows) as f64;
    Ok(InventedInkReport { cells, fraction })
}

/// Detect sides where the comp ink box keeps a margin but the build ink box is flush.
#[must_use]
pub fn plate_clip_check(
    comp: &RgbaImage,
    build: &RgbaImage,
    config: &HeroCheckConfig,
) -> Vec<ClippedSide> {
    let (Some(cb), Some(bb)) = (
        ink_box(comp, config.ink_luma_threshold),
        ink_box(build, config.ink_luma_threshold),
    ) else {
        return Vec::new();
    };

    let comp_left = cb.x;
    let comp_top = cb.y;
    let comp_right = comp.width.saturating_sub(cb.x.saturating_add(cb.width));
    let comp_bottom = comp.height.saturating_sub(cb.y.saturating_add(cb.height));

    let build_left = bb.x;
    let build_top = bb.y;
    let build_right = build.width.saturating_sub(bb.x.saturating_add(bb.width));
    let build_bottom = build.height.saturating_sub(bb.y.saturating_add(bb.height));

    let mut clipped = Vec::new();
    if comp_left >= config.plate_clip_comp_margin && build_left <= config.plate_clip_build_flush {
        clipped.push(ClippedSide::Left);
    }
    if comp_top >= config.plate_clip_comp_margin && build_top <= config.plate_clip_build_flush {
        clipped.push(ClippedSide::Top);
    }
    if comp_right >= config.plate_clip_comp_margin && build_right <= config.plate_clip_build_flush {
        clipped.push(ClippedSide::Right);
    }
    if comp_bottom >= config.plate_clip_comp_margin && build_bottom <= config.plate_clip_build_flush
    {
        clipped.push(ClippedSide::Bottom);
    }
    clipped
}

/// Run all hero sub-checks on an aligned `(comp, build)` image pair.
///
/// # Errors
/// Returns [`ImageError`] when either image fails validation or exceeds `config.limits`.
pub fn evaluate_hero_checks(
    comp: &RgbaImage,
    build: &RgbaImage,
    config: &HeroCheckConfig,
) -> Result<HeroCheckReport, ImageError> {
    comp.validate(&config.limits)?;
    build.validate(&config.limits)?;

    let comp_ink_box = ink_box(comp, config.ink_luma_threshold);
    let build_ink_box = ink_box(build, config.ink_luma_threshold);
    let comp_ink_color = ink_color(comp, config.ink_color_delta_e);
    let build_ink_color = ink_color(build, config.ink_color_delta_e);
    let chrome_strip = chrome_strip_check(comp, build, config);
    let invented = invented_ink(comp, build, config)?;
    let clipped_sides = plate_clip_check(comp, build, config);

    let mut findings = chrome_strip.findings.clone();

    let spike_count = invented
        .cells
        .iter()
        .filter(|cell| cell.build >= config.invented_spike_level)
        .count();
    if invented.fraction >= config.invented_fraction_bar
        || spike_count >= config.invented_spike_count
    {
        findings.push(format!(
            "invented ink detected on {:.1}% of cells ({} cells, {} high spikes)",
            invented.fraction * 100.0,
            invented.cells.len(),
            spike_count
        ));
    }

    if !clipped_sides.is_empty() {
        findings.push(format!(
            "plate clipping detected on sides: {clipped_sides:?}"
        ));
    }

    let status = if findings.is_empty() {
        Status::Pass
    } else {
        Status::Fail
    };

    Ok(HeroCheckReport {
        status,
        comp_ink_box,
        build_ink_box,
        comp_ink_color,
        build_ink_color,
        chrome_strip,
        invented_ink: invented,
        clipped_sides,
        findings,
    })
}

/// Configurable parameters for [`detect_reused_comp_crop`].
///
/// Defaults match the specification constants (`0.995` correlation, `7.0` root
/// mean square error, `324.0` channel variance floor, and `3%` aspect delta).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct SourcePixelCheckConfig {
    /// Minimum width and height in pixels required for copy detection.
    pub min_dimension: u32,
    /// Maximum relative aspect-ratio difference for direct registration.
    pub max_aspect_delta: f64,
    /// Working grid width for sub-pixel registration.
    pub work_width: u32,
    /// Minimum clamped working height.
    pub min_work_height: u32,
    /// Maximum clamped working height.
    pub max_work_height: u32,
    /// Minimum per-channel variance (`18^2 = 324.0`) to avoid flat-field false positives.
    pub min_variance: f64,
    /// Minimum normalized correlation required to flag a copy.
    pub min_correlation: f64,
    /// Maximum root mean square per-channel error (out of 255) to flag a copy.
    pub max_rms_error: f64,
    /// Fractional shift steps per pixel in `[-steps..=steps]`.
    pub shift_steps: i32,
    /// Whether to search for `plate` as a sub-crop inside a larger `comp`.
    pub enable_sliding_patch_search: bool,
    /// Raster dimension and pixel caps.
    pub limits: ImageLimits,
}

impl Default for SourcePixelCheckConfig {
    fn default() -> Self {
        Self {
            min_dimension: 16,
            max_aspect_delta: 0.03,
            work_width: 32,
            min_work_height: 16,
            max_work_height: 64,
            min_variance: 324.0,
            min_correlation: 0.995,
            max_rms_error: 7.0,
            shift_steps: 8,
            enable_sliding_patch_search: true,
            limits: ImageLimits::default(),
        }
    }
}

/// Detailed outcome of [`detect_reused_comp_crop`].
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct SourcePixelMatchReport {
    /// `true` when `plate` matches `comp` (or a sub-crop of `comp`) as a reused crop.
    pub is_reused_crop: bool,
    /// Normalized comparison grid width (0 when pre-checks skipped evaluation).
    pub working_width: u32,
    /// Normalized comparison grid height (0 when pre-checks skipped evaluation).
    pub working_height: u32,
    /// Best sub-pixel x shift in working pixels, when evaluated.
    pub best_shift_x: Option<f64>,
    /// Best sub-pixel y shift in working pixels, when evaluated.
    pub best_shift_y: Option<f64>,
    /// Best normalized RGB correlation across shifts passing the variance floor.
    pub correlation: Option<f64>,
    /// Root mean square RGB error at the best shift.
    pub rms_error: Option<f64>,
    /// Matched region in `comp` coordinates when sliding patch search found a crop.
    pub matched_region: Option<PixelRect>,
    /// Diagnostic explanation of the decision.
    pub note: Option<String>,
}

/// Detect whether `plate` is a resampled or translated copy of `comp` (or a crop of `comp`).
///
/// # Errors
/// Returns [`ImageError`] when either image fails validation or exceeds `config.limits`.
pub fn detect_reused_comp_crop(
    comp: &RgbaImage,
    plate: &RgbaImage,
    config: &SourcePixelCheckConfig,
) -> Result<SourcePixelMatchReport, ImageError> {
    comp.validate(&config.limits)?;
    plate.validate(&config.limits)?;

    if comp.width < config.min_dimension
        || comp.height < config.min_dimension
        || plate.width < config.min_dimension
        || plate.height < config.min_dimension
    {
        return Ok(SourcePixelMatchReport {
            is_reused_crop: false,
            working_width: 0,
            working_height: 0,
            best_shift_x: None,
            best_shift_y: None,
            correlation: None,
            rms_error: None,
            matched_region: None,
            note: Some("image smaller than minimum source-pixel dimension".into()),
        });
    }

    let comp_ratio = f64::from(comp.width) / f64::from(comp.height);
    let plate_ratio = f64::from(plate.width) / f64::from(plate.height);
    let aspect_matches = (comp_ratio / plate_ratio - 1.0).abs() <= config.max_aspect_delta;

    if aspect_matches {
        let direct = evaluate_direct_copy(comp, plate, config)?;
        if direct.is_reused_crop || !config.enable_sliding_patch_search {
            return Ok(direct);
        }
        if comp.width <= plate.width && comp.height <= plate.height {
            return Ok(direct);
        }
    }

    if config.enable_sliding_patch_search
        && comp.width >= plate.width
        && comp.height >= plate.height
        && (comp.width > plate.width || comp.height > plate.height)
    {
        if let Some(candidate_rect) = find_best_patch_rect(comp, plate, config)? {
            let sub_crop = crop(
                comp,
                i64::from(candidate_rect.x),
                i64::from(candidate_rect.y),
                candidate_rect.width,
                candidate_rect.height,
                &config.limits,
            )?;
            let mut verified = evaluate_direct_copy(&sub_crop, plate, config)?;
            verified.matched_region = Some(candidate_rect);
            if verified.is_reused_crop {
                verified.note = Some(format!(
                    "plate matches comp sub-crop at ({}, {}, {}x{})",
                    candidate_rect.x, candidate_rect.y, candidate_rect.width, candidate_rect.height
                ));
            }
            return Ok(verified);
        }
    }

    Ok(SourcePixelMatchReport {
        is_reused_crop: false,
        working_width: 0,
        working_height: 0,
        best_shift_x: None,
        best_shift_y: None,
        correlation: None,
        rms_error: None,
        matched_region: None,
        note: Some("aspect ratio differs beyond tolerance and no sub-crop matched".into()),
    })
}

fn reduce_for_source_pixels(
    img: &RgbaImage,
    w: u32,
    h: u32,
    limits: &ImageLimits,
) -> Result<RgbaImage, ImageError> {
    if img.width >= w && img.height >= h {
        resize_area_average(img, w, h, limits)
    } else {
        resize_bilinear(img, w, h, limits)
    }
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    reason = "Weighted 3x3 smoothing averages valid u8 channels within bounded working grid"
)]
fn smooth_3x3(img: &RgbaImage) -> RgbaImage {
    let w = img.width as usize;
    let h = img.height as usize;
    let mut out = img.clone();
    let weights = [1.0_f64, 2.0, 1.0];

    for y in 0..h {
        for x in 0..w {
            let mut acc = [0.0_f64; 3];
            for (ky, &wy) in weights.iter().enumerate() {
                let sy = (y as isize + ky as isize - 1).clamp(0, h as isize - 1) as usize;
                for (kx, &wx) in weights.iter().enumerate() {
                    let sx = (x as isize + kx as isize - 1).clamp(0, w as isize - 1) as usize;
                    let weight = wx * wy;
                    let src_idx = (sy * w + sx) * 4;
                    acc[0] += f64::from(img.pixels[src_idx]) * weight;
                    acc[1] += f64::from(img.pixels[src_idx + 1]) * weight;
                    acc[2] += f64::from(img.pixels[src_idx + 2]) * weight;
                }
            }
            let dst_idx = (y * w + x) * 4;
            out.pixels[dst_idx] = (acc[0] / 16.0).round().clamp(0.0, 255.0) as u8;
            out.pixels[dst_idx + 1] = (acc[1] / 16.0).round().clamp(0.0, 255.0) as u8;
            out.pixels[dst_idx + 2] = (acc[2] / 16.0).round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::many_single_char_names,
    reason = "Working height, bilinear sample coordinates, and RGB accumulators are bounded"
)]
fn evaluate_direct_copy(
    reference: &RgbaImage,
    candidate: &RgbaImage,
    config: &SourcePixelCheckConfig,
) -> Result<SourcePixelMatchReport, ImageError> {
    let ratio = f64::from(reference.width) / f64::from(reference.height);
    let w = config.work_width.max(8);
    let h = (js_round(f64::from(w) / ratio) as u32).clamp(
        config.min_work_height.max(8),
        config.max_work_height.max(16),
    );

    let a = smooth_3x3(&reduce_for_source_pixels(reference, w, h, &config.limits)?);
    let b = smooth_3x3(&reduce_for_source_pixels(candidate, w, h, &config.limits)?);
    let w_usize = w as usize;
    let h_usize = h as usize;

    let sample_b = |x: f64, y: f64, c: usize| -> f64 {
        let ix = (x.floor() as usize).min(w_usize - 2);
        let iy = (y.floor() as usize).min(h_usize - 2);
        let fx = x - ix as f64;
        let fy = y - iy as f64;
        let at = |xx: usize, yy: usize| f64::from(b.pixels[(yy * w_usize + xx) * 4 + c]);
        at(ix, iy) * (1.0 - fx) * (1.0 - fy)
            + at(ix + 1, iy) * fx * (1.0 - fy)
            + at(ix, iy + 1) * (1.0 - fx) * fy
            + at(ix + 1, iy + 1) * fx * fy
    };

    let steps = config.shift_steps.max(1);
    let mut best_corr = f64::NEG_INFINITY;
    let mut best_rms = f64::INFINITY;
    let mut best_shift: Option<(f64, f64)> = None;

    for sy in -steps..=steps {
        for sx in -steps..=steps {
            let dx = f64::from(sx) / f64::from(steps);
            let dy = f64::from(sy) / f64::from(steps);
            let (mut n, mut sa, mut sb, mut aa, mut bb, mut ab, mut err) =
                (0.0_f64, [0.0; 3], [0.0; 3], 0.0, 0.0, 0.0, 0.0);

            for y in 2..h_usize - 2 {
                for x in 2..w_usize - 2 {
                    for c in 0..3 {
                        let av = f64::from(a.pixels[(y * w_usize + x) * 4 + c]);
                        let bv = sample_b(x as f64 + dx, y as f64 + dy, c);
                        n += 1.0;
                        sa[c] += av;
                        sb[c] += bv;
                        aa += av * av;
                        bb += bv * bv;
                        ab += av * bv;
                        err += (av - bv) * (av - bv);
                    }
                }
            }

            let pixels = n / 3.0;
            if pixels <= 0.0 {
                continue;
            }
            let va = aa - sa.iter().map(|&v| v * v / pixels).sum::<f64>();
            let vb = bb - sb.iter().map(|&v| v * v / pixels).sum::<f64>();
            if va / n < config.min_variance || vb / n < config.min_variance {
                continue;
            }
            let cov = ab - (0..3).map(|c| sa[c] * sb[c] / pixels).sum::<f64>();
            let corr = cov / (va * vb).sqrt();
            let rms = (err / n).sqrt();

            if corr > best_corr {
                best_corr = corr;
                best_rms = rms;
                best_shift = Some((dx, dy));
            }
            if corr >= config.min_correlation && rms <= config.max_rms_error {
                return Ok(SourcePixelMatchReport {
                    is_reused_crop: true,
                    working_width: w,
                    working_height: h,
                    best_shift_x: Some(dx),
                    best_shift_y: Some(dy),
                    correlation: Some(round_fixed(corr, 6)),
                    rms_error: Some(round_fixed(rms, 4)),
                    matched_region: None,
                    note: Some("registered RGB pixels match as a transformed copy".into()),
                });
            }
        }
    }

    Ok(SourcePixelMatchReport {
        is_reused_crop: false,
        working_width: w,
        working_height: h,
        best_shift_x: best_shift.map(|(dx, _)| dx),
        best_shift_y: best_shift.map(|(_, dy)| dy),
        correlation: best_shift.map(|_| round_fixed(best_corr, 6)),
        rms_error: best_shift.map(|_| round_fixed(best_rms, 4)),
        matched_region: None,
        note: if best_shift.is_none() {
            Some("skipped low-variance flat field below variance floor".into())
        } else {
            Some("registered pixels differ beyond copy thresholds".into())
        },
    })
}

/// Coarse-to-fine normalized cross-correlation search locating `plate` inside a larger `comp`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    clippy::similar_names,
    reason = "Coarse-to-fine patch search operates on bounded integer coordinates"
)]
fn find_best_patch_rect(
    comp: &RgbaImage,
    plate: &RgbaImage,
    config: &SourcePixelCheckConfig,
) -> Result<Option<PixelRect>, ImageError> {
    let scale = (f64::from(comp.width.max(comp.height)) / 64.0).max(1.0);
    let cw = ((f64::from(comp.width) / scale).round() as u32).max(8);
    let ch = ((f64::from(comp.height) / scale).round() as u32).max(8);
    let pw = ((f64::from(plate.width) / scale).round() as u32)
        .max(4)
        .min(cw);
    let ph = ((f64::from(plate.height) / scale).round() as u32)
        .max(4)
        .min(ch);

    let comp_small = to_gray(&reduce_for_source_pixels(comp, cw, ch, &config.limits)?);
    let plate_small = to_gray(&reduce_for_source_pixels(plate, pw, ph, &config.limits)?);

    let p_len = plate_small.data.len() as f64;
    if p_len == 0.0 {
        return Ok(None);
    }
    let p_mean = plate_small.data.iter().map(|&v| f64::from(v)).sum::<f64>() / p_len;
    let p_var = plate_small
        .data
        .iter()
        .map(|&v| (f64::from(v) - p_mean).powi(2))
        .sum::<f64>();
    if p_var < 1e-6 {
        return Ok(None);
    }

    let cw_u = cw as usize;
    let pw_u = pw as usize;
    let ph_u = ph as usize;
    let mut best_ncc = f64::NEG_INFINITY;
    let mut best_xy = (0_u32, 0_u32);

    for oy in 0..=(ch - ph) as usize {
        for ox in 0..=(cw - pw) as usize {
            let mut sum = 0.0_f64;
            for py in 0..ph_u {
                let c_row = (oy + py) * cw_u + ox;
                for px in 0..pw_u {
                    sum += f64::from(comp_small.data[c_row + px]);
                }
            }
            let c_mean = sum / p_len;
            let mut cov = 0.0_f64;
            let mut c_var = 0.0_f64;
            for py in 0..ph_u {
                let c_row = (oy + py) * cw_u + ox;
                let p_row = py * pw_u;
                for px in 0..pw_u {
                    let dc = f64::from(comp_small.data[c_row + px]) - c_mean;
                    let dp = f64::from(plate_small.data[p_row + px]) - p_mean;
                    cov += dc * dp;
                    c_var += dc * dc;
                }
            }
            if c_var < 1e-6 {
                continue;
            }
            let ncc = cov / (c_var * p_var).sqrt();
            if ncc > best_ncc {
                best_ncc = ncc;
                best_xy = (ox as u32, oy as u32);
            }
        }
    }

    if !best_ncc.is_finite() {
        return Ok(None);
    }

    let max_x = comp.width.saturating_sub(plate.width);
    let max_y = comp.height.saturating_sub(plate.height);
    let coarse_x = ((f64::from(best_xy.0) * scale).round() as u32).min(max_x);
    let coarse_y = ((f64::from(best_xy.1) * scale).round() as u32).min(max_y);

    // Refine the coarse location over a small full-resolution window using SAD.
    let radius = (scale.ceil() as u32).clamp(1, 6);
    let x_start = coarse_x.saturating_sub(radius);
    let x_end = coarse_x.saturating_add(radius).min(max_x);
    let y_start = coarse_y.saturating_sub(radius);
    let y_end = coarse_y.saturating_add(radius).min(max_y);

    let step_x = (plate.width / 64).max(1) as usize;
    let step_y = (plate.height / 64).max(1) as usize;
    let comp_w = comp.width as usize;
    let plate_w = plate.width as usize;
    let plate_h = plate.height as usize;

    let mut best_sad = u64::MAX;
    let mut refined = (coarse_x, coarse_y);
    for ry in y_start..=y_end {
        for rx in x_start..=x_end {
            let mut sad = 0_u64;
            let mut py = 0;
            while py < plate_h {
                let c_row = (ry as usize + py) * comp_w + rx as usize;
                let p_row = py * plate_w;
                let mut px = 0;
                while px < plate_w {
                    let ci = (c_row + px) * 4;
                    let pi = (p_row + px) * 4;
                    sad += u64::from(comp.pixels[ci].abs_diff(plate.pixels[pi]))
                        + u64::from(comp.pixels[ci + 1].abs_diff(plate.pixels[pi + 1]))
                        + u64::from(comp.pixels[ci + 2].abs_diff(plate.pixels[pi + 2]));
                    px += step_x;
                }
                py += step_y;
            }
            if sad < best_sad {
                best_sad = sad;
                refined = (rx, ry);
            }
        }
    }

    Ok(Some(PixelRect {
        x: refined.0,
        y: refined.1,
        width: plate.width,
        height: plate.height,
    }))
}
