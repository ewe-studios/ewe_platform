//! Reusable visual acceptance assertions for stills and motion sequences.
//!
//! Every project can store per-platform visual references and gitignored scans
//! under `<visuals_root>/<component>/<platform>/{references,.scans}/`, where
//! `<platform>` is `web`, `desktop-gpui`, `ios`, or `android`.

use std::{
    env, fs,
    io::Cursor,
    path::{Path, PathBuf},
    time::Duration,
};

use image::{ImageDecoder as _, ImageFormat, ImageReader};

use super::{
    compare_png_regions, compare_png_regions_with_config, convert_display_p3_to_srgb,
    convert_icc_rgb_to_srgb, is_display_p3_icc_profile, save_comparison_triptych_png,
    save_comparison_triptych_png_with_config, save_motion_strip_with_reference_png,
    VisualCompareConfig, VisualComparison, VisualCropRect,
};

/// Environment variable that writes approved reference images instead of failing.
pub const UPDATE_REFERENCES_ENV: &str = "EWE_VISUAL_UPDATE_REFERENCES";

/// Explicit owner opt-in required alongside `EWE_VISUAL_UPDATE_REFERENCES=1` to
/// refresh existing Web, Android, or iOS baselines during an approved theme change.
pub const OWNER_APPROVED_REFRESH_ENV: &str = "EWE_VISUAL_OWNER_APPROVED_REFRESH";

/// Environment variable that keeps `.scans/` files after a passing run.
pub const KEEP_SCANS_ENV: &str = "EWE_VISUAL_KEEP_SCANS";

/// Command-line flag that keeps `.scans/` files after a passing run.
pub const KEEP_STILLS_FLAG: &str = "--keep-stills";

/// Target platform directory under `<visuals_root>/<component>/`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VisualPlatform {
    /// Browser host driven by `foundation_browser::BrowserDriver`.
    Web,
    /// Native desktop host rendered with GPUI.
    DesktopGpui,
    /// Apple iOS host.
    Ios,
    /// Android host.
    Android,
}

impl VisualPlatform {
    /// Return the directory slug for this platform under a component folder.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Web => "web",
            Self::DesktopGpui => "desktop-gpui",
            Self::Ios => "ios",
            Self::Android => "android",
        }
    }
}

/// Design system variant rendered inside a platform visual test.
///
/// Mobile platforms verify both `GpuiKit` (`gpuikit-*`) and their native system
/// design language (`material-*` on Android, `ios-*` on iOS).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VisualThemeVariant {
    /// Shared GPUI Kit visual language (`gpuikit-*`).
    GpuiKit,
    /// Google Material 3 guidelines on Android (`material-*`).
    Material,
    /// Apple Human Interface Guidelines on iOS (`ios-*`).
    AppleIos,
}

impl VisualThemeVariant {
    /// Return the filename prefix for this theme variant.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::GpuiKit => "gpuikit",
            Self::Material => "material",
            Self::AppleIos => "ios",
        }
    }
}

/// Frame origin under test: local on-device rendering or server-rendered remote frames.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VisualRenderMode {
    /// Local on-device frame rendered without a remote server.
    OnDevice,
    /// Remote frame delivered by a server backend.
    ServerRendered,
}

impl VisualRenderMode {
    /// All render modes that parity suites verify.
    pub const ALL: [Self; 2] = [Self::OnDevice, Self::ServerRendered];

    /// Return the filename slug for this render mode.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::OnDevice => "on-device",
            Self::ServerRendered => "server",
        }
    }
}

/// Device-pixel crop rectangle that zooms into one component region.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VisualCrop {
    /// Left coordinate in device pixels.
    pub x: u32,
    /// Top coordinate in device pixels.
    pub y: u32,
    /// Crop width in device pixels.
    pub width: u32,
    /// Crop height in device pixels.
    pub height: u32,
}

impl VisualCrop {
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

    /// Convert logical viewport coordinates into a non-empty device-pixel crop.
    #[must_use]
    pub fn from_logical(
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        scale_factor: f32,
    ) -> Option<Self> {
        let rect = VisualCropRect::from_logical(x, y, width, height, scale_factor)?;
        Some(Self::new(rect.x, rect.y, rect.width, rect.height))
    }

    /// Convert this crop into a `VisualCropRect`.
    #[must_use]
    pub const fn to_rect(self) -> VisualCropRect {
        VisualCropRect::new(self.x, self.y, self.width, self.height)
    }
}

