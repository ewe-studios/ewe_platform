//! Shared harness for visual acceptance tests across render platforms.
//!
//! Each component stores per-platform tests, references, and local scans under
//! `tests/visuals/<component>/<platform>/{references,.scans}/`, where
//! `<platform>` is `web`, `desktop-gpui`, `ios`, or `android`.

pub(crate) mod web;

use std::{
    env, fs,
    path::{Path, PathBuf},
    time::Duration,
};

use foundation_ui_native::inspect::visual::{
    compare_png_with_reference, save_comparison_triptych_png, save_motion_strip_png,
    VisualComparison,
};

/// Environment variable that updates approved reference images instead of failing.
const UPDATE_REFERENCES_ENV: &str = "EWE_VISUAL_UPDATE_REFERENCES";

/// Environment variable that keeps `.scans/` files after a passing run.
const KEEP_SCANS_ENV: &str = "EWE_VISUAL_KEEP_SCANS";

/// Command-line flag that keeps `.scans/` files after a passing run.
const KEEP_STILLS_FLAG: &str = "--keep-stills";

/// Target platform directory under `tests/visuals/<component>/`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(dead_code)]
pub(crate) enum VisualPlatform {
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
    pub(crate) const fn slug(self) -> &'static str {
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
#[allow(dead_code)]
pub(crate) enum VisualThemeVariant {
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
    pub(crate) const fn slug(self) -> &'static str {
        match self {
            Self::GpuiKit => "gpuikit",
            Self::Material => "material",
            Self::AppleIos => "ios",
        }
    }
}

/// Configurable thresholds for Structural Similarity Index (SSIM) and pixel diffs.
#[derive(Clone, Copy, Debug)]
pub(crate) struct VisualThresholds {
    /// Minimum accepted luminance SSIM in `[-1.0, 1.0]`.
    pub min_ssim: f64,
    /// Maximum accepted percentage of differing pixels in `[0.0, 100.0]`.
    pub max_diff_pct: f64,
    /// Minimum differing pixel percentage between frames when motion is expected.
    pub min_motion_delta_pct: f64,
}

impl Default for VisualThresholds {
    /// Build default visual thresholds tuned for deterministic browser rendering.
    ///
    /// Defaults follow standard screenshot regression tolerances (0.985 SSIM and
    /// 1.5% differing pixels for anti-aliasing and font hinting variance).
    fn default() -> Self {
        Self {
            min_ssim: 0.985,
            max_diff_pct: 1.5,
            min_motion_delta_pct: 0.5,
        }
    }
}

#[allow(dead_code)]
impl VisualThresholds {
    /// Set the minimum accepted luminance SSIM.
    #[must_use]
    pub(crate) const fn with_min_ssim(mut self, min_ssim: f64) -> Self {
        self.min_ssim = min_ssim;
        self
    }

    /// Set the maximum accepted percentage of differing pixels.
    #[must_use]
    pub(crate) const fn with_max_diff_pct(mut self, max_diff_pct: f64) -> Self {
        self.max_diff_pct = max_diff_pct;
        self
    }

    /// Set the minimum pixel change required to prove non-static motion.
    #[must_use]
    pub(crate) const fn with_min_motion_delta_pct(mut self, min_motion_delta_pct: f64) -> Self {
        self.min_motion_delta_pct = min_motion_delta_pct;
        self
    }
}

/// Configurable viewport and timing limits for browser visual capture.
#[derive(Clone, Copy, Debug)]
pub(crate) struct VisualCaptureConfig {
    /// Browser viewport width in logical pixels.
    pub viewport_width: u32,
    /// Browser viewport height in logical pixels.
    pub viewport_height: u32,
    /// Maximum wait duration for page state observations.
    pub timeout: Duration,
    /// Polling interval between page state checks.
    pub poll_interval: Duration,
    /// Quiet period in milliseconds after a reactive update settles.
    pub settle_ms: u64,
    /// Maximum wait in milliseconds for reactive frames to settle.
    pub reactive_timeout_ms: u64,
}

impl Default for VisualCaptureConfig {
    /// Build default browser capture limits modeled on Playwright defaults.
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

#[allow(dead_code)]
impl VisualCaptureConfig {
    /// Override the browser viewport size in logical pixels.
    #[must_use]
    pub(crate) const fn with_viewport(mut self, width: u32, height: u32) -> Self {
        self.viewport_width = width;
        self.viewport_height = height;
        self
    }

    /// Override the observation wait timeout.
    #[must_use]
    pub(crate) const fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Override the polling interval for state observations.
    #[must_use]
    pub(crate) const fn with_poll_interval(mut self, poll_interval: Duration) -> Self {
        self.poll_interval = poll_interval;
        self
    }

