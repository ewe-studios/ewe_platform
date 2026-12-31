//! Compare rendered screenshots against golden reference images across platforms.

mod acceptance;
mod android_ui;
mod mobile;
mod occlusion;
mod scroll_progress;

pub use acceptance::{
    assert_motion_matches, assert_still_matches, crop_png, is_owner_approved_refresh,
    should_keep_scans, should_update_references, validate_reference_update_policy,
    MotionVisualSpec, StillVisualSpec, VisualCaptureConfig, VisualCrop, VisualPlatform,
    VisualRenderMode, VisualThemeVariant, VisualThresholds, KEEP_SCANS_ENV, KEEP_STILLS_FLAG,
    OWNER_APPROVED_REFRESH_ENV, UPDATE_REFERENCES_ENV,
};
pub use android_ui::{
    encode_adb_input_text, parse_android_crash_summary, parse_android_dropbox,
    parse_android_exit_info, parse_pm_path_output, parse_sha256sum_output,
    parse_ui_automation_conflict_packages, validate_tap_bounds, AndroidBounds, AndroidCrashSummary,
    AndroidDropboxEntry, AndroidExitInfo, AndroidShellTransport, AndroidUiConfig, AndroidUiDriver,
    AndroidUiHierarchy, AndroidUiNode, SavedAnimationScales,
};
pub use mobile::{AndroidVisualDriver, IosVisualDriver};
pub use occlusion::{OcclusionHit, OcclusionIndex, OcclusionNodeInput, OcclusionRect};
pub use scroll_progress::{fnv1a_64, ScrollProgress, ScrollProgressConfig, ScrollProgressStatus};

use std::{fs, path::Path};

use derive_more::{Display, Error};
use foundation_inspect::images::{
    crop_clamped, delta_e, resize_auto, rgb_to_lab, ssim, to_gray, ImageLimits,
    RgbaImage as InspectRgba,
};
use image::{GenericImage as _, ImageDecoder as _, ImageFormat, ImageReader, Rgba, RgbaImage};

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
    pub fn from_logical(
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        scale_factor: f32,
    ) -> Option<Self> {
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

/// Exact per-pixel match statistics so small diffs never hide behind rounded percentages.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageMatchStats {
    /// Exact count of pixels whose maximum channel delta exceeded the tolerance.
    pub differing_pixels: u64,
    /// Total number of compared pixels (`width * height`).
    pub total_pixels: u64,
    /// Exact fraction of matching pixels in `[0.0, 1.0]` (`1.0` only when `differing_pixels == 0`).
    pub match_ratio: f64,
}

impl ImageMatchStats {
    /// Compute [`ImageMatchStats`] from exact differing and total pixel counts.
    #[must_use]
    pub fn from_counts(differing_pixels: u64, total_pixels: u64) -> Self {
        let clamped_diff = differing_pixels.min(total_pixels);
        let match_ratio = if total_pixels == 0 || clamped_diff == 0 {
            1.0
        } else {
            #[allow(
                clippy::cast_precision_loss,
                reason = "Image pixel counts fit cleanly within 53-bit f64 precision"
            )]
            let ratio = (total_pixels - clamped_diff) as f64 / total_pixels as f64;
            // Ensure a non-zero differing pixel count never rounds up to 1.0.
            if ratio >= 1.0 {
                f64::from_bits(1.0_f64.to_bits().saturating_sub(1))
            } else {
                ratio
            }
        };
        Self {
            differing_pixels: clamped_diff,
            total_pixels,
            match_ratio,
        }
    }

    /// Return `true` when zero compared pixels differed.
    #[must_use]
    pub const fn is_exact_match(self) -> bool {
        self.differing_pixels == 0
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
    /// Exact zero-tolerance differing pixel count, total pixel count, and match ratio.
    pub match_stats: ImageMatchStats,
}

