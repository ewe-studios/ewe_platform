//! Inspect and remove Unix domain socket entries at the native kernel boundary.

use std::io;

/// Remove the named socket only while its device and inode match the bind.
pub(super) fn remove_original_socket(
    path: &std::path::Path,
    original: &std::fs::Metadata,
) -> io::Result<bool> {
    use std::os::unix::fs::{FileTypeExt as _, MetadataExt as _};

    match std::fs::symlink_metadata(path) {
        Ok(current)
            if current.file_type().is_socket()
                && current.dev() == original.dev()
                && current.ino() == original.ino() =>
        {
            std::fs::remove_file(path)?;
            Ok(true)
        }
        Ok(_) => Ok(false),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(true),
        Err(error) => Err(error),
    }
}
