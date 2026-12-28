//! Synthetic Portable Network Graphics (PNG) helpers for tests.

use std::{io::Cursor, path::Path};

use image::{ImageFormat, Rgba, RgbaImage};

/// Encode a synthetic RGBA image to PNG bytes using a per-pixel paint function.
pub(crate) fn encode_test_png(
    width: u32,
    height: u32,
    paint: impl Fn(u32, u32) -> [u8; 4],
) -> Vec<u8> {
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

/// Encode a transparent synthetic PNG with the requested dimensions.
pub(crate) fn minimal_png_bytes(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    let image = RgbaImage::new(width, height);
    image
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .expect("Encode test PNG capture");
    bytes
}

/// Write a solid-background synthetic PNG with an optional accent rectangle.
pub(crate) fn write_solid_block_png(
    path: &Path,
    width: u32,
    height: u32,
    bg: [u8; 4],
    accent: Option<(u32, u32, u32, u32, [u8; 4])>,
) {
    let mut img = RgbaImage::from_pixel(width, height, Rgba(bg));
    if let Some((ax, ay, aw, ah, color)) = accent {
        for y in ay..(ay + ah).min(height) {
            for x in ax..(ax + aw).min(width) {
                img.put_pixel(x, y, Rgba(color));
            }
        }
    }
    img.save_with_format(path, ImageFormat::Png)
        .expect("Write synthetic PNG fixture");
}
