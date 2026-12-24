//! Composition diff (`comp-diff`) evaluation, phase gates, and evidence rendering.

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::shared::{Finding, Severity, Status};

use super::metrics::{compare_images_weighted, diff_map, VisualMetrics};
use super::raster::{
    blit, crop_clamped, draw_bitmap_label, fit, js_round, resize_auto, u8_wrap, Dimensions,
    ImageError, ImageLimits, RgbaImage,
};

/// Build phase gate controlling minimum diff thresholds.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum PhaseGate {
    /// Hero first-viewport gate (default pass threshold 0.72).
    Hero,
    /// Responsive layout gate (default pass threshold 0.65).
    Responsive,
    /// Plate asset gate (default pass threshold 0.40).
    Plate,
    /// Caller-defined custom thresholds.
    Custom,
}

/// Alignment strategy applied to the build image before diff scoring.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AlignMode {
    /// Scale build to comp width, then crop or pad the bottom to comp height.
    Top,
    /// Scale build to cover comp dimensions, then center-crop to comp size.
    Cover,
    /// Resize build directly to exact comp dimensions.
    Stretch,
}

/// Semantic or raster region kind controlling metric weights and verdict rules.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RegionKind {
    Plate,
    Image,
    Texture,
    Text,
    Control,
    Chrome,
    Other,
}

impl RegionKind {
    /// Return `[structure, color, detail, bands]` metric weights for this kind.
    #[must_use]
    pub const fn weights(self) -> [f64; 4] {
        match self {
            Self::Plate | Self::Image => [0.25, 0.20, 0.50, 0.05],
            Self::Texture => [0.15, 0.35, 0.50, 0.0],
            Self::Text => [0.50, 0.25, 0.15, 0.10],
            Self::Control => [0.45, 0.35, 0.20, 0.0],
            Self::Chrome | Self::Other => [0.35, 0.25, 0.25, 0.15],
        }
    }

    /// Return `true` for painted raster kinds (`plate`, `image`, `texture`).
    #[must_use]
    pub const fn is_painted(self) -> bool {
        matches!(self, Self::Plate | Self::Image | Self::Texture)
    }
}

/// Region or whole-page comp-diff verdict.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CompVerdict {
    Match,
    Drift,
    Contradicted,
    Missing,
}

impl CompVerdict {
    /// Return the uppercase annotation string for visual evidence labels.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Match => "MATCH",
            Self::Drift => "DRIFT",
            Self::Contradicted => "CONTRADICTED",
            Self::Missing => "MISSING",
        }
    }

    /// Return the RGBA background color used for annotation labels.
    #[must_use]
    pub const fn badge_rgba(self) -> [u8; 4] {
        match self {
            Self::Match => [40, 160, 80, 255],
            Self::Drift => [220, 160, 30, 255],
            Self::Contradicted | Self::Missing => [200, 40, 40, 255],
        }
    }
}

/// Configurable thresholds and limits for [`evaluate_comp_diff`].
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct CompDiffConfig {
    /// Phase gate preset for this evaluation.
    pub phase: PhaseGate,
    /// Alignment mode used to map the build onto the comp dimensions.
    pub align: AlignMode,
    /// Region kind used for metric weights and verdict assignment.
    pub region_kind: RegionKind,
    /// Minimum overall score required for `Status::Pass`.
    pub pass_threshold: f64,
    /// Minimum overall score for `Severity::Warning` instead of `Severity::Error`.
    pub warn_threshold: f64,
    /// Minimum color histogram intersection before flagging a palette warning.
    pub min_color_intersection: f64,
    /// Work width for the RGB diff map used by heatmaps.
    pub diff_map_work_width: u32,
    /// Maximum per-panel width for side-by-side evidence images.
    pub side_by_side_max_width: u32,
    /// Dimension and pixel caps applied during validation and resizing.
    pub limits: ImageLimits,
}

impl Default for CompDiffConfig {
    fn default() -> Self {
        Self::for_phase(PhaseGate::Hero)
    }
}