/// Compute exact differing-pixel statistics between two in-memory RGBA images.
///
/// Pixels outside the overlapping region are counted as differing when dimensions mismatch.
#[must_use]
pub fn compute_image_match_stats(
    reference: &RgbaImage,
    actual: &RgbaImage,
    channel_tolerance: u8,
) -> ImageMatchStats {
    let common_w = reference.width().min(actual.width());
    let common_h = reference.height().min(actual.height());
    let max_w = reference.width().max(actual.width());
    let max_h = reference.height().max(actual.height());
    let total_pixels = u64::from(max_w) * u64::from(max_h);
    let common_pixels = u64::from(common_w) * u64::from(common_h);
    let mut differing_pixels = total_pixels.saturating_sub(common_pixels);

    for y in 0..common_h {
        for x in 0..common_w {
            let ref_px = reference.get_pixel(x, y).0;
            let act_px = actual.get_pixel(x, y).0;
            let differs = (0..4).any(|ch| ref_px[ch].abs_diff(act_px[ch]) > channel_tolerance);
            if differs {
                differing_pixels = differing_pixels.saturating_add(1);
            }
        }
    }

    ImageMatchStats::from_counts(differing_pixels, total_pixels)
}

/// Load two PNG files and compute exact differing-pixel [`ImageMatchStats`].
///
/// # Errors
/// Returns an error if either image cannot be opened or decoded.
pub fn compare_png_match_stats(
    reference_path: &Path,
    actual_path: &Path,
    channel_tolerance: u8,
) -> Result<ImageMatchStats, VisualCompareError> {
    let reference = load_and_crop(reference_path, None, "reference")?;
    let actual = load_and_crop(actual_path, None, "actual")?;
    Ok(compute_image_match_stats(
        &reference,
        &actual,
        channel_tolerance,
    ))
}

/// Configurable geometry limits for visual screenshot comparisons.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VisualCompareConfig {
    /// Maximum allowed relative height divergence `|aligned_h - ref_h| / ref_h`
    /// after width alignment.
    ///
    /// Defaults to `0.15` (15%) based on standard cross-engine font metrics
    /// variance while rejecting collapsed or severely clipped renders.
    pub max_height_mismatch_ratio: f64,
}

impl Default for VisualCompareConfig {
    fn default() -> Self {
        Self {
            max_height_mismatch_ratio: 0.15,
        }
    }
}

impl VisualCompareConfig {
    /// Override the maximum allowed relative height divergence after width alignment.
    #[must_use]
    pub const fn with_max_height_mismatch_ratio(mut self, ratio: f64) -> Self {
        self.max_height_mismatch_ratio = ratio;
        self
    }
}

/// Compare an actual screenshot against a golden reference image and return pixel diagnostics.
///
/// # Errors
/// Returns an error if either image cannot be opened or decoded, or if image heights
/// diverge beyond the default [`VisualCompareConfig`] tolerance.
pub fn compare_png_with_reference(
    reference_path: &Path,
    actual_path: &Path,
) -> Result<VisualComparison, VisualCompareError> {
    compare_png_regions(reference_path, None, actual_path, None)
}

/// Compare optionally cropped regions of a golden reference and an actual screenshot.
///
/// # Errors
/// Returns an error if either image cannot be opened, decoded, or cropped to a non-empty region,
/// or if image heights diverge beyond the default [`VisualCompareConfig`] tolerance.
pub fn compare_png_regions(
    reference_path: &Path,
    reference_crop: Option<VisualCropRect>,
    actual_path: &Path,
    actual_crop: Option<VisualCropRect>,
) -> Result<VisualComparison, VisualCompareError> {
    compare_png_regions_with_config(
        reference_path,
        reference_crop,
        actual_path,
        actual_crop,
        VisualCompareConfig::default(),
    )
}

/// Compare optionally cropped regions using explicit [`VisualCompareConfig`] limits.
///
/// # Errors
/// Returns an error if either image cannot be opened, decoded, or cropped to a non-empty region,
/// or if image heights diverge beyond `config.max_height_mismatch_ratio`.
pub fn compare_png_regions_with_config(
    reference_path: &Path,
    reference_crop: Option<VisualCropRect>,
    actual_path: &Path,
    actual_crop: Option<VisualCropRect>,
    config: VisualCompareConfig,
) -> Result<VisualComparison, VisualCompareError> {
    let reference = load_and_crop(reference_path, reference_crop, "reference")?;
    let actual = load_and_crop(actual_path, actual_crop, "actual")?;
    compute_visual_comparison(&reference, &actual, config)
}

/// Write a 3-panel comparison (`Reference | Actual | Diff Heatmap`) and return pixel metrics.
///
/// # Errors
/// Returns an error if reading either image, cropping, height validation, or writing the PNG fails.
pub fn save_comparison_triptych_png(
    reference_path: &Path,
    reference_crop: Option<VisualCropRect>,
    actual_path: &Path,
    actual_crop: Option<VisualCropRect>,
    output_path: &Path,
) -> Result<VisualComparison, VisualCompareError> {
    save_comparison_triptych_png_with_config(
        reference_path,
        reference_crop,
        actual_path,
        actual_crop,
        output_path,
        VisualCompareConfig::default(),
    )
}

