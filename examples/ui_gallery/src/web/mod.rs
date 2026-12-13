//! Bind the Gallery application services to browser effects.

mod actions;
mod snapshot;

use std::sync::{Arc, Mutex};

use foundation_context::{
    env::{Timer, TimerFuture},
    Ctx, Instant,
};
use foundation_db::core::{
    AsyncQueryStream, DataValue, QueryStore, SqlRow, StorageError, StorageResult,
};
use futures_util::{stream, StreamExt};
use js_sys::Uint8Array;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sha2::{Digest, Sha256};
use snapshot::SnapshotReader;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::{
    ports::{
        GalleryEnv, GalleryObserver, GalleryStream, GalleryTask, GalleryTasks, ImageBody,
        LocalImageSource, LocalRead, ServerImageCache, ServerSnapshotSource, SnapshotResponse,
    },
    storage::SqlGalleryStore,
    AssetKey, Direction, GalleryConfig, GalleryError, GalleryId, GalleryViewService,
    GalleryViewState, ImageId, LocalCandidate, LocalFingerprint, MessageId, PageRequest,
    ServerReference, Theme,
};

#[wasm_bindgen(raw_module = "./platform.js")]
extern "C" {
    #[wasm_bindgen(catch, js_name = sqliteOperation)]
    async fn sqlite_operation(request: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_name = configureTimeout)]
    fn configure_timeout(request_timeout_ms: u32);
    #[wasm_bindgen(js_name = waitFor)]
    async fn wait_for(milliseconds: u32);
    #[wasm_bindgen(js_name = publishState)]
    fn publish_state(json: &str);
    #[wasm_bindgen(catch, js_name = snapshot)]
    async fn browser_snapshot(gallery: &str, validator: Option<String>)
        -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = openServerImage)]
    async fn browser_image(gallery: &str, location: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = nextBytes)]
    async fn next_bytes(id: u32) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_name = closeBytes)]
    fn close_bytes(id: u32);
    #[wasm_bindgen(catch, js_name = beginCache)]
    async fn begin_cache(
        gallery: &str,
        identity: &str,
        version: &str,
        media_type: &str,
    ) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = writeCache)]
    async fn write_cache(id: u32, bytes: Uint8Array) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = finishCache)]
    async fn finish_cache(id: u32) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = abortCache)]
    async fn abort_cache(id: u32) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = removeCache)]
    async fn remove_cache(asset: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = openPicker)]
    async fn open_picker(gallery: &str, kind: &str, depth: u32) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = nextCandidate)]
    async fn next_candidate(id: u32) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_name = closePicker)]
    fn close_picker(id: u32);
    #[wasm_bindgen(catch, js_name = openLocal)]
    async fn open_local(token: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = finishLocal)]
    async fn finish_local(id: u32, token: &str, checksum: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_name = closeLocal)]
    fn close_local(id: u32);
}

fn js_error(error: &JsValue) -> String {
    error.as_string().unwrap_or_else(|| format!("{error:?}"))
}

fn js_string(value: &JsValue) -> Result<String, GalleryError> {
    value
        .as_string()
        .ok_or_else(|| GalleryError::Source("Expected a browser string.".into()))
}

fn js_id(value: &JsValue) -> Result<u32, GalleryError> {
    js_string(value)?
        .parse()
        .map_err(|error: std::num::ParseIntError| GalleryError::Source(error.to_string()))
}

fn ui_error(error: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&error.to_string())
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
                let milliseconds = u32::try_from(wait.as_millis())
                    .unwrap_or(u32::MAX)
                    .clamp(1, i32::MAX.unsigned_abs());
                wait_for(milliseconds).await;
            }
            let _ = ready.try_send(());
        });
        Box::pin(async move {
            let _ = done.recv().await;
        })
    }
}

#[derive(Debug)]
struct BrowserHost {
    maximum_image_bytes: u64,
    maximum_snapshot_bytes: usize,
    latest: Arc<Mutex<GalleryViewState>>,
}

