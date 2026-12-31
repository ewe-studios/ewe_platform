//! Local filesystem [`CasBlobBackend`] using atomic temporary-file writes and renames.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::UNIX_EPOCH;

use foundation_storage::cas::{CasBlobBackend, CasError, CasFuture, CasObjectMeta};

const TEMP_FILE_PREFIX: &str = ".cas-tmp-";

/// Local filesystem [`CasBlobBackend`] rooted at one directory.
///
/// Writes write to a unique temporary file in the target shard directory, flush
/// it, and atomically rename it into place so readers never observe partial blobs.
#[derive(Debug)]
pub struct NativeFsCasBackend {
    root: PathBuf,
    temp_seq: AtomicU64,
}

impl NativeFsCasBackend {
    /// Creates a new [`NativeFsCasBackend`] rooted at `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            temp_seq: AtomicU64::new(0),
        }
    }

    /// Returns the filesystem root directory.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn resolve_key(&self, key: &str) -> Result<PathBuf, CasError> {
        if key.is_empty() {
            return Err(CasError::InvalidConfig {
                reason: "CAS key must not be empty".to_string(),
            });
        }
        if key.starts_with('/') || key.contains('\\') || key.contains('\0') {
            return Err(CasError::InvalidConfig {
                reason: format!("unsafe CAS key: {key}"),
            });
        }
        let mut path = self.root.clone();
        for segment in key.split('/') {
            if segment.is_empty() || segment == "." || segment == ".." {
                return Err(CasError::InvalidConfig {
                    reason: format!("unsafe CAS key segment in: {key}"),
                });
            }
            path.push(segment);
        }
        Ok(path)
    }

    fn next_temp_path(&self, parent: &Path) -> PathBuf {
        let seq = self.temp_seq.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        parent.join(format!("{TEMP_FILE_PREFIX}{pid}-{seq}"))
    }
}

fn modified_ms(meta: &fs::Metadata) -> Option<u64> {
    meta.modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|dur| u64::try_from(dur.as_millis()).unwrap_or(u64::MAX))
}

fn map_io_error(action: &str, key: &str, err: &io::Error) -> CasError {
    CasError::Backend {
        message: format!("native fs CAS {action} failed for '{key}': {err}"),
    }
}

fn path_to_key(root: &Path, full_path: &Path) -> Option<String> {
    let rel = full_path.strip_prefix(root).ok()?;
    let mut parts = Vec::new();
    for comp in rel.components() {
        parts.push(comp.as_os_str().to_str()?.to_string());
    }
    Some(parts.join("/"))
}

impl CasBlobBackend for NativeFsCasBackend {
    fn put<'a>(&'a self, key: &'a str, bytes: Vec<u8>) -> CasFuture<'a, ()> {
        Box::pin(async move {
            let target = self.resolve_key(key)?;
            let parent = target.parent().ok_or_else(|| CasError::Backend {
                message: format!("missing parent directory for CAS key '{key}'"),
            })?;
            fs::create_dir_all(parent).map_err(|err| map_io_error("create_dir_all", key, &err))?;

            let temp_path = self.next_temp_path(parent);
            let write_result = (|| -> io::Result<()> {
                let mut file = File::create(&temp_path)?;
                file.write_all(&bytes)?;
                file.flush()?;
                Ok(())
            })();

            if let Err(err) = write_result {
                let _ = fs::remove_file(&temp_path);
                return Err(map_io_error("write", key, &err));
            }

            if let Err(err) = fs::rename(&temp_path, &target) {
                let _ = fs::remove_file(&temp_path);
                if target.is_file() {
                    return Ok(());
                }
                return Err(map_io_error("rename", key, &err));
            }

            Ok(())
        })
    }

    fn get<'a>(&'a self, key: &'a str) -> CasFuture<'a, Vec<u8>> {
        Box::pin(async move {
            let target = self.resolve_key(key)?;
            match fs::read(&target) {
                Ok(bytes) => Ok(bytes),
                Err(err) if err.kind() == io::ErrorKind::NotFound => Err(CasError::NotFound {
                    key: key.to_string(),
                }),
                Err(err) => Err(map_io_error("read", key, &err)),
            }
        })
    }

    fn head<'a>(&'a self, key: &'a str) -> CasFuture<'a, Option<CasObjectMeta>> {
        Box::pin(async move {
            let target = self.resolve_key(key)?;
            match fs::metadata(&target) {
                Ok(meta) if meta.is_file() => Ok(Some(CasObjectMeta {
                    key: key.to_string(),
                    byte_length: meta.len(),
                    created_at_ms: modified_ms(&meta),
                })),
                Ok(_) => Ok(None),
                Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
                Err(err) => Err(map_io_error("metadata", key, &err)),
            }
        })
    }

    fn head_many<'a>(&'a self, keys: &'a [String]) -> CasFuture<'a, Vec<bool>> {
        Box::pin(async move {
            let mut results = Vec::with_capacity(keys.len());
            for key in keys {
                let target = self.resolve_key(key)?;
                match fs::metadata(&target) {
                    Ok(meta) => results.push(meta.is_file()),
                    Err(err) if err.kind() == io::ErrorKind::NotFound => results.push(false),
                    Err(err) => return Err(map_io_error("metadata", key, &err)),
                }
            }
            Ok(results)
        })
    }

    fn delete<'a>(&'a self, key: &'a str) -> CasFuture<'a, ()> {
        Box::pin(async move {
            let target = self.resolve_key(key)?;
            match fs::remove_file(&target) {
                Ok(()) => Ok(()),
                Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
                Err(err) => Err(map_io_error("delete", key, &err)),
            }
        })
    }

    fn list_prefix<'a>(&'a self, prefix: &'a str) -> CasFuture<'a, Vec<CasObjectMeta>> {
        Box::pin(async move {
            if !self.root.exists() {
                return Ok(Vec::new());
            }

            let mut results = Vec::new();
            let mut stack = vec![self.root.clone()];

            while let Some(dir) = stack.pop() {
                let entries = match fs::read_dir(&dir) {
                    Ok(entries) => entries,
                    Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
                    Err(err) => return Err(map_io_error("read_dir", prefix, &err)),
                };

                for entry in entries {
                    let entry =
                        entry.map_err(|err| map_io_error("read_dir_entry", prefix, &err))?;
                    let path = entry.path();
                    let file_name = entry.file_name();
                    if let Some(name) = file_name.to_str() {
                        if name.starts_with(TEMP_FILE_PREFIX) {
                            continue;
                        }
                    }

                    let file_type = entry
                        .file_type()
                        .map_err(|err| map_io_error("file_type", prefix, &err))?;
                    if file_type.is_dir() {
                        stack.push(path);
                    } else if file_type.is_file() {
                        let Some(key) = path_to_key(&self.root, &path) else {
                            continue;
                        };
                        if !key.starts_with(prefix) {
                            continue;
                        }
                        let meta = entry
                            .metadata()
                            .map_err(|err| map_io_error("metadata", &key, &err))?;
                        results.push(CasObjectMeta {
                            key,
                            byte_length: meta.len(),
                            created_at_ms: modified_ms(&meta),
                        });
                    }
                }
            }

            results.sort_by(|a, b| a.key.cmp(&b.key));
            Ok(results)
        })
    }
}
