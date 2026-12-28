//! Pure-Rust 8-bit Red, Green, Blue, Alpha (RGBA) raster operations.
//!
//! All pixel operations preserve the alpha channel and enforce explicit
//! dimension and memory limits through [`ImageLimits`].

use std::fmt;

use serde::{Deserialize, Serialize};

/// Configurable bounds for raster allocation and transforms.
///
/// The default 32-megapixel cap matches the review-image limit in the design
/// specification.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct ImageLimits {
    /// Maximum allowed image width in pixels.
    pub max_width: u32,
    /// Maximum allowed image height in pixels.
    pub max_height: u32,
    /// Maximum allowed total pixel count (`width * height`).
    pub max_pixels: u64,
}

impl Default for ImageLimits {
    fn default() -> Self {
        Self {
            max_width: 16_384,
            max_height: 16_384,
            max_pixels: 32_000_000,
        }
    }
}

impl ImageLimits {
    /// Set the maximum width in pixels.
    #[must_use]
    pub const fn with_max_width(mut self, max_width: u32) -> Self {
        self.max_width = max_width;
        self
    }

    /// Set the maximum height in pixels.
    #[must_use]
    pub const fn with_max_height(mut self, max_height: u32) -> Self {
        self.max_height = max_height;
        self
    }

    /// Set the maximum total pixel count.
    #[must_use]
    pub const fn with_max_pixels(mut self, max_pixels: u64) -> Self {
        self.max_pixels = max_pixels;
        self
    }

    /// Validate image dimensions against these limits.
    ///
    /// # Errors
    /// Returns [`ImageError::InvalidDimensions`] when either axis is zero, or
    /// [`ImageError::ExceedsLimits`] when width, height, or pixel count exceeds
    /// the configured bounds.
    pub fn validate_dimensions(self, width: u32, height: u32) -> Result<(), ImageError> {
        if width == 0 || height == 0 {
            return Err(ImageError::InvalidDimensions { width, height });
        }
        let pixels = u64::from(width).saturating_mul(u64::from(height));
        if width > self.max_width || height > self.max_height || pixels > self.max_pixels {
            return Err(ImageError::ExceedsLimits {
                width,
                height,
                max_width: self.max_width,
                max_height: self.max_height,
                max_pixels: self.max_pixels,
            });
        }
        Ok(())
    }
}

/// Errors produced when validating, decoding, or transforming rasters.
///
/// Callers map these errors to `Status::Unknown`, never `Status::Pass`.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub enum ImageError {
    /// One or both image dimensions are zero.
    InvalidDimensions { width: u32, height: u32 },
    /// Pixel buffer byte length does not equal `width * height * 4`.
    PixelBufferMismatch { expected: usize, actual: usize },
    /// Image dimensions exceed the active [`ImageLimits`].
    ExceedsLimits {
        width: u32,
        height: u32,
        max_width: u32,
        max_height: u32,
        max_pixels: u64,
    },
    /// Floating-point geometry contains `NaN` or infinity.
    NonFiniteGeometry,
    /// Crop rectangle is empty or lies outside the source image bounds.
    OutOfBoundsCrop {
        x: i64,
        y: i64,
        width: u32,
        height: u32,
        image_width: u32,
        image_height: u32,
    },
    /// Caller supplied corrupt or unreadable image input.
    InvalidInput(String),
}

impl fmt::Display for ImageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDimensions { width, height } => {
                write!(f, "invalid image dimensions: {width}x{height}")
            }
            Self::PixelBufferMismatch { expected, actual } => {
                write!(
                    f,
                    "pixel buffer length mismatch: expected {expected} bytes, got {actual}"
                )
            }
            Self::ExceedsLimits {
                width,
                height,
                max_width,
                max_height,
                max_pixels,
            } => write!(
                f,
                "image {width}x{height} exceeds limits ({max_width}x{max_height}, max {max_pixels} pixels)"
            ),
            Self::NonFiniteGeometry => write!(f, "geometry contains non-finite coordinates"),
            Self::OutOfBoundsCrop {
                x,
                y,
                width,
                height,
                image_width,
                image_height,
            } => write!(
                f,
                "crop ({x}, {y}, {width}x{height}) lies outside image bounds {image_width}x{image_height}"
            ),
            Self::InvalidInput(reason) => write!(f, "invalid image input: {reason}"),
        }
    }
}