impl CompDiffConfig {
    /// Create a configuration with standard thresholds for `phase`.
    #[must_use]
    pub fn for_phase(phase: PhaseGate) -> Self {
        let (pass_threshold, warn_threshold, region_kind) = match phase {
            PhaseGate::Hero | PhaseGate::Custom => (0.72, 0.60, RegionKind::Other),
            PhaseGate::Responsive => (0.65, 0.50, RegionKind::Other),
            PhaseGate::Plate => (0.40, 0.30, RegionKind::Plate),
        };
        Self {
            phase,
            align: AlignMode::Top,
            region_kind,
            pass_threshold,
            warn_threshold,
            min_color_intersection: 0.20,
            diff_map_work_width: 384,
            side_by_side_max_width: 1400,
            limits: ImageLimits::default(),
        }
    }

    /// Set the build alignment mode.
    #[must_use]
    pub const fn with_align(mut self, align: AlignMode) -> Self {
        self.align = align;
        self
    }

    /// Set the region kind used for weights and verdicts.
    #[must_use]
    pub const fn with_region_kind(mut self, kind: RegionKind) -> Self {
        self.region_kind = kind;
        self
    }

    /// Set the pass threshold in `0.0..=1.0`.
    #[must_use]
    pub const fn with_pass_threshold(mut self, pass_threshold: f64) -> Self {
        self.pass_threshold = pass_threshold;
        self
    }

    /// Set the warning threshold in `0.0..=1.0`.
    #[must_use]
    pub const fn with_warn_threshold(mut self, warn_threshold: f64) -> Self {
        self.warn_threshold = warn_threshold;
        self
    }

    /// Set the raster limits used for image validation and transforms.
    #[must_use]
    pub const fn with_limits(mut self, limits: ImageLimits) -> Self {
        self.limits = limits;
        self
    }
}

/// Common result envelope emitted by `comp-diff`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct CompDiffResult {
    /// Fixed check identifier `"comp-diff"`.
    pub check: String,
    /// Fixed check surface `"image"`.
    pub surface: String,
    /// Target asset or screenshot path.
    pub target: String,
    /// Gate status (`pass`, `fail`, or `unknown` on image error).
    pub status: Status,
    /// Effective severity (`advisory`, `warning`, or `error`).
    pub severity: Severity,
    /// Comp-diff verdict when measurements are available.
    pub verdict: Option<CompVerdict>,
    /// Source composition dimensions, when valid.
    pub source_dimensions: Option<Dimensions>,
    /// Build output dimensions, when valid.
    pub output_dimensions: Option<Dimensions>,
    /// Measured visual scores when both images are valid.
    pub images: Option<VisualMetrics>,
    /// Findings raised by threshold or palette checks.
    pub findings: Vec<Finding>,
    /// Diagnostic notes or error messages.
    pub notes: Vec<String>,
}

impl CompDiffResult {
    /// Build an `unknown` result when an image cannot be decoded or validated.
    #[must_use]
    pub fn unknown(target: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            check: "comp-diff".into(),
            surface: "image".into(),
            target: target.into(),
            status: Status::Unknown,
            severity: Severity::Warning,
            verdict: None,
            source_dimensions: None,
            output_dimensions: None,
            images: None,
            findings: Vec::new(),
            notes: vec![reason.into()],
        }
    }
}

