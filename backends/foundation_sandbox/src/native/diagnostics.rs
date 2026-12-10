//! Private control plane diagnostics.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use foundation_core::valtron::{from_future, send};
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::{AsyncVfsFile as _, VfsError, VfsResult};
use std::sync::{Arc, Mutex};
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
pub struct ServerLog {
    files: NativeFs,
    config: ServerLogConfig,
    append_order: Arc<futures::lock::Mutex<()>>,
}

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
        Ok(Self {
            files,
            config,
            append_order: Arc::new(futures::lock::Mutex::new(())),
        })
    }

    /// Return the log location for the resolved sandbox directory.
    #[must_use]
    pub fn path(root: &Path) -> PathBuf {
        root.join("logs/server.log")
    }

    /// Record one safe event. Do not pass request contents or raw errors.
    pub async fn event(
        &self,
        level: tracing::Level,
        stage: &'static str,
        detail: impl std::fmt::Display + Send,
    ) {
        if self.config.level < level {
            return;
        }
        let bytes = Arc::new(Mutex::new(Vec::new()));
        let capture = Arc::clone(&bytes);
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_target(false)
            .with_max_level(self.config.level)
            .with_writer(move || EventWriter(Arc::clone(&capture)))
            .finish();
        let dispatch = Dispatch::new(subscriber);
        tracing::dispatcher::with_default(&dispatch, || match level {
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
        let bytes = std::mem::take(
            &mut *bytes
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        if bytes.is_empty() {
            return;
        }
        let (complete, written) = futures::channel::oneshot::channel();
        let log = self.clone();
        if let Err(error) = send(from_future(async move {
            let result = log.append(bytes).await;
            let _ = complete.send(result);
        })) {
            eprintln!("ewe_sandbox: cannot queue a control log event: {error}");
            return;
        }
        match written.await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => eprintln!(
                "ewe_sandbox: cannot write {}: {error}",
                self.files.root().join("server.log").display()
            ),
            Err(error) => eprintln!("ewe_sandbox: the control log writer is unavailable: {error}"),
        }
    }
}

struct EventWriter(Arc<Mutex<Vec<u8>>>);

impl Write for EventWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl ServerLog {
    async fn append(&self, bytes: Vec<u8>) -> VfsResult<()> {
        let _order = self.append_order.lock().await;
        let _lock = self
            .files
            .open_owned_file_async("/server.lock".to_owned())
            .await?
            .lock_exclusive_async()
            .await?;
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
        file.write_all_at_async(bytes, offset).await
    }
}
