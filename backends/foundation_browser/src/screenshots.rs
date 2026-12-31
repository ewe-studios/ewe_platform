//! Browser screenshot capture modes, limits, and Portable Network Graphics (PNG) validation.
//!
//! This module defines the configuration limits, capture mode selectors,
//! capture metadata, clip normalization, and PNG header dimension decoding
//! used by browser backends.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::error::{BrowserError, Result};
use crate::geometry::Rect;

/// Standard 8-byte Portable Network Graphics (PNG) file signature.
const PNG_SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

/// Minimum byte length of a PNG file that holds a complete image header (IHDR) chunk.
///
/// Layout: 8-byte signature + 4-byte length + 4-byte type + 13-byte data + 4-byte CRC.
const MIN_PNG_IHDR_BYTES: usize = 33;

/// Expected byte length of the PNG image header (IHDR) data payload.
const PNG_IHDR_DATA_LEN: u32 = 13;

/// Configurable bounds for browser screenshot captures.
///
/// Defaults follow the design-inspection limits: 4096 Cascading Style Sheets (CSS)
/// pixels wide, 12000 CSS pixels tall, 240 stitched tiles, and 32 megabytes (MiB)
/// of encoded PNG bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenshotLimits {
    /// Maximum allowed image width in pixels. Default: 4096.
    pub max_width: u32,
    /// Maximum allowed image height in pixels. Default: 12000.
    pub max_height: u32,
    /// Maximum number of viewport tiles allowed during a stitched capture. Default: 240.
    pub max_tile_count: u32,
    /// Maximum allowed byte length of an encoded PNG payload. Default: 33554432 (32 MiB).
    pub max_png_bytes: usize,
    /// Maximum retries when layout or frame revision shifts during capture. Default: 2.
    pub max_stability_retries: u32,
    /// Wait interval between torn-screenshot stability retries. Default: 50 ms.
    pub stability_retry_delay: Duration,
    /// Reject screenshots overlapping visible `<input type="password">` fields (default: `false`).
    pub check_passwords: bool,
}

impl Default for ScreenshotLimits {
    fn default() -> Self {
        Self {
            max_width: 4_096,
            max_height: 12_000,
            max_tile_count: 240,
            max_png_bytes: 32 * 1024 * 1024,
            max_stability_retries: 2,
            stability_retry_delay: Duration::from_millis(50),
            check_passwords: false,
        }
    }
}

impl ScreenshotLimits {
    /// Create screenshot limits with default values.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the maximum allowed image width in pixels.
    #[must_use]
    pub const fn with_max_width(mut self, max_width: u32) -> Self {
        self.max_width = max_width;
        self
    }

    /// Set the maximum allowed image height in pixels.
    #[must_use]
    pub const fn with_max_height(mut self, max_height: u32) -> Self {
        self.max_height = max_height;
        self
    }

    /// Set the maximum number of viewport tiles allowed for stitched capture.
    #[must_use]
    pub const fn with_max_tile_count(mut self, max_tile_count: u32) -> Self {
        self.max_tile_count = max_tile_count;
        self
    }

    /// Set the maximum allowed PNG byte length.
    #[must_use]
    pub const fn with_max_png_bytes(mut self, max_png_bytes: usize) -> Self {
        self.max_png_bytes = max_png_bytes;
        self
    }

    /// Set the maximum retries when layout shifts during screenshot capture.
    #[must_use]
    pub const fn with_max_stability_retries(mut self, retries: u32) -> Self {
        self.max_stability_retries = retries;
        self
    }

    /// Set the wait interval between screenshot stability retries.
    #[must_use]
    pub const fn with_stability_retry_delay(mut self, delay: Duration) -> Self {
        self.stability_retry_delay = delay;
        self
    }

    /// Enable or disable rejecting screenshots that overlap visible password inputs.
    #[must_use]
    pub const fn with_check_passwords(mut self, check: bool) -> Self {
        self.check_passwords = check;
        self
    }

    /// Check that every configured limit is strictly positive.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when any limit is zero.
    pub fn validate(&self) -> Result<()> {
        if self.max_width == 0 {
            return Err(BrowserError::Protocol {
                code: 0,
                message: "ScreenshotLimits.max_width must be greater than zero".into(),
            });
        }
        if self.max_height == 0 {
            return Err(BrowserError::Protocol {
                code: 0,
                message: "ScreenshotLimits.max_height must be greater than zero".into(),
            });
        }
        if self.max_tile_count == 0 {
            return Err(BrowserError::Protocol {
                code: 0,
                message: "ScreenshotLimits.max_tile_count must be greater than zero".into(),
            });
        }
        if self.max_png_bytes == 0 {
            return Err(BrowserError::Protocol {
                code: 0,
                message: "ScreenshotLimits.max_png_bytes must be greater than zero".into(),
            });
        }
        Ok(())
    }

