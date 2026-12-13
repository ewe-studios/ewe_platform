//! Store image bytes and retain file handles on the browser origin.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use foundation_context::env::EntropySource;
use js_sys::{Array, Function, Object, Promise, Reflect};
use sha2::{Digest, Sha256};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::{future_to_promise, spawn_local, JsFuture};
use web_sys::{
    AbortController, Blob, Event, EventTarget, File, FileSystemDirectoryHandle,
    FileSystemFileHandle, FileSystemGetDirectoryOptions, FileSystemGetFileOptions,
    FileSystemWritableFileStream, IdbDatabase, IdbOpenDbRequest, IdbRequest, IdbTransactionMode,
    ImageBitmap, Url,
};

use super::browser::{error_is, image_error, js_error, storage_error, window};
use crate::{AssetKey, GalleryError, GalleryId, ServerReference};

const MEDIA_DIRECTORY: &str = "ewe-gallery-media";
const HANDLE_DATABASE: &str = "ewe-gallery-handles";
const FILE_STORE: &str = "files";

thread_local! {
    static OBJECT_URLS: RefCell<HashMap<String, String>> = RefCell::default();
    static HANDLES: RefCell<Option<IdbDatabase>> = const { RefCell::new(None) };
}

async fn private_media() -> Result<FileSystemDirectoryHandle, GalleryError> {
    let storage = window()
        .map_err(|error| storage_error(&error))?
        .navigator()
        .storage();
    let root: FileSystemDirectoryHandle = JsFuture::from(storage.get_directory())
        .await
        .map_err(|error| storage_error(&error))?
        .dyn_into()
        .map_err(|error| storage_error(&error))?;
    let options = FileSystemGetDirectoryOptions::new();
    options.set_create(true);
    JsFuture::from(root.get_directory_handle_with_options(MEDIA_DIRECTORY, &options))
        .await
        .map_err(|error| storage_error(&error))?
        .dyn_into()
        .map_err(|error| storage_error(&error))
}

pub(super) fn cache_key(
    gallery: &GalleryId,
    reference: &ServerReference,
) -> Result<String, GalleryError> {
    digest([
        gallery.0.as_str(),
        reference.id.as_str(),
        reference.version.as_str(),
    ])
}

fn digest<const N: usize>(parts: [&str; N]) -> Result<String, GalleryError> {
    let input = serde_json::to_vec(parts.as_slice())?;
    Ok(super::hex(&Sha256::digest(input)))
}

async fn validate_image(blob: &Blob) -> Result<(), GalleryError> {
    let decode = window()
        .and_then(|window| window.create_image_bitmap_with_blob(blob))
        .map_err(|error| image_error(&error))?;
    let image: ImageBitmap = JsFuture::from(decode)
        .await
        .map_err(|error| image_error(&error))?
        .dyn_into()
        .map_err(|error| image_error(&error))?;
    image.close();
    Ok(())
}

async fn remove_file(
    directory: &FileSystemDirectoryHandle,
    filename: &str,
) -> Result<(), GalleryError> {
    match JsFuture::from(directory.remove_entry(filename)).await {
        Ok(_) => Ok(()),
        Err(error) if error_is(&error, &["NotFoundError"]) => Ok(()),
        Err(error) => Err(storage_error(&error)),
    }
}

pub(super) async fn read_file(handle: &FileSystemFileHandle) -> Result<File, JsValue> {
    JsFuture::from(handle.get_file()).await?.dyn_into()
}

struct StagedFile {
    directory: FileSystemDirectoryHandle,
    key: String,
    staging_name: String,
    handle: FileSystemFileHandle,
    stream: Option<FileSystemWritableFileStream>,
    media_type: String,
}

pub(super) struct CacheWriter(Option<StagedFile>);

