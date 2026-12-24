//! Facts from a selected live window.

use std::{collections::BTreeMap, io};

use serde::{Deserialize, Serialize};

use crate::shared::{BodyCopy, Heading, Snapshot, SNAPSHOT_VERSION};

/// The platform interface that supplies the window facts.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum WindowSource {
    /// Web document measured through browser inspection.
    Web,
    /// GPUI window measured through the host accessibility service.
    Gpui,
    /// Android window measured through Android accessibility.
    Android,
    /// iOS window measured through `XCTest`.
    Ios,
}

impl WindowSource {
    fn surface(self) -> &'static str {
        match self {
            Self::Web => "web",
            Self::Gpui => "gpui",
            Self::Android => "android",
            Self::Ios => "ios",
        }
    }
}

/// The origin and unit of the element bounds.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CoordinateSpace {
    /// Points relative to the host screen origin.
    ScreenPoints,
    /// Pixels relative to the host screen origin.
    ScreenPixels,
    /// Points relative to the selected window origin.
    WindowPoints,
    /// Pixels relative to the selected window origin.
    WindowPixels,
    /// Cascading Style Sheets (CSS) pixels relative to the browser viewport origin.
    CssPixels,
}

/// A measured value or the reason why the adapter cannot supply it.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "status", content = "value", rename_all = "kebab-case")]
pub enum Fact<T> {
    /// The observer supplies the value.
    Measured(T),
    /// The observer cannot supply the value.
    Unknown(Unavailable),
}

/// A limit on the evidence supplied by the observer.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Unavailable {
    /// The observer does not report the requested element.
    ElementNotReported,
    /// The observer does not report the element bounds.
    BoundsNotReported,
    /// The observer does not report the hit-test bounds separately from accessibility bounds.
    HitBoundsNotReported,
    /// The observer does not report a platform role for the control.
    RoleNotReported,
    /// The observer does not report supported actions for the control.
    ActionsNotReported,
    /// The observer does not report keyboard focus order.
    FocusOrderNotReported,
    /// The observer does not report interactive control state.
    StateNotReported,
    /// The host does not support the requested capability.
    CapabilityUnsupported,
    /// The observer has no complete set of semantic heading levels.
    HeadingLevelsNotReported,
    /// The observer cannot distinguish prose and list separators.
    BodyCopyStructureNotReported,
    /// The caller does not supply an image.
    CaptureNotRequested,
}

/// Bounds in the coordinate space supplied with the window.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// A named accessibility element returned by the platform.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ReportedElement {
    pub text: String,
    pub bounds: Option<Bounds>,
}

/// The identity and named elements read from one selected window.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct WindowReport {
    pub window: String,
    pub elements: BTreeMap<String, ReportedElement>,
}

/// The requested measurements for one named element.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ElementFacts {
    pub text: Fact<String>,
    pub bounds: Fact<Bounds>,
}

/// The area that the image represents.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CaptureScope {
    /// The image contains the visible browser page viewport.
    BrowserViewport,
    /// The image contains the selected window.
    SelectedWindow,
    /// The image contains the display, which can include other windows.
    FullDisplay,
}

/// The origin and measured pixel size of a Portable Network Graphics (PNG) capture.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct Capture {
    pub scope: CaptureScope,
    pub width: u32,
    pub height: u32,
}

impl Capture {
    /// Read the dimensions from the PNG header.
    ///
    /// # Errors
    /// Returns an error when the header is incomplete or invalid.
    pub fn read_png_header(mut reader: impl io::Read, scope: CaptureScope) -> io::Result<Self> {
        let mut header = [0; 16];
        let mut width = [0; 4];
        let mut height = [0; 4];
        reader.read_exact(&mut header)?;
        reader.read_exact(&mut width)?;
        reader.read_exact(&mut height)?;
        let width = u32::from_be_bytes(width);
        let height = u32::from_be_bytes(height);
        if &header != b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR" || width == 0 || height == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid PNG header",
            ));
        }
        Ok(Self {
            scope,
            width,
            height,
        })
    }
}

/// Measurements with their platform identity and limits.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct WindowFacts {
    pub version: u32,
    pub source: WindowSource,
    pub target: String,
    pub window: String,
    pub coordinates: CoordinateSpace,
    pub elements: BTreeMap<String, ElementFacts>,
    pub capture: Fact<Capture>,
    pub headings: Fact<Vec<Heading>>,
    pub body_copy: Fact<BodyCopy>,
}

impl WindowFacts {
    /// Record requested values from a native window report.
    #[must_use]
    pub fn from_report(
        source: WindowSource,
        target: impl Into<String>,
        coordinates: CoordinateSpace,
        report: WindowReport,
        requested: &[&str],
        capture: Option<Capture>,
    ) -> Self {
        let WindowReport { window, elements } = report;
        let elements = requested
            .iter()
            .map(|&name| {
                let facts = elements.get(name).map_or(
                    ElementFacts {
                        text: Fact::Unknown(Unavailable::ElementNotReported),
                        bounds: Fact::Unknown(Unavailable::ElementNotReported),
                    },
                    |element| ElementFacts {
                        text: Fact::Measured(element.text.clone()),
                        bounds: element.bounds.map_or(
                            Fact::Unknown(Unavailable::BoundsNotReported),
                            Fact::Measured,
                        ),
                    },
                );
                (name.to_owned(), facts)
            })
            .collect();
        Self {
            version: SNAPSHOT_VERSION,
            source,
            target: target.into(),
            window,
            coordinates,
            elements,
            capture: capture.map_or(
                Fact::Unknown(Unavailable::CaptureNotRequested),
                Fact::Measured,
            ),
            headings: Fact::Unknown(Unavailable::HeadingLevelsNotReported),
            body_copy: Fact::Unknown(Unavailable::BodyCopyStructureNotReported),
        }
    }

    /// Give the shared rules the observations that their contract supports.
    #[must_use]
    pub fn rule_snapshot(&self) -> Snapshot {
        let mut notes = Vec::new();
        let headings = match &self.headings {
            Fact::Measured(headings) => Some(headings.clone()),
            Fact::Unknown(_) => {
                notes.push("The window observer does not report semantic heading levels.".into());
                None
            }
        };
        let body_copy = match &self.body_copy {
            Fact::Measured(copy) => Some(copy.clone()),
            Fact::Unknown(_) => {
                notes.push("The window observer does not report prose structure.".into());
                None
            }
        };
        Snapshot {
            version: self.version,
            surface: self.source.surface().into(),
            target: self.target.clone(),
            document: Some(self.window.clone()),
            headings,
            body_copy,
            containers: None,
            typography: None,
            geometry: None,
            paint: None,
            notes,
        }
    }
}
