use foundation_ui_native::inspect::{
    compare_png_with_reference, save_comparison_triptych_png, save_motion_strip_png,
    save_motion_strip_with_reference_png, save_side_by_side_png,
    visual::{compare_png_regions, VisualCropRect},
};
use image::{Rgba, RgbaImage};
use tempfile::tempdir;

use crate::support::png::write_solid_block_png;

#[test]
fn visual_compare_computes_ssim_delta_e_triptych_and_crops() {
    let dir = tempdir().expect("Create temp directory");
    let ref_path = dir.path().join("ref.png");
    let same_path = dir.path().join("same.png");
    let shifted_path = dir.path().join("shifted.png");
    let blank_path = dir.path().join("blank.png");
    let triptych_path = dir.path().join("triptych.png");
    let side_by_side_path = dir.path().join("side.png");

    // 40x32 images with a sidebar chrome strip (x < 8) and a 32x32 content stage.
    write_solid_block_png(
        &ref_path,
        40,
        32,
        [248, 250, 252, 255],
        Some((12, 8, 16, 16, [23, 23, 23, 255])),
    );
    write_solid_block_png(
        &same_path,
        40,
        32,
        [248, 250, 252, 255],
        Some((12, 8, 16, 16, [23, 23, 23, 255])),
    );
    write_solid_block_png(
        &shifted_path,
        40,
        32,
        [248, 250, 252, 255],
        Some((12, 8, 16, 16, [59, 130, 246, 255])),
    );
    write_solid_block_png(&blank_path, 40, 32, [255, 255, 255, 255], None);

    let identical = compare_png_with_reference(&ref_path, &same_path).expect("Compare identical");
    assert!(identical.non_blank);
    assert!((identical.ssim - 1.0).abs() < 1e-6);
    assert!(identical.mean_delta_e < 1e-6);
    assert!(identical.mean_rgb_diff < 1e-6);
    assert_eq!(identical.differing_pixel_percent, 0.0);

    let blank = compare_png_with_reference(&ref_path, &blank_path).expect("Compare blank");
    assert!(!blank.non_blank);

    let crop = VisualCropRect::new(8, 0, 32, 32);
    let cropped_same =
        compare_png_regions(&ref_path, Some(crop), &same_path, Some(crop)).expect("Crop identical");
    assert_eq!(cropped_same.compared_width, 32);
    assert_eq!(cropped_same.compared_height, 32);
    assert!((cropped_same.ssim - 1.0).abs() < 1e-6);

    let diff = save_comparison_triptych_png(
        &ref_path,
        Some(crop),
        &shifted_path,
        Some(crop),
        &triptych_path,
    )
    .expect("Save triptych");
    assert_eq!(diff.compared_width, 32);
    assert_eq!(diff.compared_height, 32);
    assert!(diff.non_blank);
    assert!(diff.mean_delta_e > 10.0);
    assert!(diff.differing_pixel_percent > 20.0);

    let triptych = image::open(&triptych_path)
        .expect("Open triptych PNG")
        .to_rgba8();
    assert_eq!(triptych.width(), 32 * 3 + 4);
    assert_eq!(triptych.height(), 32);

    save_side_by_side_png(&ref_path, &shifted_path, &side_by_side_path)
        .expect("Save side-by-side PNG");
    let side = image::open(&side_by_side_path)
        .expect("Open side-by-side PNG")
        .to_rgba8();
    assert_eq!(side.width(), 40 * 2 + 2);
    assert_eq!(side.height(), 32);
}

#[test]
fn motion_strip_handles_optional_reference_and_rejects_empty_frames() {
    let dir = tempdir().expect("Create temp directory");
    let ref_path = dir.path().join("ref.png");
    let f0 = dir.path().join("f0.png");
    let f1 = dir.path().join("f1.png");
    let plain_strip = dir.path().join("plain-strip.png");
    let ref_strip = dir.path().join("ref-strip.png");

    write_solid_block_png(&ref_path, 24, 24, [15, 23, 42, 255], None);
    write_solid_block_png(&f0, 48, 48, [30, 41, 59, 255], None);
    write_solid_block_png(&f1, 48, 48, [51, 65, 85, 255], None);

    let empty_err = save_motion_strip_png(&[], &plain_strip).expect_err("Zero frames should fail");
    assert!(empty_err.to_string().contains("zero frames"));

    save_motion_strip_png(&[&f0, &f1], &plain_strip).expect("Save plain motion strip");
    let plain = image::open(&plain_strip).expect("Open plain strip");
    assert_eq!(plain.width(), 48 * 2 + 2);
    assert_eq!(plain.height(), 48);

    let crop = VisualCropRect::from_logical(0.0, 0.0, 24.0, 24.0, 2.0).expect("Valid crop");
    save_motion_strip_with_reference_png(
        Some(&ref_path),
        None,
        &[&f0, &f1],
        Some(crop),
        &ref_strip,
    )
    .expect("Save motion strip with prepended reference");
    let with_ref = image::open(&ref_strip).expect("Open ref strip");
    assert_eq!(with_ref.width(), 24 * 3 + 4);
    assert_eq!(with_ref.height(), 24);
}