    /// Verify that a decoded PNG payload fits within the configured byte and dimension caps.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when the payload or dimensions exceed the limits.
    pub fn check_png(&self, png_bytes: &[u8], width: u32, height: u32) -> Result<()> {
        if png_bytes.len() > self.max_png_bytes {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!(
                    "screenshot PNG payload of {} bytes exceeds max_png_bytes {}",
                    png_bytes.len(),
                    self.max_png_bytes
                ),
            });
        }
        if width > self.max_width {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!(
                    "screenshot width {width} exceeds max_width {}",
                    self.max_width
                ),
            });
        }
        if height > self.max_height {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!(
                    "screenshot height {height} exceeds max_height {}",
                    self.max_height
                ),
            });
        }
        Ok(())
    }
}

/// Requested browser screenshot capture mode.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScreenshotMode {
    /// Capture the current visible viewport without scrolling.
    Viewport,
    /// Capture a single rectangle in Cascading Style Sheets (CSS) pixels.
    Clip(Rect),
    /// Capture the full document in one bounded beyond-viewport shot.
    FullPage,
    /// Capture bounded viewport tiles while scrolling and restore scroll offsets.
    Stitched,
    /// Resolve one element by CSS selector, scroll it into view, and capture its bounds.
    Element {
        /// CSS selector that identifies the target element.
        selector: String,
    },
}

/// Captured browser screenshot bytes and provenance metadata.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ScreenshotCapture {
    /// Capture mode requested by the caller.
    pub mode: ScreenshotMode,
    /// Raw encoded PNG bytes returned by the browser.
    pub png_bytes: Vec<u8>,
    /// Verified PNG image width in pixels.
    pub width: u32,
    /// Verified PNG image height in pixels.
    pub height: u32,
    /// Device scale factor reported by the browser page during capture.
    pub device_scale_factor: f64,
    /// Applied CSS pixel clip rectangle, when a clip bounded the capture.
    pub clip: Option<Rect>,
    /// Number of viewport tiles captured (1 for single-shot captures).
    pub tile_count: u32,
}

/// Normalize a CSS pixel clip rectangle before sending it to the browser.
///
/// Negative extents flip the origin so width and height become positive.
/// Coordinates round to whole CSS pixels.
///
/// # Errors
/// Returns [`BrowserError::Protocol`] when any coordinate is non-finite or when
/// the normalized rectangle has zero width or zero height.
pub fn normalize_clip(rect: Rect) -> Result<Rect> {
    if !rect.x.is_finite()
        || !rect.y.is_finite()
        || !rect.width.is_finite()
        || !rect.height.is_finite()
    {
        return Err(BrowserError::Protocol {
            code: 0,
            message: "screenshot clip coordinates must be finite numbers".into(),
        });
    }

    let (x, width) = if rect.width < 0.0 {
        (rect.x + rect.width, -rect.width)
    } else {
        (rect.x, rect.width)
    };
    let (y, height) = if rect.height < 0.0 {
        (rect.y + rect.height, -rect.height)
    } else {
        (rect.y, rect.height)
    };

    let normalized = Rect {
        x: x.round(),
        y: y.round(),
        width: width.round(),
        height: height.round(),
    };

    if normalized.is_empty() {
        return Err(BrowserError::Protocol {
            code: 0,
            message: "screenshot clip must have positive width and height".into(),
        });
    }

    Ok(normalized)
}

