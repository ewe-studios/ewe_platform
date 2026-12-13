//! Native-only modules (TCP, TLS, `io_uring` — not compiled on wasm).

pub mod connection;
#[cfg(all(target_os = "linux", target_env = "gnu", target_feature = "crt-static"))]
pub(crate) mod dns;
pub mod durable;
pub mod raw_stream;
pub mod readiness;
pub mod ssl;
