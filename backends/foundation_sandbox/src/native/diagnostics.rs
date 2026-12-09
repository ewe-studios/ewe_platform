//! Private control plane diagnostics.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use foundation_core::valtron::block_on_future_scoped;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::{AsyncVfsFile as _, VfsError, VfsResult};
use tracing::level_filters::LevelFilter;
use tracing::Dispatch;

/// Size and verbosity of the control plane log.
#[derive(Clone, Copy, Debug)]
pub struct ServerLogConfig {
    /// Maximum event level. The default is DEBUG.
    pub level: LevelFilter,
    /// Rotate after this many bytes. The default is 8 MiB.
    pub max_bytes: u64,
    /// Keep one previous log when enabled.
    pub keep_previous: bool,
}

impl Default for ServerLogConfig {
    fn default() -> Self {
        Self {
            level: LevelFilter::DEBUG,
            max_bytes: 8 * 1024 * 1024,
            keep_previous: true,
        }
    }
}

/// Writes only explicit diagnostic events to the scoped subscriber.
#[derive(Clone)]
pub struct ServerLog(Dispatch);

impl ServerLog {
    /// Open the log under the resolved sandbox directory.
    ///
    /// # Errors
    /// Returns the operating system error if the private file cannot open.
    pub async fn open(files: &NativeFs, root: &Path, config: ServerLogConfig) -> VfsResult<Self> {
        let directory = root.join("logs");
        let path = directory.to_str().ok_or_else(|| VfsError::InvalidPath {
            path: directory.display().to_string(),
        })?;
        let files = files
            .open_owned_directory_async(path.to_owned(), true, 0o077)
            .await?
            .ok_or_else(|| VfsError::NotFound {
                path: path.to_owned(),
            })?;
        files
            .open_owned_file_async("/server.log".to_owned())
            .await?;
        files
            .open_owned_file_async("/server.lock".to_owned())
            .await?;
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_target(false)
            .with_max_level(config.level)
            .with_writer(move || EventWriter {
                bytes: Vec::new(),
                files: files.clone(),
                config,
            })
            .finish();
        Ok(Self(Dispatch::new(subscriber)))
    }

    /// Return the log location for the resolved sandbox directory.
    #[must_use]
    pub fn path(root: &Path) -> PathBuf {
        root.join("logs/server.log")
    }

    /// Record one safe event. Do not pass request contents or raw errors.
    pub fn event(
        &self,
        level: tracing::Level,
        stage: &'static str,
        detail: impl std::fmt::Display,
    ) {
        tracing::dispatcher::with_default(&self.0, || match level {
            tracing::Level::ERROR => {
                foundation_logging::error!(stage, result = %detail, "sandbox control");
            }
            tracing::Level::WARN => {
                foundation_logging::warn!(stage, result = %detail, "sandbox control");
            }
            tracing::Level::INFO => {
                foundation_logging::info!(stage, result = %detail, "sandbox control");
            }
            tracing::Level::DEBUG => {
                foundation_logging::debug!(stage, result = %detail, "sandbox control");
            }
            _ => {
                foundation_logging::trace!(stage, result = %detail, "sandbox control");
            }
        });
    }
}

struct EventWriter {
    bytes: Vec<u8>,
    files: NativeFs,
    config: ServerLogConfig,
}

impl Write for EventWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.bytes.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl EventWriter {
    fn append(&mut self) -> VfsResult<()> {
        let lock =
            block_on_future_scoped(self.files.open_owned_file_async("/server.lock".to_owned()))?;
        lock.lock_exclusive_blocking()?;
        block_on_future_scoped(async {
            let mut file = self
                .files
                .open_owned_file_async("/server.log".to_owned())
                .await?;
            let size = file.size_async().await?;
            let offset = if size < self.config.max_bytes {
                size
            } else {
                if self.config.keep_previous {
                    drop(file);
                    self.files
                        .rename_entry_async("/server.log".to_owned(), "/server.log.1".to_owned())
                        .await?;
                    file = self
                        .files
                        .open_owned_file_async("/server.log".to_owned())
                        .await?;
                } else {
                    file.truncate_async(0).await?;
                }
                0
            };
            file.write_all_at_async(std::mem::take(&mut self.bytes), offset)
                .await
        })
    }
}

impl Drop for EventWriter {
    fn drop(&mut self) {
        if !self.bytes.is_empty() {
            if let Err(error) = self.append() {
                eprintln!(
                    "ewe_sandbox: cannot write {}: {error}",
                    self.files.root().join("server.log").display()
                );
            }
        }
    }
}
