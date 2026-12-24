//! Shared inspection utilities across desktop, web, iOS, and Android targets.

#[cfg(all(feature = "visual-inspect", not(target_family = "wasm")))]
pub mod visual;

#[cfg(all(feature = "visual-inspect", not(target_family = "wasm")))]
pub use visual::{
    compare_png_regions, compare_png_with_reference, save_comparison_triptych_png,
    save_motion_strip_png, save_motion_strip_with_reference_png, save_side_by_side_png,
    VisualCompareError, VisualComparison, VisualCropRect,
};
