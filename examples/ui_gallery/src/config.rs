//! Configurable scan, refresh, and storage bounds.

use foundation_context::Duration;

use crate::GalleryError;

/// Limits and intervals shared by all gallery hosts.
#[derive(Clone, Debug)]
pub struct GalleryConfig {
    /// Number of references in a cursor page. The default is 24.
    pub page_size: u32,
    /// Number of neighbours to validate on each side. The default is three.
    pub validation_radius: u32,
    /// Deepest folder the scanner can visit. Level zero is the root. The default is 15.
    pub folder_depth: u32,
    /// Number of accepted Local entries per repository write. The default is 24.
    pub import_batch_size: usize,
    /// Time between scheduled Server checks. The default is 15 minutes.
    pub refresh_interval: Duration,
    /// Time a message remains visible without input. The default is 2.5 seconds.
    pub bubble_duration: Duration,
    /// Time between attempts after a source failure. The default is two seconds.
    pub retry_delay: Duration,
    /// Maximum attempts per Server snapshot check. The default is three.
    pub snapshot_attempts: u32,
    /// Maximum attempts per Server image and version. The default is three.
    pub image_attempts: u32,
    /// Maximum duration of one transfer. The default is 120 seconds.
    /// This matches the minimum read timeout in `foundation_http`.
    pub request_timeout: Duration,
    /// Maximum number of references in one snapshot. The default is 10,000.
    pub max_snapshot_references: usize,
    /// Maximum total byte count for snapshot reference values. The default is eight mebibytes.
    pub max_snapshot_bytes: usize,
    /// Maximum byte count for one image body. The default is ten mebibytes.
    /// This matches the `foundation_http` server body limit.
    pub max_image_bytes: u64,
}

impl Default for GalleryConfig {
    fn default() -> Self {
        Self {
            page_size: 24,
            validation_radius: 3,
            folder_depth: 15,
            import_batch_size: 24,
            refresh_interval: Duration::from_mins(15),
            bubble_duration: Duration::from_millis(2500),
            retry_delay: Duration::from_secs(2),
            snapshot_attempts: 3,
            image_attempts: 3,
            request_timeout: Duration::from_mins(2),
            max_snapshot_references: 10_000,
            max_snapshot_bytes: 8 * 1024 * 1024,
            max_image_bytes: 10 * 1024 * 1024,
        }
    }
}

impl GalleryConfig {
    /// Set the maximum depth relative to the selected folder.
    #[must_use]
    pub fn with_folder_depth(mut self, depth: u32) -> Self {
        self.folder_depth = depth;
        self
    }

    /// Set the number of records in a thumbnail page.
    #[must_use]
    pub fn with_page_size(mut self, size: u32) -> Self {
        self.page_size = size;
        self
    }

    /// Set the delay and attempt limits for the two retry paths.
    #[must_use]
    pub fn with_retries(mut self, delay: Duration, snapshot: u32, image: u32) -> Self {
        self.retry_delay = delay;
        self.snapshot_attempts = snapshot;
        self.image_attempts = image;
        self
    }

    /// Set the number of nearby Local references to validate on each side.
    #[must_use]
    pub fn with_validation_radius(mut self, radius: u32) -> Self {
        self.validation_radius = radius;
        self
    }

    /// Set the number of Local entries committed per import batch.
    #[must_use]
    pub fn with_import_batch_size(mut self, size: usize) -> Self {
        self.import_batch_size = size;
        self
    }

    /// Set the interval between scheduled snapshot checks.
    #[must_use]
    pub fn with_refresh_interval(mut self, interval: Duration) -> Self {
        self.refresh_interval = interval;
        self
    }

    /// Set the time before a message disappears.
    #[must_use]
    pub fn with_bubble_duration(mut self, duration: Duration) -> Self {
        self.bubble_duration = duration;
        self
    }

    /// Set the time allowed for a snapshot or image transfer attempt.
    #[must_use]
    pub fn with_request_timeout(mut self, timeout: Duration) -> Self {
        self.request_timeout = timeout;
        self
    }

    /// Set the snapshot metadata and image transfer bounds.
    #[must_use]
    pub fn with_transfer_limits(
        self,
        references: usize,
        snapshot_bytes: usize,
        image_bytes: u64,
    ) -> Self {
        Self {
            max_snapshot_references: references,
            max_snapshot_bytes: snapshot_bytes,
            max_image_bytes: image_bytes,
            ..self
        }
    }

    pub(crate) fn validate(&self) -> Result<(), GalleryError> {
        if self.page_size == 0
            || self.import_batch_size == 0
            || self.max_image_bytes == 0
            || self.max_snapshot_references == 0
            || self.max_snapshot_bytes == 0
        {
            return Err(GalleryError::InvalidConfig(
                "A storage or page limit is zero",
            ));
        }
        if self.snapshot_attempts == 0 || self.image_attempts == 0 {
            return Err(GalleryError::InvalidConfig("An attempt limit is zero"));
        }
        if self.refresh_interval.is_zero() || self.request_timeout.is_zero() {
            return Err(GalleryError::InvalidConfig(
                "A refresh or request interval is zero",
            ));
        }
        if self
            .validation_radius
            .checked_mul(2)
            .and_then(|size| size.checked_add(1))
            .is_none()
        {
            return Err(GalleryError::InvalidConfig(
                "The validation window is too large",
            ));
        }
        Ok(())
    }
}