/// Write a 3-panel comparison using explicit [`VisualCompareConfig`] limits.
///
/// # Errors
/// Returns an error if reading either image, cropping, height validation, or writing the PNG fails.
pub fn save_comparison_triptych_png_with_config(
    reference_path: &Path,
    reference_crop: Option<VisualCropRect>,
    actual_path: &Path,
    actual_crop: Option<VisualCropRect>,
    output_path: &Path,
    config: VisualCompareConfig,
) -> Result<VisualComparison, VisualCompareError> {
    let reference = load_and_crop(reference_path, reference_crop, "reference")?;
    let actual = load_and_crop(actual_path, actual_crop, "actual")?;
    let report = compute_visual_comparison(&reference, &actual, config)?;

    let ref_w = reference.width();
    let ref_h = reference.height();
    let aligned = align_to_width(&actual, ref_w)?;
    let aligned_h = aligned.height();
    let common_h = ref_h.min(aligned_h);
    let diff = build_diff_heatmap(&reference, &aligned, ref_w, common_h);

    let total_width = ref_w
        .checked_mul(3)
        .and_then(|width| width.checked_add(SIDE_BY_SIDE_DIVIDER_WIDTH * 2))
        .ok_or_else(|| VisualCompareError::new("Combined triptych PNG width overflows u32"))?;
    let total_height = ref_h.max(aligned_h);

    let mut canvas = RgbaImage::from_pixel(total_width, total_height, SIDE_BY_SIDE_BACKGROUND);
    canvas.copy_from(&reference, 0, 0).map_err(|error| {
        VisualCompareError::new(format!("Cannot copy reference panel: {error}"))
    })?;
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
    canvas.copy_from(&reference, 0, 0).map_err(|error| {
        VisualCompareError::new(format!("Cannot copy reference image: {error}"))
    })?;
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
            Some(width) => align_to_width(&frame, width)?,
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
        canvas.copy_from(panel, cursor_x, 0).map_err(|error| {
            VisualCompareError::new(format!("Cannot copy motion panel: {error}"))
        })?;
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
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent).map_err(|error| {
            VisualCompareError::new(format!(
                "Cannot create screenshot directory {}: {error}",
                parent.display()
            ))
        })?;
    }
    image
        .save_with_format(path, ImageFormat::Png)
        .map_err(|error| {
            VisualCompareError::new(format!("Cannot save PNG {}: {error}", path.display()))
        })
}

fn to_inspect_rgba(image: &RgbaImage) -> Result<InspectRgba, VisualCompareError> {
    InspectRgba::from_rgba(
        image.width(),
        image.height(),
        image.as_raw().clone(),
        &ImageLimits::default(),
    )
    .map_err(|error| VisualCompareError::new(format!("Invalid RGBA buffer: {error}")))
}

fn from_inspect_rgba(image: InspectRgba) -> Result<RgbaImage, VisualCompareError> {
    RgbaImage::from_raw(image.width, image.height, image.pixels).ok_or_else(|| {
        VisualCompareError::new(format!(
            "Cannot build RGBA image from {}x{} buffer",
            image.width, image.height
        ))
    })
}

/// Return true when an embedded International Color Consortium (ICC) profile describes Display P3.
#[must_use]
pub fn is_display_p3_icc_profile(profile: &[u8]) -> bool {
    // Match ASCII "display p3" in the profile description or copyright tags.
    let needle = b"display p3";
    if profile.len() >= needle.len()
        && profile
            .windows(needle.len())
            .any(|window| window.eq_ignore_ascii_case(needle))
    {
        return true;
    }
    // Match UTF-16BE "Display P3" used by ICC `mluc` description tags on macOS.
    let utf16_be: [u8; 20] = [
        0, b'D', 0, b'i', 0, b's', 0, b'p', 0, b'l', 0, b'a', 0, b'y', 0, b' ', 0, b'P', 0, b'3',
    ];
    profile.len() >= utf16_be.len()
        && profile
            .windows(utf16_be.len())
            .any(|window| window == utf16_be)
}