impl GalleryObserver for BrowserHost {
    fn changed(&self, _gallery: &GalleryId, state: &GalleryViewState) {
        *self
            .latest
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = state.clone();
        match serde_json::to_string(state) {
            Ok(json) => publish_state(&json),
            Err(error) => tracing::error!(%error, "Encode browser gallery state"),
        }
    }
}

impl GalleryTasks for BrowserHost {
    fn spawn(&self, task: GalleryTask) {
        spawn_local(task);
    }
}

#[derive(Deserialize)]
struct SnapshotEnvelope {
    validator: String,
    id: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ServerStream {
    id: u32,
    media_type: String,
}

#[derive(Deserialize)]
struct LocalStream {
    id: u32,
    size: u64,
    modified: i64,
}

struct ByteReader(u32);

impl Drop for ByteReader {
    fn drop(&mut self) {
        close_bytes(self.0);
    }
}

impl ByteReader {
    async fn next(&self) -> Result<Option<Vec<u8>>, GalleryError> {
        let value = next_bytes(self.0)
            .await
            .map_err(|error| GalleryError::Image(js_error(&error)))?;
        Ok((!value.is_undefined()).then(|| Uint8Array::new(&value).to_vec()))
    }
}

#[async_trait::async_trait(?Send)]
impl ServerSnapshotSource for BrowserHost {
    async fn snapshot(
        &self,
        gallery: &GalleryId,
        validator: Option<&str>,
    ) -> Result<SnapshotResponse, GalleryError> {
        let value = browser_snapshot(&gallery.0, validator.map(str::to_owned))
            .await
            .map_err(|error| GalleryError::Source(js_error(&error)))?;
        let json = js_string(&value)?;
        if json.is_empty() {
            return Ok(SnapshotResponse::Unchanged);
        }
        let SnapshotEnvelope { validator, id } = serde_json::from_str(&json)?;
        let reader = SnapshotReader::new(ByteReader(id), self.maximum_snapshot_bytes);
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
        let value = browser_image(&gallery.0, &reference.location)
            .await
            .map_err(|error| GalleryError::Image(js_error(&error)))?;
        let ServerStream { id, media_type } = serde_json::from_str(&js_string(&value)?)?;
        let chunks = stream::try_unfold(ByteReader(id), |reader| async move {
            Ok(reader.next().await?.map(|bytes| (bytes, reader)))
        });
        Ok(ImageBody {
            media_type,
            chunks: Box::pin(chunks),
        })
    }
}

struct CacheWriter(Option<u32>);

impl Drop for CacheWriter {
    fn drop(&mut self) {
        if let Some(id) = self.0 {
            spawn_local(async move {
                if let Err(error) = abort_cache(id).await {
                    tracing::warn!(message = js_error(&error), "Discard staged browser image");
                }
            });
        }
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
        let value = begin_cache(
            &gallery.0,
            &reference.id,
            &reference.version,
            &body.media_type,
        )
        .await
        .map_err(|error| GalleryError::Storage(js_error(&error)))?;
        let id = js_id(&value)?;
        let mut writer = CacheWriter(Some(id));
        let mut written = 0u64;
        while let Some(chunk) = body.chunks.next().await {
            let bytes = chunk?;
            written = written.saturating_add(bytes.len() as u64);
            if written > maximum_bytes {
                return Err(GalleryError::Limit("Server image bytes"));
            }
            write_cache(id, Uint8Array::from(bytes.as_slice()))
                .await
                .map_err(|error| GalleryError::Storage(js_error(&error)))?;
        }
        let value = finish_cache(id)
            .await
            .map_err(|error| GalleryError::Image(js_error(&error)))?;
        writer.0 = None;
        Ok(AssetKey(js_string(&value)?))
    }

