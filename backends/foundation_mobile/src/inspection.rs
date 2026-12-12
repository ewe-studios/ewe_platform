//! Read Android and iOS window reports for the shared inspection contract.

use std::{
    io::{self, Read},
    path::Path,
};

use foundation_inspect::window::{
    Capture, CaptureScope, CoordinateSpace, WindowFacts, WindowReport, WindowSource,
};

/// Read the text that an XCTest observation attached.
///
/// # Errors
/// Returns the file read error.
pub fn read_text_attachment(path: impl AsRef<Path>) -> io::Result<String> {
    std::fs::read_to_string(path)
}

/// The platform that produced the report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    /// Android accessibility with an optional display capture.
    Android,
    /// XCTest with an optional capture of its selected window.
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