/// Align `build` onto the pixel dimensions of `comp` using `align`.
///
/// # Errors
/// Returns [`ImageError`] when either image is invalid or resizing exceeds `limits`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Aligned target dimensions are clamped to >= 1 before casting to u32"
)]
pub fn align_build(
    comp: &RgbaImage,
    build: &RgbaImage,
    align: AlignMode,
    limits: &ImageLimits,
) -> Result<RgbaImage, ImageError> {
    comp.validate(limits)?;
    build.validate(limits)?;
    match align {
        AlignMode::Stretch => {
            let (resized, _) = resize_auto(build, comp.width, comp.height, limits)?;
            Ok(resized)
        }
        AlignMode::Cover => {
            let scale = (f64::from(comp.width) / f64::from(build.width))
                .max(f64::from(comp.height) / f64::from(build.height));
            let sw = 1.0_f64.max(js_round(f64::from(build.width) * scale)) as u32;
            let sh = 1.0_f64.max(js_round(f64::from(build.height) * scale)) as u32;
            let (scaled, _) = resize_auto(build, sw, sh, limits)?;
            let ox = f64::from(scaled.width.saturating_sub(comp.width)) / 2.0;
            let oy = f64::from(scaled.height.saturating_sub(comp.height)) / 2.0;
            crop_clamped(
                &scaled,
                ox,
                oy,
                f64::from(comp.width),
                f64::from(comp.height),
                limits,
            )
        }
        AlignMode::Top => {
            let scaled = if build.width == comp.width {
                build.clone()
            } else {
                let sh = 1.0_f64.max(js_round(
                    (f64::from(build.height) / f64::from(build.width)) * f64::from(comp.width),
                )) as u32;
                resize_auto(build, comp.width, sh, limits)?.0
            };
            match scaled.height.cmp(&comp.height) {
                std::cmp::Ordering::Greater => crop_clamped(
                    &scaled,
                    0.0,
                    0.0,
                    f64::from(comp.width),
                    f64::from(comp.height),
                    limits,
                ),
                std::cmp::Ordering::Equal => Ok(scaled),
                std::cmp::Ordering::Less => {
                    let mut canvas =
                        RgbaImage::solid(comp.width, comp.height, [255, 255, 255, 255], limits)?;
                    blit(&mut canvas, &scaled, 0, 0);
                    Ok(canvas)
                }
            }
        }
    }
}

/// Assign a [`CompVerdict`] using the nine specification verdict rules.
#[must_use]
pub fn verdict_for(metrics: &VisualMetrics, kind: RegionKind) -> CompVerdict {
    if metrics.detail_raw < 0.15 {
        return CompVerdict::Missing;
    }
    if kind.is_painted() && metrics.detail < 0.5 {
        return CompVerdict::Missing;
    }
    if !kind.is_painted() && metrics.detail < 0.35 && metrics.structure < 0.6 {
        if metrics.detail_raw < 0.2 {
            return CompVerdict::Missing;
        }
        if metrics.structure >= 0.5 && metrics.color >= 0.5 {
            return CompVerdict::Drift;
        }
        return CompVerdict::Contradicted;
    }
    if metrics.detail < 0.35 && metrics.structure < 0.6 {
        return CompVerdict::Missing;
    }
    if metrics.structure < 0.3 {
        return CompVerdict::Contradicted;
    }
    if kind.is_painted() && (metrics.structure < 0.45 || metrics.detail_added > 0.4) {
        return CompVerdict::Contradicted;
    }
    if kind == RegionKind::Text && metrics.color >= 0.5 {
        return if metrics.overall >= 0.8 {
            CompVerdict::Match
        } else {
            CompVerdict::Drift
        };
    }
    if matches!(kind, RegionKind::Chrome | RegionKind::Control)
        && metrics.structure >= 0.5
        && metrics.color >= 0.5
    {
        return if metrics.overall >= 0.8 {
            CompVerdict::Match
        } else {
            CompVerdict::Drift
        };
    }
    if metrics.overall >= 0.8 {
        CompVerdict::Match
    } else if metrics.overall >= 0.6 {
        CompVerdict::Drift
    } else {
        CompVerdict::Contradicted
    }
}

