//! Check the desktop inspection API with a saved window image.

#![cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]

use foundation_ui::gpui::inspection::{DesktopError, WindowInspector};
use image::{Rgb, RgbImage};
use tracing_test::traced_test;

mod checkbox;
mod collections;

#[test]
#[traced_test]
fn samples_saved_capture_and_rejects_positions_beyond_its_edge() {
    let directory =
        tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).expect("Create capture fixture");
    let capture = directory.path().join("window.png");
    let first = [25, 40, 60];
    let last = [80, 90, 100];
    let mut image = RgbImage::from_pixel(2, 2, Rgb(first));
    image.put_pixel(1, 1, Rgb(last));
    image.save(&capture).expect("Save capture fixture");

    assert_eq!(
        WindowInspector::sample_capture_pixel(&capture, 0, 0).unwrap(),
        first
    );
    assert_eq!(
        WindowInspector::sample_capture_pixel(&capture, 99, 99).unwrap(),
        last
    );
    assert!(matches!(
        WindowInspector::sample_capture_pixel(&capture, 100, 0),
        Err(DesktopError::InvalidRequest(_))
    ));
}