impl std::error::Error for ImageError {}

/// Whole-pixel width and height pair recorded in evidence envelopes.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct Dimensions {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

/// Whole-pixel rectangle inside an image.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct PixelRect {
    /// Left origin in pixels.
    pub x: u32,
    /// Top origin in pixels.
    pub y: u32,
    /// Rectangle width in pixels.
    pub width: u32,
    /// Rectangle height in pixels.
    pub height: u32,
}

/// Resampling method selected by [`resize_auto`] or [`fit`].
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ResizeMethod {
    /// Target size equals source size; pixels are cloned.
    Clone,
    /// Both axes shrink or stay equal; pixels use box area averaging.
    AreaAverage,
    /// One or both axes grow; pixels use bilinear interpolation.
    Bilinear,
}

/// An 8-bit RGBA raster image stored in row-major order.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct RgbaImage {
    /// Width in pixels. Always at least 1 for validated images.
    pub width: u32,
    /// Height in pixels. Always at least 1 for validated images.
    pub height: u32,
    /// Row-major RGBA8 pixel buffer of length `width * height * 4`.
    pub pixels: Vec<u8>,
}

impl RgbaImage {
    /// Allocate a transparent zeroed RGBA image within `limits`.
    ///
    /// # Errors
    /// Returns [`ImageError`] when dimensions are zero or exceed `limits`.
    pub fn new(width: u32, height: u32, limits: &ImageLimits) -> Result<Self, ImageError> {
        limits.validate_dimensions(width, height)?;
        let len = pixel_buffer_len(width, height)?;
        Ok(Self {
            width,
            height,
            pixels: vec![0u8; len],
        })
    }

    /// Construct an image from existing RGBA8 bytes after validating dimensions and length.
    ///
    /// # Errors
    /// Returns [`ImageError`] when dimensions are invalid, exceed `limits`, or
    /// `pixels.len()` does not match `width * height * 4`.
    pub fn from_rgba(
        width: u32,
        height: u32,
        pixels: Vec<u8>,
        limits: &ImageLimits,
    ) -> Result<Self, ImageError> {
        limits.validate_dimensions(width, height)?;
        let expected = pixel_buffer_len(width, height)?;
        if pixels.len() != expected {
            return Err(ImageError::PixelBufferMismatch {
                expected,
                actual: pixels.len(),
            });
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    /// Allocate a solid-color RGBA image within `limits`.
    ///
    /// # Errors
    /// Returns [`ImageError`] when dimensions are zero or exceed `limits`.
    pub fn solid(
        width: u32,
        height: u32,
        rgba: [u8; 4],
        limits: &ImageLimits,
    ) -> Result<Self, ImageError> {
        let mut img = Self::new(width, height, limits)?;
        let (chunks, _) = img.pixels.as_chunks_mut::<4>();
        for chunk in chunks {
            *chunk = rgba;
        }
        Ok(img)
    }

    /// Validate that this image has valid dimensions, fits `limits`, and owns an exact buffer.
    ///
    /// # Errors
    /// Returns [`ImageError`] if dimensions are invalid, exceed `limits`, or
    /// the byte length does not equal `width * height * 4`.
    pub fn validate(&self, limits: &ImageLimits) -> Result<(), ImageError> {
        limits.validate_dimensions(self.width, self.height)?;
        let expected = pixel_buffer_len(self.width, self.height)?;
        if self.pixels.len() != expected {
            return Err(ImageError::PixelBufferMismatch {
                expected,
                actual: self.pixels.len(),
            });
        }
        Ok(())
    }

    /// Return the image width and height as [`Dimensions`].
    #[must_use]
    pub const fn dimensions(&self) -> Dimensions {
        Dimensions {
            width: self.width,
            height: self.height,
        }
    }

    /// Read the RGBA pixel at `(x, y)`, or `None` when out of bounds.
    #[must_use]
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let offset = (y as usize * self.width as usize + x as usize) * 4;
        if offset + 4 > self.pixels.len() {
            return None;
        }
        Some([
            self.pixels[offset],
            self.pixels[offset + 1],
            self.pixels[offset + 2],
            self.pixels[offset + 3],
        ])
    }

    /// Write one RGBA pixel at `(x, y)`. Returns `false` when out of bounds.
    pub fn set_pixel(&mut self, x: u32, y: u32, rgba: [u8; 4]) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        let offset = (y as usize * self.width as usize + x as usize) * 4;
        if offset + 4 > self.pixels.len() {
            return false;
        }
        self.pixels[offset..offset + 4].copy_from_slice(&rgba);
        true
    }
}