/// Evaluate `comp-diff` against `config` and return the common result envelope.
///
/// Any invalid image dimension, buffer mismatch, or limit violation maps to
/// `Status::Unknown`, never `Status::Pass`.
#[must_use]
pub fn evaluate_comp_diff(
    target: &str,
    comp: &RgbaImage,
    build: &RgbaImage,
    config: &CompDiffConfig,
) -> CompDiffResult {
    if let Err(err) = comp.validate(&config.limits) {
        return CompDiffResult::unknown(target, format!("comp image invalid: {err}"));
    }
    if let Err(err) = build.validate(&config.limits) {
        return CompDiffResult::unknown(target, format!("build image invalid: {err}"));
    }

    let aligned = match align_build(comp, build, config.align, &config.limits) {
        Ok(img) => img,
        Err(err) => return CompDiffResult::unknown(target, format!("alignment failed: {err}")),
    };

    let metrics =
        match compare_images_weighted(comp, &aligned, config.region_kind.weights(), &config.limits)
        {
            Ok(m) => m,
            Err(err) => {
                return CompDiffResult::unknown(target, format!("metric computation failed: {err}"))
            }
        };

    let verdict = verdict_for(&metrics, config.region_kind);
    let mut findings = Vec::new();
    let mut notes = Vec::new();

    let passed_overall = metrics.overall >= config.pass_threshold;
    let passed_palette = metrics.color_intersection >= config.min_color_intersection;

    if !passed_overall {
        let sev = if metrics.overall >= config.warn_threshold {
            Severity::Warning
        } else {
            Severity::Error
        };
        findings.push(Finding {
            check: "comp-diff".into(),
            severity: sev,
            message: format!(
                "Overall comp-diff score {:.4} is below the {:.4} gate threshold.",
                metrics.overall, config.pass_threshold
            ),
            selector: None,
            target_identity: target.into(),
            file: Some(target.into()),
            line: 0,
            snippet: None,
            values: json!({
                "overall": metrics.overall,
                "threshold": config.pass_threshold,
                "verdict": verdict,
            }),
            advisory: false,
        });
    }

    if !passed_palette {
        findings.push(Finding {
            check: "comp-diff".into(),
            severity: Severity::Warning,
            message: format!(
                "Color intersection {:.4} is below the {:.4} minimum bar.",
                metrics.color_intersection, config.min_color_intersection
            ),
            selector: None,
            target_identity: target.into(),
            file: Some(target.into()),
            line: 0,
            snippet: None,
            values: json!({
                "colorIntersection": metrics.color_intersection,
                "threshold": config.min_color_intersection,
            }),
            advisory: false,
        });
    }

    let (status, severity) = if findings.is_empty() {
        (Status::Pass, Severity::Advisory)
    } else if findings.iter().any(|f| f.severity == Severity::Error) {
        (Status::Fail, Severity::Error)
    } else {
        (Status::Fail, Severity::Warning)
    };

    notes.push(format!(
        "comp {}x{}, build {}x{}, align {:?}",
        comp.width, comp.height, build.width, build.height, config.align
    ));

    CompDiffResult {
        check: "comp-diff".into(),
        surface: "image".into(),
        target: target.into(),
        status,
        severity,
        verdict: Some(verdict),
        source_dimensions: Some(comp.dimensions()),
        output_dimensions: Some(build.dimensions()),
        images: Some(metrics),
        findings,
        notes,
    }
}

/// Render a red-overlaid difference heatmap at `comp` dimensions.
///
/// Pixels with diff below 0.12 dim slightly; pixels at or above 0.12 blend
/// toward red `(235, 40, 40)`.
///
/// # Errors
/// Returns [`ImageError`] when either image is invalid or resizing exceeds `limits`.
#[allow(
    clippy::many_single_char_names,
    reason = "Standard RGB pixel channels and diff intensity variable"
)]
pub fn render_diff_heatmap(
    comp: &RgbaImage,
    build: &RgbaImage,
    limits: &ImageLimits,
) -> Result<RgbaImage, ImageError> {
    comp.validate(limits)?;
    build.validate(limits)?;
    let map = diff_map(comp, build, 384, limits)?;
    let (mut canvas, _) = resize_auto(build, map.width, map.height, limits)?;

    for (idx, &d_f32) in map.data.iter().enumerate() {
        let d = f64::from(d_f32);
        let p = idx * 4;
        let r = f64::from(canvas.pixels[p]);
        let g = f64::from(canvas.pixels[p + 1]);
        let b = f64::from(canvas.pixels[p + 2]);
        if d < 0.12 {
            canvas.pixels[p] = u8_wrap(r * 0.55 + 255.0 * 0.45 * 0.2);
            canvas.pixels[p + 1] = u8_wrap(g * 0.55);
            canvas.pixels[p + 2] = u8_wrap(b * 0.55);
        } else {
            let alpha = ((d - 0.12) / 0.5).min(1.0);
            canvas.pixels[p] = u8_wrap(r * (1.0 - alpha) + 235.0 * alpha);
            canvas.pixels[p + 1] = u8_wrap(g * (1.0 - alpha) + 40.0 * alpha);
            canvas.pixels[p + 2] = u8_wrap(b * (1.0 - alpha) + 40.0 * alpha);
        }
        canvas.pixels[p + 3] = 255;
    }

    let (mut output, _) = resize_auto(&canvas, comp.width, comp.height, limits)?;
    draw_bitmap_label(
        &mut output,
        "DIFF: RED = DIFFERS FROM COMP",
        12,
        12,
        [255, 255, 255, 255],
        [0, 0, 0, 220],
        2,
        4,
    );
    Ok(output)
}

