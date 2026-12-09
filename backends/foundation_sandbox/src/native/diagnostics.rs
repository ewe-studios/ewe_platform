//! Private control plane diagnostics.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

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
    pub fn open(root: &Path, config: ServerLogConfig) -> io::Result<Self> {
        let path = Self::path(root);
        private_directory(&root.join("logs"))?;
        open_private(&path)?;
        let lock = std::sync::Arc::new(path.with_extension("lock"));
        let path = std::sync::Arc::new(path);
        open_private(lock.as_ref())?;
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_target(false)
            .with_max_level(config.level)
            .with_writer(move || EventWriter {
                bytes: Vec::new(),
                path: path.clone(),
                lock: lock.clone(),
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
    path: std::sync::Arc<PathBuf>,
    lock: std::sync::Arc<PathBuf>,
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
    fn append(&self) -> io::Result<()> {
        let lock = open_private(&self.lock)?;
        lock.lock()?;
        let mut file = open_private(&self.path)?;
        if file.metadata()?.len() >= self.config.max_bytes {
            if self.config.keep_previous {
                drop(file);
                std::fs::rename(self.path.as_ref(), self.path.with_extension("log.1"))?;
                file = open_private(&self.path)?;
            } else {
                file.set_len(0)?;
            }
        }
        file.write_all(&self.bytes)
    }
}

impl Drop for EventWriter {
    fn drop(&mut self) {
        if !self.bytes.is_empty() {
            if let Err(error) = self.append() {
                eprintln!("ewe_sandbox: cannot write {}: {error}", self.path.display());
            }
        }
    }
}

fn private_directory(path: &Path) -> io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(path)?;
    private_metadata(&std::fs::symlink_metadata(path)?, true)
}

fn open_private(path: &Path) -> io::Result<File> {
    if let Some(metadata) = std::fs::symlink_metadata(path).map(Some).or_else(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            Ok(None)
        } else {
            Err(error)
        }
    })? {
        private_metadata(&metadata, false)?;
    }
    let mut options = OpenOptions::new();
    options.create(true).append(true).read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    let file = options.open(path)?;
    private_metadata(&file.metadata()?, false)?;
    Ok(file)
}

fn private_metadata(metadata: &std::fs::Metadata, directory: bool) -> io::Result<()> {
    let correct_type = if directory {
        metadata.is_dir()
    } else {
        metadata.is_file()
    };
    #[cfg(unix)]
    let private = {
        use std::os::unix::fs::MetadataExt;
        // SAFETY: geteuid takes no arguments.
        let uid = unsafe { libc::geteuid() };
        metadata.uid() == uid && metadata.mode().trailing_zeros() >= 6
    };
    #[cfg(not(unix))]
    let private = true;
    if correct_type && private {
        return Ok(());
    }
    Err(io::Error::new(
        io::ErrorKind::PermissionDenied,
        "expected an owner-only log path",
    ))
}