fn pixel_buffer_len(width: u32, height: u32) -> Result<usize, ImageError> {
    let pixels = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or(ImageError::InvalidDimensions { width, height })?;
    Ok(pixels)
}

/// Round half toward positive infinity (`floor(x + 0.5)`), matching JavaScript `Math.round`.
#[must_use]
pub(crate) fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// Truncate toward zero and wrap modulo 256 into an 8-bit channel.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Intentional JavaScript Uint8Clamped/u8 wrap truncation semantics"
)]
#[must_use]
pub(crate) fn u8_wrap(v: f64) -> u8 {
    if !v.is_finite() {
        return 0;
    }
    (v.trunc() as i64).rem_euclid(256) as u8
}

/// Round a finite floating-point number to `decimals` decimal places.
#[must_use]
pub(crate) fn round_fixed(v: f64, decimals: u32) -> f64 {
    if !v.is_finite() {
        return v;
    }
    let factor = 10_f64.powi(i32::try_from(decimals).unwrap_or(4));
    let scaled = v * factor;
    let rounded = if scaled >= 0.0 {
        (scaled + 0.5).floor()
    } else {
        -((-scaled) + 0.5).floor()
    };
    rounded / factor
}

/// Format an RGB triple as `#rrggbb` with half-up rounding and clamping.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Clamped to 0.0..=255.0 before casting to u8"
)]
#[must_use]
pub(crate) fn to_hex(rgb: [f64; 3]) -> String {
    let clamp = |c: f64| js_round(c).clamp(0.0, 255.0) as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        clamp(rgb[0]),
        clamp(rgb[1]),
        clamp(rgb[2])
    )
}

/// Round fractional edges with half-up semantics and clamp to image bounds.
///
/// # Errors
/// Returns [`ImageError::NonFiniteGeometry`] when any coordinate is `NaN` or infinite.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Coordinates are clamped to non-negative values within u32 image dimensions"
)]
pub fn clamp_rect(
    img: &RgbaImage,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
) -> Result<PixelRect, ImageError> {
    if !x.is_finite() || !y.is_finite() || !w.is_finite() || !h.is_finite() {
        return Err(ImageError::NonFiniteGeometry);
    }
    let iw = f64::from(img.width);
    let ih = f64::from(img.height);
    let x0 = 0.0_f64.max(iw.min(js_round(x)));
    let y0 = 0.0_f64.max(ih.min(js_round(y)));
    let x1 = x0.max(iw.min(js_round(x + w)));
    let y1 = y0.max(ih.min(js_round(y + h)));
    Ok(PixelRect {
        x: x0 as u32,
        y: y0 as u32,
        width: (x1 - x0) as u32,
        height: (y1 - y0) as u32,
    })
}

/// Crop an exact whole-pixel rectangle from `img`.
///
/// Returns an explicit error when the rectangle is empty or extends outside `img`.
///
/// # Errors
/// Returns [`ImageError`] when `img` is invalid, the crop has zero width or
/// height, or the crop rectangle lies outside the image bounds.
pub fn crop(
    img: &RgbaImage,
    x: i64,
    y: i64,
    width: u32,
    height: u32,
    limits: &ImageLimits,
) -> Result<RgbaImage, ImageError> {
    img.validate(limits)?;
    if width == 0 || height == 0 {
        return Err(ImageError::OutOfBoundsCrop {
            x,
            y,
            width,
            height,
            image_width: img.width,
            image_height: img.height,
        });
    }
    let x_end = x.checked_add(i64::from(width));
    let y_end = y.checked_add(i64::from(height));
    if x < 0
        || y < 0
        || x_end.is_none_or(|end| end > i64::from(img.width))
        || y_end.is_none_or(|end| end > i64::from(img.height))
    {
        return Err(ImageError::OutOfBoundsCrop {
            x,
            y,
            width,
            height,
            image_width: img.width,
            image_height: img.height,
        });
    }
    let mut out = RgbaImage::new(width, height, limits)?;
    let x0 = usize::try_from(x).unwrap_or(0);
    let y0 = usize::try_from(y).unwrap_or(0);
    let src_stride = img.width as usize * 4;
    let dst_stride = width as usize * 4;
    for row in 0..height as usize {
        let src_start = (y0 + row) * src_stride + x0 * 4;
        let dst_start = row * dst_stride;
        out.pixels[dst_start..dst_start + dst_stride]
            .copy_from_slice(&img.pixels[src_start..src_start + dst_stride]);
    }
    Ok(out)
}

