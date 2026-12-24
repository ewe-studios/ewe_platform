//! Compare rendered screenshots against golden reference images across platforms.

use std::{fs, path::Path};

use derive_more::{Display, Error};
use image::{GenericImage as _, ImageFormat, Rgba, RgbaImage};

const SIDE_BY_SIDE_DIVIDER_WIDTH: u32 = 2;
const SIDE_BY_SIDE_BACKGROUND: Rgba<u8> = Rgba([24, 24, 27, 255]);
const SIDE_BY_SIDE_DIVIDER_COLOR: Rgba<u8> = Rgba([113, 113, 122, 255]);

/// Error returned when reading, cropping, comparing, or writing screenshot images fails.
#[derive(Clone, Debug, Display, Eq, Error, PartialEq)]
#[display("{detail}")]
pub struct VisualCompareError {
    /// Human-readable reason for the image comparison failure.
    pub detail: String,
}

impl VisualCompareError {
    fn new(detail: impl Into<String>) -> Self {
        Self {
            detail: detail.into(),
        }
    }
}

/// Device-pixel rectangle used to crop a screenshot before visual comparison.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VisualCropRect {
    /// Left pixel coordinate.
    pub x: u32,
    /// Top pixel coordinate.
    pub y: u32,
    /// Crop width in pixels.
    pub width: u32,
    /// Crop height in pixels.
    pub height: u32,
}

impl VisualCropRect {
    /// Create a crop rectangle in device pixels.
    #[must_use]
    pub const fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Convert logical viewport coordinates into a non-empty device-pixel crop rectangle.
    #[must_use]
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Coordinates and scale factor are clamped to non-negative values"
    )]
    pub fn from_logical(x: f64, y: f64, width: f64, height: f64, scale_factor: f32) -> Option<Self> {
        let scale = f64::from(scale_factor.max(1.0));
        let px_x = (x.max(0.0) * scale).round() as u32;
        let px_y = (y.max(0.0) * scale).round() as u32;
        let px_w = (width.max(0.0) * scale).round() as u32;
        let px_h = (height.max(0.0) * scale).round() as u32;
        (px_w > 0 && px_h > 0).then_some(Self {
            x: px_x,
            y: px_y,
            width: px_w,
            height: px_h,
        })
    }
}

/// Pixel diagnostics comparing a rendered screenshot against a golden reference image.
#[derive(Clone, Copy, Debug)]
pub struct VisualComparison {
    /// Width of the reference image (after optional cropping) in pixels.
    pub reference_width: u32,
    /// Height of the reference image (after optional cropping) in pixels.
    pub reference_height: u32,
    /// Width of the actual screenshot (after optional cropping) in pixels.
    pub actual_width: u32,
    /// Height of the actual screenshot (after optional cropping) in pixels.
    pub actual_height: u32,
    /// Width of the overlapping compared region in pixels.
    pub compared_width: u32,
    /// Height of the overlapping compared region in pixels.
    pub compared_height: u32,
    /// True when the actual screenshot contains more than one pixel color.
    pub non_blank: bool,
    /// Luminance Structural Similarity Index (SSIM) in `[-1.0, 1.0]`.
    pub ssim: f64,
    /// Mean perceptual color difference (CIE76 Delta-E) in `[0.0, ~100.0+]`.
    pub mean_delta_e: f64,
    /// Mean absolute per-channel Red Green Blue (RGB) difference in `[0.0, 255.0]`.
    pub mean_rgb_diff: f64,
    /// Percentage of pixels in `[0.0, 100.0]` whose max RGB channel delta exceeds tolerance.
    pub differing_pixel_percent: f64,
}

/// Compare an actual screenshot against a golden reference image and return pixel diagnostics.
///
/// # Errors
/// Returns an error if either image cannot be opened or decoded.
pub fn compare_png_with_reference(
    reference_path: &Path,
    actual_path: &Path,
) -> Result<VisualComparison, VisualCompareError> {
    compare_png_regions(reference_path, None, actual_path, None)
}

/// Compare optionally cropped regions of a golden reference and an actual screenshot.
///
/// # Errors
/// Returns an error if either image cannot be opened, decoded, or cropped to a non-empty region.
pub fn compare_png_regions(
    reference_path: &Path,
    reference_crop: Option<VisualCropRect>,
    actual_path: &Path,
    actual_crop: Option<VisualCropRect>,
) -> Result<VisualComparison, VisualCompareError> {
    let reference = load_and_crop(reference_path, reference_crop, "reference")?;
    let actual = load_and_crop(actual_path, actual_crop, "actual")?;
    Ok(compute_visual_comparison(&reference, &actual))
}

