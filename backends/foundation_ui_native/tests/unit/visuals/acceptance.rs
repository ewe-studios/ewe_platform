//! Unit tests for the reusable visual acceptance framework in `foundation_ui_native`.

use std::{fs, io::Cursor, path::Path};

use foundation_ui_native::inspect::visual::{
    assert_motion_matches, assert_still_matches, crop_png, MotionVisualSpec, StillVisualSpec,
    VisualCrop, VisualPlatform, VisualThemeVariant, VisualThresholds,
};
use image::{ImageFormat, Rgba, RgbaImage};
use tempfile::tempdir;

fn encode_test_png(width: u32, height: u32, paint: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
    let mut img = RgbaImage::new(width, height);
    for y in 0..height {
        for x in 0..width {
            img.put_pixel(x, y, Rgba(paint(x, y)));
        }
    }
    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, ImageFormat::Png)
        .expect("Encode synthetic PNG");
    out.into_inner()
}

#[test]
fn visual_platform_and_theme_variant_paths_match_layout() {
    let root = Path::new("tests/visuals");

    let android_gpuikit = StillVisualSpec::new(root, "alert", "light", VisualPlatform::Android)
        .with_theme_variant(VisualThemeVariant::GpuiKit);
    assert!(android_gpuikit
        .reference_path()
        .ends_with("tests/visuals/alert/android/references/gpuikit-light.png"));
    assert!(android_gpuikit
        .scan_dir()
        .ends_with("tests/visuals/alert/android/.scans/gpuikit-light"));

    let android_material = StillVisualSpec::new(root, "alert", "light", VisualPlatform::Android)
        .with_theme_variant(VisualThemeVariant::Material);
    assert!(android_material
        .reference_path()
        .ends_with("tests/visuals/alert/android/references/material-light.png"));

    let ios_gpuikit = MotionVisualSpec::new(root, "carousel", "next-slide", VisualPlatform::Ios)
        .with_theme_variant(VisualThemeVariant::GpuiKit);
    assert!(ios_gpuikit
        .reference_dir()
        .ends_with("tests/visuals/carousel/ios/references/gpuikit-next-slide"));

    let ios_apple = MotionVisualSpec::new(root, "carousel", "next-slide", VisualPlatform::Ios)
        .with_theme_variant(VisualThemeVariant::AppleIos);
    assert!(ios_apple
        .reference_dir()
        .ends_with("tests/visuals/carousel/ios/references/ios-next-slide"));

    let desktop = StillVisualSpec::new(root, "alert", "dark", VisualPlatform::DesktopGpui);
    assert!(desktop
        .reference_path()
        .ends_with("tests/visuals/alert/desktop-gpui/references/dark.png"));
}

#[test]
fn crop_png_slices_exact_region_and_rejects_empty_crop() {
    let full = encode_test_png(64, 48, |x, y| {
        if (16..40).contains(&x) && (8..32).contains(&y) {
            [20, 120, 220, 255]
        } else {
            [240, 240, 240, 255]
        }
    });

    let cropped = crop_png(&full, VisualCrop::new(16, 8, 24, 24)).expect("Crop PNG region");
    let decoded = image::load_from_memory(&cropped)
        .expect("Decode cropped PNG")
        .to_rgba8();
    assert_eq!(decoded.width(), 24);
    assert_eq!(decoded.height(), 24);
    assert_eq!(decoded.get_pixel(0, 0).0, [20, 120, 220, 255]);

    let zero_err = crop_png(&full, VisualCrop::new(0, 0, 0, 10)).unwrap_err();
    assert!(zero_err.contains("positive"));

    let empty_err = crop_png(&[], VisualCrop::new(0, 0, 10, 10)).unwrap_err();
    assert!(empty_err.contains("empty"));
}

#[test]
fn assert_still_matches_supports_cropped_comparison_and_cleans_scans() {
    let temp = tempdir().expect("Create temporary visuals root");
    let full = encode_test_png(64, 64, |x, y| {
        if (x + y) % 2 == 0 {
            [30, 80, 180, 255]
        } else {
            [220, 225, 235, 255]
        }
    });
    let spec = StillVisualSpec::new(temp.path(), "alert", "light", VisualPlatform::Web)
        .with_crop(VisualCrop::new(8, 8, 32, 32))
        .with_thresholds(VisualThresholds::default());

    let reference_path = spec.reference_path();
    fs::create_dir_all(reference_path.parent().expect("Reference parent"))
        .expect("Create references dir");
    fs::write(&reference_path, &full).expect("Write reference PNG");

    let comparison = assert_still_matches(&spec, &full);
    assert_eq!(comparison.compared_width, 32);
    assert_eq!(comparison.compared_height, 32);
    assert!(comparison.ssim > 0.999);
    assert!(comparison.differing_pixel_percent < 0.01);
    assert!(
        !spec.scans_dir().exists(),
        "Passing run without keep flag must remove .scans/"
    );
}

#[test]
fn assert_still_matches_saves_actual_and_diff_on_mismatch() {
    let temp = tempdir().expect("Create temporary visuals root");
    let reference = encode_test_png(48, 48, |x, _| {
        if x < 24 {
            [20, 20, 20, 255]
        } else {
            [240, 240, 240, 255]
        }
    });
    let actual = encode_test_png(48, 48, |x, _| {
        if x < 24 {
            [240, 240, 240, 255]
        } else {
            [20, 20, 20, 255]
        }
    });
    let spec = StillVisualSpec::new(temp.path(), "alert", "mismatch", VisualPlatform::Web);
    let reference_path = spec.reference_path();
    fs::create_dir_all(reference_path.parent().expect("Reference parent"))
        .expect("Create references dir");
    fs::write(&reference_path, &reference).expect("Write reference PNG");

    let result = std::panic::catch_unwind(|| {
        let _ = assert_still_matches(&spec, &actual);
    });
    assert!(result.is_err(), "Mismatched still must fail");
    assert!(spec.scan_dir().join("actual.png").is_file());
    assert!(spec.scan_dir().join("diff.png").is_file());
}

#[test]
fn assert_motion_matches_verifies_frames_and_progression() {
    let temp = tempdir().expect("Create temporary visuals root");
    let frame0 = encode_test_png(48, 48, |x, _| {
        if x < 24 {
            [20, 90, 200, 255]
        } else {
            [240, 240, 240, 255]
        }
    });
    let frame1 = encode_test_png(48, 48, |x, _| {
        if x < 24 {
            [240, 240, 240, 255]
        } else {
            [20, 90, 200, 255]
        }
    });
    let spec = MotionVisualSpec::new(temp.path(), "carousel", "slide", VisualPlatform::Web);
    fs::create_dir_all(spec.reference_dir()).expect("Create motion reference dir");
    fs::write(spec.reference_dir().join("frame-00.png"), &frame0).expect("Write frame-00");
    fs::write(spec.reference_dir().join("frame-01.png"), &frame1).expect("Write frame-01");

    let results = assert_motion_matches(&spec, &[frame0, frame1]);
    assert_eq!(results.len(), 2);
    assert!(!spec.scans_dir().exists());
}