/// Slice a Portable Network Graphics (PNG) byte buffer to the given crop region.
///
/// Decodes the PNG in memory, normalizes any embedded wide-gamut color profile to
/// Standard Red Green Blue (sRGB), clamps the rectangle to the image bounds, and
/// encodes the sliced region back to PNG bytes.
///
/// # Errors
/// Returns an error when the buffer is empty, the crop dimensions are zero, or
/// decoding, cropping, or encoding fails.
pub fn crop_png(bytes: &[u8], crop: VisualCrop) -> Result<Vec<u8>, String> {
    if bytes.is_empty() {
        return Err("Cannot crop an empty PNG buffer".to_string());
    }
    if crop.width == 0 || crop.height == 0 {
        return Err(format!(
            "Crop dimensions must be positive (got {}x{})",
            crop.width, crop.height
        ));
    }

    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|error| format!("Cannot detect PNG format: {error}"))?;
    let mut decoder = reader
        .into_decoder()
        .map_err(|error| format!("Cannot decode PNG: {error}"))?;
    let icc_profile = decoder.icc_profile().ok().flatten();
    let mut rgba = image::DynamicImage::from_decoder(decoder)
        .map_err(|error| format!("Cannot decode PNG pixels: {error}"))?
        .to_rgba8();

    if let Some(profile) = icc_profile.as_deref() {
        if !convert_icc_rgb_to_srgb(&mut rgba, profile) && is_display_p3_icc_profile(profile) {
            convert_display_p3_to_srgb(&mut rgba);
        }
    }

    let max_w = rgba.width();
    let max_h = rgba.height();
    let x = crop.x.min(max_w.saturating_sub(1));
    let y = crop.y.min(max_h.saturating_sub(1));
    let width = crop.width.min(max_w.saturating_sub(x));
    let height = crop.height.min(max_h.saturating_sub(y));
    if width == 0 || height == 0 {
        return Err(format!(
            "Crop rectangle {crop:?} is empty inside {max_w}x{max_h} image"
        ));
    }

    let cropped = image::imageops::crop_imm(&rgba, x, y, width, height).to_image();
    let mut out = Cursor::new(Vec::new());
    cropped
        .write_to(&mut out, ImageFormat::Png)
        .map_err(|error| format!("Cannot encode cropped PNG: {error}"))?;
    Ok(out.into_inner())
}

/// Configurable thresholds for Structural Similarity Index (SSIM) and pixel diffs.
#[derive(Clone, Copy, Debug)]
pub struct VisualThresholds {
    /// Minimum accepted luminance SSIM in `[-1.0, 1.0]`.
    pub min_ssim: f64,
    /// Maximum accepted percentage of differing pixels in `[0.0, 100.0]`.
    pub max_diff_pct: f64,
    /// Minimum differing pixel percentage between frames when motion is expected.
    pub min_motion_delta_pct: f64,
    /// Maximum allowed relative height divergence `|aligned_h - ref_h| / ref_h`
    /// after width alignment.
    pub max_height_mismatch_ratio: f64,
}

impl Default for VisualThresholds {
    /// Build default visual thresholds tuned for deterministic screenshot regression.
    ///
    /// Defaults follow standard screenshot regression tolerances (0.985 SSIM,
    /// 1.5% differing pixels for anti-aliasing and font hinting variance, and
    /// 15% maximum relative height divergence).
    fn default() -> Self {
        Self {
            min_ssim: 0.985,
            max_diff_pct: 1.5,
            min_motion_delta_pct: 0.5,
            max_height_mismatch_ratio: VisualCompareConfig::default().max_height_mismatch_ratio,
        }
    }
}

impl VisualThresholds {
    /// Set the minimum accepted luminance SSIM.
    #[must_use]
    pub const fn with_min_ssim(mut self, min_ssim: f64) -> Self {
        self.min_ssim = min_ssim;
        self
    }

    /// Set the maximum accepted percentage of differing pixels.
    #[must_use]
    pub const fn with_max_diff_pct(mut self, max_diff_pct: f64) -> Self {
        self.max_diff_pct = max_diff_pct;
        self
    }

    /// Set the minimum pixel change required to prove non-static motion.
    #[must_use]
    pub const fn with_min_motion_delta_pct(mut self, min_motion_delta_pct: f64) -> Self {
        self.min_motion_delta_pct = min_motion_delta_pct;
        self
    }

    /// Set the maximum allowed relative height divergence after width alignment.
    #[must_use]
    pub const fn with_max_height_mismatch_ratio(mut self, ratio: f64) -> Self {
        self.max_height_mismatch_ratio = ratio;
        self
    }

    /// Build a [`VisualCompareConfig`] from these thresholds.
    #[must_use]
    pub const fn compare_config(self) -> VisualCompareConfig {
        VisualCompareConfig {
            max_height_mismatch_ratio: self.max_height_mismatch_ratio,
        }
    }
}

/// Configurable viewport and timing limits for visual capture hosts.
#[derive(Clone, Copy, Debug)]
pub struct VisualCaptureConfig {
    /// Host viewport width in logical pixels.
    pub viewport_width: u32,
    /// Host viewport height in logical pixels.
    pub viewport_height: u32,
    /// Maximum wait duration for UI state observations.
    pub timeout: Duration,
    /// Polling interval between UI state checks.
    pub poll_interval: Duration,
    /// Quiet period in milliseconds after a reactive update settles.
    pub settle_ms: u64,
    /// Maximum wait in milliseconds for reactive frames to settle.
    pub reactive_timeout_ms: u64,
}

impl Default for VisualCaptureConfig {
    /// Build default capture limits modeled on Playwright defaults.
    fn default() -> Self {
        Self {
            viewport_width: 1280,
            viewport_height: 900,
            timeout: Duration::from_secs(12),
            poll_interval: Duration::from_millis(25),
            settle_ms: 50,
            reactive_timeout_ms: 2_000,
        }
    }
}

