//! Embedded story assets and shared story definitions.
//!
//! Enable the `stories` feature to access [`EmbeddedDirectory`], [`ExplorerMedia`],
//! and the [`explorer`] module.

use foundation_macros::EmbedDirectoryAs;
pub use foundation_nostd::embeddable::{
    DirectoryData, EmbeddableDirectory, EmbeddedDirectory, FileInfo, StaticDirectoryData,
};

pub mod explorer;

/// Embedded explorer media assets compiled from `assets/explorer-media/`.
#[derive(Clone, Copy, Debug, Default, EmbedDirectoryAs)]
#[source = "$CRATE/assets/explorer-media/"]
#[always_embed]
pub struct ExplorerMedia;

/// Constant [`EmbeddedDirectory`] view over [`ExplorerMedia`].
pub const EXPLORER_MEDIA: EmbeddedDirectory = EmbeddedDirectory::from_embedded::<ExplorerMedia>();

impl ExplorerMedia {
    /// Return the [`EmbeddedDirectory`] view for explorer media assets.
    #[must_use]
    pub const fn directory() -> EmbeddedDirectory {
        EXPLORER_MEDIA
    }
}