/// Render a side-by-side comparison sheet placing `comp` on the left and `build` on the right.
///
/// # Errors
/// Returns [`ImageError`] when either image is invalid or canvas creation exceeds `limits`.
pub fn render_side_by_side(
    comp: &RgbaImage,
    build: &RgbaImage,
    limits: &ImageLimits,
) -> Result<RgbaImage, ImageError> {
    let metrics = compare_images_weighted(comp, build, RegionKind::Other.weights(), limits)?;
    let verdict = verdict_for(&metrics, RegionKind::Other);
    render_side_by_side_annotated(comp, build, &metrics, verdict, "", limits)
}

/// Render an annotated side-by-side comparison sheet with custom metrics and verdict banner.
///
/// # Errors
/// Returns [`ImageError`] when either image is invalid or canvas creation exceeds `limits`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Percentage banners round 0..=100 scores to integers"
)]
pub fn render_side_by_side_annotated(
    comp: &RgbaImage,
    build: &RgbaImage,
    metrics: &VisualMetrics,
    verdict: CompVerdict,
    label: &str,
    limits: &ImageLimits,
) -> Result<RgbaImage, ImageError> {
    comp.validate(limits)?;
    build.validate(limits)?;
    let gap: u32 = 24;
    let pad: u32 = 48;
    let header_band: u32 = 24;
    let max_panel_w = comp.width.min(1400);
    let (panel_a, _) = fit(comp, max_panel_w, comp.height, false, limits)?;
    let (panel_b, _) = resize_auto(build, panel_a.width, panel_a.height, limits)?;

    let canvas_w = panel_a
        .width
        .saturating_mul(2)
        .saturating_add(gap)
        .saturating_add(pad.saturating_mul(2));
    let canvas_h = panel_a
        .height
        .saturating_add(pad.saturating_mul(2))
        .saturating_add(header_band);
    let mut canvas = RgbaImage::solid(canvas_w, canvas_h, [24, 24, 28, 255], limits)?;

    let pad_i32 = i32::try_from(pad).unwrap_or(0);
    let y_img = i32::try_from(pad + header_band).unwrap_or(0);
    let right_x = i32::try_from(pad + panel_a.width + gap).unwrap_or(0);

    blit(&mut canvas, &panel_a, pad_i32, y_img);
    blit(&mut canvas, &panel_b, right_x, y_img);

    draw_bitmap_label(
        &mut canvas,
        "COMP",
        pad_i32,
        44,
        [255, 255, 255, 255],
        [0, 0, 0, 220],
        2,
        4,
    );

    let build_title = if label.is_empty() {
        "BUILD".to_string()
    } else {
        format!("BUILD {}", label.to_uppercase())
    };
    draw_bitmap_label(
        &mut canvas,
        &build_title,
        right_x,
        44,
        [255, 255, 255, 255],
        [0, 0, 0, 220],
        2,
        4,
    );

    let pct = |v: f64| js_round(v * 100.0).clamp(0.0, 100.0) as u32;
    let footer = format!(
        "OVERALL {}%  STRUCT {}%  COLOR {}%  DETAIL {}%  BANDS {}%",
        pct(metrics.overall),
        pct(metrics.structure),
        pct(metrics.color),
        pct(metrics.detail),
        pct(metrics.bands),
    );
    let footer_y = i32::try_from(canvas.height.saturating_sub(40)).unwrap_or(0);
    draw_bitmap_label(
        &mut canvas,
        &footer,
        pad_i32,
        footer_y,
        [255, 255, 255, 255],
        verdict.badge_rgba(),
        2,
        4,
    );

    Ok(canvas)
}
