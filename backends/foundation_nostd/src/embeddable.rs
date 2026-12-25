use crate::path::PurePath;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Debug, Clone)]
pub enum DataCompression {
    NONE,
    GZIP,
    BROTTLI,
}

#[derive(Debug, Clone)]
pub enum FsInfo {
    Dir(DirectoryInfo),
    File(OwnedFileInfo),
}

#[derive(Debug, Clone)]
pub struct DirectoryInfo {
    pub index: Option<usize>,
    pub dir_name: String,
    pub dir_path: String,
    pub root_dir: String,
    pub date_modified_since_unix_epoc: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct OwnedFileInfo {
    pub index: Option<usize>,
    pub source_file_path: String,
    pub source_name: String,
    pub source_path: String,
    pub source_path_from_parent: String,
    pub package_directory: String,
    pub e_tag: String,
    pub hash: String,
    pub mime_type: Option<String>,
    pub date_modified_since_unix_epoc: Option<i64>,
    pub is_directory: bool,
}

impl OwnedFileInfo {
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        index: Option<usize>,
        source_file_path: String,
        source_name: String,
        source_path: String,
        source_path_from_parent: String,
        package_directory: String,
        hash: String,
        e_tag: String,
        mime_type: Option<String>,
        date_modified: Option<i64>,
        is_directory: bool,
    ) -> Self {
        Self {
            is_directory,
            date_modified_since_unix_epoc: date_modified,
            source_file_path,
            package_directory,
            source_name,
            source_path,
            source_path_from_parent,
            index,
            e_tag,
            hash,
            mime_type,
        }
    }
}

#[derive(Debug, Clone)]
pub struct FileInfo {
    pub index: Option<usize>,
    pub source_file_path: &'static str,
    pub source_name: &'static str,
    pub source_path: &'static str,
    pub source_path_from_parent: &'static str,
    pub package_directory: &'static str,
    pub e_tag: &'static str,
    pub hash: &'static str,
    pub mime_type: Option<&'static str>,
    pub date_modified_since_unix_epoc: Option<i64>,
    pub is_directory: bool,
}

impl FileInfo {
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub const fn create(
        index: Option<usize>,
        source_file_path: &'static str,
        source_name: &'static str,
        source_path: &'static str,
        source_path_from_parent: &'static str,
        package_directory: &'static str,
        hash: &'static str,
        e_tag: &'static str,
        mime_type: Option<&'static str>,
        date_modified: Option<i64>,
        is_directory: bool,
    ) -> Self {
        Self {
            is_directory,
            source_file_path,
            date_modified_since_unix_epoc: date_modified,
            package_directory,
            source_name,
            source_path,
            source_path_from_parent,
            index,
            e_tag,
            hash,
            mime_type,
        }
    }

    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        index: Option<usize>,
        source_file_path: &'static str,
        source_name: &'static str,
        source_path: &'static str,
        source_path_from_parent: &'static str,
        package_directory: &'static str,
        hash: &'static str,
        e_tag: &'static str,
        mime_type: Option<&'static str>,
        date_modified: Option<i64>,
        is_directory: bool,
    ) -> Self {
        Self {
            is_directory,
            date_modified_since_unix_epoc: date_modified,
            source_file_path,
            package_directory,
            source_name,
            source_path,
            source_path_from_parent,
            index,
            e_tag,
            hash,
            mime_type,
        }
    }
}

pub trait HasCompression {
    /// [`compression`] returns the compression used for the file data.
    fn compression(&self) -> DataCompression;
}

pub trait FileData: HasCompression {
    /// [`read_utf8`] will return the data related to the File if its
    /// a file else returns None.
    fn read_utf8(&self) -> Option<Vec<u8>>;

    /// [`read_utf16`] will return the UTF16 data related to the File if its
    /// a file else returns None.
    fn read_utf16(&self) -> Option<Vec<u8>>;
}