/// Decode and validate width and height from raw PNG bytes.
///
/// This function checks the 8-byte PNG signature, validates the leading IHDR
/// chunk length and type, and rejects empty, truncated, or zero-sized images.
///
/// # Errors
/// Returns [`BrowserError::Protocol`] when the bytes are not a valid PNG header.
pub fn decode_png_dimensions(png_bytes: &[u8]) -> Result<(u32, u32)> {
    if png_bytes.len() < MIN_PNG_IHDR_BYTES {
        return Err(BrowserError::Protocol {
            code: 0,
            message: format!(
                "PNG payload too short: expected at least {MIN_PNG_IHDR_BYTES} bytes, got {}",
                png_bytes.len()
            ),
        });
    }

    if png_bytes[..8] != PNG_SIGNATURE {
        return Err(BrowserError::Protocol {
            code: 0,
            message: "invalid PNG signature".into(),
        });
    }

    let ihdr_len = u32::from_be_bytes([png_bytes[8], png_bytes[9], png_bytes[10], png_bytes[11]]);
    if ihdr_len != PNG_IHDR_DATA_LEN {
        return Err(BrowserError::Protocol {
            code: 0,
            message: format!(
                "invalid PNG IHDR chunk length: expected {PNG_IHDR_DATA_LEN}, got {ihdr_len}"
            ),
        });
    }

    if &png_bytes[12..16] != b"IHDR" {
        return Err(BrowserError::Protocol {
            code: 0,
            message: "missing PNG IHDR chunk at header offset".into(),
        });
    }

    let width = u32::from_be_bytes([png_bytes[16], png_bytes[17], png_bytes[18], png_bytes[19]]);
    let height = u32::from_be_bytes([png_bytes[20], png_bytes[21], png_bytes[22], png_bytes[23]]);

    if width == 0 || height == 0 {
        return Err(BrowserError::Protocol {
            code: 0,
            message: format!("PNG dimensions must be positive, got {width}x{height}"),
        });
    }

    Ok((width, height))
}

/// Lightweight layout and frame-revision snapshot taken before and after capture.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LayoutSnapshot {
    /// Horizontal viewport scroll offset in CSS pixels.
    pub scroll_x: f64,
    /// Vertical viewport scroll offset in CSS pixels.
    pub scroll_y: f64,
    /// Document scroll width in CSS pixels.
    pub doc_width: f64,
    /// Document scroll height in CSS pixels.
    pub doc_height: f64,
    /// Viewport width in CSS pixels.
    pub viewport_width: f64,
    /// Viewport height in CSS pixels.
    pub viewport_height: f64,
    /// Reactive or layout revision counter observed in the page.
    pub frame_revision: u64,
}

/// Bracket a screenshot capture with before and after layout snapshots.
///
/// Retries up to `limits.max_stability_retries` when layout or frame revision
/// shifts during capture. Returns [`BrowserError::UnstableScreenshot`] if the
/// page never stabilizes.
///
/// # Errors
/// Returns any layout-read or capture error, or [`BrowserError::UnstableScreenshot`].
pub fn capture_with_stability_bracket<T, FRead, FCap, FWait>(
    limits: &ScreenshotLimits,
    mut read_layout: FRead,
    mut capture: FCap,
    mut wait: FWait,
) -> Result<T>
where
    FRead: FnMut() -> Result<LayoutSnapshot>,
    FCap: FnMut() -> Result<T>,
    FWait: FnMut(Duration),
{
    let total_attempts = limits.max_stability_retries.saturating_add(1);
    let mut last_reason = String::new();
    for attempt in 1..=total_attempts {
        let before = read_layout()?;
        let captured = capture()?;
        let after = read_layout()?;
        if before == after {
            return Ok(captured);
        }
        last_reason = format!(
            "before(scroll=({:.1},{:.1}), doc=({:.1}x{:.1}), rev={}) != after(scroll=({:.1},{:.1}), doc=({:.1}x{:.1}), rev={})",
            before.scroll_x,
            before.scroll_y,
            before.doc_width,
            before.doc_height,
            before.frame_revision,
            after.scroll_x,
            after.scroll_y,
            after.doc_width,
            after.doc_height,
            after.frame_revision,
        );
        if attempt < total_attempts && !limits.stability_retry_delay.is_zero() {
            wait(limits.stability_retry_delay);
        }
    }
    Err(BrowserError::UnstableScreenshot {
        attempts: total_attempts,
        reason: last_reason,
    })
}

/// One visible `<input type="password">` element discovered before screenshot capture.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PasswordFieldOverlap {
    /// Concise selector or descriptor for the password input.
    pub selector: String,
    /// Bounding box in viewport CSS pixels.
    pub bounds: Rect,
}

/// Reject a screenshot when any visible password input overlaps `clip` (or the viewport when `clip` is `None`).
///
/// # Errors
/// Returns [`BrowserError::Protocol`] naming the overlapping password input.
pub fn check_password_overlap(clip: Option<Rect>, fields: &[PasswordFieldOverlap]) -> Result<()> {
    for field in fields {
        if field.bounds.is_empty() {
            continue;
        }
        let overlaps = match clip {
            None => true,
            Some(c) => {
                field.bounds.x < c.x + c.width
                    && field.bounds.x + field.bounds.width > c.x
                    && field.bounds.y < c.y + c.height
                    && field.bounds.y + field.bounds.height > c.y
            }
        };
        if overlaps {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!(
                    "screenshot blocked by check_passwords: visible password input '{}' overlaps capture region",
                    field.selector
                ),
            });
        }
    }
    Ok(())
}