/// Convert an RGBA image in-place from Display P3 to Standard Red Green Blue (sRGB).
///
/// Display P3 shares the sRGB transfer function and D65 white point, so each pixel converts by:
/// decoding sRGB electro-optical transfer function (EOTF), multiplying by the linear Display P3
/// to linear sRGB matrix, clamping to `[0.0, 1.0]`, and re-encoding with the sRGB transfer curve.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Converted channels are clamped to [0.0, 255.0] before casting to u8"
)]
pub fn convert_display_p3_to_srgb(image: &mut RgbaImage) {
    for pixel in image.pixels_mut() {
        let [r, g, b, a] = pixel.0;
        let lr = srgb_to_linear(f64::from(r) / 255.0);
        let lg = srgb_to_linear(f64::from(g) / 255.0);
        let lb = srgb_to_linear(f64::from(b) / 255.0);

        let sr = (1.224_940_1 * lr - 0.224_940_4 * lg).clamp(0.0, 1.0);
        let sg = (-0.042_056_9 * lr + 1.042_057_1 * lg).clamp(0.0, 1.0);
        let sb = (-0.019_637_6 * lr - 0.078_636_1 * lg + 1.098_273_5 * lb).clamp(0.0, 1.0);

        pixel.0 = [
            (linear_to_srgb(sr) * 255.0).round().clamp(0.0, 255.0) as u8,
            (linear_to_srgb(sg) * 255.0).round().clamp(0.0, 255.0) as u8,
            (linear_to_srgb(sb) * 255.0).round().clamp(0.0, 255.0) as u8,
            a,
        ];
    }
}

/// Convert an RGBA image in-place from an embedded RGB ICC profile's primaries to sRGB.
///
/// Parses ICC v2 and v4 RGB profiles with `rXYZ`/`gXYZ`/`bXYZ` D50 Profile Connection Space
/// (PCS) primaries and applies the primaries gamut matrix in linear sRGB space so neutral grays
/// remain invariant while wide-gamut colors (Display P3, wide-gamut displays) map accurately to
/// sRGB. Returns `true` when the profile is parsed and applied.
#[must_use]
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Converted channels are clamped to [0.0, 255.0] before casting to u8"
)]
pub fn convert_icc_rgb_to_srgb(image: &mut RgbaImage, profile: &[u8]) -> bool {
    let Some(matrix) = parse_icc_rgb_primaries_matrix(profile) else {
        return false;
    };
    let mut srgb_lut = [0.0_f64; 256];
    for (index, slot) in srgb_lut.iter_mut().enumerate() {
        #[allow(clippy::cast_precision_loss, reason = "Index is in 0..=255")]
        {
            *slot = srgb_to_linear(index as f64 / 255.0);
        }
    }
    for pixel in image.pixels_mut() {
        let [r, g, b, a] = pixel.0;
        let lr = srgb_lut[usize::from(r)];
        let lg = srgb_lut[usize::from(g)];
        let lb = srgb_lut[usize::from(b)];

        let sr = (matrix[0][0] * lr + matrix[0][1] * lg + matrix[0][2] * lb).clamp(0.0, 1.0);
        let sg = (matrix[1][0] * lr + matrix[1][1] * lg + matrix[1][2] * lb).clamp(0.0, 1.0);
        let sb = (matrix[2][0] * lr + matrix[2][1] * lg + matrix[2][2] * lb).clamp(0.0, 1.0);

        pixel.0 = [
            (linear_to_srgb(sr) * 255.0).round().clamp(0.0, 255.0) as u8,
            (linear_to_srgb(sg) * 255.0).round().clamp(0.0, 255.0) as u8,
            (linear_to_srgb(sb) * 255.0).round().clamp(0.0, 255.0) as u8,
            a,
        ];
    }
    true
}

/// Combined Bradford D50-to-D65 chromatic adaptation and XYZ D65-to-linear-sRGB matrix.
const D50_XYZ_TO_LINEAR_SRGB: [[f64; 3]; 3] = [
    [3.133_856_05, -1.616_866_49, -0.490_614_79],
    [-0.978_768_25, 1.916_141_37, 0.033_454_07],
    [0.071_945_29, -0.228_991_37, 1.405_242_68],
];