impl VisualCaptureConfig {
    /// Override the viewport size in logical pixels.
    #[must_use]
    pub const fn with_viewport(mut self, width: u32, height: u32) -> Self {
        self.viewport_width = width;
        self.viewport_height = height;
        self
    }

    /// Override the observation wait timeout.
    #[must_use]
    pub const fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Override the polling interval for state observations.
    #[must_use]
    pub const fn with_poll_interval(mut self, poll_interval: Duration) -> Self {
        self.poll_interval = poll_interval;
        self
    }

    /// Override reactive settle timing in milliseconds.
    #[must_use]
    pub const fn with_reactive_timing(mut self, settle_ms: u64, reactive_timeout_ms: u64) -> Self {
        self.settle_ms = settle_ms;
        self.reactive_timeout_ms = reactive_timeout_ms;
        self
    }
}

/// Specification for one visual still image assertion.
#[derive(Clone, Debug)]
pub struct StillVisualSpec {
    /// Component or story folder name under `visuals_root`.
    pub component: String,
    /// Unique case name inside `<component>/<platform>/`.
    pub name: String,
    /// Render platform under test.
    pub platform: VisualPlatform,
    /// Optional design system variant prefix (`gpuikit`, `material`, or `ios`).
    pub theme_variant: Option<VisualThemeVariant>,
    /// Optional render mode prefix (`on-device` or `server`).
    pub render_mode: Option<VisualRenderMode>,
    /// Per-platform directory containing `references/` and `.scans/`.
    pub platform_dir: PathBuf,
    /// Comparison thresholds for this specification.
    pub thresholds: VisualThresholds,
    /// Optional device-pixel crop applied to the actual captured image.
    pub actual_crop: Option<VisualCrop>,
    /// Optional device-pixel crop applied to the reference image.
    pub reference_crop: Option<VisualCrop>,
    /// Optional explicit golden reference PNG path override.
    pub reference_override: Option<PathBuf>,
}

impl StillVisualSpec {
    /// Create a still specification rooted at `<visuals_root>/<component>/<platform>`.
    #[must_use]
    pub fn new(
        visuals_root: impl AsRef<Path>,
        component: impl Into<String>,
        name: impl Into<String>,
        platform: VisualPlatform,
    ) -> Self {
        let component = component.into();
        let platform_dir = visuals_root.as_ref().join(&component).join(platform.slug());
        Self {
            component,
            name: name.into(),
            platform,
            theme_variant: None,
            render_mode: None,
            platform_dir,
            thresholds: VisualThresholds::default(),
            actual_crop: None,
            reference_crop: None,
            reference_override: None,
        }
    }

    /// Prefix reference and scan artifacts with a design system theme variant.
    #[must_use]
    pub const fn with_theme_variant(mut self, variant: VisualThemeVariant) -> Self {
        self.theme_variant = Some(variant);
        self
    }

    /// Prefix reference and scan artifacts with a render mode (`on-device` or `server`).
    #[must_use]
    pub const fn with_render_mode(mut self, mode: VisualRenderMode) -> Self {
        self.render_mode = Some(mode);
        self
    }

    /// Override the visual comparison thresholds for this specification.
    #[must_use]
    pub const fn with_thresholds(mut self, thresholds: VisualThresholds) -> Self {
        self.thresholds = thresholds;
        self
    }

    /// Slice the actual captured image to the given device-pixel region before comparison.
    #[must_use]
    pub const fn with_actual_crop(mut self, crop: VisualCrop) -> Self {
        self.actual_crop = Some(crop);
        self
    }

    /// Slice the reference image to the given device-pixel region before comparison.
    #[must_use]
    pub const fn with_reference_crop(mut self, crop: VisualCrop) -> Self {
        self.reference_crop = Some(crop);
        self
    }

    /// Slice both actual and reference images to the same device-pixel region.
    #[must_use]
    pub const fn with_crop(mut self, crop: VisualCrop) -> Self {
        self.actual_crop = Some(crop);
        self.reference_crop = Some(crop);
        self
    }

    /// Override the reference Portable Network Graphics (PNG) path explicitly.
    #[must_use]
    pub fn with_reference_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.reference_override = Some(path.into());
        self
    }

    /// Point this specification at the component's audited Desktop GPUI golden image
    /// under `<visuals_root>/<component>/desktop_gpui/references/<golden_name>.png`.
    ///
    /// Falls back to `<visuals_root>/<component>/desktop-gpui/references/<golden_name>.png`
    /// when only the hyphenated folder exists.
    #[must_use]
    pub fn against_desktop_gpui_golden(
        mut self,
        visuals_root: impl AsRef<Path>,
        golden_name: &str,
    ) -> Self {
        let component_root = visuals_root.as_ref().join(&self.component);
        let underscore = component_root
            .join("desktop_gpui")
            .join("references")
            .join(format!("{golden_name}.png"));
        let path = if underscore.is_file() {
            underscore
        } else {
            let hyphen = component_root
                .join(VisualPlatform::DesktopGpui.slug())
                .join("references")
                .join(format!("{golden_name}.png"));
            if hyphen.is_file() {
                hyphen
            } else {
                underscore
            }
        };
        self.reference_override = Some(path);
        self
    }

    /// Return the artifact base name, prefixed with theme variant and render mode when set.
    #[must_use]
    pub fn artifact_name(&self) -> String {
        format_artifact_name(self.theme_variant, self.render_mode, &self.name)
    }

    /// Return the co-located `references/` directory for this component and platform.
    #[must_use]
    pub fn references_dir(&self) -> PathBuf {
        self.platform_dir.join("references")
    }

    /// Return the gitignored `.scans/` directory for this component and platform.
    #[must_use]
    pub fn scans_dir(&self) -> PathBuf {
        self.platform_dir.join(".scans")
    }

    /// Return the reference PNG path for this still case.
    #[must_use]
    pub fn reference_path(&self) -> PathBuf {
        self.reference_override.clone().unwrap_or_else(|| {
            self.references_dir()
                .join(format!("{}.png", self.artifact_name()))
        })
    }

    /// Return the scan output directory for this still case.
    #[must_use]
    pub fn scan_dir(&self) -> PathBuf {
        self.scans_dir().join(self.artifact_name())
    }
}

