//! Read Android and iOS window reports for the shared inspection contract.

use std::{
    io::{self, Read},
    path::Path,
};

use foundation_inspect::window::{
    Capture, CaptureScope, CoordinateSpace, WindowFacts, WindowReport, WindowSource,
};

/// Read the text that an `XCTest` observation attached.
///
/// # Errors
/// Returns the file read error.
pub fn read_text_attachment(path: impl AsRef<Path>) -> io::Result<String> {
    std::fs::read_to_string(path)
}

/// Read one pixel from a Portable Network Graphics (PNG) capture.
///
/// # Errors
/// Returns a decode error or an out-of-range pixel position.
pub fn sample_png_pixel(png: &[u8], x: u32, y: u32) -> io::Result<[u8; 3]> {
    let image = image::load_from_memory_with_format(png, image::ImageFormat::Png)
        .map_err(io::Error::other)?
        .to_rgb8();
    if x >= image.width() || y >= image.height() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the sample position lies outside the capture",
        ));
    }
    Ok(image.get_pixel(x, y).0)
}

/// Sample the middle of the left border of an element in a screen capture.
///
/// The bounds contain the left, top, right, and bottom edges in pixels.
///
/// # Errors
/// Returns an error for invalid bounds, an inset outside the element, or an unreadable pixel.
pub fn sample_left_border(png: &[u8], bounds: [i32; 4], inset: u32) -> io::Result<[u8; 3]> {
    let invalid = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "The border sample lies outside the element",
        )
    };
    let [left, top, right, bottom] = bounds;
    let x = left.checked_add_unsigned(inset).ok_or_else(invalid)?;
    if top >= bottom || x >= right {
        return Err(invalid());
    }
    let x = u32::try_from(x).map_err(|_| invalid())?;
    let y = u32::try_from(i32::midpoint(top, bottom)).map_err(|_| invalid())?;
    sample_png_pixel(png, x, y)
}

/// Return the first value whose expected color matches within the tolerance.
///
/// The caller supplies the expected colors and their classification values.
#[must_use]
pub fn classify_color<T: Copy>(
    actual: [u8; 3],
    expected: &[(T, [u8; 3])],
    tolerance: u8,
) -> Option<T> {
    expected
        .iter()
        .find(|(_, color)| {
            actual
                .iter()
                .zip(color)
                .all(|(actual, expected)| actual.abs_diff(*expected) <= tolerance)
        })
        .map(|(value, _)| *value)
}

/// Match a sampled color with the standard tolerance of 32 levels per channel.
#[must_use]
pub fn classify_border_color<T: Copy>(actual: [u8; 3], expected: &[(T, [u8; 3])]) -> Option<T> {
    classify_color(actual, expected, 32)
}

/// The platform that produced the report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    /// Android accessibility with an optional display capture.
    Android,
    /// `XCTest` with an optional capture of its selected window.
    Ios,
}

impl Device {
    /// Read a window report and an optional capture from the selected platform.
    ///
    /// # Errors
    /// Returns an error for an invalid report, missing window identity, or invalid capture.
    pub fn read_window(
        self,
        target: impl Into<String>,
        requested: &[&str],
        report: impl Read,
        capture: Option<&mut dyn Read>,
    ) -> io::Result<WindowFacts> {
        let report: WindowReport = serde_json::from_reader(report)?;
        if report.window.trim().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "missing window identity",
            ));
        }
        let (source, coordinates, scope) = match self {
            Self::Android => (
                WindowSource::Android,
                CoordinateSpace::ScreenPixels,
                CaptureScope::FullDisplay,
            ),
            Self::Ios => (
                WindowSource::Ios,
                CoordinateSpace::ScreenPoints,
                CaptureScope::SelectedWindow,
            ),
        };
        let capture = capture
            .map(|reader| Capture::read_png_header(reader, scope))
            .transpose()?;
        Ok(WindowFacts::from_report(
            source,
            target,
            coordinates,
            report,
            requested,
            capture,
        ))
    }
}
