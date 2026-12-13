//! Bind the Gallery application services to browser effects.

mod actions;
mod browser;
mod files;
mod picker;
mod snapshot;

use std::sync::{Arc, Mutex, PoisonError};

use foundation_context::{
    env::{EntropySource, Timer, TimerFuture},
    Ctx, Instant,
};
use foundation_db::{RusqliteConfig, RusqliteStore};
use futures_util::{stream, StreamExt};
use sha2::{Digest, Sha256};
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::spawn_local;

use crate::{
    ports::{
        GalleryEnv, GalleryObserver, GalleryStream, GalleryTask, GalleryTasks, ImageBody,
        LocalImageSource, LocalRead, ServerImageCache, ServerSnapshotSource, SnapshotResponse,
    },
    storage::{SqlGalleryStore, SNAPSHOT_BATCH_OVERHEAD},
    AssetKey, GalleryConfig, GalleryError, GalleryId, GalleryViewService, GalleryViewState,
    LocalCandidate, LocalFingerprint, ServerReference,
};

use browser::{publish_state, ByteReader};
use snapshot::SnapshotReader;

fn ui_error(error: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&error.to_string())
}

fn hex(bytes: &[u8]) -> String {
    let digits = b"0123456789abcdef";
    let mut result = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        result.push(char::from(digits[usize::from(byte >> 4)]));
        result.push(char::from(digits[usize::from(byte & 15)]));
    }
    result
}

#[derive(Debug)]
struct BrowserTimer;

impl Timer for BrowserTimer {
    fn sleep_until(&self, ctx: Ctx, deadline: Instant) -> TimerFuture {
        let (ready, done) = async_channel::bounded(1);
        spawn_local(async move {
            let clock = ctx.clock();
            loop {
                let wait = deadline.saturating_duration_since(clock.now());
                if wait.is_zero() {
                    break;
                }
                let milliseconds = i32::try_from(wait.as_millis()).unwrap_or(i32::MAX).max(1);
                if let Err(error) = browser::wait_for(milliseconds).await {
                    tracing::error!(%error, "Wait for the Gallery timer");
                    break;
                }
            }
            if let Err(error) = ready.try_send(()) {
                tracing::trace!(%error, "The Gallery timer is no longer in use");
            }
        });
        Box::pin(async move {
            if let Err(error) = done.recv().await {
                tracing::trace!(%error, "The Gallery timer channel closed");
            }
        })
    }
}

struct BrowserHost {
    maximum_image_bytes: u64,
    maximum_snapshot_bytes: usize,
    request_timeout_ms: u32,
    entropy: Arc<dyn EntropySource>,
    latest: Arc<Mutex<GalleryViewState>>,
}

impl GalleryObserver for BrowserHost {
    fn changed(&self, _gallery: &GalleryId, state: &GalleryViewState) {
        *self.latest.lock().unwrap_or_else(PoisonError::into_inner) = state.clone();
        publish_state();
    }
}

impl GalleryTasks for BrowserHost {
    fn spawn(&self, task: GalleryTask) {
        spawn_local(task);
    }
}

#[async_trait::async_trait(?Send)]
impl ServerSnapshotSource for BrowserHost {
    async fn snapshot(
        &self,
        gallery: &GalleryId,
        validator: Option<&str>,
    ) -> Result<SnapshotResponse, GalleryError> {
        let snapshot = browser::snapshot(gallery, validator, self.request_timeout_ms).await?;
        let Some((validator, body)) = snapshot else {
            return Ok(SnapshotResponse::Unchanged);
        };
        let reader = SnapshotReader::new(body, self.maximum_snapshot_bytes);
        let references = stream::try_unfold(reader, |mut reader| async move {
            Ok(reader.next().await?.map(|reference| (reference, reader)))
        });
        Ok(SnapshotResponse::Changed {
            validator,
            references: Box::pin(references),
        })
    }

    async fn image(
        &self,
        gallery: &GalleryId,
        reference: &ServerReference,
    ) -> Result<ImageBody, GalleryError> {
        let (media_type, reader) =
            browser::image(gallery, &reference.location, self.request_timeout_ms).await?;
        let chunks = stream::try_unfold(reader, |mut reader| async move {
            Ok(reader.next().await?.map(|bytes| (bytes, reader)))
        });
        Ok(ImageBody {
            media_type,
            chunks: Box::pin(chunks),
        })
    }
}