fn parse_icc_rgb_primaries_matrix(profile: &[u8]) -> Option<[[f64; 3]; 3]> {
    if profile.len() < 132 {
        return None;
    }
    // Data colour space must be "RGB " and PCS must be "XYZ ".
    if &profile[16..20] != b"RGB " || &profile[20..24] != b"XYZ " {
        return None;
    }
    let tag_count = usize::try_from(u32::from_be_bytes(profile[128..132].try_into().ok()?)).ok()?;
    let table_end = 132_usize.checked_add(tag_count.checked_mul(12)?)?;
    if table_end > profile.len() {
        return None;
    }

    let find_tag = |sig: &[u8; 4]| -> Option<&[u8]> {
        for idx in 0..tag_count {
            let entry = 132 + idx * 12;
            if &profile[entry..entry + 4] == sig {
                let offset = usize::try_from(u32::from_be_bytes(
                    profile[entry + 4..entry + 8].try_into().ok()?,
                ))
                .ok()?;
                let size = usize::try_from(u32::from_be_bytes(
                    profile[entry + 8..entry + 12].try_into().ok()?,
                ))
                .ok()?;
                let end = offset.checked_add(size)?;
                if end <= profile.len() {
                    return Some(&profile[offset..end]);
                }
            }
        }
        None
    };

    let r_xyz = parse_icc_xyz(find_tag(b"rXYZ")?)?;
    let g_xyz = parse_icc_xyz(find_tag(b"gXYZ")?)?;
    let b_xyz = parse_icc_xyz(find_tag(b"bXYZ")?)?;

    // Columns of M_rgb_to_d50 are r_xyz, g_xyz, b_xyz.
    let cols = [r_xyz, g_xyz, b_xyz];
    let mut matrix = [[0.0_f64; 3]; 3];
    for row in 0..3 {
        for col in 0..3 {
            matrix[row][col] = D50_XYZ_TO_LINEAR_SRGB[row][0] * cols[col][0]
                + D50_XYZ_TO_LINEAR_SRGB[row][1] * cols[col][1]
                + D50_XYZ_TO_LINEAR_SRGB[row][2] * cols[col][2];
        }
    }

    Some(matrix)
}

fn parse_icc_xyz(tag: &[u8]) -> Option<[f64; 3]> {
    if tag.len() < 20 || &tag[0..4] != b"XYZ " {
        return None;
    }
    let x = f64::from(i32::from_be_bytes(tag[8..12].try_into().ok()?)) / 65_536.0;
    let y = f64::from(i32::from_be_bytes(tag[12..16].try_into().ok()?)) / 65_536.0;
    let z = f64::from(i32::from_be_bytes(tag[16..20].try_into().ok()?)) / 65_536.0;
    Some([x, y, z])
}