/// Crop a fractional rectangle clamped to image bounds, returning at least 1x1 pixels.
///
/// # Errors
/// Returns [`ImageError`] when `img` is invalid or geometry is non-finite.
pub fn crop_clamped(
    img: &RgbaImage,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    limits: &ImageLimits,
) -> Result<RgbaImage, ImageError> {
    img.validate(limits)?;
    let rect = clamp_rect(img, x, y, w, h)?;
    let out_w = rect.width.max(1);
    let out_h = rect.height.max(1);
    let mut out = RgbaImage::new(out_w, out_h, limits)?;
    let copy_w = rect.width as usize * 4;
    let src_stride = img.width as usize * 4;
    let dst_stride = out_w as usize * 4;
    for row in 0..rect.height as usize {
        let src_start = (rect.y as usize + row) * src_stride + rect.x as usize * 4;
        let dst_start = row * dst_stride;
        out.pixels[dst_start..dst_start + copy_w]
            .copy_from_slice(&img.pixels[src_start..src_start + copy_w]);
    }
    Ok(out)
}

/// Resize an image using area averaging over each covered source pixel box.
///
/// Use this method when shrinking an image so high-frequency edges average
/// cleanly without aliasing.
///
/// # Errors
/// Returns [`ImageError`] when `img` is invalid or target dimensions are zero
/// or exceed `limits`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "Pixel coordinates and channel averages operate in f64 within validated u32 bounds"
)]
pub fn resize_area_average(
    img: &RgbaImage,
    width: u32,
    height: u32,
    limits: &ImageLimits,
) -> Result<RgbaImage, ImageError> {
    img.validate(limits)?;
    limits.validate_dimensions(width, height)?;
    if width == img.width && height == img.height {
        return Ok(img.clone());
    }
    let mut out = RgbaImage::new(width, height, limits)?;
    let src_w = img.width as usize;
    let src_h = img.height as usize;
    let dst_w = width as usize;
    let dst_h = height as usize;
    let sx = src_w as f64 / dst_w as f64;
    let sy = src_h as f64 / dst_h as f64;

    for y in 0..dst_h {
        let y0 = (y as f64 * sy).floor() as usize;
        let y1 = src_h.min((y0 + 1).max(((y + 1) as f64 * sy).floor() as usize));
        for x in 0..dst_w {
            let x0 = (x as f64 * sx).floor() as usize;
            let x1 = src_w.min((x0 + 1).max(((x + 1) as f64 * sx).floor() as usize));
            let (mut r, mut g, mut b, mut a) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
            let mut count = 0.0_f64;
            for yy in y0..y1 {
                let mut offset = (yy * src_w + x0) * 4;
                for _xx in x0..x1 {
                    r += f64::from(img.pixels[offset]);
                    g += f64::from(img.pixels[offset + 1]);
                    b += f64::from(img.pixels[offset + 2]);
                    a += f64::from(img.pixels[offset + 3]);
                    count += 1.0;
                    offset += 4;
                }
            }
            let out_idx = (y * dst_w + x) * 4;
            out.pixels[out_idx] = u8_wrap(r / count);
            out.pixels[out_idx + 1] = u8_wrap(g / count);
            out.pixels[out_idx + 2] = u8_wrap(b / count);
            out.pixels[out_idx + 3] = u8_wrap(a / count);
        }
    }
    Ok(out)
}