/// Write a 3-panel comparison (`Reference | Actual | Diff Heatmap`) and return pixel metrics.
///
/// # Errors
/// Returns an error if reading either image, cropping, or writing the output PNG fails.
pub fn save_comparison_triptych_png(
    reference_path: &Path,
    reference_crop: Option<VisualCropRect>,
    actual_path: &Path,
    actual_crop: Option<VisualCropRect>,
    output_path: &Path,
) -> Result<VisualComparison, VisualCompareError> {
    let reference = load_and_crop(reference_path, reference_crop, "reference")?;
    let actual = load_and_crop(actual_path, actual_crop, "actual")?;
    let report = compute_visual_comparison(&reference, &actual);

    let ref_w = reference.width();
    let ref_h = reference.height();
    let aligned = align_to_width(&actual, ref_w);
    let aligned_h = aligned.height();
    let common_h = ref_h.min(aligned_h);
    let diff = build_diff_heatmap(&reference, &aligned, ref_w, common_h);

    let total_width = ref_w
        .checked_mul(3)
        .and_then(|width| width.checked_add(SIDE_BY_SIDE_DIVIDER_WIDTH * 2))
        .ok_or_else(|| VisualCompareError::new("Combined triptych PNG width overflows u32"))?;
    let total_height = ref_h.max(aligned_h);

    let mut canvas = RgbaImage::from_pixel(total_width, total_height, SIDE_BY_SIDE_BACKGROUND);
    canvas
        .copy_from(&reference, 0, 0)
        .map_err(|error| VisualCompareError::new(format!("Cannot copy reference panel: {error}")))?;
    draw_vertical_divider(&mut canvas, ref_w, total_height);

    let actual_x = ref_w + SIDE_BY_SIDE_DIVIDER_WIDTH;
    canvas
        .copy_from(&aligned, actual_x, 0)
        .map_err(|error| VisualCompareError::new(format!("Cannot copy actual panel: {error}")))?;
    draw_vertical_divider(&mut canvas, actual_x + ref_w, total_height);

    let diff_x = actual_x + ref_w + SIDE_BY_SIDE_DIVIDER_WIDTH;
    canvas.copy_from(&diff, diff_x, 0).map_err(|error| {
        VisualCompareError::new(format!("Cannot copy diff heatmap panel: {error}"))
    })?;

    save_rgba_png(&canvas, output_path)?;
    Ok(report)
}

/// Place a reference image on the left and an actual image on the right with a thin divider.
///
/// # Errors
/// Returns an error if reading either input image or writing `output_path` fails.
pub fn save_side_by_side_png(
    reference_path: &Path,
    actual_path: &Path,
    output_path: &Path,
) -> Result<(), VisualCompareError> {
    let reference = load_and_crop(reference_path, None, "reference")?;
    let actual = load_and_crop(actual_path, None, "actual")?;

    let total_width = reference
        .width()
        .checked_add(SIDE_BY_SIDE_DIVIDER_WIDTH)
        .and_then(|width| width.checked_add(actual.width()))
        .ok_or_else(|| VisualCompareError::new("Combined PNG width overflows u32"))?;
    let total_height = reference.height().max(actual.height());

    let mut canvas = RgbaImage::from_pixel(total_width, total_height, SIDE_BY_SIDE_BACKGROUND);
    canvas
        .copy_from(&reference, 0, 0)
        .map_err(|error| VisualCompareError::new(format!("Cannot copy reference image: {error}")))?;
    let divider_x = reference.width();
    draw_vertical_divider(&mut canvas, divider_x, total_height);

    let actual_x = divider_x + SIDE_BY_SIDE_DIVIDER_WIDTH;
    canvas
        .copy_from(&actual, actual_x, 0)
        .map_err(|error| VisualCompareError::new(format!("Cannot copy actual image: {error}")))?;

    save_rgba_png(&canvas, output_path)
}

/// Arrange sequential motion frames horizontally with thin dividers into a single PNG strip.
///
/// # Errors
/// Returns an error if `frame_paths` is empty or any frame cannot be read or encoded.
pub fn save_motion_strip_png(
    frame_paths: &[&Path],
    output_path: &Path,
) -> Result<(), VisualCompareError> {
    save_motion_strip_with_reference_png(None, None, frame_paths, None, output_path)
}

