//! Independent TenantApp Two product application crate.
//!
//! TenantApp Two demonstrates embedded sign-in strategies (`Inline Component`,
//! `Hosted Popup`, and `Sandboxed Iframe`) backed by Auth Core and JSON Web Key
//! Set (JWKS) verification. It owns its own local role-based access control
//! (RBAC) policies and local Admin Panel API.

pub mod app;
pub mod config;
pub mod embed;
pub mod local_authz;
pub mod local_vault;
pub mod oidc;
pub mod templates;

#[cfg(target_family = "wasm")]
mod worker_entry;
