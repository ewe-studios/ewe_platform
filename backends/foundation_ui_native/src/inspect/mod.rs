//! Shared inspection utilities across desktop, web, iOS, and Android targets.

#[cfg(all(feature = "visual-inspect", not(target_family = "wasm")))]
pub mod visual;

#[cfg(all(feature = "visual-inspect", not(target_family = "wasm")))]
pub use visual::{
    assert_motion_matches, assert_still_matches, compare_png_regions, compare_png_with_reference,
    crop_png, encode_adb_input_text, save_comparison_triptych_png, save_motion_strip_png,
    save_motion_strip_with_reference_png, save_side_by_side_png, should_keep_scans,
    should_update_references, AndroidBounds, AndroidUiConfig, AndroidUiDriver, AndroidUiHierarchy,
    AndroidUiNode, AndroidVisualDriver, IosVisualDriver, MotionVisualSpec, StillVisualSpec,
    VisualCaptureConfig, VisualCompareError, VisualComparison, VisualCrop, VisualCropRect,
    VisualPlatform, VisualRenderMode, VisualThemeVariant, VisualThresholds, KEEP_SCANS_ENV,
    KEEP_STILLS_FLAG, UPDATE_REFERENCES_ENV,
};
