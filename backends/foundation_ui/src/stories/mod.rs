//! Embedded story assets and shared story definitions.
//!
//! Enable the `stories` feature to access [`EmbeddedDirectory`], [`ExplorerMedia`],
//! and the [`explorer`] module.

extern crate alloc;

// `EmbedDirectoryAs` expands a `FileData` implementation that names `Vec`.
#[allow(unused_imports)]
use alloc::vec::Vec;

use foundation_macros::EmbedDirectoryAs;
pub use foundation_nostd::embeddable::{
    DirectoryData, EmbeddableDirectory, FileInfo, StaticDirectoryData,
};

pub mod explorer;

/// Read-only view over a compile-time embedded asset directory.
///
/// Wraps any type that derives [`EmbedDirectoryAs`] with `#[always_embed]` and
/// returns static byte slices without heap allocation.
#[derive(Clone, Copy, Debug)]
pub struct EmbeddedDirectory {
    metadata: &'static [FileInfo],
    data: &'static [StaticDirectoryData],
}

impl EmbeddedDirectory {
    /// Create a directory view from an [`EmbeddableDirectory`] type.
    #[must_use]
    pub const fn from_embedded<D: EmbeddableDirectory>() -> Self {
        Self {
            metadata: D::FILES_METADATA,
            data: D::FILES_DATA,
        }
    }

    /// Return the embedded bytes for `path`, or `None` when no file matches.
    ///
    /// Accepts a path relative to the embedded directory, with or without a
    /// leading `/` or the directory name prefix.
    #[must_use]
    pub fn get(&self, path: &str) -> Option<&'static [u8]> {
        let normalized = normalize_path(path);
        if normalized.is_empty() {
            return None;
        }
        self.metadata
            .iter()
            .zip(self.data.iter())
            .find(|(info, _)| {
                !info.is_directory
                    && (info.source_path == normalized
                        || info.source_path_from_parent == normalized)
            })
            .map(|(_, entry)| entry.3)
    }

    /// Return `true` when `path` matches an embedded file in this directory.
    #[must_use]
    pub fn contains(&self, path: &str) -> bool {
        self.get(path).is_some()
    }

    /// Return the [`FileInfo`] metadata for `path`, or `None` when no file matches.
    #[must_use]
    pub fn info(&self, path: &str) -> Option<&'static FileInfo> {
        let normalized = normalize_path(path);
        if normalized.is_empty() {
            return None;
        }
        self.metadata.iter().find(|info| {
            !info.is_directory
                && (info.source_path == normalized || info.source_path_from_parent == normalized)
        })
    }

    /// Iterate over the relative paths of all embedded files in this directory.
    pub fn list(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.metadata
            .iter()
            .filter(|info| !info.is_directory)
            .map(|info| info.source_path)
    }

    /// Iterate over `(path, bytes)` pairs for all embedded files in this directory.
    pub fn entries(&self) -> impl Iterator<Item = (&'static str, &'static [u8])> + '_ {
        self.metadata
            .iter()
            .zip(self.data.iter())
            .filter(|(info, _)| !info.is_directory)
            .map(|(info, entry)| (info.source_path, entry.3))
    }

    /// Return the number of embedded files in this directory.
    #[must_use]
    pub fn len(&self) -> usize {
        self.metadata
            .iter()
            .filter(|info| !info.is_directory)
            .count()
    }

    /// Return `true` when this directory contains no embedded files.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

fn normalize_path(path: &str) -> &str {
    path.strip_prefix('/').unwrap_or(path)
}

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

    /// Return the embedded bytes for `path`, or `None` when no file matches.
    #[must_use]
    pub fn get(&self, path: &str) -> Option<&'static [u8]> {
        Self::directory().get(path)
    }

    /// Return `true` when `path` matches an embedded media file.
    #[must_use]
    pub fn contains(&self, path: &str) -> bool {
        Self::directory().contains(path)
    }

    /// Return the [`FileInfo`] metadata for `path`, or `None` when no file matches.
    #[must_use]
    pub fn info(&self, path: &str) -> Option<&'static FileInfo> {
        Self::directory().info(path)
    }

    /// Iterate over the relative paths of all embedded media files.
    pub fn list(&self) -> impl Iterator<Item = &'static str> {
        EXPLORER_MEDIA.list()
    }

    /// Iterate over `(path, bytes)` pairs for all embedded media files.
    pub fn entries(&self) -> impl Iterator<Item = (&'static str, &'static [u8])> {
        EXPLORER_MEDIA.entries()
    }

    /// Return the number of embedded media files.
    #[must_use]
    pub fn len(&self) -> usize {
        Self::directory().len()
    }

    /// Return `true` when no media files are embedded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        Self::directory().is_empty()
    }
}
