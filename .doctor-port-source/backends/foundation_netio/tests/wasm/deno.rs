//! `foundation_netio` wasm cases that need the Deno host.
//!
//! WHY: `body_stream` reads `globalThis.__FWT_BASE_URL__`, which only the
//! wasm-testbed Deno runner sets, and it calls the echo server that runner
//! starts (issue #1346).
//!
//! HOW: `wasm-testbed test bindgen-deno ./backends/foundation_netio
//! --features wasm-fetch --test wasm_deno`.

#![cfg(target_arch = "wasm32")]

mod body_stream;
