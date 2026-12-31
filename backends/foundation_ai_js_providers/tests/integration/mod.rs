//! Integration tests for `foundation_ai_js_providers`.
//!
//! Real embedded V8 (`deno_core`) suites are gated on `native-deno` so
//! `--no-default-features` compiles cleanly.

#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
mod common;
#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
mod native_isolation_and_model_stream_tests;
#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
mod native_preemption_tests;
#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
mod native_redirect_tests;
#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
mod native_sandbox_tests;
#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
mod native_streaming_tests;