#[test]
fn display_p3_icc_detection_and_srgb_conversion_math() {
    use foundation_ui_native::inspect::visual::{
        convert_display_p3_to_srgb, is_display_p3_icc_profile,
    };

    assert!(is_display_p3_icc_profile(b"Apple Display P3 profile"));
    assert!(is_display_p3_icc_profile(&[
        0, b'D', 0, b'i', 0, b's', 0, b'p', 0, b'l', 0, b'a', 0, b'y', 0, b' ', 0, b'P', 0, b'3',
    ]));
    assert!(!is_display_p3_icc_profile(b"sRGB IEC61966-2.1"));

    // Verify white, black, neutral gray, and Display P3 mid-tone conversion.
    let mut img = RgbaImage::new(4, 1);
    img.put_pixel(0, 0, Rgba([0, 0, 0, 255]));
    img.put_pixel(1, 0, Rgba([255, 255, 255, 255]));
    img.put_pixel(2, 0, Rgba([128, 128, 128, 200]));
    // Saturated Display P3 green-ish color shifts noticeably toward sRGB green.
    img.put_pixel(3, 0, Rgba([80, 220, 100, 255]));

    convert_display_p3_to_srgb(&mut img);

    assert_eq!(img.get_pixel(0, 0).0, [0, 0, 0, 255]);
    assert_eq!(img.get_pixel(1, 0).0, [255, 255, 255, 255]);
    // Neutral gray stays neutral and preserves alpha.
    let gray = img.get_pixel(2, 0).0;
    assert_eq!(gray[3], 200);
    assert!(gray[0].abs_diff(128) <= 1);
    assert!(gray[1].abs_diff(128) <= 1);
    assert!(gray[2].abs_diff(128) <= 1);

    // Display P3 (80, 220, 100): high green pulls linear red down in sRGB conversion.
    let shifted = img.get_pixel(3, 0).0;
    assert!(
        shifted[0] < 80,
        "Expected sRGB red < 80, got {}",
        shifted[0]
    );
    assert!(
        shifted[1] >= 220,
        "Expected sRGB green >= 220, got {}",
        shifted[1]
    );
    assert_eq!(shifted[3], 255);
}

#[test]
fn visual_compare_rejects_collapsed_or_divergent_height_beyond_config_tolerance() {
    use foundation_ui_native::inspect::visual::{
        compare_png_regions_with_config, VisualCompareConfig,
    };

    let dir = tempdir().expect("Create temp directory");
    let ref_path = dir.path().join("ref.png");
    let collapsed_path = dir.path().join("collapsed.png");
    let close_path = dir.path().join("close.png");

    write_solid_block_png(
        &ref_path,
        100,
        100,
        [248, 250, 252, 255],
        Some((20, 20, 60, 60, [23, 23, 23, 255])),
    );
    write_solid_block_png(
        &collapsed_path,
        100,
        20,
        [248, 250, 252, 255],
        Some((20, 4, 60, 12, [23, 23, 23, 255])),
    );
    write_solid_block_png(
        &close_path,
        100,
        92,
        [248, 250, 252, 255],
        Some((20, 20, 60, 60, [23, 23, 23, 255])),
    );

    let err = compare_png_with_reference(&ref_path, &collapsed_path)
        .expect_err("Collapsed height must fail default comparison");
    assert!(
        err.to_string().contains("Visual height mismatch"),
        "Expected height mismatch error, got: {err}"
    );

    let within = compare_png_regions_with_config(
        &ref_path,
        None,
        &close_path,
        None,
        VisualCompareConfig::default().with_max_height_mismatch_ratio(0.10),
    )
    .expect("8% height difference must pass 10% tolerance");
    assert_eq!(within.compared_height, 92);

    let strict_err = compare_png_regions_with_config(
        &ref_path,
        None,
        &close_path,
        None,
        VisualCompareConfig::default().with_max_height_mismatch_ratio(0.05),
    )
    .expect_err("8% height difference must fail 5% tolerance");
    assert!(strict_err.to_string().contains("Visual height mismatch"));
}
