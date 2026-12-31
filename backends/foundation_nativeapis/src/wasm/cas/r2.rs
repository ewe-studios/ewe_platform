//! Cloudflare Workers R2 [`CasBlobBackend`] implementation for WebAssembly (`wasm32`).

use core::fmt;

use foundation_compact::SendWrapper;
use foundation_db::wasm::bindgen::{R2Bucket, R2Object, R2ObjectBody, R2Objects};
use foundation_db::wasm::wasm_storage::R2WasmStorage;
use foundation_storage::cas::{CasBlobBackend, CasConfig, CasError, CasFuture, CasObjectMeta};
use js_sys::{Object, Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

/// [`CasBlobBackend`] over one Cloudflare Workers R2 bucket binding.
pub struct R2CasBackend {
    bucket: R2Bucket,
    prefix: String,
    max_chunk_bytes: usize,
}

impl R2CasBackend {
    /// Creates an [`R2CasBackend`] over `bucket` with a normalized key prefix.
    ///
    /// Uses `CasConfig::default().max_chunk_bytes` as the default bounded read limit.
    #[must_use]
    pub fn new(bucket: R2Bucket, prefix: impl Into<String>) -> Self {
        Self {
            bucket,
            prefix: prefix.into().trim_matches('/').to_string(),
            max_chunk_bytes: CasConfig::default().max_chunk_bytes,
        }
    }

    /// Sets the maximum byte length accepted when streaming an object body from R2.
    #[must_use]
    pub const fn with_max_chunk_bytes(mut self, max_chunk_bytes: usize) -> Self {
        self.max_chunk_bytes = max_chunk_bytes;
        self
    }

    /// Returns the normalized object key prefix.
    #[must_use]
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    /// Returns the configured maximum read byte length.
    #[must_use]
    pub const fn max_chunk_bytes(&self) -> usize {
        self.max_chunk_bytes
    }

    fn object_key(&self, key: &str) -> String {
        if self.prefix.is_empty() {
            key.to_string()
        } else {
            format!("{}/{key}", self.prefix)
        }
    }

    fn strip_prefix(&self, full_key: &str) -> Option<String> {
        if self.prefix.is_empty() {
            Some(full_key.to_string())
        } else {
            full_key
                .strip_prefix(&format!("{}/", self.prefix))
                .map(ToString::to_string)
        }
    }
}

impl fmt::Debug for R2CasBackend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("R2CasBackend")
            .field("prefix", &self.prefix)
            .field("max_chunk_bytes", &self.max_chunk_bytes)
            .finish_non_exhaustive()
    }
}

fn backend_error(message: impl fmt::Display) -> CasError {
    CasError::Backend {
        message: message.to_string(),
    }
}