    /// Override reactive settle timing in milliseconds.
    #[must_use]
    pub(crate) const fn with_reactive_timing(
        mut self,
        settle_ms: u64,
        reactive_timeout_ms: u64,
    ) -> Self {
        self.settle_ms = settle_ms;
        self.reactive_timeout_ms = reactive_timeout_ms;
        self
    }
}

/// Specification for one visual still or motion sequence assertion.
#[derive(Clone, Debug)]
pub(crate) struct VisualSpec {
    /// Component or story folder name under `tests/visuals/`.
    pub component: String,
    /// Unique case name inside `<component>/<platform>/`.
    pub name: String,
    /// Render platform under test.
    pub platform: VisualPlatform,
    /// Optional design system variant prefix (`gpuikit`, `material`, or `ios`).
    pub theme_variant: Option<VisualThemeVariant>,
    /// Per-platform directory containing `references/` and `.scans/`.
    pub platform_dir: PathBuf,
    /// Comparison thresholds for this specification.
    pub thresholds: VisualThresholds,
    /// When true, motion sequences must change visually across frames.
    pub expect_motion: bool,
}

#[allow(dead_code)]
impl VisualSpec {
    /// Create a specification for a single still image.
    #[must_use]
    pub(crate) fn still(
        component: impl Into<String>,
        name: impl Into<String>,
        platform: VisualPlatform,
    ) -> Self {
        let component = component.into();
        let platform_dir = platform_visual_dir(&component, platform);
        Self {
            component,
            name: name.into(),
            platform,
            theme_variant: None,
            platform_dir,
            thresholds: VisualThresholds::default(),
            expect_motion: false,
        }
    }

    /// Create a specification for a frame-by-frame motion sequence.
    #[must_use]
    pub(crate) fn motion(
        component: impl Into<String>,
        name: impl Into<String>,
        platform: VisualPlatform,
    ) -> Self {
        let component = component.into();
        let platform_dir = platform_visual_dir(&component, platform);
        Self {
            component,
            name: name.into(),
            platform,
            theme_variant: None,
            platform_dir,
            thresholds: VisualThresholds::default(),
            expect_motion: true,
        }
    }

    /// Prefix reference and scan artifacts with a design system theme variant.
    #[must_use]
    pub(crate) const fn with_theme_variant(mut self, variant: VisualThemeVariant) -> Self {
        self.theme_variant = Some(variant);
        self
    }

    /// Override the visual comparison thresholds for this specification.
    #[must_use]
    pub(crate) const fn with_thresholds(mut self, thresholds: VisualThresholds) -> Self {
        self.thresholds = thresholds;
        self
    }

    /// Configure whether a motion sequence must show non-static frame progression.
    #[must_use]
    pub(crate) const fn with_expect_motion(mut self, expect_motion: bool) -> Self {
        self.expect_motion = expect_motion;
        self
    }

    /// Return the artifact base name, prefixed with the theme variant when set.
    #[must_use]
    pub(crate) fn artifact_name(&self) -> String {
        match self.theme_variant {
            Some(variant) => format!("{}-{}", variant.slug(), self.name),
            None => self.name.clone(),
        }
    }

    /// Return the co-located `references/` directory for this component and platform.
    #[must_use]
    pub(crate) fn references_dir(&self) -> PathBuf {
        self.platform_dir.join("references")
    }

    /// Return the gitignored `.scans/` directory for this component and platform.
    #[must_use]
    pub(crate) fn scans_dir(&self) -> PathBuf {
        self.platform_dir.join(".scans")
    }

    /// Return the reference Portable Network Graphics (PNG) path for a still case.
    #[must_use]
    pub(crate) fn still_reference_path(&self) -> PathBuf {
        self.references_dir()
            .join(format!("{}.png", self.artifact_name()))
    }

    /// Return the reference directory for a motion sequence case.
    #[must_use]
    pub(crate) fn motion_reference_dir(&self) -> PathBuf {
        self.references_dir().join(self.artifact_name())
    }

    /// Return the scan output directory for this still or motion case.
    #[must_use]
    pub(crate) fn case_scan_dir(&self) -> PathBuf {
        self.scans_dir().join(self.artifact_name())
    }
}

/// Resolve `tests/visuals/<component>/<platform>` relative to `CARGO_MANIFEST_DIR`.
#[must_use]
pub(crate) fn platform_visual_dir(component: &str, platform: VisualPlatform) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("visuals")
        .join(component)
        .join(platform.slug())
}

/// Return true when `EWE_VISUAL_UPDATE_REFERENCES` requests reference generation.
#[must_use]
pub(crate) fn should_update_references() -> bool {
    env_flag_enabled(UPDATE_REFERENCES_ENV)
}