/// Resize an image using bilinear interpolation over the four nearest pixels.
///
/// Use this method when growing one or both axes.
///
/// # Errors
/// Returns [`ImageError`] when `img` is invalid or target dimensions are zero
/// or exceed `limits`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "Bilinear center mapping uses f64 coordinates clamped to validated image bounds"
)]
pub fn resize_bilinear(
    img: &RgbaImage,
    width: u32,
    height: u32,
    limits: &ImageLimits,
) -> Result<RgbaImage, ImageError> {
    img.validate(limits)?;
    limits.validate_dimensions(width, height)?;
    if width == img.width && height == img.height {
        return Ok(img.clone());
    }
    let mut out = RgbaImage::new(width, height, limits)?;
    let src_w = img.width as usize;
    let src_h = img.height as usize;
    let dst_w = width as usize;
    let dst_h = height as usize;
    let sx = src_w as f64 / dst_w as f64;
    let sy = src_h as f64 / dst_h as f64;

    for y in 0..dst_h {
        let fy = ((src_h - 1) as f64).min((y as f64 + 0.5) * sy - 0.5);
        let y0 = 0.0_f64.max(fy.floor()) as usize;
        let y1 = (src_h - 1).min(y0 + 1);
        let wy = (fy - y0 as f64).max(0.0);
        for x in 0..dst_w {
            let fx = ((src_w - 1) as f64).min((x as f64 + 0.5) * sx - 0.5);
            let x0 = 0.0_f64.max(fx.floor()) as usize;
            let x1 = (src_w - 1).min(x0 + 1);
            let wx = (fx - x0 as f64).max(0.0);
            let out_idx = (y * dst_w + x) * 4;
            for c in 0..4 {
                let p00 = f64::from(img.pixels[(y0 * src_w + x0) * 4 + c]);
                let p10 = f64::from(img.pixels[(y0 * src_w + x1) * 4 + c]);
                let p01 = f64::from(img.pixels[(y1 * src_w + x0) * 4 + c]);
                let p11 = f64::from(img.pixels[(y1 * src_w + x1) * 4 + c]);
                let top = p00 * (1.0 - wx) + p10 * wx;
                let bot = p01 * (1.0 - wx) + p11 * wx;
                out.pixels[out_idx + c] = u8_wrap(top * (1.0 - wy) + bot * wy);
            }
        }
    }
    Ok(out)
}

/// Resize an image automatically: area averaging when both axes shrink, else bilinear.
///
/// # Errors
/// Returns [`ImageError`] when `img` is invalid or target dimensions are zero
/// or exceed `limits`.
pub fn resize_auto(
    img: &RgbaImage,
    width: u32,
    height: u32,
    limits: &ImageLimits,
) -> Result<(RgbaImage, ResizeMethod), ImageError> {
    img.validate(limits)?;
    limits.validate_dimensions(width, height)?;
    if width == img.width && height == img.height {
        return Ok((img.clone(), ResizeMethod::Clone));
    }
    if img.width >= width && img.height >= height {
        Ok((
            resize_area_average(img, width, height, limits)?,
            ResizeMethod::AreaAverage,
        ))
    } else {
        Ok((
            resize_bilinear(img, width, height, limits)?,
            ResizeMethod::Bilinear,
        ))
    }
}

/// Scale an image proportionally to fit inside `max_width` by `max_height`.
///
/// When `allow_upscale` is `false` and the image already fits, returns a clone.
///
/// # Errors
/// Returns [`ImageError`] when `img` is invalid or bounds are zero or exceed `limits`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Scaled dimensions are clamped to >= 1 before casting to u32"
)]
pub fn fit(
    img: &RgbaImage,
    max_width: u32,
    max_height: u32,
    allow_upscale: bool,
    limits: &ImageLimits,
) -> Result<(RgbaImage, ResizeMethod), ImageError> {
    img.validate(limits)?;
    limits.validate_dimensions(max_width, max_height)?;
    let scale = (f64::from(max_width) / f64::from(img.width))
        .min(f64::from(max_height) / f64::from(img.height));
    if scale >= 1.0 && !allow_upscale {
        return Ok((img.clone(), ResizeMethod::Clone));
    }
    let target_w = 1.0_f64.max(js_round(f64::from(img.width) * scale)) as u32;
    let target_h = 1.0_f64.max(js_round(f64::from(img.height) * scale)) as u32;
    resize_auto(img, target_w, target_h, limits)
}

