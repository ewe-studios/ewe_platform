//! Tests for the Durable Streams protocol core.

#[cfg(not(target_arch = "wasm32"))]
mod architecture;
#[cfg(not(target_arch = "wasm32"))]
mod cache;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod client;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod conformance_edges;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod coverage_memory;
#[cfg(all(not(target_arch = "wasm32"), feature = "test-clock"))]
mod dst;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod fault_injection;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod fork;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod fuzz_harness;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod json;
mod leak;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod producer;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod producer_cancel;
#[cfg(not(target_arch = "wasm32"))]
mod producer_outcomes;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod property;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod reader;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod retention;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod runtime_matrix;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod scenarios;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod service;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod soft_delete_read;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod spans;
#[cfg(all(not(target_arch = "wasm32"), feature = "test-clock"))]
mod sql;
mod store_contract;
mod support;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod ttl;
mod types;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod valtron_producer;
#[cfg(all(feature = "valtron", not(target_arch = "wasm32")))]
mod valtron_reader;
#[cfg(all(not(target_arch = "wasm32"), feature = "vfs-testkit"))]
mod vfs_conformance;