fn to_uint8(bytes: &[u8]) -> Uint8Array {
    let data = Uint8Array::new_with_length(u32::try_from(bytes.len()).unwrap_or(u32::MAX));
    data.copy_from(bytes);
    data
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn r2_size_u64(object: &R2Object) -> u64 {
    let size = object.size();
    if size.is_finite() && size >= 0.0 {
        size as u64
    } else {
        0
    }
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn r2_uploaded_ms(object: &R2Object) -> Option<u64> {
    let ts = object.uploaded().get_time();
    if ts.is_finite() && ts > 0.0 {
        Some(ts as u64)
    } else {
        None
    }
}

fn build_list_options(prefix: &str, cursor: Option<&str>) -> Result<JsValue, CasError> {
    let options = Object::new();
    Reflect::set(
        &options,
        &JsValue::from_str("prefix"),
        &JsValue::from_str(prefix),
    )
    .map_err(|err| backend_error(format!("R2 list prefix option failed: {err:?}")))?;
    if let Some(cursor_value) = cursor {
        Reflect::set(
            &options,
            &JsValue::from_str("cursor"),
            &JsValue::from_str(cursor_value),
        )
        .map_err(|err| backend_error(format!("R2 list cursor option failed: {err:?}")))?;
    }
    Ok(options.into())
}

impl CasBlobBackend for R2CasBackend {
    fn put<'a>(&'a self, key: &'a str, bytes: Vec<u8>) -> CasFuture<'a, ()> {
        let object_key = self.object_key(key);
        Box::pin(SendWrapper::new(async move {
            let body = to_uint8(&bytes);
            let promise = self.bucket.put(&object_key, &body.into());
            JsFuture::from(promise)
                .await
                .map_err(|err| backend_error(format!("R2 put failed for '{key}': {err:?}")))?;
            Ok(())
        }))
    }

    fn get<'a>(&'a self, key: &'a str) -> CasFuture<'a, Vec<u8>> {
        let object_key = self.object_key(key);
        let max_bytes = self.max_chunk_bytes;
        Box::pin(SendWrapper::new(async move {
            let promise = self.bucket.get(&object_key);
            let result = JsFuture::from(promise)
                .await
                .map_err(|err| backend_error(format!("R2 get failed for '{key}': {err:?}")))?;
            if result.is_null() || result.is_undefined() {
                return Err(CasError::NotFound {
                    key: key.to_string(),
                });
            }
            let object: R2ObjectBody = result.unchecked_into();
            let mut body = R2WasmStorage::bounded_body_stream(object.body(), max_bytes, max_bytes);
            let mut bytes = Vec::new();
            while let Some(chunk) = core::future::poll_fn(|cx| body.as_mut().poll_next(cx)).await {
                let part = chunk.map_err(backend_error)?;
                bytes.extend_from_slice(&part);
            }
            Ok(bytes)
        }))
    }

    fn head<'a>(&'a self, key: &'a str) -> CasFuture<'a, Option<CasObjectMeta>> {
        let object_key = self.object_key(key);
        Box::pin(SendWrapper::new(async move {
            let promise = self.bucket.head(&object_key);
            let result = JsFuture::from(promise)
                .await
                .map_err(|err| backend_error(format!("R2 head failed for '{key}': {err:?}")))?;
            if result.is_null() || result.is_undefined() {
                return Ok(None);
            }
            let object: R2Object = result.unchecked_into();
            Ok(Some(CasObjectMeta {
                key: key.to_string(),
                byte_length: r2_size_u64(&object),
                created_at_ms: r2_uploaded_ms(&object),
            }))
        }))
    }

    fn head_many<'a>(&'a self, keys: &'a [String]) -> CasFuture<'a, Vec<bool>> {
        Box::pin(SendWrapper::new(async move {
            let mut results = Vec::with_capacity(keys.len());
            for key in keys {
                let object_key = self.object_key(key);
                let promise = self.bucket.head(&object_key);
                let result = JsFuture::from(promise).await.map_err(|err| {
                    backend_error(format!("R2 head_many failed for '{key}': {err:?}"))
                })?;
                results.push(!result.is_null() && !result.is_undefined());
            }
            Ok(results)
        }))
    }

    fn delete<'a>(&'a self, key: &'a str) -> CasFuture<'a, ()> {
        let object_key = self.object_key(key);
        Box::pin(SendWrapper::new(async move {
            let promise = self.bucket.delete(&object_key);
            JsFuture::from(promise)
                .await
                .map_err(|err| backend_error(format!("R2 delete failed for '{key}': {err:?}")))?;
            Ok(())
        }))
    }

    fn list_prefix<'a>(&'a self, prefix: &'a str) -> CasFuture<'a, Vec<CasObjectMeta>> {
        let full_prefix = self.object_key(prefix);
        Box::pin(SendWrapper::new(async move {
            let mut out = Vec::new();
            let mut cursor: Option<String> = None;
            loop {
                let options = build_list_options(&full_prefix, cursor.as_deref())?;
                let promise = self.bucket.list(&options);
                let result = JsFuture::from(promise)
                    .await
                    .map_err(|err| backend_error(format!("R2 list failed: {err:?}")))?;
                let listed: R2Objects = result.unchecked_into();
                let page = listed.objects();
                for idx in 0..page.length() {
                    let value = page.get(idx);
                    if value.is_null() || value.is_undefined() {
                        continue;
                    }
                    let object: R2Object = value.unchecked_into();
                    let Some(rel_key) = self.strip_prefix(&object.key()) else {
                        continue;
                    };
                    if !rel_key.starts_with(prefix) {
                        continue;
                    }
                    out.push(CasObjectMeta {
                        key: rel_key,
                        byte_length: r2_size_u64(&object),
                        created_at_ms: r2_uploaded_ms(&object),
                    });
                }
                if !listed.truncated() {
                    break;
                }
                match listed.cursor() {
                    Some(next) if !next.is_empty() => cursor = Some(next),
                    _ => break,
                }
            }
            out.sort_by(|a, b| a.key.cmp(&b.key));
            Ok(out)
        }))
    }
}