/// Alpha-composite `src` over `dst` at `(x, y)` using source-over blending.
#[allow(
    clippy::many_single_char_names,
    reason = "Standard raster compositing coordinates and alpha channels"
)]
pub fn blit(dst: &mut RgbaImage, src: &RgbaImage, x: i32, y: i32) {
    let dst_w = i64::from(dst.width);
    let dst_h = i64::from(dst.height);
    let src_w = i64::from(src.width);
    let src_h = i64::from(src.height);

    for sy in 0..src_h {
        let dy = i64::from(y) + sy;
        if dy < 0 || dy >= dst_h {
            continue;
        }
        for sx in 0..src_w {
            let dx = i64::from(x) + sx;
            if dx < 0 || dx >= dst_w {
                continue;
            }
            let s = (usize::try_from(sy).unwrap_or(0) * src.width as usize
                + usize::try_from(sx).unwrap_or(0))
                * 4;
            let d = (usize::try_from(dy).unwrap_or(0) * dst.width as usize
                + usize::try_from(dx).unwrap_or(0))
                * 4;
            let a = f64::from(src.pixels[s + 3]) / 255.0;
            if a >= 1.0 {
                dst.pixels[d] = src.pixels[s];
                dst.pixels[d + 1] = src.pixels[s + 1];
                dst.pixels[d + 2] = src.pixels[s + 2];
                dst.pixels[d + 3] = 255;
                continue;
            }
            if a <= 0.0 {
                continue;
            }
            let da = f64::from(dst.pixels[d + 3]) / 255.0;
            let oa = a + da * (1.0 - a);
            let denom = if oa == 0.0 { 1.0 } else { oa };
            for c in 0..3 {
                let v = (f64::from(src.pixels[s + c]) * a
                    + f64::from(dst.pixels[d + c]) * da * (1.0 - a))
                    / denom;
                dst.pixels[d + c] = u8_wrap(v);
            }
            dst.pixels[d + 3] = u8_wrap(oa * 255.0);
        }
    }
}

/// Fill a rectangle with paint blending.
///
/// At full alpha (255), overwrites the destination pixel. Below full alpha,
/// linearly interpolates RGB channels toward `rgba` and keeps the larger alpha.
pub fn fill_rect(img: &mut RgbaImage, x: i32, y: i32, width: u32, height: u32, rgba: [u8; 4]) {
    if width == 0 || height == 0 {
        return;
    }
    let Ok(rect) = clamp_rect(
        img,
        f64::from(x),
        f64::from(y),
        f64::from(width),
        f64::from(height),
    ) else {
        return;
    };
    let alpha = f64::from(rgba[3]) / 255.0;
    let img_w = img.width as usize;
    for yy in rect.y as usize..(rect.y + rect.height) as usize {
        for xx in rect.x as usize..(rect.x + rect.width) as usize {
            let offset = (yy * img_w + xx) * 4;
            if alpha >= 1.0 {
                img.pixels[offset] = rgba[0];
                img.pixels[offset + 1] = rgba[1];
                img.pixels[offset + 2] = rgba[2];
                img.pixels[offset + 3] = 255;
            } else {
                for c in 0..3 {
                    let blended = f64::from(rgba[c]) * alpha
                        + f64::from(img.pixels[offset + c]) * (1.0 - alpha);
                    img.pixels[offset + c] = u8_wrap(blended);
                }
                let next_alpha = f64::from(img.pixels[offset + 3]).max(alpha * 255.0);
                img.pixels[offset + 3] = u8_wrap(next_alpha);
            }
        }
    }
}

/// Draw a four-edge rectangle outline using [`fill_rect`].
pub fn stroke_rect(
    img: &mut RgbaImage,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    rgba: [u8; 4],
    thickness: u32,
) {
    if width == 0 || height == 0 || thickness == 0 {
        return;
    }
    let t = thickness.min(width).min(height);
    let bottom_y = y.saturating_add(i32::try_from(height.saturating_sub(t)).unwrap_or(0));
    let right_x = x.saturating_add(i32::try_from(width.saturating_sub(t)).unwrap_or(0));
    fill_rect(img, x, y, width, t, rgba);
    fill_rect(img, x, bottom_y, width, t, rgba);
    fill_rect(img, x, y, t, height, rgba);
    fill_rect(img, right_x, y, t, height, rgba);
}

