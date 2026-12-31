//! D1 database bindings — Cloudflare Workers.

use js_sys::{Array, Object, Promise};
use wasm_bindgen::prelude::*;

use super::get_binding;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Object)]
    #[derive(Clone, Debug)]
    pub type D1Database;

    #[wasm_bindgen(method, js_name = prepare)]
    pub fn prepare(this: &D1Database, query: &str) -> D1PreparedStatement;

    #[wasm_bindgen(method, js_name = exec)]
    pub fn exec(this: &D1Database, query: &str) -> Promise;

    /// Run the statements as one atomic batch. D1 wraps the set in a
    /// transaction: all statements apply, or none does.
    #[wasm_bindgen(method, js_name = batch)]
    pub fn batch(this: &D1Database, statements: Array) -> Promise;

    /// Start a D1 database session with an optional constraint or bookmark token.
    #[wasm_bindgen(method, js_name = withSession)]
    pub fn with_session(
        this: &D1Database,
        constraint_or_bookmark: Option<&str>,
    ) -> D1DatabaseSession;
}

impl D1Database {
    /// Extract a D1Database from the CF env object.
    pub fn from_env(env: &JsValue, binding: &str) -> Result<Self, JsError> {
        get_binding(env, binding)
    }
}

/// # Safety: `Send` and `Sync` on wasm32
/// `D1Database` wraps a JS `Object` which is `!Send` by default.
/// On wasm32 there is only one thread and no shared memory,
/// so it is safe to mark this type `Send + Sync`. This allows
/// it to be stored in `Ctx` and retrieved by type.
unsafe impl Send for D1Database {}
unsafe impl Sync for D1Database {}

#[wasm_bindgen]
extern "C" {
    /// A Cloudflare D1 database session for sequential consistency and read-your-writes.
    #[wasm_bindgen(extends = Object)]
    #[derive(Clone, Debug)]
    pub type D1DatabaseSession;

    /// Prepare a SQL statement inside this D1 session.
    #[wasm_bindgen(method, js_name = prepare)]
    pub fn prepare(this: &D1DatabaseSession, query: &str) -> D1PreparedStatement;

    /// Run statements as one atomic batch inside this D1 session.
    #[wasm_bindgen(method, js_name = batch)]
    pub fn batch(this: &D1DatabaseSession, statements: Array) -> Promise;

    /// Return the latest bookmark token for this session, or `None` when none exists.
    #[wasm_bindgen(method, js_name = getBookmark)]
    pub fn get_bookmark(this: &D1DatabaseSession) -> Option<String>;
}

// Safety: wasm32 has one thread and no shared memory.
unsafe impl Send for D1DatabaseSession {}
unsafe impl Sync for D1DatabaseSession {}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Object)]
    #[derive(Clone, Debug)]
    pub type D1PreparedStatement;

    #[wasm_bindgen(method, js_name = bind, variadic)]
    pub fn bind(this: &D1PreparedStatement, values: Array) -> D1PreparedStatement;

    #[wasm_bindgen(method, js_name = first)]
    pub fn first(this: &D1PreparedStatement, col_name: Option<&str>) -> Promise;

    #[wasm_bindgen(method, js_name = run)]
    pub fn run(this: &D1PreparedStatement) -> Promise;

    #[wasm_bindgen(method, js_name = all)]
    pub fn all(this: &D1PreparedStatement) -> Promise;

    /// Run the query and return each row as an array of column values in query
    /// order. The SQL VFS reads rows by position, so it uses this call.
    #[wasm_bindgen(method, js_name = raw)]
    pub fn raw(this: &D1PreparedStatement) -> Promise;
}