    async fn remove(&self, _gallery: &GalleryId, asset: &AssetKey) -> Result<(), GalleryError> {
        remove_cache(&asset.0)
            .await
            .map(|_| ())
            .map_err(|error| GalleryError::Storage(js_error(&error)))
    }
}

struct PickerReader(u32);

impl Drop for PickerReader {
    fn drop(&mut self) {
        close_picker(self.0);
    }
}

async fn browser_picker(
    gallery: &GalleryId,
    kind: &str,
    depth: u32,
) -> Result<Option<GalleryStream<LocalCandidate>>, GalleryError> {
    let value = open_picker(&gallery.0, kind, depth)
        .await
        .map_err(|error| GalleryError::Source(js_error(&error)))?;
    let id = js_id(&value)?;
    if id == 0 {
        return Ok(None);
    }
    let stream = stream::try_unfold(PickerReader(id), |reader| async move {
        let value = next_candidate(reader.0)
            .await
            .map_err(|error| GalleryError::Source(js_error(&error)))?;
        let json = js_string(&value)?;
        if json.is_empty() {
            return Ok(None);
        }
        Ok(Some((serde_json::from_str(&json)?, reader)))
    });
    Ok(Some(Box::pin(stream)))
}

struct LocalReader(u32);

impl Drop for LocalReader {
    fn drop(&mut self) {
        close_local(self.0);
    }
}

#[async_trait::async_trait(?Send)]
impl LocalImageSource for BrowserHost {
    async fn pick_images(
        &self,
        gallery: &GalleryId,
    ) -> Result<Option<GalleryStream<LocalCandidate>>, GalleryError> {
        browser_picker(gallery, "images", 0).await
    }

    async fn pick_folder(
        &self,
        gallery: &GalleryId,
        depth: u32,
    ) -> Result<Option<GalleryStream<LocalCandidate>>, GalleryError> {
        browser_picker(gallery, "folder", depth).await
    }

