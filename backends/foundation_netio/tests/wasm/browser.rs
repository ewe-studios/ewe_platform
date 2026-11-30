//! `foundation_netio` wasm cases that need a browser.
//!
//! WHY: these cases use `web_sys::window()` or browser-only globals, so they
//! cannot run on the Deno host (issue #1346).
//!
//! WHAT: the SSE reader and wake cases, the provider SSE wake cases, the
//! WebSocket client cases and the exchange construction cases.
//!
//! HOW: `wasm-testbed test bindgen-web ./backends/foundation_netio
//! --features wasm-fetch --test wasm_browser --headless`.

#![cfg(target_arch = "wasm32")]

wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

mod exchange_client;
mod http_exchange_task;
mod sse;
mod sse_provider;
mod sse_wake;
mod websocket;