/// Specification for one frame-by-frame motion sequence assertion.
#[derive(Clone, Debug)]
pub struct MotionVisualSpec {
    /// Component or story folder name under `visuals_root`.
    pub component: String,
    /// Unique case name inside `<component>/<platform>/`.
    pub name: String,
    /// Render platform under test.
    pub platform: VisualPlatform,
    /// Optional design system variant prefix (`gpuikit`, `material`, or `ios`).
    pub theme_variant: Option<VisualThemeVariant>,
    /// Optional render mode prefix (`on-device` or `server`).
    pub render_mode: Option<VisualRenderMode>,
    /// Per-platform directory containing `references/` and `.scans/`.
    pub platform_dir: PathBuf,
    /// Comparison thresholds for this specification.
    pub thresholds: VisualThresholds,
    /// When true, consecutive frames must change visually by at least `min_motion_delta_pct`.
    pub expect_motion: bool,
    /// Optional device-pixel crop applied to each actual captured frame.
    pub actual_crop: Option<VisualCrop>,
    /// Optional device-pixel crop applied to each reference frame.
    pub reference_crop: Option<VisualCrop>,
}

impl MotionVisualSpec {
    /// Create a motion specification rooted at `<visuals_root>/<component>/<platform>`.
    #[must_use]
    pub fn new(
        visuals_root: impl AsRef<Path>,
        component: impl Into<String>,
        name: impl Into<String>,
        platform: VisualPlatform,
    ) -> Self {
        let component = component.into();
        let platform_dir = visuals_root.as_ref().join(&component).join(platform.slug());
        Self {
            component,
            name: name.into(),
            platform,
            theme_variant: None,
            render_mode: None,
            platform_dir,
            thresholds: VisualThresholds::default(),
            expect_motion: true,
            actual_crop: None,
            reference_crop: None,
        }
    }

    /// Prefix reference and scan artifacts with a design system theme variant.
    #[must_use]
    pub const fn with_theme_variant(mut self, variant: VisualThemeVariant) -> Self {
        self.theme_variant = Some(variant);
        self
    }

    /// Prefix reference and scan artifacts with a render mode (`on-device` or `server`).
    #[must_use]
    pub const fn with_render_mode(mut self, mode: VisualRenderMode) -> Self {
        self.render_mode = Some(mode);
        self
    }

    /// Override the visual comparison thresholds for this specification.
    #[must_use]
    pub const fn with_thresholds(mut self, thresholds: VisualThresholds) -> Self {
        self.thresholds = thresholds;
        self
    }

    /// Configure whether consecutive frames must show non-static progression.
    #[must_use]
    pub const fn with_expect_motion(mut self, expect_motion: bool) -> Self {
        self.expect_motion = expect_motion;
        self
    }

    /// Slice each actual captured frame to the given device-pixel region before comparison.
    #[must_use]
    pub const fn with_actual_crop(mut self, crop: VisualCrop) -> Self {
        self.actual_crop = Some(crop);
        self
    }

    /// Slice each reference frame to the given device-pixel region before comparison.
    #[must_use]
    pub const fn with_reference_crop(mut self, crop: VisualCrop) -> Self {
        self.reference_crop = Some(crop);
        self
    }

    /// Slice both actual and reference frames to the same device-pixel region.
    #[must_use]
    pub const fn with_crop(mut self, crop: VisualCrop) -> Self {
        self.actual_crop = Some(crop);
        self.reference_crop = Some(crop);
        self
    }

    /// Return the artifact base name, prefixed with theme variant and render mode when set.
    #[must_use]
    pub fn artifact_name(&self) -> String {
        format_artifact_name(self.theme_variant, self.render_mode, &self.name)
    }

    /// Return the co-located `references/` directory for this component and platform.
    #[must_use]
    pub fn references_dir(&self) -> PathBuf {
        self.platform_dir.join("references")
    }

    /// Return the gitignored `.scans/` directory for this component and platform.
    #[must_use]
    pub fn scans_dir(&self) -> PathBuf {
        self.platform_dir.join(".scans")
    }

    /// Return the reference directory holding `frame-00.png`, `frame-01.png`, and so on.
    #[must_use]
    pub fn reference_dir(&self) -> PathBuf {
        self.references_dir().join(self.artifact_name())
    }