/// Arrange an optional reference image followed by sequential motion frames into a PNG strip.
///
/// When `reference_path` is provided, the reference image is placed first and every motion frame
/// is scaled to match the reference width so frame transitions align cleanly.
///
/// # Errors
/// Returns an error if `frame_paths` is empty or any image cannot be read, cropped, or encoded.
pub fn save_motion_strip_with_reference_png(
    reference_path: Option<&Path>,
    reference_crop: Option<VisualCropRect>,
    frame_paths: &[&Path],
    frame_crop: Option<VisualCropRect>,
    output_path: &Path,
) -> Result<(), VisualCompareError> {
    if frame_paths.is_empty() {
        return Err(VisualCompareError::new(
            "Cannot build a motion strip from zero frames",
        ));
    }

    let mut panels = Vec::with_capacity(frame_paths.len() + usize::from(reference_path.is_some()));
    let target_width = if let Some(ref_path) = reference_path {
        let reference = load_and_crop(ref_path, reference_crop, "reference")?;
        let width = reference.width();
        panels.push(reference);
        Some(width)
    } else {
        None
    };

    for path in frame_paths {
        let frame = load_and_crop(path, frame_crop, "motion frame")?;
        panels.push(match target_width {
            Some(width) => align_to_width(&frame, width),
            None => frame,
        });
    }

    #[allow(
        clippy::cast_possible_truncation,
        reason = "Panel count in motion strips is bounded by test configurations"
    )]
    let divider_count = (panels.len().saturating_sub(1)) as u32;
    let total_width = panels
        .iter()
        .try_fold(0_u32, |acc, panel| acc.checked_add(panel.width()))
        .and_then(|sum| sum.checked_add(divider_count * SIDE_BY_SIDE_DIVIDER_WIDTH))
        .ok_or_else(|| VisualCompareError::new("Motion strip width overflows u32"))?;
    let total_height = panels.iter().map(RgbaImage::height).max().unwrap_or(0);

    let mut canvas = RgbaImage::from_pixel(total_width, total_height, SIDE_BY_SIDE_BACKGROUND);
    let mut cursor_x = 0_u32;
    for (index, panel) in panels.iter().enumerate() {
        canvas
            .copy_from(panel, cursor_x, 0)
            .map_err(|error| VisualCompareError::new(format!("Cannot copy motion panel: {error}")))?;
        cursor_x += panel.width();
        if index + 1 < panels.len() {
            draw_vertical_divider(&mut canvas, cursor_x, total_height);
            cursor_x += SIDE_BY_SIDE_DIVIDER_WIDTH;
        }
    }
    save_rgba_png(&canvas, output_path)
}

/// Encode an in-memory RGBA buffer as a PNG file, creating parent directories if needed.
///
/// # Errors
/// Returns an error if creating parent directories or saving the PNG fails.
pub(crate) fn save_rgba_png(image: &RgbaImage, path: &Path) -> Result<(), VisualCompareError> {
    if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|error| {
            VisualCompareError::new(format!(
                "Cannot create screenshot directory {}: {error}",
                parent.display()
            ))
        })?;
    }
    image.save_with_format(path, ImageFormat::Png).map_err(|error| {
        VisualCompareError::new(format!("Cannot save PNG {}: {error}", path.display()))
    })
}

fn load_and_crop(
    path: &Path,
    crop: Option<VisualCropRect>,
    label: &str,
) -> Result<RgbaImage, VisualCompareError> {
    let image = image::open(path)
        .map_err(|error| {
            VisualCompareError::new(format!(
                "Cannot open {label} image {}: {error}",
                path.display()
            ))
        })?
        .to_rgba8();
    let Some(rect) = crop else {
        return Ok(image);
    };
    let max_w = image.width();
    let max_h = image.height();
    let x = rect.x.min(max_w.saturating_sub(1));
    let y = rect.y.min(max_h.saturating_sub(1));
    let w = rect.width.min(max_w.saturating_sub(x));
    let h = rect.height.min(max_h.saturating_sub(y));
    if w == 0 || h == 0 {
        return Err(VisualCompareError::new(format!(
            "Crop rectangle for {label} {} is empty ({w}x{h})",
            path.display()
        )));
    }
    Ok(image::imageops::crop_imm(&image, x, y, w, h).to_image())
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Positive non-zero dimensions scale cleanly to target width"
)]
fn align_to_width(image: &RgbaImage, target_width: u32) -> RgbaImage {
    if image.width() == target_width {
        return image.clone();
    }
    let scaled_h = (f64::from(image.height()) * f64::from(target_width)
        / f64::from(image.width().max(1)))
    .round()
    .max(1.0) as u32;
    image::imageops::resize(
        image,
        target_width,
        scaled_h,
        image::imageops::FilterType::Triangle,
    )
}