#[async_trait::async_trait(?Send)]
impl ServerImageCache for BrowserHost {
    async fn publish(
        &self,
        gallery: &GalleryId,
        reference: &ServerReference,
        mut body: ImageBody,
        maximum_bytes: u64,
    ) -> Result<AssetKey, GalleryError> {
        let key = files::cache_key(gallery, reference)?;
        let writer = files::CacheWriter::open(key, body.media_type, self.entropy.as_ref()).await?;
        let mut written = 0u64;
        while let Some(chunk) = body.chunks.next().await {
            let bytes = chunk?;
            written = written.saturating_add(bytes.len() as u64);
            if written > maximum_bytes {
                return Err(GalleryError::Limit("Server image bytes"));
            }
            writer.write(&bytes).await?;
        }
        writer.finish().await
    }

    async fn remove(&self, _gallery: &GalleryId, asset: &AssetKey) -> Result<(), GalleryError> {
        files::remove_cache(asset).await
    }
}

#[async_trait::async_trait(?Send)]
impl LocalImageSource for BrowserHost {
    async fn pick_images(
        &self,
        gallery: &GalleryId,
    ) -> Result<Option<GalleryStream<LocalCandidate>>, GalleryError> {
        picker::candidates(
            gallery.clone(),
            picker::Kind::Images,
            0,
            Arc::clone(&self.entropy),
        )
        .await
    }

    async fn pick_folder(
        &self,
        gallery: &GalleryId,
        depth: u32,
    ) -> Result<Option<GalleryStream<LocalCandidate>>, GalleryError> {
        picker::candidates(
            gallery.clone(),
            picker::Kind::Folder,
            depth,
            Arc::clone(&self.entropy),
        )
        .await
    }

    async fn inspect(
        &self,
        _gallery: &GalleryId,
        candidate: &LocalCandidate,
        previous: Option<&LocalFingerprint>,
    ) -> Result<LocalRead, GalleryError> {
        let Some(file) = files::local_file(&candidate.token).await? else {
            return Ok(LocalRead::Unavailable);
        };
        let size = browser::image_integer(file.size())?;
        if size > self.maximum_image_bytes {
            return Ok(LocalRead::Unavailable);
        }
        let mut reader = ByteReader::new(&file.stream())?;
        let mut checksum = Sha256::new();
        while let Some(chunk) = reader.next().await? {
            checksum.update(chunk);
        }
        let fingerprint = LocalFingerprint {
            modified_ms: browser::image_integer(file.last_modified())?,
            size,
            checksum: hex(&checksum.finalize()),
        };
        if previous == Some(&fingerprint) {
            return Ok(LocalRead::Unchanged);
        }
        match files::publish_local(&candidate.token, &file, &fingerprint.checksum).await {
            Ok(asset) => Ok(LocalRead::Ready { fingerprint, asset }),
            Err(error) => {
                tracing::debug!(%error, "Local image cannot be decoded");
                Ok(LocalRead::Unavailable)
            }
        }
    }
}

#[derive(Clone)]
struct BrowserGallery {
    view: GalleryViewService,
    gallery: GalleryId,
    latest: Arc<Mutex<GalleryViewState>>,
}

impl BrowserGallery {
    async fn open_in(ctx: Ctx, gallery: GalleryId, config: GalleryConfig) -> Result<Self, JsValue> {
        let request_timeout_ms =
            u32::try_from(config.request_timeout.as_millis()).map_err(ui_error)?;
        let entropy = ctx
            .env()
            .ok_or_else(|| ui_error(GalleryError::MissingEnvironment))?
            .entropy();
        let latest = Arc::default();
        let host = Arc::new(BrowserHost {
            maximum_image_bytes: config.max_image_bytes,
            maximum_snapshot_bytes: config.max_snapshot_bytes,
            request_timeout_ms,
            entropy,
            latest: Arc::clone(&latest),
        });
        let batch_limit = config
            .max_snapshot_references
            .saturating_add(SNAPSHOT_BATCH_OVERHEAD);
        let database = RusqliteConfig::opfs("ewe-gallery.sqlite3")
            .with_worker_module(format!("/app/{}", crate::SQLITE_WORKER_FILE))
            .with_max_batch_len(batch_limit);
        let provider = RusqliteStore::open(database, ctx.clone())
            .await
            .map_err(ui_error)?;
        let store = Arc::new(
            SqlGalleryStore::new(Arc::new(provider))
                .await
                .map_err(ui_error)?,
        );
        ctx.store(GalleryEnv {
            repository: store.clone(),
            views: store,
            server: host.clone(),
            cache: host.clone(),
            local: host.clone(),
            observer: host.clone(),
            tasks: host,
        });
        let view = GalleryViewService::new(ctx, config).map_err(ui_error)?;
        view.open(gallery.clone()).await.map_err(ui_error)?;
        Ok(Self {
            view,
            gallery,
            latest,
        })
    }
}