/// [`EmbeddableFile`] defines a trait definition in a ``no_std`` environment where
/// the underlying data of the file are brought into the source tree via direct
/// replication of the underlying bytes for a file and basic meta-data (think:
/// ``date_modified``, ``etag``, and ``sha256`` hash of file content).
pub trait EmbeddableFile: FileData {
    /// [`get_info`] returns the related information for the self
    /// implementation of [`FileData`].
    fn info(&self) -> &FileInfo;
}

pub type StaticDirectoryData = (
    usize,
    &'static str,
    &'static str,
    &'static [u8],
    Option<&'static [u8]>,
);

pub trait DirectoryData: HasCompression {
    const FILES_DATA: &'static [StaticDirectoryData];

    /// [`get_utf8_for`] will return the data related to the File
    /// pointed to by source path str pointer the if its
    /// a file else returns None.
    fn get_utf8_for(&self, index: usize) -> Option<Vec<u8>> {
        Self::FILES_DATA.get(index).map(|(_, _, _, utf8_data, _)| {
            let mut data = Vec::with_capacity(utf8_data.len());
            data.extend_from_slice(utf8_data);
            data
        })
    }

    /// [`read_utf8_for`] will return the data related to the File
    /// pointed to by source path str pointer the if its
    /// a file else returns None.
    fn read_utf8_for(&self, source: &str) -> Option<Vec<u8>> {
        Self::FILES_DATA
            .iter()
            .find(|item| item.1 == source || item.2 == source)
            .map(|(_, _, _, utf8_data, _)| {
                let mut data = Vec::with_capacity(utf8_data.len());
                data.extend_from_slice(utf8_data);
                data
            })
    }

    /// [`get_utf16_for`] will return the UTF16 data related to the File
    /// pointed to by source path str pointer the if its
    /// a file else returns None.
    fn get_utf16_for(&self, index: usize) -> Option<Vec<u8>> {
        Self::FILES_DATA
            .get(index)
            .map(|(_, _, _, _, utf16_data)| {
                utf16_data.map(|inner| {
                    let mut data = Vec::with_capacity(inner.len());
                    data.extend_from_slice(inner);
                    data
                })
            })?
    }

    /// [`read_utf16_for`] will return the UTF16 data related to the File
    /// pointed to by source path str pointer the if its
    /// a file else returns None.
    fn read_utf16_for(&self, source: &str) -> Option<Vec<u8>> {
        Self::FILES_DATA
            .iter()
            .find(|item| item.1 == source || item.2 == source)
            .map(|(_, _, _, _, utf16_data)| {
                utf16_data.map(|inner| {
                    let mut data = Vec::with_capacity(inner.len());
                    data.extend_from_slice(inner);
                    data
                })
            })?
    }
}

pub trait EmbeddableDirectory: DirectoryData {
    const FILES_METADATA: &'static [FileInfo];

