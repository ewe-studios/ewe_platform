//! Private Cloudflare R2 bucket adapter for directory backups.

use crate::shared::cloudflare::backup::BackupBucket;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::{BoxByteStream, BoxFuture};
use foundation_compact::SendWrapper;
use futures::StreamExt;

/// A bucket binding supplied by the Worker host.
pub struct WorkerBackupBucket(SendWrapper<worker::Bucket>);

impl WorkerBackupBucket {
    /// Use a private bucket that only the host can access.
    #[must_use]
    pub fn new(bucket: worker::Bucket) -> Self {
        Self(SendWrapper::new(bucket))
    }
}

fn failure(error: worker::Error) -> SandboxError {
    SandboxError::Io {
        op: "backup bucket".into(),
        message: error.to_string(),
    }
}

impl BackupBucket for WorkerBackupBucket {
    fn create(&self, key: String, chunk: Vec<u8>) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(SendWrapper::new(async move {
            self.0
                .put(key, chunk)
                .only_if(worker::Conditional {
                    etag_does_not_match: Some("*".into()),
                    ..Default::default()
                })
                .execute()
                .await
                .map_err(failure)?
                .ok_or_else(|| SandboxError::Io {
                    op: "backup bucket".into(),
                    message: "backup part already exists".into(),
                })?;
            Ok(())
        }))
    }

    fn read(&self, key: String) -> BoxFuture<'_, SandboxResult<BoxByteStream>> {
        Box::pin(SendWrapper::new(async move {
            let object = self
                .0
                .get(key)
                .execute()
                .await
                .map_err(failure)?
                .ok_or_else(|| SandboxError::NotFound {
                    what: "backup part".into(),
                })?;
            let body = object
                .body()
                .ok_or(SandboxError::StreamLost)?
                .stream()
                .map_err(failure)?
                .map(|part| part.map_err(|error| failure(error).into()));
            let stream: BoxByteStream = Box::pin(super::WasmSendStream(SendWrapper::new(body)));
            Ok(stream)
        }))
    }

    fn remove(&self, key: String) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(SendWrapper::new(async move {
            self.0
                .delete(key)
                .await
                .map_err(|error| failure(error).into())
        }))
    }
}
