//! Cloudflare Workers and Durable Object (DO) extensions.
//!
//! This crate groups hand-written Cloudflare runtime extensions behind Cargo
//! feature flags:
//! - `hibernation`: Typed WebSocket (WS) hibernation hub and attachments.
//! - `d1-sessions`: Hypertext Transfer Protocol (HTTP) middleware and batch
//!   helpers for Cloudflare D1 sessions.
//! - `ai`, `sandbox`, `secrets`, `durables`, `signalr`: Consolidated Durable
//!   Object capability packs.

#[cfg(feature = "hibernation")]
pub mod hibernation;

#[cfg(all(feature = "hibernation", target_arch = "wasm32"))]
pub mod hibernation_cf;

#[cfg(feature = "d1-sessions")]
pub mod d1_sessions;

#[cfg(all(feature = "d1-sessions", target_arch = "wasm32"))]
pub mod d1_sessions_cf;

#[cfg(feature = "ai")]
pub mod ai;

#[cfg(feature = "sandbox")]
pub mod sandbox;

#[cfg(feature = "secrets")]
pub mod secrets;

#[cfg(feature = "durables")]
pub mod durables;

#[cfg(feature = "signalr")]
pub mod signalr;