fn draw_vertical_divider(canvas: &mut RgbaImage, x: u32, height: u32) {
    for y in 0..height {
        for offset in 0..SIDE_BY_SIDE_DIVIDER_WIDTH {
            if x + offset < canvas.width() {
                canvas.put_pixel(x + offset, y, SIDE_BY_SIDE_DIVIDER_COLOR);
            }
        }
    }
}

fn compute_visual_comparison(reference: &RgbaImage, actual: &RgbaImage) -> VisualComparison {
    let non_blank = actual
        .pixels()
        .next()
        .is_some_and(|first| actual.pixels().any(|pixel| pixel != first));

    let ref_w = reference.width();
    let ref_h = reference.height();
    let act_w = actual.width();
    let act_h = actual.height();

    let aligned = align_to_width(actual, ref_w);
    let common_w = ref_w;
    let common_h = ref_h.min(aligned.height());

    let mut total_channel_diff: u64 = 0;
    let mut total_delta_e: f64 = 0.0;
    let mut differing_pixels: u64 = 0;
    let pixel_count = u64::from(common_w) * u64::from(common_h);

    for y in 0..common_h {
        for x in 0..common_w {
            let ref_px = reference.get_pixel(x, y).0;
            let act_px = aligned.get_pixel(x, y).0;
            let mut max_delta = 0_u8;
            for channel in 0..3 {
                let delta = ref_px[channel].abs_diff(act_px[channel]);
                total_channel_diff += u64::from(delta);
                max_delta = max_delta.max(delta);
            }
            if max_delta > 12 {
                differing_pixels += 1;
            }
            total_delta_e += rgb_delta_e(ref_px, act_px);
        }
    }

    let (mean_rgb_diff, mean_delta_e, differing_pixel_percent) = if pixel_count == 0 {
        (0.0, 0.0, 0.0)
    } else {
        #[allow(
            clippy::cast_precision_loss,
            reason = "Diagnostic pixel counts fit within 53-bit f64 mantissa"
        )]
        let count_f = pixel_count as f64;
        #[allow(
            clippy::cast_precision_loss,
            reason = "Diagnostic channel sums fit within 53-bit f64 mantissa"
        )]
        let mean_rgb = total_channel_diff as f64 / (count_f * 3.0);
        #[allow(
            clippy::cast_precision_loss,
            reason = "Diagnostic pixel counts fit within 53-bit f64 mantissa"
        )]
        let diff_pct = differing_pixels as f64 * 100.0 / count_f;
        (mean_rgb, total_delta_e / count_f, diff_pct)
    };

    let ssim = compute_luminance_ssim(reference, &aligned, common_w, common_h);

    VisualComparison {
        reference_width: ref_w,
        reference_height: ref_h,
        actual_width: act_w,
        actual_height: act_h,
        compared_width: common_w,
        compared_height: common_h,
        non_blank,
        ssim,
        mean_delta_e,
        mean_rgb_diff,
        differing_pixel_percent,
    }
}

fn build_diff_heatmap(
    reference: &RgbaImage,
    aligned_actual: &RgbaImage,
    width: u32,
    height: u32,
) -> RgbaImage {
    let mut diff = RgbaImage::new(width, height);
    for y in 0..height {
        for x in 0..width {
            let ref_px = reference.get_pixel(x, y).0;
            let act_px = aligned_actual.get_pixel(x, y).0;
            let delta_e = rgb_delta_e(ref_px, act_px);
            let out = if delta_e <= 2.5 {
                let lum = 0.299 * f64::from(ref_px[0])
                    + 0.587 * f64::from(ref_px[1])
                    + 0.114 * f64::from(ref_px[2]);
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let v = (lum * 0.35).clamp(0.0, 255.0) as u8;
                Rgba([v, v, v, 255])
            } else if delta_e <= 15.0 {
                let t = ((delta_e - 2.5) / 12.5).clamp(0.0, 1.0);
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let g = (220.0 - 90.0 * t) as u8;
                Rgba([250, g, 24, 255])
            } else {
                let t = ((delta_e - 15.0) / 35.0).clamp(0.0, 1.0);
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let b = (40.0 + 100.0 * t) as u8;
                Rgba([239, 48, b, 255])
            };
            diff.put_pixel(x, y, out);
        }
    }
    diff
}