    /// Return the scan output directory for this motion case.
    #[must_use]
    pub fn scan_dir(&self) -> PathBuf {
        self.scans_dir().join(self.artifact_name())
    }
}

/// Return true when `EWE_VISUAL_UPDATE_REFERENCES` requests reference generation.
#[must_use]
pub fn should_update_references() -> bool {
    env_flag_enabled(UPDATE_REFERENCES_ENV)
}

/// Return true when `EWE_VISUAL_OWNER_APPROVED_REFRESH` authorizes an audited theme refresh.
#[must_use]
pub fn is_owner_approved_refresh() -> bool {
    env_flag_enabled(OWNER_APPROVED_REFRESH_ENV)
}

/// Validate whether Rule 21 permits updating a golden reference for `platform`.
///
/// # Errors
/// Returns an error message when updating a Web, Android, or iOS reference without
/// explicit owner approval, or when attempting to overwrite an overridden golden path.
pub fn validate_reference_update_policy(
    platform: VisualPlatform,
    component: &str,
    artifact_name: &str,
    has_reference_override: bool,
    owner_approved_refresh: bool,
) -> Result<(), String> {
    if has_reference_override {
        return Err(format!(
            "Rule 21 violation: {UPDATE_REFERENCES_ENV}=1 cannot overwrite an overridden golden \
             reference for {component}/{}/{artifact_name}.",
            platform.slug()
        ));
    }
    let restricted = matches!(
        platform,
        VisualPlatform::Web | VisualPlatform::Android | VisualPlatform::Ios
    );
    if restricted && !owner_approved_refresh {
        return Err(format!(
            "Rule 21 violation: {UPDATE_REFERENCES_ENV}=1 is forbidden on {} ({component}/{artifact_name}). \
             Never self-capture Web, Android, or iOS output as its own golden reference. \
             Compare against audited Desktop GPUI, Material Design 3, or Apple HIG references, \
             or set {OWNER_APPROVED_REFRESH_ENV}=1 for an explicit owner-approved theme refresh.",
            platform.slug()
        ));
    }
    Ok(())
}

fn ensure_reference_update_allowed(
    platform: VisualPlatform,
    component: &str,
    artifact_name: &str,
    has_reference_override: bool,
) {
    if let Err(reason) = validate_reference_update_policy(
        platform,
        component,
        artifact_name,
        has_reference_override,
        is_owner_approved_refresh(),
    ) {
        panic!("{reason}");
    }
}

/// Return true when `.scans/` files must remain on disk after a passing run.
#[must_use]
pub fn should_keep_scans() -> bool {
    env_flag_enabled(KEEP_SCANS_ENV) || env::args().any(|arg| arg == KEEP_STILLS_FLAG)
}

fn env_flag_enabled(name: &str) -> bool {
    env::var(name).is_ok_and(|value| {
        let trimmed = value.trim();
        trimmed == "1"
            || trimmed.eq_ignore_ascii_case("true")
            || trimmed.eq_ignore_ascii_case("yes")
    })
}

/// Assert that one captured PNG still matches its co-located reference image.
///
/// When `EWE_VISUAL_UPDATE_REFERENCES=1` is set, this function writes the new
/// approved reference PNG instead of failing on differences.
///
/// On failure, this function keeps `actual.png` and `diff.png` inside
/// `<platform_dir>/.scans/<artifact_name>/` and panics with exact SSIM and
/// differing pixel percentage (`DiffPct`) values.
///
/// On pass, this function removes `.scans/` files unless `EWE_VISUAL_KEEP_SCANS=1`
/// or `--keep-stills` is set.
///
/// # Panics
/// Panics when `png_bytes` is empty, the reference file is missing, decoding fails,
/// or the comparison fails SSIM, `DiffPct`, or non-blank thresholds.
pub fn assert_still_matches(spec: &StillVisualSpec, png_bytes: &[u8]) -> VisualComparison {
    assert!(
        !png_bytes.is_empty(),
        "Visual capture for {}/{}/{} returned zero bytes",
        spec.component,
        spec.platform.slug(),
        spec.artifact_name()
    );

    let reference_path = spec.reference_path();
    let scan_dir = spec.scan_dir();
    let actual_path = scan_dir.join("actual.png");
    let diff_path = scan_dir.join("diff.png");
    let ref_crop = spec.reference_crop.map(VisualCrop::to_rect);
    let act_crop = spec.actual_crop.map(VisualCrop::to_rect);

    if should_update_references() {
        ensure_reference_update_allowed(
            spec.platform,
            &spec.component,
            &spec.artifact_name(),
            spec.reference_override.is_some(),
        );
        return update_still_reference(
            spec,
            png_bytes,
            &reference_path,
            &scan_dir,
            &actual_path,
            &diff_path,
        );
    }

    write_bytes(&actual_path, png_bytes);

    assert!(
        reference_path.is_file(),
        "Missing visual reference for {}/{}/{} at {}. Saved actual scan to {}. \
         Provide an audited golden reference from Desktop GPUI, Material Design 3, or Apple HIG.",
        spec.component,
        spec.platform.slug(),
        spec.artifact_name(),
        reference_path.display(),
        actual_path.display()
    );

    let compare_config = spec.thresholds.compare_config();
    let comparison = compare_png_regions_with_config(
        &reference_path,
        ref_crop,
        &actual_path,
        act_crop,
        compare_config,
    )
    .unwrap_or_else(|error| {
        panic!(
            "Compare visual still {}/{}/{}: {error}. Actual saved at {}.",
            spec.component,
            spec.platform.slug(),
            spec.artifact_name(),
            actual_path.display()
        )
    });

    let passed = comparison.non_blank
        && comparison.ssim >= spec.thresholds.min_ssim
        && comparison.differing_pixel_percent <= spec.thresholds.max_diff_pct;

    finalize_still_scan(
        spec,
        &reference_path,
        &scan_dir,
        &actual_path,
        &diff_path,
        ref_crop,
        act_crop,
        compare_config,
        comparison,
        passed,
    );

    comparison
}