    /// Setups the core function to get all registered [`FileInfo`] for the
    /// embedded directory, you can modify this method to provide custom behaviors
    /// which other functions in the trait use.
    fn info_iter(&self) -> core::slice::Iter<'_, FileInfo> {
        Self::FILES_METADATA.iter()
    }

    /// [`info_for`] returns the related information for the file based on the provided
    /// source path string if it exists internal else returns None.
    ///
    /// All call the [`EmbeddableDirectory::info_iter`] method internally
    /// to get the iterator.
    fn info_for(&self, source: &str) -> Option<FileInfo> {
        self.info_iter()
            .find(|item| item.source_path == source || item.source_path_from_parent == source)
            .cloned()
    }

    /// [`info_under_directory`] returns the related source info which are under
    /// a giving directory.
    ///
    /// All call the [`EmbeddableDirectory::info_iter`] method internally
    /// to get the iterator.
    fn info_under_directory(&self, directory: &str) -> Vec<FileInfo> {
        self.info_iter()
            .filter(|item| {
                item.source_path.starts_with(directory)
                    || item.source_path_from_parent.starts_with(directory)
            })
            .cloned()
            .collect()
    }

    /// [`request_utf8`] returns the relevant data and information for giving file if available.
    /// with the utf8 data copied into the returned owned vec.
    ///
    /// All call the [`EmbeddableDirectory::info_iter`] method internally
    /// to get the iterator.
    fn request_utf8(&self, source: &str) -> Option<(Vec<u8>, Option<FileInfo>)> {
        match self
            .info_iter()
            .find(|item| item.source_path == source || item.source_path_from_parent == source)
        {
            Some(info) => match info.index {
                Some(index) => match self.get_utf8_for(index) {
                    Some(data) => Some((data, Some(info.clone()))),
                    None => self
                        .read_utf8_for(source)
                        .map(|data| (data, Some(info.clone()))),
                },
                None => self
                    .read_utf8_for(source)
                    .map(|data| (data, Some(info.clone()))),
            },
            None => self.read_utf8_for(source).map(|data| (data, None)),
        }
    }

    /// [`request_utf16`] returns the relevant data and information for giving file if available.
    /// with the utf16 data copied into the returned owned vec.
    ///
    /// All call the [`EmbeddableDirectory::info_iter`] method internally
    /// to get the iterator.
    fn request_utf16(&self, source: &str) -> Option<(Vec<u8>, Option<FileInfo>)> {
        match self
            .info_iter()
            .find(|item| item.source_path == source || item.source_path_from_parent == source)
        {
            Some(info) => match info.index {
                Some(index) => match self.get_utf16_for(index) {
                    Some(data) => Some((data, Some(info.clone()))),
                    None => self
                        .read_utf16_for(source)
                        .map(|data| (data, Some(info.clone()))),
                },
                None => self
                    .read_utf16_for(source)
                    .map(|data| (data, Some(info.clone()))),
            },
            None => self.read_utf16_for(source).map(|data| (data, None)),
        }
    }
}

const MAX_SCOPE_DEPTH: usize = 16;

struct AlwaysEmbedGuard<D: ?Sized>(core::marker::PhantomData<D>);

impl<D: EmbeddableDirectory> AlwaysEmbedGuard<D> {
    const CHECK: () = assert!(
        D::FILES_DATA.len() == D::FILES_METADATA.len() || D::FILES_METADATA.is_empty(),
        "EmbedDirectoryAs type must use #[always_embed] for EmbeddedDirectory"
    );
}