fn srgb_to_linear(channel: f64) -> f64 {
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(channel: f64) -> f64 {
    if channel <= 0.003_130_8 {
        12.92 * channel
    } else {
        1.055 * channel.powf(1.0 / 2.4) - 0.055
    }
}

fn load_and_crop(
    path: &Path,
    crop: Option<VisualCropRect>,
    label: &str,
) -> Result<RgbaImage, VisualCompareError> {
    let reader = ImageReader::open(path)
        .map_err(|error| {
            VisualCompareError::new(format!(
                "Cannot open {label} image {}: {error}",
                path.display()
            ))
        })?
        .with_guessed_format()
        .map_err(|error| {
            VisualCompareError::new(format!(
                "Cannot detect format for {label} image {}: {error}",
                path.display()
            ))
        })?;
    let mut decoder = reader.into_decoder().map_err(|error| {
        VisualCompareError::new(format!(
            "Cannot decode {label} image {}: {error}",
            path.display()
        ))
    })?;
    let icc_profile = decoder.icc_profile().ok().flatten();
    let mut image = image::DynamicImage::from_decoder(decoder)
        .map_err(|error| {
            VisualCompareError::new(format!(
                "Cannot decode pixels for {label} image {}: {error}",
                path.display()
            ))
        })?
        .to_rgba8();
    if let Some(profile) = icc_profile.as_deref() {
        if !convert_icc_rgb_to_srgb(&mut image, profile) && is_display_p3_icc_profile(profile) {
            convert_display_p3_to_srgb(&mut image);
        }
    }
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
    let inspect_img = to_inspect_rgba(&image)?;
    let cropped = crop_clamped(
        &inspect_img,
        f64::from(x),
        f64::from(y),
        f64::from(w),
        f64::from(h),
        &ImageLimits::default(),
    )
    .map_err(|error| {
        VisualCompareError::new(format!("Cannot crop {label} {}: {error}", path.display()))
    })?;
    from_inspect_rgba(cropped)
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Positive non-zero dimensions scale cleanly to target width"
)]
fn align_to_width(image: &RgbaImage, target_width: u32) -> Result<RgbaImage, VisualCompareError> {
    if image.width() == target_width {
        return Ok(image.clone());
    }
    let scaled_h = (f64::from(image.height()) * f64::from(target_width)
        / f64::from(image.width().max(1)))
    .round()
    .max(1.0) as u32;
    let inspect_img = to_inspect_rgba(image)?;
    let (resized, _) = resize_auto(
        &inspect_img,
        target_width,
        scaled_h,
        &ImageLimits::default(),
    )
    .map_err(|error| VisualCompareError::new(format!("Cannot resize image: {error}")))?;
    from_inspect_rgba(resized)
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

fn compute_visual_comparison(
    reference: &RgbaImage,
    actual: &RgbaImage,
    config: VisualCompareConfig,
) -> Result<VisualComparison, VisualCompareError> {
    let non_blank = actual
        .pixels()
        .next()
        .is_some_and(|first| actual.pixels().any(|pixel| pixel != first));

    let ref_w = reference.width();
    let ref_h = reference.height();
    let act_w = actual.width();
    let act_h = actual.height();

    let aligned = align_to_width(actual, ref_w)?;
    let aligned_h = aligned.height();
    if ref_h == 0 || aligned_h == 0 {
        return Err(VisualCompareError::new(format!(
            "Visual image has empty height: reference is {ref_w}x{ref_h}, actual is {act_w}x{act_h}"
        )));
    }
    let height_diff = ref_h.abs_diff(aligned_h);
    let height_mismatch_ratio = f64::from(height_diff) / f64::from(ref_h);
    if height_mismatch_ratio > config.max_height_mismatch_ratio {
        return Err(VisualCompareError::new(format!(
            "Visual height mismatch: reference is {ref_w}x{ref_h}, actual is {act_w}x{act_h} \
             (aligned {ref_w}x{aligned_h}), height mismatch ratio {height_mismatch_ratio:.3} \
             exceeds max {:.3}",
            config.max_height_mismatch_ratio
        )));
    }

    let common_w = ref_w;
    let common_h = ref_h.min(aligned_h);

    let mut total_channel_diff: u64 = 0;
    let mut total_delta_e: f64 = 0.0;
    let mut differing_pixels: u64 = 0;
    let mut exact_differing_pixels: u64 = 0;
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
            if ref_px != act_px {
                exact_differing_pixels += 1;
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

    let match_stats = ImageMatchStats::from_counts(exact_differing_pixels, pixel_count);
    let ssim_score = compute_luminance_ssim(reference, &aligned, common_w, common_h)?;

    Ok(VisualComparison {
        reference_width: ref_w,
        reference_height: ref_h,
        actual_width: act_w,
        actual_height: act_h,
        compared_width: common_w,
        compared_height: common_h,
        non_blank,
        ssim: ssim_score,
        mean_delta_e,
        mean_rgb_diff,
        differing_pixel_percent,
        match_stats,
    })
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
) -> Result<f64, VisualCompareError> {
    if width < 8 || height < 8 {
        return Ok(0.0);
    }
    let limits = ImageLimits::default();
    let ref_crop = crop_clamped(
        &to_inspect_rgba(reference)?,
        0.0,
        0.0,
        f64::from(width),
        f64::from(height),
        &limits,
    )
    .map_err(|error| VisualCompareError::new(format!("Cannot crop reference for SSIM: {error}")))?;
    let act_crop = crop_clamped(
        &to_inspect_rgba(actual)?,
        0.0,
        0.0,
        f64::from(width),
        f64::from(height),
        &limits,
    )
    .map_err(|error| VisualCompareError::new(format!("Cannot crop actual for SSIM: {error}")))?;
    Ok(ssim(&to_gray(&ref_crop), &to_gray(&act_crop), 8))
}

fn rgb_delta_e(left: [u8; 4], right: [u8; 4]) -> f64 {
    let lab1 = rgb_to_lab(f64::from(left[0]), f64::from(left[1]), f64::from(left[2]));
    let lab2 = rgb_to_lab(
        f64::from(right[0]),
        f64::from(right[1]),
        f64::from(right[2]),
    );
    delta_e(lab1, lab2)
}