impl CacheWriter {
    pub(super) async fn open(
        key: String,
        media_type: String,
        entropy: &dyn EntropySource,
    ) -> Result<Self, GalleryError> {
        let directory = private_media().await?;
        let uuid = entropy
            .uuid_v4()
            .map_err(|error| GalleryError::Storage(error.to_string()))?;
        let staging_name = format!("staging-{uuid}");
        let handle = create_file(&directory, &staging_name).await?;
        let mut writer = Self(Some(StagedFile {
            directory,
            key,
            staging_name,
            handle: handle.clone(),
            stream: None,
            media_type,
        }));
        let stream = open_writer(&handle).await?;
        if let Some(item) = &mut writer.0 {
            item.stream = Some(stream);
        }
        Ok(writer)
    }

    pub(super) async fn write(&self, bytes: &[u8]) -> Result<(), GalleryError> {
        let stream = self
            .0
            .as_ref()
            .and_then(|item| item.stream.as_ref())
            .ok_or_else(|| GalleryError::Storage("The image writer is closed".into()))?;
        let write = stream
            .write_with_u8_array(bytes)
            .map_err(|error| storage_error(&error))?;
        JsFuture::from(write)
            .await
            .map(|_| ())
            .map_err(|error| storage_error(&error))
    }

    pub(super) async fn finish(mut self) -> Result<AssetKey, GalleryError> {
        let item = self
            .0
            .as_mut()
            .ok_or_else(|| GalleryError::Storage("The image writer is closed".into()))?;
        let stream = item
            .stream
            .take()
            .ok_or_else(|| GalleryError::Storage("The image writer is closed".into()))?;
        JsFuture::from(stream.close())
            .await
            .map_err(|error| storage_error(&error))?;
        let file = read_file(&item.handle)
            .await
            .map_err(|error| storage_error(&error))?;
        let blob = file
            .slice_with_f64_and_f64_and_content_type(0.0, file.size(), &item.media_type)
            .map_err(|error| image_error(&error))?;
        validate_image(&blob).await?;
        let destination = create_file(&item.directory, &item.key).await?;
        let destination = open_writer(&destination).await?;
        JsFuture::from(file.stream().pipe_to(&destination))
            .await
            .map_err(|error| storage_error(&error))?;
        remove_file(&item.directory, &item.staging_name).await?;
        let key = serde_json::to_string(&("server", &item.key, &item.media_type))?;
        self.0 = None;
        Ok(AssetKey(key))
    }
}

impl Drop for CacheWriter {
    fn drop(&mut self) {
        if let Some(item) = self.0.take() {
            spawn_local(async move {
                if let Some(stream) = item.stream {
                    if let Err(error) = JsFuture::from(stream.abort()).await {
                        tracing::debug!(
                            error = js_error(&error),
                            "Close the staged Gallery image stream"
                        );
                    }
                }
                if let Err(error) = remove_file(&item.directory, &item.staging_name).await {
                    tracing::warn!(%error, "Discard the staged Gallery image");
                }
            });
        }
    }
}

async fn create_file(
    directory: &FileSystemDirectoryHandle,
    name: &str,
) -> Result<FileSystemFileHandle, GalleryError> {
    let options = FileSystemGetFileOptions::new();
    options.set_create(true);
    JsFuture::from(directory.get_file_handle_with_options(name, &options))
        .await
        .map_err(|error| storage_error(&error))?
        .dyn_into()
        .map_err(|error| storage_error(&error))
}

async fn open_writer(
    handle: &FileSystemFileHandle,
) -> Result<FileSystemWritableFileStream, GalleryError> {
    JsFuture::from(handle.create_writable())
        .await
        .map_err(|error| storage_error(&error))?
        .dyn_into()
        .map_err(|error| storage_error(&error))
}

fn parse_asset(asset: &str) -> Result<(String, String, String), GalleryError> {
    let fields: Vec<String> = serde_json::from_str(asset)?;
    if let [origin, key, media_type, ..] = fields.as_slice() {
        return Ok((origin.clone(), key.clone(), media_type.clone()));
    }
    Err(GalleryError::Storage(
        "Invalid browser image reference".into(),
    ))
}

pub(super) async fn remove_cache(asset: &AssetKey) -> Result<(), GalleryError> {
    let (origin, key, _) = parse_asset(&asset.0)?;
    if origin == "server" {
        remove_file(&private_media().await?, &key).await?;
    }
    Ok(())
}