#[allow(
    clippy::too_many_arguments,
    reason = "Internal scan finalizer passes paths, crops, config, and comparison metrics"
)]
fn finalize_still_scan(
    spec: &StillVisualSpec,
    reference_path: &Path,
    scan_dir: &Path,
    actual_path: &Path,
    diff_path: &Path,
    ref_crop: Option<VisualCropRect>,
    act_crop: Option<VisualCropRect>,
    compare_config: VisualCompareConfig,
    comparison: VisualComparison,
    passed: bool,
) {
    if !passed {
        save_comparison_triptych_png_with_config(
            reference_path,
            ref_crop,
            actual_path,
            act_crop,
            diff_path,
            compare_config,
        )
        .unwrap_or_else(|error| panic!("Write diff triptych {}: {error}", diff_path.display()));
        panic!(
            "Visual still mismatch for {}/{}/{}: SSIM={:.6} (min {:.6}), DiffPct={:.3}% \
             (max {:.3}%), non_blank={}, reference={}, actual={}, diff={}",
            spec.component,
            spec.platform.slug(),
            spec.artifact_name(),
            comparison.ssim,
            spec.thresholds.min_ssim,
            comparison.differing_pixel_percent,
            spec.thresholds.max_diff_pct,
            comparison.non_blank,
            reference_path.display(),
            actual_path.display(),
            diff_path.display()
        );
    }

    if should_keep_scans() {
        save_comparison_triptych_png_with_config(
            reference_path,
            ref_crop,
            actual_path,
            act_crop,
            diff_path,
            compare_config,
        )
        .unwrap_or_else(|error| {
            panic!(
                "Write retained diff triptych {}: {error}",
                diff_path.display()
            )
        });
    } else {
        cleanup_scan_dir(scan_dir, &spec.scans_dir());
    }
}

fn update_still_reference(
    spec: &StillVisualSpec,
    png_bytes: &[u8],
    reference_path: &Path,
    scan_dir: &Path,
    actual_path: &Path,
    diff_path: &Path,
) -> VisualComparison {
    let ref_crop = spec.reference_crop.map(VisualCrop::to_rect);
    let act_crop = spec.actual_crop.map(VisualCrop::to_rect);
    let to_store = match (spec.actual_crop, spec.reference_crop) {
        (Some(crop), None) => crop_png(png_bytes, crop)
            .unwrap_or_else(|error| panic!("Crop updated reference: {error}")),
        _ => png_bytes.to_vec(),
    };
    write_bytes(reference_path, &to_store);
    let check = compare_png_regions(reference_path, ref_crop, reference_path, ref_crop)
        .unwrap_or_else(|error| {
            panic!(
                "Decode updated reference {}: {error}",
                reference_path.display()
            )
        });
    assert!(
        check.non_blank,
        "Updated reference {} must not be blank",
        reference_path.display()
    );
    if should_keep_scans() {
        write_bytes(actual_path, png_bytes);
        let _ = save_comparison_triptych_png(
            reference_path,
            ref_crop,
            actual_path,
            act_crop,
            diff_path,
        );
    } else {
        cleanup_scan_dir(scan_dir, &spec.scans_dir());
    }
    check
}

