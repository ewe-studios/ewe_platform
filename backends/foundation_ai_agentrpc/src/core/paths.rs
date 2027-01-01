//! The Connect paths of the `AgentService` procedures.
//!
//! WHY: every host routes the same procedures: the native listener, the Worker
//! host and the instance Durable Object. A sandbox Durable Object that hosts
//! the agent runtime needs the paths too, and that crate must not depend on the
//! Worker-only host module.
//!
//! WHAT: [`SERVICE_PATHS`] (one path per procedure) and [`is_agent_path`] (the
//! routing test).
//!
//! HOW: the generated code names each procedure. A route with a `:method`
//! parameter does not match a Durable Object dispatch, so each procedure has
//! its own exact path.

/// The Connect path of every `AgentService` procedure.
pub const SERVICE_PATHS: &[&str] = &[
    crate::proto::v1::agent_service::procedure::HEALTH,
    crate::proto::v1::agent_service::procedure::GET_CAPABILITIES,
    crate::proto::v1::agent_service::procedure::CREATE_INSTANCE,
    crate::proto::v1::agent_service::procedure::LIST_INSTANCES,
    crate::proto::v1::agent_service::procedure::DESTROY_INSTANCE,
    crate::proto::v1::agent_service::procedure::CHAT,
    crate::proto::v1::agent_service::procedure::CHAT_STREAM,
    crate::proto::v1::agent_service::procedure::DECIDE,
];

/// The liveness path of the agent host.
pub const HEALTH_PATH: &str = "/healthz";

/// Whether `path` belongs to the agent host.
///
/// A host that serves both the agent runtime and another service routes a path
/// that this function accepts to the agent host.
#[must_use]
pub fn is_agent_path(path: &str) -> bool {
    path == HEALTH_PATH || SERVICE_PATHS.contains(&path)
}