fn cached_url(asset: &str, blob: &Blob) -> Result<String, GalleryError> {
    OBJECT_URLS.with_borrow_mut(|urls| {
        if let Some(url) = urls.get(asset) {
            return Ok(url.clone());
        }
        let url = Url::create_object_url_with_blob(blob).map_err(|error| image_error(&error))?;
        urls.insert(asset.into(), url.clone());
        Ok(url)
    })
}

async fn cached_server_file(key: &str) -> Result<Option<File>, GalleryError> {
    let directory = private_media().await?;
    let file = async {
        let handle = JsFuture::from(directory.get_file_handle(key))
            .await?
            .dyn_into()?;
        read_file(&handle).await
    }
    .await;
    match file {
        Ok(file) => Ok(Some(file)),
        Err(error) if error_is(&error, &["NotFoundError"]) => Ok(None),
        Err(error) => Err(storage_error(&error)),
    }
}

pub(super) async fn asset_url(asset: &str) -> Result<Option<String>, GalleryError> {
    if let Some(url) = OBJECT_URLS.with_borrow(|urls| urls.get(asset).cloned()) {
        return Ok(Some(url));
    }
    let (origin, key, media_type) = parse_asset(asset)?;
    let blob = if origin == "server" {
        let Some(file) = cached_server_file(&key).await? else {
            return Ok(None);
        };
        file.slice_with_f64_and_f64_and_content_type(0.0, file.size(), &media_type)
            .map_err(|error| image_error(&error))?
    } else {
        let Some(file) = local_file(&key).await? else {
            return Ok(None);
        };
        file.into()
    };
    cached_url(asset, &blob).map(Some)
}

pub(super) fn retain_assets(assets: &HashSet<String>) {
    OBJECT_URLS.with_borrow_mut(|urls| {
        urls.retain(|asset, url| {
            if assets.contains(asset) {
                return true;
            }
            if let Err(error) = Url::revoke_object_url(url) {
                tracing::debug!(error = js_error(&error), "Release the Gallery image URL");
            }
            false
        });
    });
}

pub(super) fn close_origin() {
    retain_assets(&HashSet::new());
    if let Some(db) = HANDLES.with_borrow_mut(Option::take) {
        db.close();
    }
}

pub(super) async fn publish_local(
    token: &str,
    file: &File,
    checksum: &str,
) -> Result<AssetKey, GalleryError> {
    validate_image(file).await?;
    let asset = serde_json::to_string(&("local", token, file.type_(), checksum))?;
    cached_url(&asset, file)?;
    Ok(AssetKey(asset))
}

struct Listeners {
    target: EventTarget,
    success_name: &'static str,
    success: Closure<dyn FnMut(Event)>,
    error_name: &'static str,
    error: Closure<dyn FnMut(Event)>,
}

impl Drop for Listeners {
    fn drop(&mut self) {
        for (event, listener) in [
            (self.success_name, &self.success),
            (self.error_name, &self.error),
        ] {
            if let Err(error) = self
                .target
                .remove_event_listener_with_callback(event, listener.as_ref().unchecked_ref())
            {
                tracing::warn!(
                    error = js_error(&error),
                    "Remove the Gallery storage listener"
                );
            }
        }
    }
}

async fn wait_for_event(
    target: &EventTarget,
    success: &'static str,
    failure: &'static str,
) -> Result<bool, JsValue> {
    let (send, receive) = async_channel::bounded(1);
    let okay = send.clone();
    let listeners = Listeners {
        target: target.clone(),
        success_name: success,
        success: Closure::new(move |_| {
            if let Err(error) = okay.try_send(true) {
                tracing::debug!(%error, "The Gallery storage request already finished");
            }
        }),
        error_name: failure,
        error: Closure::new(move |_| {
            if let Err(error) = send.try_send(false) {
                tracing::debug!(%error, "The Gallery storage failure has no waiting request");
            }
        }),
    };
    target.add_event_listener_with_callback(success, listeners.success.as_ref().unchecked_ref())?;
    target.add_event_listener_with_callback(failure, listeners.error.as_ref().unchecked_ref())?;
    receive
        .recv()
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

async fn request_result(request: &IdbRequest) -> Result<JsValue, JsValue> {
    if wait_for_event(request, "success", "error").await? {
        request.result()
    } else {
        Err(request.error()?.map_or_else(
            || JsValue::from_str("The file handle request failed"),
            JsValue::from,
        ))
    }
}

struct UpgradeListener<'a>(&'a IdbOpenDbRequest);