fn compute_luminance_ssim(
    reference: &RgbaImage,
    actual: &RgbaImage,
    width: u32,
    height: u32,
) -> f64 {
    if width < 8 || height < 8 {
        return 0.0;
    }
    let window = 8_u32;
    let step = 4_u32;
    let c1 = (0.01_f64 * 255.0).powi(2);
    let c2 = (0.03_f64 * 255.0).powi(2);
    let n = f64::from(window * window);

    let mut total_ssim = 0.0_f64;
    let mut windows = 0_u64;

    let mut y0 = 0;
    while y0 + window <= height {
        let mut x0 = 0;
        while x0 + window <= width {
            let mut ref_sum = 0.0_f64;
            let mut act_sum = 0.0_f64;
            let mut ref_sq_sum = 0.0_f64;
            let mut act_sq_sum = 0.0_f64;
            let mut cross_sum = 0.0_f64;

            for dy in 0..window {
                for dx in 0..window {
                    let ref_px = reference.get_pixel(x0 + dx, y0 + dy).0;
                    let act_px = actual.get_pixel(x0 + dx, y0 + dy).0;
                    let left_luma = 0.299 * f64::from(ref_px[0])
                        + 0.587 * f64::from(ref_px[1])
                        + 0.114 * f64::from(ref_px[2]);
                    let right_luma = 0.299 * f64::from(act_px[0])
                        + 0.587 * f64::from(act_px[1])
                        + 0.114 * f64::from(act_px[2]);
                    ref_sum += left_luma;
                    act_sum += right_luma;
                    ref_sq_sum += left_luma * left_luma;
                    act_sq_sum += right_luma * right_luma;
                    cross_sum += left_luma * right_luma;
                }
            }

            let mean_ref = ref_sum / n;
            let mean_act = act_sum / n;
            let var_ref = (ref_sq_sum / n - mean_ref * mean_ref).max(0.0);
            let var_act = (act_sq_sum / n - mean_act * mean_act).max(0.0);
            let cov = cross_sum / n - mean_ref * mean_act;

            let num = (2.0 * mean_ref * mean_act + c1) * (2.0 * cov + c2);
            let den = (mean_ref * mean_ref + mean_act * mean_act + c1) * (var_ref + var_act + c2);
            total_ssim += num / den;
            windows += 1;
            x0 += step;
        }
        y0 += step;
    }

    if windows == 0 {
        0.0
    } else {
        #[allow(
            clippy::cast_precision_loss,
            reason = "Window count fits within 53-bit f64 mantissa"
        )]
        let denom = windows as f64;
        total_ssim / denom
    }
}

fn rgb_delta_e(left: [u8; 4], right: [u8; 4]) -> f64 {
    let (l1, a1, b1) = srgb_to_lab(left[0], left[1], left[2]);
    let (l2, a2, b2) = srgb_to_lab(right[0], right[1], right[2]);
    let dl = l1 - l2;
    let da = a1 - a2;
    let db = b1 - b2;
    (dl * dl + da * da + db * db).sqrt()
}

fn srgb_to_lab(red: u8, green: u8, blue: u8) -> (f64, f64, f64) {
    fn linearize(channel: u8) -> f64 {
        let c = f64::from(channel) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    fn f_lab(t: f64) -> f64 {
        if t > 0.008_856 {
            t.cbrt()
        } else {
            7.787 * t + 16.0 / 116.0
        }
    }
    let rl = linearize(red);
    let gl = linearize(green);
    let bl = linearize(blue);

    let cie_x = (0.412_456_4 * rl + 0.357_576_1 * gl + 0.180_437_5 * bl) / 0.950_47;
    let cie_y = 0.212_672_9 * rl + 0.715_152_2 * gl + 0.072_175_0 * bl;
    let cie_z = (0.019_333_9 * rl + 0.119_192_0 * gl + 0.950_304_1 * bl) / 1.088_83;

    let fx = f_lab(cie_x);
    let fy = f_lab(cie_y);
    let fz = f_lab(cie_z);
    (116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz))
}