/// Assert that a sequence of motion frames matches `references/<artifact_name>/frame-XX.png`.
///
/// Every frame must pass per-frame SSIM and `DiffPct` thresholds against its
/// reference frame. When `spec.expect_motion` is true and at least two frames
/// exist, consecutive frames must also show non-static visual progression.
///
/// # Panics
/// Panics when `frames` is empty, any reference frame is missing, any frame fails
/// visual thresholds, or an expected motion sequence is static.
pub fn assert_motion_matches(spec: &MotionVisualSpec, frames: &[Vec<u8>]) -> Vec<VisualComparison> {
    assert!(
        !frames.is_empty(),
        "Visual motion capture for {}/{}/{} returned zero frames",
        spec.component,
        spec.platform.slug(),
        spec.artifact_name()
    );

    let reference_dir = spec.reference_dir();
    let scan_dir = spec.scan_dir();

    if should_update_references() {
        ensure_reference_update_allowed(
            spec.platform,
            &spec.component,
            &spec.artifact_name(),
            false,
        );
        return update_motion_references(spec, &reference_dir, &scan_dir, frames);
    }

    let scan_paths = write_motion_scan_frames(&scan_dir, frames);
    let mut results = Vec::with_capacity(frames.len());
    let mut failures = Vec::new();
    let mut primary_diff_written = false;

    for (index, actual_path) in scan_paths.iter().enumerate() {
        compare_motion_frame(
            spec,
            &reference_dir,
            &scan_dir,
            index,
            actual_path,
            &mut primary_diff_written,
            &mut results,
            &mut failures,
        );
    }

    let act_crop = spec.actual_crop.map(VisualCrop::to_rect);

    if spec.expect_motion && scan_paths.len() > 1 {
        if let Some(static_error) = check_motion_progression(&scan_paths, act_crop, spec.thresholds)
        {
            if !primary_diff_written {
                let _ = fs::copy(&scan_paths[0], scan_dir.join("actual.png"));
                let _ = save_comparison_triptych_png(
                    &scan_paths[0],
                    act_crop,
                    &scan_paths[1],
                    act_crop,
                    &scan_dir.join("diff.png"),
                );
            }
            failures.push(static_error);
        }
    }

    if !failures.is_empty() {
        let path_refs: Vec<&Path> = scan_paths.iter().map(PathBuf::as_path).collect();
        let strip_path = scan_dir.join("strip.png");
        save_motion_strip_with_reference_png(None, None, &path_refs, act_crop, &strip_path)
            .unwrap_or_else(|error| {
                panic!(
                    "Write failure motion strip {}: {error}",
                    strip_path.display()
                )
            });
        panic!(
            "Visual motion mismatch for {}/{}/{}:\n  {}\nScans saved under {} (strip={})",
            spec.component,
            spec.platform.slug(),
            spec.artifact_name(),
            failures.join("\n  "),
            scan_dir.display(),
            strip_path.display()
        );
    }

    if should_keep_scans() {
        let path_refs: Vec<&Path> = scan_paths.iter().map(PathBuf::as_path).collect();
        save_motion_strip_with_reference_png(
            None,
            None,
            &path_refs,
            act_crop,
            &scan_dir.join("strip.png"),
        )
        .unwrap_or_else(|error| panic!("Write retained motion strip: {error}"));
    } else {
        cleanup_scan_dir(&scan_dir, &spec.scans_dir());
    }

    results
}

#[allow(
    clippy::too_many_arguments,
    reason = "Internal motion frame comparison helper passes paths and accumulators"
)]
fn compare_motion_frame(
    spec: &MotionVisualSpec,
    reference_dir: &Path,
    scan_dir: &Path,
    index: usize,
    actual_path: &Path,
    primary_diff_written: &mut bool,
    results: &mut Vec<VisualComparison>,
    failures: &mut Vec<String>,
) {
    let reference_path = reference_dir.join(frame_filename(index));
    if !reference_path.is_file() {
        failures.push(format!(
            "frame {index:02}: missing reference {} (re-run with {UPDATE_REFERENCES_ENV}=1)",
            reference_path.display()
        ));
        return;
    }

    let ref_crop = spec.reference_crop.map(VisualCrop::to_rect);
    let act_crop = spec.actual_crop.map(VisualCrop::to_rect);

    let compare_config = spec.thresholds.compare_config();
    let comparison = compare_png_regions_with_config(
        &reference_path,
        ref_crop,
        actual_path,
        act_crop,
        compare_config,
    )
    .unwrap_or_else(|error| {
        panic!(
            "Compare motion frame {index:02} for {}/{}/{}: {error}",
            spec.component,
            spec.platform.slug(),
            spec.artifact_name()
        )
    });

    let passed = comparison.non_blank
        && comparison.ssim >= spec.thresholds.min_ssim
        && comparison.differing_pixel_percent <= spec.thresholds.max_diff_pct;

    if !passed {
        let frame_diff_path = scan_dir.join(format!("frame-{index:02}-diff.png"));
        save_comparison_triptych_png_with_config(
            &reference_path,
            ref_crop,
            actual_path,
            act_crop,
            &frame_diff_path,
            compare_config,
        )
        .unwrap_or_else(|error| {
            panic!(
                "Write motion frame diff {}: {error}",
                frame_diff_path.display()
            )
        });
        if !*primary_diff_written {
            let _ = fs::copy(&frame_diff_path, scan_dir.join("diff.png"));
            let _ = fs::copy(actual_path, scan_dir.join("actual.png"));
            *primary_diff_written = true;
        }
        failures.push(format!(
            "frame {index:02}: SSIM={:.6} (min {:.6}), DiffPct={:.3}% (max {:.3}%), \
             non_blank={}, diff={}",
            comparison.ssim,
            spec.thresholds.min_ssim,
            comparison.differing_pixel_percent,
            spec.thresholds.max_diff_pct,
            comparison.non_blank,
            frame_diff_path.display()
        ));
    }

    results.push(comparison);
}

