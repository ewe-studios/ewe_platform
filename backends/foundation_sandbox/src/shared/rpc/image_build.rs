//! Messages for image builds accepted by the sandbox control service.

use serde::{Deserialize, Serialize};

use crate::shared::guest_deploy::WorkloadBegin;
use crate::shared::spec::ImageRef;

/// The identifier that a caller reuses after it disconnects.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageBuildOperation {
    /// A caller-generated operation identifier.
    pub id: String,
}

impl ImageBuildOperation {
    /// Check the portable receipt format before selecting a build record.
    #[must_use]
    pub fn valid_receipt(value: &str) -> bool {
        value.len() == 32
            && value
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    }
}

/// The metadata that precedes the build context.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageBuildBegin {
    /// The retry identifier.
    pub operation: ImageBuildOperation,
    /// The manifest and digest of the complete program archive.
    pub context: WorkloadBegin,
}

/// Transfers a build context in bounded chunks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[allow(clippy::large_enum_variant, reason = "one upload carries one manifest")]
pub enum ImageBuildUpload {
    /// The first message of the build upload.
    Begin(ImageBuildBegin),
    /// Part of the compressed program archive.
    Chunk(Vec<u8>),
}

/// The state or retained result of an accepted build.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum ImageBuildEvent {
    /// The service still owns the build.
    Running,
    /// The published image.
    Ready { image: ImageRef },
    /// The build failed before it could return an image.
    Failed { message: String },
    /// The caller or host stopped the build.
    Cancelled,
    /// The host's execution budget elapsed.
    TimedOut,
    /// The host no longer retains the result.
    Expired,
}
