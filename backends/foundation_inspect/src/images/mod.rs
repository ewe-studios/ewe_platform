//! Pure-Rust image engine for raster transforms, visual metrics, comp-diff,
//! hero/source-pixel checks, and font lettering fingerprinting.

pub mod comp;
pub mod fonts;
pub mod hero;
pub mod metrics;
pub mod raster;

pub use comp::{
    align_build, evaluate_comp_diff, render_diff_heatmap, render_side_by_side,
    render_side_by_side_annotated, verdict_for, AlignMode, CompDiffConfig, CompDiffResult,
    CompVerdict, PhaseGate, RegionKind,
};
pub use fonts::{
    fingerprint_distance, fingerprint_glyph_image, is_non_text_family, pack_vector,
    rank_font_candidates, unpack_vector, FontFingerprint, FontFingerprintConfig, FontIndex,
    FontIndexEntry, FontMatchRank, FontRankConfig, WeightClass, WidthClass, FEATURE_NAMES,
};
pub use hero::{
    chrome_strip_check, detect_reused_comp_crop, evaluate_hero_checks, ink_box, ink_color,
    invented_ink, plate_clip_check, rule_rows, ChromeStripReport, ClippedSide, HeroCheckConfig,
    HeroCheckReport, InkBox, InkColor, InventedInkCell, InventedInkReport, SourcePixelCheckConfig,
    SourcePixelMatchReport,
};
pub use metrics::{
    band_score, blur_gray, color_histogram, compare_images, compare_images_weighted,
    compute_band_similarity, compute_color_similarity, compute_detail_energy,
    compute_ssim_structure, compute_ssim_structure_with_width, delta_e, detail_grid, diff_map,
    extract_palette, histogram_intersection, horizontal_bands, palette_match, rgb_to_lab, ssim,
    ssim_shifted, to_gray, ColorScoreDetail, DetailGrid, DetailScoreDetail, GrayImage,
    HorizontalBand, MetricsConfig, PaletteEntry, VisualMetrics,
};
pub use raster::{
    bitmap_text_width, blit, clamp_rect, crop, crop_clamped, draw_bitmap_label, draw_bitmap_text,
    fill_rect, fit, resize_area_average, resize_auto, resize_bilinear, stroke_rect, Dimensions,
    ImageError, ImageLimits, PixelRect, ResizeMethod, RgbaImage,
};
