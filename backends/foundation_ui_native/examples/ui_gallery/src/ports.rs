//! Side effects that a host installs before it opens a gallery.

use std::{future::Future, pin::Pin, sync::Arc};

use futures_util::Stream;

use crate::{
    AssetKey, GalleryError, GalleryId, GalleryItem, GalleryPage, GalleryViewState, ImageId,
    LocalCandidate, LocalFingerprint, LocalReference, PageRequest, SavedViewState, ServerReference,
};

/// A stream of validated transfer units or an error.
#[cfg(not(target_family = "wasm"))]
pub type GalleryStream<T> = Pin<Box<dyn Stream<Item = Result<T, GalleryError>> + Send>>;

/// A stream of validated transfer units or an error on the browser thread.
#[cfg(target_family = "wasm")]
pub type GalleryStream<T> = Pin<Box<dyn Stream<Item = Result<T, GalleryError>>>>;

/// Gallery work that a native host can run in the background.
#[cfg(not(target_family = "wasm"))]
pub type GalleryTask = Pin<Box<dyn Future<Output = ()> + Send>>;

/// Gallery work that a browser host can run on its application thread.
#[cfg(target_family = "wasm")]
pub type GalleryTask = Pin<Box<dyn Future<Output = ()>>>;

/// The result of checking a snapshot validator.
pub enum SnapshotResponse {
    /// The snapshot is unchanged.
    Unchanged,
    /// The server returned the complete ordered references.
    Changed {
        /// The new snapshot validator.
        validator: String,
        /// References in server order. A stream error prevents publication.
        references: GalleryStream<ServerReference>,
    },
}

/// An image content type and the bytes from its source.
pub struct ImageBody {
    /// Advertised media type.
    pub media_type: String,
    /// Ordered image body chunks.
    pub chunks: GalleryStream<Vec<u8>>,
}

/// Source of conditional snapshots and Server image bodies.
#[cfg_attr(target_family = "wasm", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_family = "wasm"), async_trait::async_trait)]
pub trait ServerSnapshotSource: Send + Sync {
    /// Check the snapshot with the last committed validator.
    async fn snapshot(
        &self,
        gallery: &GalleryId,
        validator: Option<&str>,
    ) -> Result<SnapshotResponse, GalleryError>;

    /// Start a successful image response after checking its status.
    async fn image(
        &self,
        gallery: &GalleryId,
        reference: &ServerReference,
    ) -> Result<ImageBody, GalleryError>;
}

/// Stores complete Server images across launches.
#[cfg_attr(target_family = "wasm", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_family = "wasm"), async_trait::async_trait)]
pub trait ServerImageCache: Send + Sync {
    /// Stage the stream, validate the image, then publish it as one ready asset.
    ///
    /// Remove the staging data on error or cancellation. Apply the byte limit
    /// before each write. Return a stable key that can be used after reopen.
    async fn publish(
        &self,
        gallery: &GalleryId,
        reference: &ServerReference,
        body: ImageBody,
        maximum_bytes: u64,
    ) -> Result<AssetKey, GalleryError>;

    /// Remove the unreferenced ready asset. Success includes an absent asset.
    async fn remove(&self, gallery: &GalleryId, asset: &AssetKey) -> Result<(), GalleryError>;
}

/// Result of inspecting a Local image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocalRead {
    /// The file still matches its last validated properties.
    Unchanged,
    /// The provider verified a new or changed image.
    Ready {
        /// New tracked file properties.
        fingerprint: LocalFingerprint,
        /// Its ready rendering resource.
        asset: AssetKey,
    },
    /// The file is missing, inaccessible, or invalid as an image.
    Unavailable,
}

/// Picker and file operations for a private device.
#[cfg_attr(target_family = "wasm", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_family = "wasm"), async_trait::async_trait)]
pub trait LocalImageSource: Send + Sync {
    /// Pick several files in the current folder. A cancelled picker returns no stream.
    async fn pick_images(
        &self,
        gallery: &GalleryId,
    ) -> Result<Option<GalleryStream<LocalCandidate>>, GalleryError>;

    /// Pick and scan a folder in the background.
    ///
    /// Start at level zero. Skip symbolic links, revisited directories, and hidden names.
    async fn pick_folder(
        &self,
        gallery: &GalleryId,
        maximum_depth: u32,
    ) -> Result<Option<GalleryStream<LocalCandidate>>, GalleryError>;

    /// Read the tracked properties of a selected or nearby file.
    ///
    /// If any tracked property differs, validate the replacement before returning it.
    async fn inspect(
        &self,
        gallery: &GalleryId,
        file: &LocalCandidate,
        previous: Option<&LocalFingerprint>,
    ) -> Result<LocalRead, GalleryError>;
}

/// Receives view updates in their commit order.
pub trait GalleryObserver: Send + Sync {
    /// Send a complete update to the host without waiting for its rendering work.
    fn changed(&self, gallery: &GalleryId, state: &GalleryViewState);
}

/// Schedules background work through the host runtime.
pub trait GalleryTasks: Send + Sync {
    /// Start a job without waiting for it to finish.
    fn spawn(&self, task: GalleryTask);
}

/// Separate storage boundary for presentation state.
#[cfg_attr(target_family = "wasm", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_family = "wasm"), async_trait::async_trait)]
pub trait GalleryViewStateStore: Send + Sync {
    /// Load the state saved for this gallery.
    async fn load(&self, gallery: &GalleryId) -> Result<Option<SavedViewState>, GalleryError>;

    /// Replace the saved state for this gallery.
    async fn save(&self, gallery: &GalleryId, state: &SavedViewState) -> Result<(), GalleryError>;
}