/// Return true when `.scans/` files must remain on disk after a passing run.
#[must_use]
pub(crate) fn should_keep_scans() -> bool {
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
/// `tests/visuals/<component>/<platform>/.scans/<name>/` and panics with exact
/// SSIM and differing pixel percentage (`DiffPct`) values.
///
/// On pass, this function removes `.scans/` files unless `EWE_VISUAL_KEEP_SCANS=1`
/// or `--keep-stills` is set.
pub(crate) fn assert_still_matches(spec: &VisualSpec, png_bytes: &[u8]) -> VisualComparison {
    assert!(
        !png_bytes.is_empty(),
        "Visual capture for {}/{}/{} returned zero bytes",
        spec.component,
        spec.platform.slug(),
        spec.name
    );

    let reference_path = spec.still_reference_path();
    let scan_dir = spec.case_scan_dir();
    let actual_path = scan_dir.join("actual.png");
    let diff_path = scan_dir.join("diff.png");

    if should_update_references() {
        write_bytes(&reference_path, png_bytes);
        let check = compare_png_with_reference(&reference_path, &reference_path).unwrap_or_else(
            |error| panic!("Decode updated reference {}: {error}", reference_path.display()),
        );
        assert!(
            check.non_blank,
            "Updated reference {} must not be blank",
            reference_path.display()
        );
        if should_keep_scans() {
            write_bytes(&actual_path, png_bytes);
            let _ =
                save_comparison_triptych_png(&reference_path, None, &actual_path, None, &diff_path);
        } else {
            cleanup_scan_dir(&scan_dir, &spec.scans_dir());
        }
        return check;
    }

    write_bytes(&actual_path, png_bytes);

    assert!(
        reference_path.is_file(),
        "Missing visual reference for {}/{}/{} at {}. Saved actual scan to {}. \
         Re-run with {UPDATE_REFERENCES_ENV}=1 to generate approved references.",
        spec.component,
        spec.platform.slug(),
        spec.artifact_name(),
        reference_path.display(),
        actual_path.display()
    );

    let comparison =
        compare_png_with_reference(&reference_path, &actual_path).unwrap_or_else(|error| {
            panic!(
                "Compare visual still {}/{}/{}: {error}. Actual saved at {}.",
                spec.component,
                spec.platform.slug(),
                spec.name,
                actual_path.display()
            )
        });

    let passed = comparison.non_blank
        && comparison.ssim >= spec.thresholds.min_ssim
        && comparison.differing_pixel_percent <= spec.thresholds.max_diff_pct;

    if !passed {
        save_comparison_triptych_png(&reference_path, None, &actual_path, None, &diff_path)
            .unwrap_or_else(|error| {
                panic!("Write diff triptych {}: {error}", diff_path.display())
            });
        panic!(
            "Visual still mismatch for {}/{}/{}: SSIM={:.6} (min {:.6}), DiffPct={:.3}% \
             (max {:.3}%), non_blank={}, reference={}, actual={}, diff={}",
            spec.component,
            spec.platform.slug(),
            spec.name,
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
        save_comparison_triptych_png(&reference_path, None, &actual_path, None, &diff_path)
            .unwrap_or_else(|error| {
                panic!(
                    "Write retained diff triptych {}: {error}",
                    diff_path.display()
                )
            });
    } else {
        cleanup_scan_dir(&scan_dir, &spec.scans_dir());
    }

    comparison
}

/// Assert that a sequence of motion frames matches `references/<name>/frame-XX.png`.
///
/// Every frame must pass per-frame SSIM and `DiffPct` thresholds against its
/// reference frame. When `spec.expect_motion` is true and at least two frames
/// exist, consecutive frames must also show non-static visual progression.
pub(crate) fn assert_motion_matches(
    spec: &VisualSpec,
    frames: &[Vec<u8>],
) -> Vec<VisualComparison> {
    assert!(
        !frames.is_empty(),
        "Visual motion capture for {}/{}/{} returned zero frames",
        spec.component,
        spec.platform.slug(),
        spec.name
    );

    let reference_dir = spec.motion_reference_dir();
    let scan_dir = spec.case_scan_dir();

    if should_update_references() {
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

    if spec.expect_motion && scan_paths.len() > 1 {
        if let Some(static_error) = check_motion_progression(&scan_paths, spec.thresholds) {
            if !primary_diff_written {
                let _ = fs::copy(&scan_paths[0], scan_dir.join("actual.png"));
                let _ = save_comparison_triptych_png(
                    &scan_paths[0],
                    None,
                    &scan_paths[1],
                    None,
                    &scan_dir.join("diff.png"),
                );
            }
            failures.push(static_error);
        }
    }

    if !failures.is_empty() {
        let path_refs: Vec<&Path> = scan_paths.iter().map(PathBuf::as_path).collect();
        let strip_path = scan_dir.join("strip.png");
        save_motion_strip_png(&path_refs, &strip_path).unwrap_or_else(|error| {
            panic!("Write failure motion strip {}: {error}", strip_path.display())
        });
        panic!(
            "Visual motion mismatch for {}/{}/{}:\n  {}\nScans saved under {} (strip={})",
            spec.component,
            spec.platform.slug(),
            spec.name,
            failures.join("\n  "),
            scan_dir.display(),
            strip_path.display()
        );
    }

    if should_keep_scans() {
        let path_refs: Vec<&Path> = scan_paths.iter().map(PathBuf::as_path).collect();
        save_motion_strip_png(&path_refs, &scan_dir.join("strip.png"))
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
    spec: &VisualSpec,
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

    let comparison =
        compare_png_with_reference(&reference_path, actual_path).unwrap_or_else(|error| {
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
        save_comparison_triptych_png(&reference_path, None, actual_path, None, &frame_diff_path)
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
    spec: &VisualSpec,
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
        let frame_path = reference_dir.join(frame_filename(index));
        write_bytes(&frame_path, bytes);
        let check = compare_png_with_reference(&frame_path, &frame_path).unwrap_or_else(|error| {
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
        if let Some(static_error) = check_motion_progression(&ref_paths, spec.thresholds) {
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
        save_motion_strip_png(&path_refs, &scan_dir.join("strip.png"))
            .unwrap_or_else(|error| panic!("Write motion strip: {error}"));
    } else {
        cleanup_scan_dir(scan_dir, &spec.scans_dir());
    }
    results
}

fn check_motion_progression(
    frame_paths: &[PathBuf],
    thresholds: VisualThresholds,
) -> Option<String> {
    let mut max_delta_pct = 0.0_f64;
    let mut lowest_ssim = 1.0_f64;
    for pair in frame_paths.windows(2) {
        let step = compare_png_with_reference(&pair[0], &pair[1]).unwrap_or_else(|error| {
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

fn frame_filename(index: usize) -> String {
    format!("frame-{index:02}.png")
}

fn write_bytes(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .unwrap_or_else(|error| panic!("Create directory {}: {error}", parent.display()));
    }
    fs::write(path, bytes)
        .unwrap_or_else(|error| panic!("Write file {}: {error}", path.display()));
}

fn cleanup_scan_dir(case_scan_dir: &Path, scans_root: &Path) {
    if case_scan_dir.exists() {
        let _ = fs::remove_dir_all(case_scan_dir);
    }
    if scans_root.is_dir() {
        let is_empty =
            fs::read_dir(scans_root).is_ok_and(|mut entries| entries.next().is_none());
        if is_empty {
            let _ = fs::remove_dir(scans_root);
        }
    }
}

#[test]
fn visual_spec_resolves_per_platform_and_theme_variant_paths() {
    let android_gpuikit = VisualSpec::still("alert", "light", VisualPlatform::Android)
        .with_theme_variant(VisualThemeVariant::GpuiKit);
    assert!(android_gpuikit
        .still_reference_path()
        .ends_with("tests/visuals/alert/android/references/gpuikit-light.png"));
    assert!(android_gpuikit
        .case_scan_dir()
        .ends_with("tests/visuals/alert/android/.scans/gpuikit-light"));

    let android_material = VisualSpec::still("alert", "light", VisualPlatform::Android)
        .with_theme_variant(VisualThemeVariant::Material);
    assert!(android_material
        .still_reference_path()
        .ends_with("tests/visuals/alert/android/references/material-light.png"));

    let ios_gpuikit = VisualSpec::motion("carousel", "next-slide", VisualPlatform::Ios)
        .with_theme_variant(VisualThemeVariant::GpuiKit);
    assert!(ios_gpuikit
        .motion_reference_dir()
        .ends_with("tests/visuals/carousel/ios/references/gpuikit-next-slide"));

    let ios_apple = VisualSpec::motion("carousel", "next-slide", VisualPlatform::Ios)
        .with_theme_variant(VisualThemeVariant::AppleIos);
    assert!(ios_apple
        .motion_reference_dir()
        .ends_with("tests/visuals/carousel/ios/references/ios-next-slide"));

    let desktop = VisualSpec::still("alert", "dark", VisualPlatform::DesktopGpui);
    assert!(desktop
        .still_reference_path()
        .ends_with("tests/visuals/alert/desktop-gpui/references/dark.png"));
}
