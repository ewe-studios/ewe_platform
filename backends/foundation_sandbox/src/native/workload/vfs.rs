//! Byte adapters for the synchronous archive codec on the background worker.

use std::io::{self, Read, Write};

use foundation_nativeapis::shared::vfs::VfsFile;

/// Position-independent view of a virtual file.
pub(super) struct Cursor<F> {
    file: F,
    offset: u64,
}

impl<F> Cursor<F> {
    pub(super) fn new(file: F) -> Self {
        Self { file, offset: 0 }
    }
}

impl<F: VfsFile> Read for Cursor<F> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let count = self
            .file
            .read_at(bytes, self.offset)
            .map_err(io::Error::other)?;
        self.offset += count as u64;
        Ok(count)
    }
}

impl<F: VfsFile> Write for Cursor<F> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let count = self
            .file
            .write_at(bytes, self.offset)
            .map_err(io::Error::other)?;
        self.offset += count as u64;
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.sync_data().map_err(io::Error::other)
    }
}