/// Return pixel width of an annotation label rendered with the 5x7 bitmap font.
#[must_use]
pub fn bitmap_text_width(text: &str, scale: u32) -> u32 {
    let count = u32::try_from(text.chars().count()).unwrap_or(u32::MAX);
    count.saturating_mul(6).saturating_mul(scale)
}

/// Draw uppercase annotation text using the built-in 5x7 bitmap glyph table.
pub fn draw_bitmap_text(
    img: &mut RgbaImage,
    text: &str,
    x: i32,
    y: i32,
    rgba: [u8; 4],
    scale: u32,
) -> u32 {
    if scale == 0 {
        return 0;
    }
    let mut cx = x;
    let step = i32::try_from(6_u32.saturating_mul(scale)).unwrap_or(i32::MAX);
    for ch in text.to_uppercase().chars() {
        let rows = bitmap_glyph(ch);
        for (r, row) in rows.iter().enumerate() {
            let bytes = row.as_bytes();
            for (c, &bit) in bytes.iter().enumerate().take(5) {
                if bit == b'1' {
                    let px = cx.saturating_add(
                        i32::try_from(u32::try_from(c).unwrap_or(0).saturating_mul(scale))
                            .unwrap_or(0),
                    );
                    let py = y.saturating_add(
                        i32::try_from(u32::try_from(r).unwrap_or(0).saturating_mul(scale))
                            .unwrap_or(0),
                    );
                    fill_rect(img, px, py, scale, scale, rgba);
                }
            }
        }
        cx = cx.saturating_add(step);
    }
    u32::try_from(cx.saturating_sub(x)).unwrap_or(0)
}

/// Draw a padded background box with uppercase bitmap annotation text.
#[allow(
    clippy::too_many_arguments,
    reason = "Matches the specification draw_label signature with foreground, background, scale, and padding"
)]
pub fn draw_bitmap_label(
    img: &mut RgbaImage,
    text: &str,
    x: i32,
    y: i32,
    fg: [u8; 4],
    bg: [u8; 4],
    scale: u32,
    pad: u32,
) -> Dimensions {
    let width = bitmap_text_width(text, scale).saturating_add(pad.saturating_mul(2));
    let height = 7_u32
        .saturating_mul(scale)
        .saturating_add(pad.saturating_mul(2));
    fill_rect(img, x, y, width, height, bg);
    let pad_i32 = i32::try_from(pad).unwrap_or(0);
    draw_bitmap_text(
        img,
        text,
        x.saturating_add(pad_i32),
        y.saturating_add(pad_i32),
        fg,
        scale,
    );
    Dimensions { width, height }
}

