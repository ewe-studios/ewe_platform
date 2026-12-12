#![cfg(feature = "inspection")]

use foundation_mobile::inspection::{classify_color, sample_png_pixel};
use image::{ImageFormat, Rgb, RgbImage};
use std::io::Cursor;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Border {
    Error,
    Neutral,
}

#[test]
fn samples_a_pixel_from_a_png_capture() {
    let mut image = RgbImage::new(4, 4);
    image.put_pixel(1, 2, Rgb([10, 20, 30]));
    let mut bytes = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .expect("encode the test capture");
    assert_eq!(
        sample_png_pixel(&bytes, 1, 2).expect("sample the pixel"),
        [10, 20, 30]
    );
    assert!(sample_png_pixel(&bytes, 4, 2).is_err());
}

#[test]
fn classifies_colors_with_the_supplied_tolerance() {
    let expected = [
        (Border::Error, [186, 26, 26]),
        (Border::Neutral, [119, 105, 133]),
    ];
    assert_eq!(
        classify_color([190, 20, 30], &expected, 32),
        Some(Border::Error)
    );
    assert_eq!(
        classify_color([130, 100, 130], &expected, 32),
        Some(Border::Neutral)
    );
    assert_eq!(classify_color([0, 0, 0], &expected, 32), None);
}
