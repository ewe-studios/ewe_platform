//! Independent TenantApp One product application crate.
//!
//! TenantApp One uses full-page OpenID Connect (OIDC) Authorization Code with
//! Proof Key for Code Exchange (PKCE) redirects to Auth Core. It owns its own
//! local role-based access control (RBAC) policies and local Admin Panel API.

pub mod app;
pub mod config;
pub mod local_authz;
pub mod local_vault;
pub mod oidc;
pub mod templates;

#[cfg(target_family = "wasm")]
mod worker_entry;