const fn trim_slashes(s: &'static str) -> &'static str {
    let mut bytes = s.as_bytes();
    while let Some((&b'/', rest)) = bytes.split_first() {
        bytes = rest;
    }
    while let Some((&b'/', rest)) = bytes.split_last() {
        bytes = rest;
    }
    match core::str::from_utf8(bytes) {
        Ok(trimmed) => trimmed,
        Err(_) => unreachable!(),
    }
}

/// Read-only zero-copy view over a compile-time embedded asset directory.
///
/// Wraps any type that derives `EmbedDirectoryAs` with `#[always_embed]` and
/// returns static byte slices without heap allocation. Supports optional
/// subdirectory scoping via [`EmbeddedDirectory::scoped`].
#[derive(Clone, Copy, Debug)]
pub struct EmbeddedDirectory {
    metadata: &'static [FileInfo],
    data: &'static [StaticDirectoryData],
    scopes: [&'static str; MAX_SCOPE_DEPTH],
    scope_len: usize,
    invalid_scope: bool,
}

impl EmbeddedDirectory {
    /// Create a directory view from an [`EmbeddableDirectory`] type.
    ///
    /// Enforces at compile time that the embedded type has static byte slices
    /// (`#[always_embed]` in debug builds).
    #[must_use]
    pub const fn from_embedded<D: EmbeddableDirectory>() -> Self {
        let () = AlwaysEmbedGuard::<D>::CHECK;
        Self {
            metadata: D::FILES_METADATA,
            data: D::FILES_DATA,
            scopes: [""; MAX_SCOPE_DEPTH],
            scope_len: 0,
            invalid_scope: false,
        }
    }

    /// Return a view scoped strictly to the subdirectory `prefix`.
    ///
    /// Leading and trailing `/` characters are trimmed. Nested calls narrow
    /// the scope further. Any `..` traversal or `\` separator produces an empty
    /// scope that matches no files.
    ///
    /// # Panics
    /// Panics when nested scoping exceeds the fixed maximum scope depth.
    #[must_use]
    pub const fn scoped(mut self, prefix: &'static str) -> Self {
        if self.invalid_scope
            || PurePath::from_str(prefix).has_parent_traversal()
            || contains_backslash(prefix.as_bytes())
        {
            self.invalid_scope = true;
            return self;
        }
        let trimmed = trim_slashes(prefix);
        if trimmed.is_empty() {
            return self;
        }
        assert!(
            self.scope_len < MAX_SCOPE_DEPTH,
            "EmbeddedDirectory scope depth exceeded"
        );
        self.scopes[self.scope_len] = trimmed;
        self.scope_len += 1;
        self
    }

    fn strip_scope(&self, source_path: &'static str) -> Option<&'static str> {
        if self.invalid_scope {
            return None;
        }
        let mut rest = source_path;
        for scope in &self.scopes[..self.scope_len] {
            rest = rest.strip_prefix(scope)?;
            rest = rest.strip_prefix('/')?;
        }
        if rest.is_empty() {
            return None;
        }
        Some(rest)
    }

    fn matches_path(&self, info: &FileInfo, normalized: &PurePath) -> bool {
        let Some(rel) = self.strip_scope(info.source_path) else {
            return false;
        };
        if PurePath::from_str(rel) == normalized {
            return true;
        }
        self.scope_len == 0 && PurePath::from_str(info.source_path_from_parent) == normalized
    }

    /// Return the embedded bytes for `path`, or `None` when no file matches.
    ///
    /// Accepts a path relative to the current directory view (with or without
    /// a leading `/`). Paths containing `..` or `\` are always rejected.
    #[must_use]
    pub fn get(&self, path: &str) -> Option<&'static [u8]> {
        let normalized = normalize_lookup_path(path)?;
        self.metadata
            .iter()
            .zip(self.data.iter())
            .find(|(info, _)| !info.is_directory && self.matches_path(info, normalized))
            .map(|(_, entry)| entry.3)
    }

    /// Return `true` when `path` matches an embedded file in this directory view.
    #[must_use]
    pub fn contains(&self, path: &str) -> bool {
        self.get(path).is_some()
    }

    /// Return the [`FileInfo`] metadata for `path`, or `None` when no file matches.
    #[must_use]
    pub fn info(&self, path: &str) -> Option<&'static FileInfo> {
        let normalized = normalize_lookup_path(path)?;
        self.metadata
            .iter()
            .find(|info| !info.is_directory && self.matches_path(info, normalized))
    }

    /// Iterate over the relative paths of all embedded files in this directory view.
    pub fn list(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.metadata
            .iter()
            .filter(|info| !info.is_directory)
            .filter_map(|info| self.strip_scope(info.source_path))
    }

    /// Iterate over `(path, bytes)` pairs for all embedded files in this directory view.
    pub fn entries(&self) -> impl Iterator<Item = (&'static str, &'static [u8])> + '_ {
        self.metadata
            .iter()
            .zip(self.data.iter())
            .filter(|(info, _)| !info.is_directory)
            .filter_map(|(info, entry)| {
                self.strip_scope(info.source_path)
                    .map(|path| (path, entry.3))
            })
    }

    /// Return the number of embedded files in this directory view.
    #[must_use]
    pub fn len(&self) -> usize {
        self.list().count()
    }

    /// Return `true` when this directory view contains no embedded files.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.list().next().is_none()
    }
}

const fn contains_backslash(bytes: &[u8]) -> bool {
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            return true;
        }
        i += 1;
    }
    false
}

fn normalize_lookup_path(path: &str) -> Option<&PurePath> {
    let pure = PurePath::from_str(path);
    if pure.has_parent_traversal() || contains_backslash(path.as_bytes()) {
        return None;
    }
    let stripped = pure.strip_prefix("/").unwrap_or(pure);
    if stripped.is_empty() {
        return None;
    }
    Some(stripped)
}
