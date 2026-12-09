//! The Cloudflare Worker host (spec 83 feature 05, T21).
//!
//! WHY: a Worker serves unrelated clients and forwards each call to the
//! Durable Object that holds the instance.
//!
//! WHAT: the configuration, the secrets, the Durable Object client and, in
//! later modules, the entry and the instance object.
//!
//! HOW: every layer is built from the Worker bindings and the `Ctx`. Nothing
//! here opens a socket; the platform-neutral client sends each call.

/// The agent instance Durable Object behavior.
pub mod agent_do;
pub mod config;
pub mod do_client;
pub mod entry;
/// Import and export the legacy agent storage.
pub mod legacy_state;
pub mod object;
pub mod orchestrator;
pub mod registry;
pub mod secrets;
pub mod serve;

/// The Connect path of every `AgentService` procedure.
///
/// The generated code names each one; a route with a `:method` parameter does
/// not match a Durable Object dispatch, so each procedure has its own route.
/// The core module owns the list, so a non-Worker host can route it too.
pub use crate::core::paths::SERVICE_PATHS;