impl Drop for UpgradeListener<'_> {
    fn drop(&mut self) {
        self.0.set_onupgradeneeded(None);
    }
}

async fn database() -> Result<IdbDatabase, JsValue> {
    if let Some(database) = HANDLES.with_borrow(Clone::clone) {
        return Ok(database);
    }
    let factory = window()?
        .indexed_db()?
        .ok_or_else(|| JsValue::from_str("IndexedDB is unavailable"))?;
    let request = factory.open_with_u32(HANDLE_DATABASE, 1)?;
    let upgrading = request.clone();
    let upgrade = Closure::<dyn FnMut(Event)>::new(move |_| {
        let created = upgrading
            .result()
            .and_then(JsCast::dyn_into::<IdbDatabase>)
            .and_then(|database| database.create_object_store(FILE_STORE));
        if let Err(error) = created {
            tracing::error!(
                error = js_error(&error),
                "Create the Gallery file handle store"
            );
            if let Some(transaction) = upgrading.transaction() {
                if let Err(error) = transaction.abort() {
                    tracing::error!(
                        error = js_error(&error),
                        "Stop the Gallery file handle upgrade"
                    );
                }
            }
        }
    });
    request.set_onupgradeneeded(Some(upgrade.as_ref().unchecked_ref()));
    let upgrade_listener = UpgradeListener(&request);
    let result = request_result(&request).await;
    drop(upgrade_listener);
    let database = result?.dyn_into::<IdbDatabase>()?;
    HANDLES.with_borrow_mut(|slot| *slot = Some(database.clone()));
    Ok(database)
}

struct LockWait(AbortController);

impl Drop for LockWait {
    fn drop(&mut self) {
        self.0.abort();
    }
}

async fn get_local(key: &str) -> Result<JsValue, JsValue> {
    let db = database().await?;
    let transaction = db.transaction_with_str(FILE_STORE)?;
    let request = transaction.object_store(FILE_STORE)?.get(&key.into())?;
    request_result(&request).await
}

async fn save_local(
    group: &str,
    tokens: &Array,
    token: &str,
    record: &Object,
) -> Result<(), JsValue> {
    let db = database().await?;
    let transaction =
        db.transaction_with_str_and_mode(FILE_STORE, IdbTransactionMode::Readwrite)?;
    let store = transaction.object_store(FILE_STORE)?;
    store.put_with_key(record, &token.into())?;
    store.put_with_key(tokens, &group.into())?;
    if wait_for_event(&transaction, "complete", "abort").await? {
        Ok(())
    } else {
        Err(transaction.error().map_or_else(
            || JsValue::from_str("The file handle write was aborted"),
            JsValue::from,
        ))
    }
}

pub(super) async fn register_local(
    gallery: &GalleryId,
    handle: Option<FileSystemFileHandle>,
    file: File,
    location: String,
    entropy: Arc<dyn EntropySource>,
) -> Result<String, GalleryError> {
    let group = format!(
        "files:{}",
        digest([gallery.0.as_str(), file.name().as_str()])?
    );
    let navigator = window().map_err(|error| storage_error(&error))?.navigator();
    let locks = Reflect::get(&navigator, &"locks".into()).map_err(|error| storage_error(&error))?;
    let request: Function = Reflect::get(&locks, &"request".into())
        .and_then(JsCast::dyn_into)
        .map_err(|error| storage_error(&error))?;
    let wait = LockWait(AbortController::new().map_err(|error| storage_error(&error))?);
    let options = Object::new();
    Reflect::set(&options, &"signal".into(), &wait.0.signal())
        .map_err(|error| storage_error(&error))?;
    let callback_group = group.clone();
    let callback = Closure::<dyn FnMut() -> Promise>::new(move || {
        let group = callback_group.clone();
        let handle = handle.clone();
        let file = file.clone();
        let location = location.clone();
        let entropy = Arc::clone(&entropy);
        future_to_promise(async move {
            register_locked(&group, handle, file, &location, entropy.as_ref())
                .await
                .map(JsValue::from)
        })
    });
    let pending: Promise = request
        .call3(&locks, &group.into(), &options, callback.as_ref())
        .and_then(JsCast::dyn_into)
        .map_err(|error| storage_error(&error))?;
    let token = JsFuture::from(pending)
        .await
        .map_err(|error| storage_error(&error))?;
    token
        .as_string()
        .ok_or_else(|| GalleryError::Storage("The file handle has no identifier".into()))
}

