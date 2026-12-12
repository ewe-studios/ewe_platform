#![cfg(feature = "inspection")]

use foundation_mobile::inspection::{
    classify_border_color, classify_color, sample_left_border, sample_png_pixel,
};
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
    assert_eq!(
        sample_left_border(&bytes, [0, 0, 4, 4], 1).unwrap(),
        [10, 20, 30]
    );
    for (bounds, inset) in [
        ([0, 0, 4, 4], 4),
        ([-5, 0, 4, 4], 0),
        ([0, 2, 4, 2], 0),
        ([0, 0, 4, 4], u32::MAX),
    ] {
        assert!(sample_left_border(&bytes, bounds, inset).is_err());
    }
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

#[test]
fn default_border_tolerance_includes_32_levels_in_each_channel() {
    let choices = [(Border::Neutral, [128, 128, 128])];
    for sample in u8::MIN..=u8::MAX {
        let expected = (sample.abs_diff(128) <= 32).then_some(Border::Neutral);
        for pixel in [[sample, 128, 128], [128, sample, 128], [128, 128, sample]] {
            assert_eq!(classify_border_color(pixel, &choices), expected);
        }
    }
}
