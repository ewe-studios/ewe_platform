//! Gallery identities, collection rules, and view data.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::{GalleryConfig, GalleryError};

/// The identity of one gallery on this device.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(transparent)]
pub struct GalleryId(pub String);

impl From<&str> for GalleryId {
    fn from(value: &str) -> Self {
        Self(value.into())
    }
}

impl From<String> for GalleryId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

/// The source of an image. Server copies keep the Server origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageOrigin {
    /// Images from the server.
    Server,
    /// Private files selected on this device.
    Local,
}

impl ImageOrigin {
    pub(crate) fn group(self) -> i64 {
        match self {
            Self::Server => 0,
            Self::Local => 1,
        }
    }

    pub(crate) fn from_group(group: i64) -> Result<Self, GalleryError> {
        match group {
            0 => Ok(Self::Server),
            1 => Ok(Self::Local),
            _ => Err(GalleryError::Storage("Unknown image origin".into())),
        }
    }
}

/// A stable image key scoped by source and gallery.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct ImageId {
    /// Source group.
    pub origin: ImageOrigin,
    /// Key within the source group.
    pub key: String,
}

impl ImageId {
    /// Make a Server image identity.
    pub fn server(key: impl Into<String>) -> Self {
        Self {
            origin: ImageOrigin::Server,
            key: key.into(),
        }
    }

    /// Make a private Local image identity.
    pub fn local(key: impl Into<String>) -> Self {
        Self {
            origin: ImageOrigin::Local,
            key: key.into(),
        }
    }
}

/// A Server image version. An identity can have several versions over time.
pub type ImageVersion = String;

/// A host-owned rendering resource key.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(transparent)]
pub struct AssetKey(pub String);

/// One entry in the complete Server snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct ServerReference {
    /// Stable identity assigned by the server.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Version assigned by the server.
    pub version: ImageVersion,
    /// Location where the host can request the image.
    #[serde(alias = "url")]
    pub location: String,
}

/// A private file that the host may read.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct LocalCandidate {
    /// Stable identity assigned by the private file provider.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Private provider reference. Keep it on this device.
    pub token: String,
}

/// Values tracked when a Local file enters the validation window.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct LocalFingerprint {
    /// File modification time in milliseconds.
    pub modified_ms: i64,
    /// File size in bytes.
    pub size: u64,
    /// Checksum of the file contents.
    pub checksum: String,
}

/// A Local file and its last validated content.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct LocalReference {
    /// Private reference and stable identity.
    pub file: LocalCandidate,
    /// Last validated file properties.
    pub fingerprint: LocalFingerprint,
    /// Host-local rendering resource.
    pub asset: AssetKey,
}

/// Local images to add in the order the user supplied them.
pub type LocalBatch = Vec<LocalReference>;

/// An available image that the host can render.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct GalleryItem {
    /// Stable identity.
    pub id: ImageId,
    /// Display name.
    pub name: String,
    /// Host-local rendering resource.
    pub asset: AssetKey,
}

/// Bookmark for an available image at one collection revision.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct GalleryCursor {
    pub(crate) gallery: GalleryId,
    pub(crate) revision: i64,
    pub(crate) id: ImageId,
    pub(crate) ordinal: i64,
}

/// A request for a bounded portion of the gallery.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PageRequest {
    /// Read from the beginning.
    First,
    /// Read earlier images before this cursor.
    Before(GalleryCursor),
    /// Read later images after this cursor.
    After(GalleryCursor),
}

/// A bounded page in gallery display order.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct GalleryPage {
    /// Available images in this page.
    pub items: Vec<GalleryItem>,
    /// Read before the first item in the page when present.
    pub previous: Option<GalleryCursor>,
    /// Read after the last item in the page when present.
    pub next: Option<GalleryCursor>,
}

/// How the current image moves after an arrow action.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    /// Select the image before the current image.
    Previous,
    /// Select the image after the current image.
    Next,
}

/// Theme saved for each gallery.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    /// Light theme.
    #[default]
    Light,
    /// Dark theme.
    Dark,
}

/// The sync ring state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncStatus {
    /// The server is unavailable or has not answered yet.
    #[default]
    Offline,
    /// A Server check is in progress.
    Syncing,
    /// The last Server check succeeded.
    Synced,
}

/// Identity used to dismiss exactly one message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(transparent)]
pub struct MessageId(pub u64);

/// A gallery message which leaves the controls available.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct GalleryMessage {
    /// Identifier for the current message.
    pub id: MessageId,
    /// Text to show in the message.
    pub text: String,
}

/// The view data published together to the host.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct GalleryViewState {
    /// The selected image, if any.
    pub selection: Option<GalleryItem>,
    /// Zero-based position of the selected image.
    pub position: Option<u64>,
    /// Number of available images in the gallery.
    pub available_count: u64,
    /// The thumbnail page near the selected image.
    pub visible: GalleryPage,
    /// True when the user can move to an earlier image.
    pub can_go_back: bool,
    /// True when the user can move to a later image.
    pub can_go_forward: bool,
    /// The active theme.
    pub theme: Theme,
    /// The state of the sync ring.
    pub sync: SyncStatus,
    /// The visible message, if any.
    pub message: Option<GalleryMessage>,
    /// Direction for an arrow-initiated selection change.
    pub transition: Option<Direction>,
}

/// The presentation values saved across application launches.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct SavedViewState {
    /// The stable identity of the selected image.
    pub selected: Option<ImageId>,
    /// The selected image's last zero-based position.
    pub position: Option<u64>,
    /// The saved theme.
    pub theme: Theme,
}

/// The reason a Server snapshot check starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefreshTrigger {
    /// The user opens a gallery.
    Open,
    /// The refresh interval ends.
    Scheduled,
    /// The user selects the sync ring.
    Manual,
    /// A failed snapshot check is retried.
    Retry,
}

/// Result of checking and loading Server images.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RefreshOutcome {
    /// The server supplied a changed ordering snapshot.
    pub changed: bool,
    /// Number of new Server references in this check.
    pub added: usize,
}

/// Result of adding a batch of Local images.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppendOutcome {
    /// Number of newly available Local entries.
    pub added: usize,
}

/// Collection rules shared by the application services.
#[derive(Clone, Debug, Default)]
pub struct GalleryModel;

impl GalleryModel {
    pub(crate) fn validate_reference(
        reference: &ServerReference,
        identities: &mut HashSet<String>,
        bytes: &mut usize,
        config: &GalleryConfig,
    ) -> Result<(), GalleryError> {
        let fields = [
            &reference.id,
            &reference.name,
            &reference.version,
            &reference.location,
        ];
        if fields.iter().any(|value| value.trim().is_empty()) {
            return Err(GalleryError::InvalidSnapshot(
                "A reference has an empty value",
            ));
        }
        if identities.len() >= config.max_snapshot_references {
            return Err(GalleryError::Limit("Server snapshot references"));
        }
        for value in fields {
            *bytes = bytes.saturating_add(value.len());
        }
        if *bytes > config.max_snapshot_bytes {
            return Err(GalleryError::Limit("Server snapshot bytes"));
        }
        if !identities.insert(reference.id.clone()) {
            return Err(GalleryError::InvalidSnapshot(
                "A Server identity occurs twice",
            ));
        }
        Ok(())
    }
}
