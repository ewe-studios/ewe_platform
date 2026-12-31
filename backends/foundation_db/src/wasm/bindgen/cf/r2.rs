//! R2 object storage bindings — Cloudflare Workers.

use js_sys::Object;
use wasm_bindgen::prelude::*;

use super::get_binding;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Object)]
    #[derive(Clone, Debug)]
    pub type R2Bucket;

    #[wasm_bindgen(method, js_name = get)]
    pub fn get(this: &R2Bucket, key: &str) -> js_sys::Promise;

    /// GET with an options object (`range`, `onlyIf`, ...).
    #[wasm_bindgen(method, js_name = get)]
    pub fn get_with_options(this: &R2Bucket, key: &str, options: &JsValue) -> js_sys::Promise;

    #[wasm_bindgen(method, js_name = put)]
    pub fn put(this: &R2Bucket, key: &str, value: &JsValue) -> js_sys::Promise;

    /// PUT with an options object (`onlyIf`, `httpMetadata`, ...).
    ///
    /// A conditional write sends `onlyIf` in the options. The object is written
    /// only when the condition holds.
    #[wasm_bindgen(method, js_name = put)]
    pub fn put_with_options(
        this: &R2Bucket,
        key: &str,
        value: &JsValue,
        options: &JsValue,
    ) -> js_sys::Promise;

    #[wasm_bindgen(method, js_name = delete)]
    pub fn delete(this: &R2Bucket, key: &str) -> js_sys::Promise;

    #[wasm_bindgen(method, js_name = head)]
    pub fn head(this: &R2Bucket, key: &str) -> js_sys::Promise;

    #[wasm_bindgen(method, js_name = list)]
    pub fn list(this: &R2Bucket, opts: &JsValue) -> js_sys::Promise;

    /// Start a multipart upload (issue #940).
    #[wasm_bindgen(method, js_name = createMultipartUpload)]
    pub fn create_multipart_upload(this: &R2Bucket, key: &str) -> js_sys::Promise;
}

/// An R2 multipart upload in progress.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Object)]
    #[derive(Clone, Debug)]
    pub type R2MultipartUpload;

    /// Upload one part. `part_number` starts at 1.
    #[wasm_bindgen(method, js_name = uploadPart)]
    pub fn upload_part(
        this: &R2MultipartUpload,
        part_number: u16,
        value: &JsValue,
    ) -> js_sys::Promise;

    /// Finish the upload with the parts that `uploadPart` returned.
    #[wasm_bindgen(method, js_name = complete)]
    pub fn complete(this: &R2MultipartUpload, uploaded_parts: &JsValue) -> js_sys::Promise;

    /// Abandon the upload.
    #[wasm_bindgen(method, js_name = abort)]
    pub fn abort(this: &R2MultipartUpload) -> js_sys::Promise;
}

/// # Safety: `Send` and `Sync` on wasm32.
unsafe impl Send for R2MultipartUpload {}
unsafe impl Sync for R2MultipartUpload {}

impl R2Bucket {
    /// Extract an R2Bucket from the CF env object.
    pub fn from_env(env: &JsValue, binding: &str) -> Result<Self, JsError> {
        get_binding(env, binding)
    }
}

/// # Safety: `Send` and `Sync` on wasm32.
/// `R2Bucket` wraps a JS `Object` which is `!Send` by default.
/// On wasm32 there is only one thread and no shared memory,
/// so it is safe to mark this type `Send + Sync`.
unsafe impl Send for R2Bucket {}
unsafe impl Sync for R2Bucket {}

/// # Safety: `Send` and `Sync` on wasm32.
unsafe impl Send for R2Object {}
unsafe impl Sync for R2Object {}

/// # Safety: `Send` and `Sync` on wasm32.
unsafe impl Send for R2ObjectBody {}
unsafe impl Sync for R2ObjectBody {}

/// # Safety: `Send` and `Sync` on wasm32.
unsafe impl Send for R2Objects {}
unsafe impl Sync for R2Objects {}

/// R2 object returned by `R2Bucket::get()`.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Object)]
    #[derive(Clone, Debug)]
    pub type R2Object;

    #[wasm_bindgen(method, getter)]
    pub fn size(this: &R2Object) -> f64;

    /// The object's quoted HTTP `ETag` (the value a conditional PUT compares).
    #[wasm_bindgen(method, getter, js_name = httpEtag)]
    pub fn http_etag(this: &R2Object) -> String;

    /// The object's bare hexadecimal `ETag`.
    ///
    /// A conditional PUT compares this value, not the quoted HTTP form.
    #[wasm_bindgen(method, getter)]
    pub fn etag(this: &R2Object) -> String;

    /// The object's key, as a listing returns it.
    #[wasm_bindgen(method, getter)]
    pub fn key(this: &R2Object) -> String;

    /// The upload timestamp of the object.
    #[wasm_bindgen(method, getter)]
    pub fn uploaded(this: &R2Object) -> js_sys::Date;
}

/// R2 object body returned by `R2Bucket::get()`.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = R2Object, extends = Object)]
    #[derive(Clone, Debug)]
    pub type R2ObjectBody;

    /// The readable stream for the object body.
    #[wasm_bindgen(method, getter)]
    pub fn body(this: &R2ObjectBody) -> web_sys::ReadableStream;
}

/// R2 list output returned by `R2Bucket::list()`.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Object)]
    #[derive(Clone, Debug)]
    pub type R2Objects;

    #[wasm_bindgen(method, getter, js_name = objects)]
    pub fn objects(this: &R2Objects) -> js_sys::Array;

    #[wasm_bindgen(method, getter, js_name = truncated)]
    pub fn truncated(this: &R2Objects) -> bool;

    #[wasm_bindgen(method, getter, js_name = cursor)]
    pub fn cursor(this: &R2Objects) -> Option<String>;
}
