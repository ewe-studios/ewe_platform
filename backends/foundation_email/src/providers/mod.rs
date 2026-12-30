//! Email sender provider implementations.

#[cfg(feature = "aws-ses")]
pub mod aws_ses;
#[cfg(all(feature = "wasm-cf-binding", target_family = "wasm"))]
pub mod cloudflare_binding;
pub mod cloudflare_rest;
pub(crate) mod http;
pub mod memory;