#[allow(
    clippy::too_many_lines,
    reason = "Lookup table for the 5x7 bitmap annotation glyph set"
)]
fn bitmap_glyph(ch: char) -> [&'static str; 7] {
    match ch {
        'A' => [
            "01110", "10001", "10001", "11111", "10001", "10001", "10001",
        ],
        'B' => [
            "11110", "10001", "10001", "11110", "10001", "10001", "11110",
        ],
        'C' => [
            "01110", "10001", "10000", "10000", "10000", "10001", "01110",
        ],
        'D' => [
            "11110", "10001", "10001", "10001", "10001", "10001", "11110",
        ],
        'E' => [
            "11111", "10000", "10000", "11110", "10000", "10000", "11111",
        ],
        'F' => [
            "11111", "10000", "10000", "11110", "10000", "10000", "10000",
        ],
        'G' => [
            "01110", "10001", "10000", "10111", "10001", "10001", "01111",
        ],
        'H' => [
            "10001", "10001", "10001", "11111", "10001", "10001", "10001",
        ],
        'I' => [
            "11111", "00100", "00100", "00100", "00100", "00100", "11111",
        ],
        'J' => [
            "00111", "00010", "00010", "00010", "00010", "10010", "01100",
        ],
        'K' => [
            "10001", "10010", "10100", "11000", "10100", "10010", "10001",
        ],
        'L' => [
            "10000", "10000", "10000", "10000", "10000", "10000", "11111",
        ],
        'M' => [
            "10001", "11011", "10101", "10101", "10001", "10001", "10001",
        ],
        'N' => [
            "10001", "10001", "11001", "10101", "10011", "10001", "10001",
        ],
        'O' => [
            "01110", "10001", "10001", "10001", "10001", "10001", "01110",
        ],
        'P' => [
            "11110", "10001", "10001", "11110", "10000", "10000", "10000",
        ],
        'Q' => [
            "01110", "10001", "10001", "10001", "10101", "10010", "01101",
        ],
        'R' => [
            "11110", "10001", "10001", "11110", "10100", "10010", "10001",
        ],
        'S' => [
            "01111", "10000", "10000", "01110", "00001", "00001", "11110",
        ],
        'T' => [
            "11111", "00100", "00100", "00100", "00100", "00100", "00100",
        ],
        'U' => [
            "10001", "10001", "10001", "10001", "10001", "10001", "01110",
        ],
        'V' => [
            "10001", "10001", "10001", "10001", "10001", "01010", "00100",
        ],
        'W' => [
            "10001", "10001", "10001", "10101", "10101", "10101", "01010",
        ],
        'X' => [
            "10001", "10001", "01010", "00100", "01010", "10001", "10001",
        ],
        'Y' => [
            "10001", "10001", "01010", "00100", "00100", "00100", "00100",
        ],
        'Z' => [
            "11111", "00001", "00010", "00100", "01000", "10000", "11111",
        ],
        '0' => [
            "01110", "10001", "10011", "10101", "11001", "10001", "01110",
        ],
        '1' => [
            "00100", "01100", "00100", "00100", "00100", "00100", "01110",
        ],
        '2' => [
            "01110", "10001", "00001", "00010", "00100", "01000", "11111",
        ],
        '3' => [
            "11110", "00001", "00001", "01110", "00001", "00001", "11110",
        ],
        '4' => [
            "00010", "00110", "01010", "10010", "11111", "00010", "00010",
        ],
        '5' => [
            "11111", "10000", "11110", "00001", "00001", "10001", "01110",
        ],
        '6' => [
            "00110", "01000", "10000", "11110", "10001", "10001", "01110",
        ],
        '7' => [
            "11111", "00001", "00010", "00100", "01000", "01000", "01000",
        ],
        '8' => [
            "01110", "10001", "10001", "01110", "10001", "10001", "01110",
        ],
        '9' => [
            "01110", "10001", "10001", "01111", "00001", "00010", "01100",
        ],
        ' ' => [
            "00000", "00000", "00000", "00000", "00000", "00000", "00000",
        ],
        '.' => [
            "00000", "00000", "00000", "00000", "00000", "01100", "01100",
        ],
        ':' => [
            "00000", "01100", "01100", "00000", "01100", "01100", "00000",
        ],
        '-' => [
            "00000", "00000", "00000", "11111", "00000", "00000", "00000",
        ],
        '/' => [
            "00001", "00010", "00010", "00100", "01000", "01000", "10000",
        ],
        '%' => [
            "11001", "11010", "00010", "00100", "01000", "01011", "10011",
        ],
        '(' => [
            "00010", "00100", "01000", "01000", "01000", "00100", "00010",
        ],
        ')' => [
            "01000", "00100", "00010", "00010", "00010", "00100", "01000",
        ],
        '#' => [
            "01010", "01010", "11111", "01010", "11111", "01010", "01010",
        ],
        '_' => [
            "00000", "00000", "00000", "00000", "00000", "00000", "11111",
        ],
        '=' => [
            "00000", "00000", "11111", "00000", "11111", "00000", "00000",
        ],
        '+' => [
            "00000", "00100", "00100", "11111", "00100", "00100", "00000",
        ],
        ',' => [
            "00000", "00000", "00000", "00000", "01100", "00100", "01000",
        ],
        _ => [
            "01110", "10001", "00001", "00010", "00100", "00000", "00100",
        ],
    }
}