/// Where the view requests a selection.
#[derive(Clone, Debug)]
pub enum SelectionRequest {
    /// Keep an available identity or apply the saved position fallback.
    Restore(SavedViewState),
    /// Look up one exact identity.
    Find(ImageId),
}

/// Available gallery selection and its adjacent image references.
#[derive(Clone, Debug)]
pub struct AnchoredPage {
    /// The selected item and its zero-based position.
    pub selected: Option<(GalleryItem, u64)>,
    /// Number of available images before pagination.
    pub available_count: u64,
    /// The page around the requested selection.
    pub page: GalleryPage,
    /// The nearest earlier available image.
    pub previous: Option<ImageId>,
    /// The nearest later available image.
    pub next: Option<ImageId>,
    /// A nearer Server image before the selection still needs a load.
    pub pending_previous: bool,
    /// A nearer Server image after the selection still needs a load.
    pub pending_next: bool,
}

/// The Server validator and its local publication sequence.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SnapshotMarker {
    /// Transport validator for the saved snapshot.
    pub validator: Option<String>,
    /// Publication sequence. Local changes do not move this sequence.
    pub generation: i64,
}

/// Effects of committing a complete Server reference snapshot.
#[derive(Clone, Debug, Default)]
pub struct SnapshotCommit {
    /// Count of newly introduced Server identities.
    pub added: usize,
    /// Keys of ready assets with no remaining reference.
    pub retired: Vec<AssetKey>,
}

/// Location of a bounded Server image load.
#[derive(Clone, Debug)]
pub enum PendingScope {
    /// Start near the first image.
    First,
    /// Load around an existing selection.
    Around(ImageId),
    /// Load before this image.
    Before(ImageId),
    /// Load after this image.
    After(ImageId),
}

/// A Server version which is ready to load or retry.
#[derive(Clone, Debug)]
pub struct PendingImage {
    /// Reference and version to load.
    pub reference: ServerReference,
}

/// The outcome to persist after loading a Server version.
#[derive(Clone, Debug)]
pub enum ServerLoadResult {
    /// The version is ready.
    Ready(AssetKey),
    /// The version has used all attempts for this launch.
    Exhausted,
}

/// The effect of recording one Server image result.
#[derive(Clone, Debug)]
pub struct ServerImageCommit {
    /// True when this exact version is still in the snapshot.
    pub applied: bool,
    /// Prior ready copy, when the commit no longer needs it.
    pub retired: Option<AssetKey>,
}

/// Model storage. The repository holds complete references and pages their projection.
#[cfg_attr(target_family = "wasm", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_family = "wasm"), async_trait::async_trait)]
pub trait GalleryRepository: Send + Sync {
    /// Read the Server publication sequence and validator together.
    async fn snapshot_marker(&self, gallery: &GalleryId) -> Result<SnapshotMarker, GalleryError>;

    /// Replace Server references only if the publication sequence still matches.
    ///
    /// Update the sequence and validator in the same transaction. Preserve Local rows.
    async fn publish_snapshot(
        &self,
        gallery: &GalleryId,
        marker: &SnapshotMarker,
        validator: &str,
        references: &[ServerReference],
    ) -> Result<SnapshotCommit, GalleryError>;

    /// Read one page of the available gallery.
    async fn page(
        &self,
        gallery: &GalleryId,
        request: &PageRequest,
        limit: u32,
    ) -> Result<GalleryPage, GalleryError>;

    /// Resolve an identity or saved position and return bounded neighbours.
    async fn anchor(
        &self,
        gallery: &GalleryId,
        request: &SelectionRequest,
        radius: u32,
    ) -> Result<AnchoredPage, GalleryError>;

    /// Make exhausted versions eligible again at application launch.
    async fn reopen_failures(&self, gallery: &GalleryId) -> Result<(), GalleryError>;

    /// Read pending Server versions from one bounded range of snapshot ordinals.
    async fn pending_images(
        &self,
        gallery: &GalleryId,
        scope: &PendingScope,
        limit: u32,
    ) -> Result<Vec<PendingImage>, GalleryError>;

    /// Record the result if this image version is still current.
    async fn finish_image(
        &self,
        gallery: &GalleryId,
        reference: &ServerReference,
        result: ServerLoadResult,
    ) -> Result<ServerImageCommit, GalleryError>;

    /// Append new Local entries in input order and report the number added.
    async fn append_local(
        &self,
        gallery: &GalleryId,
        batch: &[LocalReference],
    ) -> Result<usize, GalleryError>;

    /// Read the private reference of one available Local entry.
    async fn local_reference(
        &self,
        gallery: &GalleryId,
        id: &ImageId,
    ) -> Result<Option<LocalReference>, GalleryError>;

    /// Update the private reference after the near-window validation completes.
    ///
    /// Protect a newer update by applying the result only to the reference inspected.
    async fn finish_local(
        &self,
        gallery: &GalleryId,
        reference: &LocalReference,
        result: LocalRead,
    ) -> Result<(), GalleryError>;
}

/// The typed Gallery environment stored in the host context.
#[derive(Clone)]
pub struct GalleryEnv {
    /// Model metadata and ordered pages.
    pub repository: Arc<dyn GalleryRepository>,
    /// Durable selection and theme.
    pub views: Arc<dyn GalleryViewStateStore>,
    /// Server requests and body streams.
    pub server: Arc<dyn ServerSnapshotSource>,
    /// Device-local Server copies.
    pub cache: Arc<dyn ServerImageCache>,
    /// Private device file operations.
    pub local: Arc<dyn LocalImageSource>,
    /// Host view updates.
    pub observer: Arc<dyn GalleryObserver>,
    /// Host background execution.
    pub tasks: Arc<dyn GalleryTasks>,
}
