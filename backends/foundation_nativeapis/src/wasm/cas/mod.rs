//! WebAssembly (Wasm) Content-Addressable Storage (CAS) backends for Cloudflare Workers.

pub mod r2;

pub use r2::R2CasBackend;