async fn register_locked(
    group: &str,
    handle: Option<FileSystemFileHandle>,
    file: File,
    location: &str,
    entropy: &dyn EntropySource,
) -> Result<String, JsValue> {
    let stored = get_local(group).await?;
    let tokens = if stored.is_undefined() {
        Array::new()
    } else {
        stored.dyn_into::<Array>()?
    };
    for token in tokens.iter().filter_map(|token| token.as_string()) {
        let record = get_local(&token).await?;
        if record.is_undefined() {
            continue;
        }
        let saved_handle = Reflect::get(&record, &"handle".into())?;
        let saved_file = Reflect::get(&record, &"file".into())?;
        if let Some(handle) = &handle {
            if let Ok(saved_handle) = saved_handle.dyn_into::<FileSystemFileHandle>() {
                if JsFuture::from(handle.is_same_entry(&saved_handle))
                    .await?
                    .as_bool()
                    == Some(true)
                {
                    return Ok(token);
                }
            }
        } else if let Ok(saved_file) = saved_file.dyn_into::<File>() {
            let path = Reflect::get(&record, &"location".into())?
                .as_string()
                .unwrap_or_default();
            let path_matches = !location.contains('/') || !path.contains('/') || path == location;
            if path_matches
                && saved_file.size().to_bits() == file.size().to_bits()
                && saved_file.last_modified().to_bits() == file.last_modified().to_bits()
            {
                return Ok(token);
            }
        }
    }
    let token = entropy
        .uuid_v4()
        .map_err(|error| JsValue::from_str(&error.to_string()))?
        .to_string();
    let record = Object::new();
    if let Some(handle) = handle {
        Reflect::set(&record, &"handle".into(), &handle)?;
    } else {
        Reflect::set(&record, &"file".into(), &file)?;
        Reflect::set(&record, &"location".into(), &location.into())?;
    }
    tokens.push(&token.clone().into());
    save_local(group, &tokens, &token, &record).await?;
    Ok(token)
}

pub(super) async fn local_file(token: &str) -> Result<Option<File>, GalleryError> {
    let record = get_local(token)
        .await
        .map_err(|error| storage_error(&error))?;
    if record.is_undefined() {
        return Ok(None);
    }
    let file = Reflect::get(&record, &"file".into()).map_err(|error| storage_error(&error))?;
    if let Ok(file) = file.dyn_into::<File>() {
        return Ok(Some(file));
    }
    let handle = Reflect::get(&record, &"handle".into())
        .map_err(|error| storage_error(&error))?
        .dyn_into::<FileSystemFileHandle>()
        .map_err(|error| storage_error(&error))?;
    let query: Function = Reflect::get(&handle, &"queryPermission".into())
        .and_then(JsCast::dyn_into)
        .map_err(|error| storage_error(&error))?;
    let request: Promise = query
        .call0(&handle)
        .and_then(JsCast::dyn_into)
        .map_err(|error| storage_error(&error))?;
    let permission = JsFuture::from(request)
        .await
        .map_err(|error| storage_error(&error))?;
    if permission.as_string().as_deref() != Some("granted") {
        return Ok(None);
    }
    match read_file(&handle).await {
        Ok(file) => Ok(Some(file)),
        Err(error) if error_is(&error, &["NotAllowedError", "NotFoundError"]) => Ok(None),
        Err(error) => Err(storage_error(&error)),
    }
}