fn update_motion_references(
    spec: &MotionVisualSpec,
    reference_dir: &Path,
    scan_dir: &Path,
    frames: &[Vec<u8>],
) -> Vec<VisualComparison> {
    if reference_dir.exists() {
        fs::remove_dir_all(reference_dir).unwrap_or_else(|error| {
            panic!(
                "Clear old reference directory {}: {error}",
                reference_dir.display()
            )
        });
    }
    fs::create_dir_all(reference_dir).unwrap_or_else(|error| {
        panic!(
            "Create reference directory {}: {error}",
            reference_dir.display()
        )
    });

    let ref_crop = spec.reference_crop.map(VisualCrop::to_rect);
    let act_crop = spec.actual_crop.map(VisualCrop::to_rect);

    let mut ref_paths = Vec::with_capacity(frames.len());
    let mut results = Vec::with_capacity(frames.len());
    for (index, bytes) in frames.iter().enumerate() {
        assert!(
            !bytes.is_empty(),
            "Visual motion frame {index} for {}/{}/{} is empty",
            spec.component,
            spec.platform.slug(),
            spec.artifact_name()
        );
        let to_store = match (spec.actual_crop, spec.reference_crop) {
            (Some(crop), None) => crop_png(bytes, crop)
                .unwrap_or_else(|error| panic!("Crop updated motion frame {index:02}: {error}")),
            _ => bytes.clone(),
        };
        let frame_path = reference_dir.join(frame_filename(index));
        write_bytes(&frame_path, &to_store);
        let check = compare_png_regions(&frame_path, ref_crop, &frame_path, ref_crop)
            .unwrap_or_else(|error| {
                panic!(
                    "Decode updated motion frame {}: {error}",
                    frame_path.display()
                )
            });
        assert!(
            check.non_blank,
            "Updated motion frame {} must not be blank",
            frame_path.display()
        );
        ref_paths.push(frame_path);
        results.push(check);
    }

    if spec.expect_motion && ref_paths.len() > 1 {
        if let Some(static_error) = check_motion_progression(&ref_paths, ref_crop, spec.thresholds)
        {
            panic!(
                "Updated motion references for {}/{}/{} did not show motion: {static_error}",
                spec.component,
                spec.platform.slug(),
                spec.artifact_name()
            );
        }
    }

    if should_keep_scans() {
        let scan_paths = write_motion_scan_frames(scan_dir, frames);
        let path_refs: Vec<&Path> = scan_paths.iter().map(PathBuf::as_path).collect();
        save_motion_strip_with_reference_png(
            None,
            None,
            &path_refs,
            act_crop,
            &scan_dir.join("strip.png"),
        )
        .unwrap_or_else(|error| panic!("Write motion strip: {error}"));
    } else {
        cleanup_scan_dir(scan_dir, &spec.scans_dir());
    }
    results
}

fn check_motion_progression(
    frame_paths: &[PathBuf],
    crop: Option<VisualCropRect>,
    thresholds: VisualThresholds,
) -> Option<String> {
    let mut max_delta_pct = 0.0_f64;
    let mut lowest_ssim = 1.0_f64;
    for pair in frame_paths.windows(2) {
        let step = compare_png_regions_with_config(
            &pair[0],
            crop,
            &pair[1],
            crop,
            thresholds.compare_config(),
        )
        .unwrap_or_else(|error| {
            panic!(
                "Compare adjacent motion frames {} and {}: {error}",
                pair[0].display(),
                pair[1].display()
            )
        });
        max_delta_pct = max_delta_pct.max(step.differing_pixel_percent);
        lowest_ssim = lowest_ssim.min(step.ssim);
    }
    if max_delta_pct < thresholds.min_motion_delta_pct {
        return Some(format!(
            "static sequence detected: max adjacent DiffPct={max_delta_pct:.3}% \
             (min {:.3}%), min adjacent SSIM={lowest_ssim:.6}",
            thresholds.min_motion_delta_pct
        ));
    }
    None
}

fn write_motion_scan_frames(scan_dir: &Path, frames: &[Vec<u8>]) -> Vec<PathBuf> {
    let mut scan_paths = Vec::with_capacity(frames.len());
    for (index, bytes) in frames.iter().enumerate() {
        assert!(
            !bytes.is_empty(),
            "Captured motion frame {index:02} returned zero bytes"
        );
        let path = scan_dir.join(frame_filename(index));
        write_bytes(&path, bytes);
        scan_paths.push(path);
    }
    scan_paths
}

fn format_artifact_name(
    theme_variant: Option<VisualThemeVariant>,
    render_mode: Option<VisualRenderMode>,
    name: &str,
) -> String {
    match (theme_variant, render_mode) {
        (Some(variant), Some(mode)) => format!("{}-{}-{name}", variant.slug(), mode.slug()),
        (Some(variant), None) => format!("{}-{name}", variant.slug()),
        (None, Some(mode)) => format!("{}-{name}", mode.slug()),
        (None, None) => name.to_string(),
    }
}

fn frame_filename(index: usize) -> String {
    format!("frame-{index:02}.png")
}

fn write_bytes(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .unwrap_or_else(|error| panic!("Create directory {}: {error}", parent.display()));
    }
    fs::write(path, bytes).unwrap_or_else(|error| panic!("Write file {}: {error}", path.display()));
}

fn cleanup_scan_dir(case_scan_dir: &Path, scans_root: &Path) {
    if case_scan_dir.exists() {
        let _ = fs::remove_dir_all(case_scan_dir);
    }
    if scans_root.is_dir() {
        let is_empty = fs::read_dir(scans_root).is_ok_and(|mut entries| entries.next().is_none());
        if is_empty {
            let _ = fs::remove_dir(scans_root);
        }
    }
}
