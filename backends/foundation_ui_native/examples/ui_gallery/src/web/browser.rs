//! Browser document events and streamed media transfers.

use js_sys::{BigInt, Function, Promise, Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{
    AbortSignal, Document, Event, Headers, ReadableStream, ReadableStreamDefaultReader,
    RequestCache, RequestCredentials, RequestInit, Response, Url, Window,
};

use crate::{GalleryError, GalleryId};

pub(super) fn window() -> Result<Window, JsValue> {
    web_sys::window().ok_or_else(|| JsValue::from_str("The browser has no window"))
}

pub(super) fn document() -> Result<Document, JsValue> {
    window()?
        .document()
        .ok_or_else(|| JsValue::from_str("The browser has no document"))
}

pub(super) fn js_error(error: &JsValue) -> String {
    error.as_string().unwrap_or_else(|| format!("{error:?}"))
}

pub(super) fn error_is(error: &JsValue, names: &[&str]) -> bool {
    Reflect::get(error, &"name".into())
        .ok()
        .and_then(|name| name.as_string())
        .is_some_and(|name| names.contains(&name.as_str()))
}

pub(super) fn publish_state() {
    let result =
        document().and_then(|document| document.dispatch_event(&Event::new("gallery-state")?));
    if let Err(error) = result {
        tracing::error!(
            error = js_error(&error),
            "Send the Gallery state change to the browser"
        );
    }
}

pub(super) async fn wait_for(milliseconds: i32) -> Result<(), GalleryError> {
    let window = window().map_err(|error| source_error(&error))?;
    let timer = Promise::new(&mut |resolve: Function, reject: Function| {
        if let Err(error) =
            window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, milliseconds)
        {
            if let Err(error) = reject.call1(&JsValue::UNDEFINED, &error) {
                tracing::warn!(error = js_error(&error), "Report the Gallery timer error");
            }
        }
    });
    JsFuture::from(timer)
        .await
        .map(|_| ())
        .map_err(|error| source_error(&error))
}

pub(super) fn source_error(error: &JsValue) -> GalleryError {
    GalleryError::Source(js_error(error))
}

pub(super) fn image_error(error: &JsValue) -> GalleryError {
    GalleryError::Image(js_error(error))
}

pub(super) fn storage_error(error: &JsValue) -> GalleryError {
    GalleryError::Storage(js_error(error))
}

pub(super) fn image_integer<T: TryFrom<BigInt>>(value: f64) -> Result<T, GalleryError> {
    BigInt::new(&value.into())
        .map_err(|error| image_error(error.as_ref()))?
        .try_into()
        .map_err(|_| {
            GalleryError::Image(
                "The browser file metadata is outside the supported integer range".into(),
            )
        })
}

pub(super) struct ByteReader(Option<ReadableStreamDefaultReader>);

impl ByteReader {
    pub(super) fn new(stream: &ReadableStream) -> Result<Self, GalleryError> {
        let reader = stream
            .get_reader()
            .dyn_into::<ReadableStreamDefaultReader>()
            .map_err(|value| image_error(value.as_ref()))?;
        Ok(Self(Some(reader)))
    }

    pub(super) async fn next(&mut self) -> Result<Option<Vec<u8>>, GalleryError> {
        let Some(reader) = &self.0 else {
            return Ok(None);
        };
        let part = JsFuture::from(reader.read())
            .await
            .map_err(|error| image_error(&error))?;
        let done = Reflect::get(&part, &"done".into()).map_err(|error| image_error(&error))?;
        if done.as_bool() == Some(true) {
            reader.release_lock();
            self.0 = None;
            return Ok(None);
        }
        let value = Reflect::get(&part, &"value".into()).map_err(|error| image_error(&error))?;
        let bytes = value
            .dyn_into::<Uint8Array>()
            .map_err(|error| image_error(&error))?;
        Ok(Some(bytes.to_vec()))
    }
}

impl Drop for ByteReader {
    fn drop(&mut self) {
        if let Some(reader) = self.0.take() {
            spawn_local(async move {
                if let Err(error) = JsFuture::from(reader.cancel()).await {
                    tracing::debug!(error = js_error(&error), "Cancel the Gallery body stream");
                }
                reader.release_lock();
            });
        }
    }
}

fn snapshot_path(gallery: &GalleryId) -> String {
    format!(
        "/api/gallery/{}/snapshot",
        String::from(js_sys::encode_uri_component(&gallery.0))
    )
}

async fn fetch(path: &str, init: &RequestInit) -> Result<Response, JsValue> {
    JsFuture::from(window()?.fetch_with_str_and_init(path, init))
        .await?
        .dyn_into()
}

pub(super) async fn snapshot(
    gallery: &GalleryId,
    validator: Option<&str>,
    timeout: u32,
) -> Result<Option<(String, ByteReader)>, GalleryError> {
    let headers = Headers::new().map_err(|error| source_error(&error))?;
    if let Some(validator) = validator {
        headers
            .set("If-None-Match", validator)
            .map_err(|error| source_error(&error))?;
    }
    let init = RequestInit::new();
    init.set_headers(headers.as_ref());
    init.set_cache(RequestCache::NoStore);
    init.set_signal(Some(&AbortSignal::timeout_with_u32(timeout)));
    let response = fetch(&snapshot_path(gallery), &init)
        .await
        .map_err(|error| source_error(&error))?;
    if response.status() == 304 {
        return Ok(None);
    }
    if !response.ok() {
        return Err(GalleryError::Source(format!(
            "Gallery snapshot returned HTTP {}",
            response.status()
        )));
    }
    let validator = response
        .headers()
        .get("ETag")
        .map_err(|error| source_error(&error))?
        .filter(|tag| !tag.is_empty())
        .ok_or_else(|| GalleryError::Source("The snapshot has no entity tag".into()))?;
    let body = response
        .body()
        .ok_or_else(|| GalleryError::Source("The snapshot has no response body".into()))?;
    Ok(Some((validator, ByteReader::new(&body)?)))
}

pub(super) async fn image(
    gallery: &GalleryId,
    location: &str,
    timeout: u32,
) -> Result<(String, ByteReader), GalleryError> {
    let origin = window()
        .and_then(|window| window.location().origin())
        .map_err(|error| image_error(&error))?;
    let base = Url::new_with_base(&snapshot_path(gallery), &origin)
        .map_err(|error| image_error(&error))?;
    let url = Url::new_with_base(location, &base.href()).map_err(|error| image_error(&error))?;
    if !matches!(url.protocol().as_str(), "http:" | "https:") {
        return Err(GalleryError::Image("Invalid Server image location".into()));
    }
    let init = RequestInit::new();
    init.set_credentials(RequestCredentials::Omit);
    init.set_signal(Some(&AbortSignal::timeout_with_u32(timeout)));
    let response = fetch(&url.href(), &init)
        .await
        .map_err(|error| image_error(&error))?;
    if !response.ok() {
        return Err(GalleryError::Image(format!(
            "Server image returned HTTP {}",
            response.status()
        )));
    }
    let media_type = response
        .headers()
        .get("Content-Type")
        .map_err(|error| image_error(&error))?
        .map(|header| {
            header
                .split(';')
                .next()
                .unwrap_or_default()
                .trim()
                .to_owned()
        })
        .filter(|media_type| media_type.starts_with("image/"))
        .ok_or_else(|| GalleryError::Image("The Server resource is not an image".into()))?;
    let body = response
        .body()
        .ok_or_else(|| GalleryError::Image("The Server image has no response body".into()))?;
    Ok((media_type, ByteReader::new(&body)?))
}