    async fn inspect(
        &self,
        _gallery: &GalleryId,
        file: &LocalCandidate,
        previous: Option<&LocalFingerprint>,
    ) -> Result<LocalRead, GalleryError> {
        let value = open_local(&file.token)
            .await
            .map_err(|error| GalleryError::Source(js_error(&error)))?;
        let json = js_string(&value)?;
        if json.is_empty() {
            return Ok(LocalRead::Unavailable);
        }
        let LocalStream { id, size, modified } = serde_json::from_str(&json)?;
        let _local = LocalReader(id);
        if size > self.maximum_image_bytes {
            return Ok(LocalRead::Unavailable);
        }
        let reader = ByteReader(id);
        let mut checksum = Sha256::new();
        while let Some(chunk) = reader.next().await? {
            checksum.update(chunk);
        }
        let fingerprint = LocalFingerprint {
            modified_ms: modified,
            size,
            checksum: Uint8Array::from(checksum.finalize().as_slice())
                .to_hex()
                .into(),
        };
        if previous == Some(&fingerprint) {
            return Ok(LocalRead::Unchanged);
        }
        match finish_local(id, &file.token, &fingerprint.checksum).await {
            Ok(value) => Ok(LocalRead::Ready {
                fingerprint,
                asset: AssetKey(js_string(&value)?),
            }),
            Err(error) => {
                tracing::debug!(message = js_error(&error), "Local image cannot be decoded");
                Ok(LocalRead::Unavailable)
            }
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
enum SqlValue {
    Null,
    Integer(String),
    Real(f64),
    Text(String),
    Blob(Vec<u8>),
}

impl From<&DataValue> for SqlValue {
    fn from(value: &DataValue) -> Self {
        match value {
            DataValue::Null => Self::Null,
            DataValue::Integer(value) => Self::Integer(value.to_string()),
            DataValue::Real(value) => Self::Real(*value),
            DataValue::Text(value) => Self::Text(value.clone()),
            DataValue::Blob(value) => Self::Blob(value.clone()),
        }
    }
}

impl TryFrom<SqlValue> for DataValue {
    type Error = StorageError;

    fn try_from(value: SqlValue) -> StorageResult<Self> {
        Ok(match value {
            SqlValue::Null => Self::Null,
            SqlValue::Integer(value) => {
                Self::Integer(value.parse().map_err(|error: std::num::ParseIntError| {
                    StorageError::SqlConversion(error.to_string())
                })?)
            }
            SqlValue::Real(value) => Self::Real(value),
            SqlValue::Text(value) => Self::Text(value),
            SqlValue::Blob(value) => Self::Blob(value),
        })
    }
}

#[derive(Serialize)]
#[serde(tag = "operation", rename_all = "snake_case")]
enum SqlRequest<'a> {
    Query {
        sql: &'a str,
        params: Vec<SqlValue>,
    },
    Execute {
        sql: &'a str,
        params: Vec<SqlValue>,
    },
    Batch {
        sql: &'a str,
    },
    Transaction {
        statements: Vec<(&'a str, Vec<SqlValue>)>,
    },
}

async fn browser_sql<T: DeserializeOwned>(request: SqlRequest<'_>) -> StorageResult<T> {
    let json = serde_json::to_string(&request)?;
    let (send, receive) = async_channel::bounded(1);
    spawn_local(async move {
        let result = match sqlite_operation(&json).await {
            Ok(value) => value
                .as_string()
                .ok_or_else(|| StorageError::Backend("SQLite did not return a result.".into())),
            Err(error) => Err(StorageError::Backend(js_error(&error))),
        };
        let _ = send.try_send(result);
    });
    let reply = receive
        .recv()
        .await
        .map_err(|error| StorageError::Connection(error.to_string()))??;
    Ok(serde_json::from_str(&reply)?)
}

#[derive(Debug)]
struct BrowserSql;

type SqlRows = Vec<Vec<(String, SqlValue)>>;

#[async_trait::async_trait]
impl QueryStore for BrowserSql {
    async fn query(&self, sql: &str, params: &[DataValue]) -> StorageResult<AsyncQueryStream> {
        let rows: SqlRows = browser_sql(SqlRequest::Query {
            sql,
            params: params.iter().map(SqlValue::from).collect(),
        })
        .await?;
        let rows = rows.into_iter().map(|columns| {
            columns
                .into_iter()
                .map(|(name, value)| Ok((name, value.try_into()?)))
                .collect::<StorageResult<_>>()
                .map(SqlRow::new)
        });
        Ok(AsyncQueryStream::new(stream::iter(rows)))
    }

    async fn execute(&self, sql: &str, params: &[DataValue]) -> StorageResult<u64> {
        browser_sql(SqlRequest::Execute {
            sql,
            params: params.iter().map(SqlValue::from).collect(),
        })
        .await
    }

    async fn execute_batch(&self, sql: &str) -> StorageResult<()> {
        browser_sql(SqlRequest::Batch { sql }).await
    }

    async fn execute_batch_statements(
        &self,
        statements: &[(String, Vec<DataValue>)],
    ) -> StorageResult<()> {
        let statements = statements
            .iter()
            .map(|(sql, params)| (sql.as_str(), params.iter().map(SqlValue::from).collect()))
            .collect();
        browser_sql(SqlRequest::Transaction { statements }).await
    }

    fn batch_is_transactional(&self) -> bool {
        true
    }
}

/// The browser entry point for Gallery actions.
#[wasm_bindgen]
#[derive(Clone)]
pub struct BrowserGallery {
    view: GalleryViewService,
    gallery: GalleryId,
    latest: Arc<Mutex<GalleryViewState>>,
}

impl BrowserGallery {
    async fn open_in(
        ctx: Ctx,
        gallery: GalleryId,
        config: GalleryConfig,
    ) -> Result<BrowserGallery, JsValue> {
        configure_timeout(u32::try_from(config.request_timeout.as_millis()).map_err(ui_error)?);
        let latest = Arc::default();
        let host = Arc::new(BrowserHost {
            maximum_image_bytes: config.max_image_bytes,
            maximum_snapshot_bytes: config.max_snapshot_bytes,
            latest: Arc::clone(&latest),
        });
        let store = Arc::new(
            SqlGalleryStore::new(Arc::new(BrowserSql))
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

#[wasm_bindgen]
impl BrowserGallery {
    /// Open the gallery with the browser's private storage and file access.
    pub async fn start(
        gallery: String,
        folder_depth: Option<u32>,
    ) -> Result<BrowserGallery, JsValue> {
        let mut config = GalleryConfig::default();
        if let Some(depth) = folder_depth {
            config = config.with_folder_depth(depth);
        }
        let ctx = foundation_context::env::try_host(Arc::new(BrowserTimer)).map_err(ui_error)?;
        Self::open_in(ctx, GalleryId(gallery), config).await
    }

    /// Read the requested thumbnail page.
    pub async fn page(&self, request: String) -> Result<String, JsValue> {
        let request: PageRequest = serde_json::from_str(&request).map_err(ui_error)?;
        let page = self
            .view
            .page(self.gallery.clone(), request)
            .await
            .map_err(ui_error)?;
        serde_json::to_string(&page).map_err(ui_error)
    }

    /// Stop scheduled checks when the browser leaves the gallery.
    pub async fn close(&self) {
        self.view.close(self.gallery.clone()).await;
    }

    #[wasm_bindgen(js_name = moveSelection)]
    pub async fn move_selection(&self, forward: bool) -> Result<(), JsValue> {
        let direction = if forward {
            Direction::Next
        } else {
            Direction::Previous
        };
        self.view
            .move_selection(self.gallery.clone(), direction)
            .await
            .map(|_| ())
            .map_err(ui_error)
    }

    /// Select the image assigned to a thumbnail.
    pub async fn select(&self, identity: String) -> Result<(), JsValue> {
        let image: ImageId = serde_json::from_str(&identity).map_err(ui_error)?;
        self.view
            .select_image(self.gallery.clone(), image)
            .await
            .map(|_| ())
            .map_err(ui_error)
    }

    /// Recheck a Local image when the browser cannot open its rendering resource.
    #[wasm_bindgen(js_name = reportUnavailableLocal)]
    pub async fn report_unavailable_local(
        &self,
        identity: String,
        asset: String,
    ) -> Result<(), JsValue> {
        let image: ImageId = serde_json::from_str(&identity).map_err(ui_error)?;
        self.view
            .report_unavailable_local(self.gallery.clone(), image, AssetKey(asset))
            .await
            .map_err(ui_error)
    }

    /// Save the theme for the current gallery.
    #[wasm_bindgen(js_name = setTheme)]
    pub async fn set_theme(&self, dark: bool) -> Result<(), JsValue> {
        let theme = if dark { Theme::Dark } else { Theme::Light };
        self.view
            .set_theme(self.gallery.clone(), theme)
            .await
            .map_err(ui_error)
    }

    /// Request a new Server snapshot.
    pub async fn refresh(&self) -> Result<(), JsValue> {
        self.view
            .refresh(self.gallery.clone())
            .await
            .map_err(ui_error)
    }

    /// Import the files supplied by the browser picker.
    #[wasm_bindgen(js_name = addImages)]
    pub async fn add_images(&self) -> Result<(), JsValue> {
        self.view
            .add_images(self.gallery.clone())
            .await
            .map_err(ui_error)
    }

    /// Import the directory supplied by the browser picker.
    #[wasm_bindgen(js_name = addFolder)]
    pub async fn add_folder(&self) -> Result<(), JsValue> {
        self.view
            .add_folder(self.gallery.clone())
            .await
            .map_err(ui_error)
    }

    /// Dismiss the selected notification.
    pub async fn dismiss(&self, message: u64) -> Result<(), JsValue> {
        self.view
            .dismiss_message(self.gallery.clone(), MessageId(message))
            .await
            .map_err(ui_error)
    }
}
