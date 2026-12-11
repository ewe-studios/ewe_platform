//! The two RPC service definitions.
//!
//! `SlaveService` runs in the sandbox. `SandboxService` runs in the control
//! plane, local or remote. Every call is unary or server-streaming; no call
//! streams its request.
//!
//! Each service lives in its own module because the `#[service]` macro emits a
//! `procedure` module at the same scope. The names are re-exported here, so a
//! caller uses one path.

/// The internal container service (feature 07). The module is public so the
/// server reads the generated procedure paths.
pub mod container;

pub mod guest_services;
pub mod messages;
pub mod sandbox;
/// The slave service. The module is public so the server reads the generated
/// procedure paths of [`slave::procedure`].
pub mod slave;

pub use container::{
    ContainerService, ContainerServiceClient, ContainerServiceClientExt,
    UnimplementedContainerServiceHandler, register_container_service,
};
pub use sandbox::{
    SandboxService, SandboxServiceClient, SandboxServiceClientExt,
    UnimplementedSandboxServiceHandler, register_sandbox_service,
};
pub use slave::{
    SlaveService, SlaveServiceClient, SlaveServiceClientExt, UnimplementedSlaveServiceHandler,
    register_slave_service,
};

pub mod worker_publication;
