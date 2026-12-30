//! Server hook system, durable event streams, quarantine bridge, and paginated store handles.

pub mod bridge;
pub mod driver;
pub mod handle;
pub mod router;
pub mod streams;
pub mod types;

pub use bridge::QuarantineAlertBridge;
pub use driver::{HookRuntimeHandle, QuarantineAlertDrainer, StreamEventHookDriver};
pub use handle::{AuditPageStream, PromisePageStream, PromiseServerHandle, QuarantinePageStream};
pub use router::{normalize_and_validate_prefix, PrefixRouter};
pub use streams::DurableEventStreams;
pub use types::{
    HookConfig, HookError, HookNotification, HookSignal, HookSubscription, PromiseLifecycleEvent,
    ServerEvent, ServerHook, ServerHookContext, StreamEventHook,
};
