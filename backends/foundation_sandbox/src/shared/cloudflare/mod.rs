//! The Cloudflare part of the platform.
//!
//! One Durable Object (DO) holds one container and one sandbox. This module
//! holds the traits that the DO implements, the host bundle and the
//! configuration. The logic here depends only on the traits, so it compiles and
//! passes its tests on a native host with fakes. Only [`crate::cloudflare`]
//! names a `worker` type.
//!
//! The trait set: [`ContainerApi`] (the DO's container), [`BlobStore`] (the DO
//! byte records), [`DoAlarm`] (the DO's one timer) and [`SandboxIndex`] (the
//! Worker-wide list of sandboxes).

use std::sync::Arc;
use std::time::Duration;

use foundation_db::core::storage_provider::{BlobStore, StorageError};

use crate::shared::control::RecordWriter;
use crate::shared::error::SandboxResult;
use crate::shared::spec::{NetworkMode, SandboxSpec};
use crate::shared::{BoxFuture, Secret};

pub mod accepted_create;
pub mod backup;
pub mod container;
pub mod container_service;
pub mod control;
pub mod do_slave;
pub mod driver;
pub mod exec;
pub mod outbound;
/// Serialize and recover email grants for one managed Access policy.
pub mod personal_grants;
pub mod platform;
pub mod routing;
pub mod snapshot;
pub mod storage;
pub mod store;
pub mod terminal;
pub mod transport;
pub mod workload;

#[cfg(feature = "testing")]
pub mod testing;

pub use container::{
    CloudflareContainerClasses, CloudflareContainerControl, DoContainerClient, DoContainerOps,
};
pub use container_service::ContainerControlService;
pub use control::{DoControlPlane, HttpRequestParts, HttpResponseParts, StopReason, StreamGuard};
pub use do_slave::{DoSlaveConnector, ServiceBinding};
pub use driver::CloudflareContainerDriver;
pub use exec::{DirectCallsFactory, DirectExecFileCalls};
pub use platform::{as_cloudflare, CloudflarePlatform};
pub use routing::{is_create_path, route, RouteTarget};
pub use store::DoRecordStore;
pub use transport::{ContainerPortTransport, PortConnector, PortSource};

// The port values of this part are the port values of the contract (feature 00,
// section 6.13). One type, not two.
pub use crate::shared::container::{PortError, PortRequest, PortResponse};

/// A futures stream that is `Send` on every target.
///
/// A `worker` response body is a JavaScript stream, so it is `!Send`. On
/// single-threaded wasm [`foundation_compact::SendWrapper`] supplies the bound.
/// On a native target the wrapped stream is `Send` already, and the wrapper is
/// transparent.
pub(crate) struct SendStream<S>(foundation_compact::SendWrapper<S>);

impl<S> SendStream<S> {
    pub(crate) fn new(inner: S) -> Self {
        Self(foundation_compact::SendWrapper::new(inner))
    }
}

impl<S: futures::Stream> futures::Stream for SendStream<S> {
    type Item = S::Item;

    #[allow(unsafe_code, reason = "the stream stays in its pinned field")]
    fn poll_next(
        self: std::pin::Pin<&mut Self>,
        context: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        // SAFETY: Pin holds the wrapper in place. This method borrows the
        // stream field in place, and the wrapper has no Drop implementation
        // or field replacement API. The wrapper is Unpin only when S is Unpin.
        let this = unsafe { self.get_unchecked_mut() };
        let inner = unsafe { std::pin::Pin::new_unchecked(&mut *this.0) };
        inner.poll_next(context)
    }
}

/// The container of one DO. It mirrors `worker::Container`.
pub trait ContainerApi: Send + Sync + 'static {
    /// Whether the container runs.
    fn running(&self) -> bool;

    /// The state of the container, or `None` when the host cannot tell.
    ///
    /// A host that reads the state through a foreign call can fail the read.
    /// The default answers from [`running`](Self::running), because a host
    /// with no foreign call cannot fail it. A host that can fail the read
    /// overrides this method, so a control plane never treats an unreadable
    /// container as a stopped one.
    fn status(&self) -> Option<crate::shared::container::ContainerStatus> {
        Some(if self.running() {
            crate::shared::container::ContainerStatus::Running
        } else {
            crate::shared::container::ContainerStatus::Stopped
        })
    }

    /// Starts the container with `options`.
    ///
    /// # Errors
    /// [`crate::shared::error::SandboxError::SubstrateApi`] when the platform
    /// refuses the start.
    fn start(&self, options: ContainerStart) -> SandboxResult<()>;

    /// Confirm that the running container blocks direct access and enforces this policy.
    fn enforces_outbound(&self, _policy: &outbound::OutboundPolicy) -> bool {
        false
    }

    /// Start with direct internet access disabled. Intercept every request and redirect.
    ///
    /// # Errors
    /// Refuse before startup if the provider cannot enforce the entire policy.
    fn start_restricted(
        &self,
        _options: ContainerStart,
        _policy: &outbound::OutboundPolicy,
    ) -> SandboxResult<()> {
        Err(crate::shared::error::SandboxError::UnsupportedCapability {
            capability: "outbound_allow_list".into(),
        }
        .into())
    }

    /// Destroys the container and every resource it holds.
    ///
    /// # Errors
    /// The error of the platform call.
    fn destroy(&self) -> BoxFuture<'_, SandboxResult<()>>;

    /// Sends one signal to the container.
    ///
    /// # Errors
    /// The error of the platform call.
    fn signal(&self, signo: i32) -> SandboxResult<()>;

    /// Completes when the container exits.
    ///
    /// # Errors
    /// The error of the platform call.
    fn wait_for_exit(&self) -> BoxFuture<'_, SandboxResult<()>>;

    /// Sends one HTTP request to `port` in the container.
    ///
    /// The response body streams.
    ///
    /// # Errors
    /// [`PortError::NotListening`] when no process listens on the port, or
    /// [`PortError::Other`] for every other failure.
    fn fetch(
        &self,
        port: u16,
        request: PortRequest,
    ) -> BoxFuture<'_, Result<PortResponse, PortError>>;
}

/// What the DO asks the platform to start.
///
/// The image and the instance type are in the Worker configuration, not here.
#[derive(Clone, PartialEq, Eq)]
pub struct ContainerStart {
    /// The entry point. It replaces the image default.
    pub entrypoint: Vec<String>,
    /// Whether the container has the internet.
    pub enable_internet: bool,
    /// The container environment.
    pub env: Vec<(String, String)>,
}

impl std::fmt::Debug for ContainerStart {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ContainerStart")
            .field("entrypoint", &self.entrypoint)
            .field("enable_internet", &self.enable_internet)
            .field("environment_entries", &self.env.len())
            .finish()
    }
}

/// Selects a trusted service manifest for containers with a matching label.
#[derive(Clone, Debug)]
pub struct GuestServiceLaunch {
    /// The label that enables the closed service route.
    pub label: String,
    /// The required label value.
    pub value: String,
    /// The validated manifest location in the guest image.
    pub manifest: String,
    /// The private credential shared by this object and its slave.
    pub credential: Secret,
}

impl PartialEq for GuestServiceLaunch {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label
            && self.value == other.value
            && self.manifest == other.manifest
            && self.credential.ct_eq(&other.credential)
    }
}

impl Eq for GuestServiceLaunch {}

fn blob_error(error: &StorageError) -> crate::shared::error::SandboxError {
    crate::shared::error::SandboxError::Io {
        op: "access Durable Object storage".into(),
        message: error.to_string(),
    }
}

/// The one timer of a DO.
pub trait DoAlarm: Send + Sync + 'static {
    /// Sets the alarm at `at_unix_ms`. It replaces a pending alarm.
    ///
    /// # Errors
    /// The error of the platform call.
    fn set(&self, at_unix_ms: u64) -> BoxFuture<'_, SandboxResult<()>>;

    /// Clears the alarm.
    ///
    /// # Errors
    /// The error of the platform call.
    fn clear(&self) -> BoxFuture<'_, SandboxResult<()>>;
}

/// The Worker-wide list of sandboxes.
///
/// It is a view: an index error is logged and does not fail the call.
pub trait SandboxIndex: Send + Sync + 'static {
    /// Adds or replaces one entry.
    ///
    /// # Errors
    /// The error of the index.
    fn put(&self, info: crate::shared::control::SandboxInfo) -> BoxFuture<'_, SandboxResult<()>>;

    /// Removes one entry. A missing entry is not an error.
    ///
    /// # Errors
    /// The error of the index.
    fn remove(&self, id: &crate::shared::ids::SandboxId) -> BoxFuture<'_, SandboxResult<()>>;
}

/// What one DO can do.
///
/// It is one bundle: the container, the store, the alarm, the index and the
/// configuration. A caller builds it from the DO state.
#[derive(Clone)]
pub struct CloudflareHost {
    /// The container of this DO.
    pub container: Arc<dyn ContainerApi>,
    /// The key-value store of this DO.
    pub storage: Arc<dyn BlobStore>,
    /// The one timer of this DO.
    pub alarm: Arc<dyn DoAlarm>,
    /// The Worker-wide list of sandboxes.
    pub index: Arc<dyn SandboxIndex>,
    /// An optional service binding for remote slave endpoints.
    pub service: Option<Arc<dyn do_slave::ServiceBinding>>,
    /// Defers the record writes of the create task to this host coroutine.
    ///
    /// The Durable Object's own async task flushes it, where a storage promise
    /// settles.
    pub record_writer: Arc<dyn RecordWriter>,
    /// Runs the container promises that a valtron task must not await on this
    /// host coroutine. `None` on a host with no foreign promise.
    pub host_spawn: Option<Arc<dyn crate::shared::control::HostSpawn>>,
    /// The configuration of this part.
    pub config: Arc<CloudflareConfig>,
}

/// The configuration of the Cloudflare part.
///
/// Every field is configuration, never a constant in a code path. Build a value
/// with [`CloudflareConfig::default`] and change the fields that matter with the
/// `with_` methods.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloudflareConfig {
    /// Restrict host networking to these origins. The default uses the requested network mode.
    pub outbound: Option<outbound::OutboundPolicy>,
    /// The name that a sandbox spec must use for its container image.
    ///
    /// Default `sandbox`: the image name of the Worker configuration.
    pub image_name: String,
    /// The name of this DO: the container identifier and the sandbox identifier.
    ///
    /// Default `sandbox`. Feature 08 sets the DO name.
    pub name: String,
    /// The port of the slave in the container.
    ///
    /// Default 1024.
    pub slave_port: u16,
    /// The path of the slave in the container.
    ///
    /// Default `/usr/local/bin/agent_sandbox`.
    pub slave_path: String,
    /// An optional guest service manifest and routing credential.
    pub guest_service: Option<GuestServiceLaunch>,
    /// The time with no request after which the sandbox stops.
    ///
    /// Default 10 minutes: the default `sleepAfter` of `@cloudflare/containers`.
    pub idle_timeout: Duration,
    /// The deadline for the slave to answer after the container starts.
    ///
    /// Default 60 s. A cold container start with a first image pull takes much
    /// longer than a micro virtual machine (VM) boot.
    pub boot_timeout: Duration,
    /// The deadline for one call to the container.
    ///
    /// Default 30 s. A cold Durable Object or container takes seconds on a
    /// continuous integration (CI) runner: the first call of a test took about
    /// 5 s, which one unary `rpc_timeout` of 5 s does not cover.
    pub call_timeout: Duration,
    /// The deadline for a remote `Wait` call, or `None` for no deadline.
    ///
    /// Default `None`: a container runs for hours, so a boot deadline is wrong.
    pub wait_timeout: Option<Duration>,
    /// The most bytes of error text that one port error carries.
    ///
    /// Default 64 KiB: [`crate::shared::limits::SandboxLimits::max_error_message`].
    pub max_error_message: usize,
    /// The most response frames held for one streaming response.
    ///
    /// Default 4: [`foundation_core::valtron::Pipe::DEFAULT_DEPTH`].
    pub stream_queue_len: usize,
    /// The longest time that one streaming response stays open.
    ///
    /// The limit applies to each `Exec`, `Create` and `FileRead` response, not
    /// to the sandbox. A second command gets a new stream and a new deadline.
    /// At the deadline the stream ends with `deadline_exceeded`, and the slave
    /// kills its program when the stream ends. An open stream is an open
    /// request, so it keeps the Durable Object (DO) awake and billed.
    ///
    /// Default 1 hour: the value of feature 18. It is longer than the
    /// 60-second `proxy_read_timeout` default of nginx, because one build
    /// command can run for hours. An operator can raise it.
    pub stream_max_duration: Duration,
}

impl Default for CloudflareConfig {
    fn default() -> Self {
        let limits = crate::shared::limits::SandboxLimits::default().for_cloudflare();
        Self {
            outbound: None,
            image_name: crate::shared::CLOUDFLARE_SANDBOX_IMAGE.to_string(),
            name: "sandbox".to_string(),
            slave_port: 1024,
            slave_path: "/usr/local/bin/agent_sandbox".to_string(),
            guest_service: None,
            idle_timeout: Duration::from_secs(600),
            boot_timeout: limits.boot_timeout,
            call_timeout: limits.rpc_timeout,
            wait_timeout: None,
            max_error_message: crate::shared::limits::SandboxLimits::default().max_error_message,
            stream_queue_len: foundation_core::valtron::Pipe::<()>::DEFAULT_DEPTH,
            stream_max_duration: Duration::from_secs(3_600),
        }
    }
}

impl CloudflareConfig {
    /// A configuration with every default.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Require an outbound policy when the guest requests internet access.
    #[must_use]
    pub fn with_outbound(mut self, policy: outbound::OutboundPolicy) -> Self {
        self.outbound = Some(policy);
        self
    }

    /// Replaces [`Self::image_name`].
    #[must_use]
    pub fn with_image_name(mut self, value: impl Into<String>) -> Self {
        self.image_name = value.into();
        self
    }

    /// Replaces [`Self::name`].
    #[must_use]
    pub fn with_name(mut self, value: impl Into<String>) -> Self {
        self.name = value.into();
        self
    }

    /// Replaces [`Self::slave_port`].
    #[must_use]
    pub fn with_slave_port(mut self, value: u16) -> Self {
        self.slave_port = value;
        self
    }

    /// Replaces [`Self::slave_path`].
    #[must_use]
    pub fn with_slave_path(mut self, value: impl Into<String>) -> Self {
        self.slave_path = value.into();
        self
    }

    /// Replaces [`Self::idle_timeout`].
    #[must_use]
    pub fn with_idle_timeout(mut self, value: Duration) -> Self {
        self.idle_timeout = value;
        self
    }

    /// Replaces [`Self::boot_timeout`].
    #[must_use]
    pub fn with_boot_timeout(mut self, value: Duration) -> Self {
        self.boot_timeout = value;
        self
    }

    /// Replaces [`Self::call_timeout`].
    #[must_use]
    pub fn with_call_timeout(mut self, value: Duration) -> Self {
        self.call_timeout = value;
        self
    }

    /// Replaces [`Self::wait_timeout`].
    #[must_use]
    pub fn with_wait_timeout(mut self, value: Option<Duration>) -> Self {
        self.wait_timeout = value;
        self
    }

    /// Replaces [`Self::max_error_message`].
    #[must_use]
    pub fn with_max_error_message(mut self, value: usize) -> Self {
        self.max_error_message = value;
        self
    }

    /// Replaces [`Self::stream_queue_len`].
    #[must_use]
    pub fn with_stream_queue_len(mut self, value: usize) -> Self {
        self.stream_queue_len = value;
        self
    }

    /// Replaces [`Self::stream_max_duration`].
    #[must_use]
    pub fn with_stream_max_duration(mut self, value: Duration) -> Self {
        self.stream_max_duration = value;
        self
    }

    /// The selected service configuration, when the sandbox has its label.
    #[must_use]
    pub fn guest_service_for(
        &self,
        labels: &std::collections::BTreeMap<String, String>,
    ) -> Option<&GuestServiceLaunch> {
        self.guest_service
            .as_ref()
            .filter(|service| labels.get(&service.label) == Some(&service.value))
    }

    /// Builds the startup options for the initial start and each restart.
    #[must_use]
    pub fn start_for_spec(&self, spec: &SandboxSpec) -> ContainerStart {
        let env = self
            .guest_service_for(&spec.labels)
            .map_or_else(Vec::new, |service| {
                vec![
                    (
                        "EWE_SANDBOX_SERVICE_MANIFEST".into(),
                        service.manifest.clone(),
                    ),
                    (
                        "EWE_SANDBOX_SERVICE_TOKEN".into(),
                        service.credential.expose().into(),
                    ),
                ]
            });
        ContainerStart {
            entrypoint: self.slave_entrypoint(),
            enable_internet: spec.network == NetworkMode::Host,
            env,
        }
    }

    /// The entry point of the slave in the container.
    #[must_use]
    pub fn slave_entrypoint(&self) -> Vec<String> {
        vec![
            self.slave_path.clone(),
            "slave".to_string(),
            "--listen".to_string(),
            format!("tcp:0.0.0.0:{}", self.slave_port),
        ]
    }
}

/// The text rule of a failed port fetch.
///
/// The Cloudflare library says "the container is not listening"; the local
/// `wrangler dev` runtime says "Cannot perform I/O on behalf of a different
/// Durable Object" when it refuses a port that another object made; every
/// other error is an [`PortError::Other`]. The readiness wait retries
/// `NotListening` and `Other`, but not [`PortError::PortOwnerMismatch`], which
/// no retry can fix. This function is platform-agnostic, so its test runs on a
/// native host.
#[must_use]
pub fn port_error_from_text(text: &str, max_error_message: usize) -> PortError {
    if text.contains("the container is not listening") {
        PortError::NotListening
    } else if crate::shared::error::is_local_container_port_limit(text) {
        // The local container runtime refused the port of a container that
        // another Durable Object made (issue #1221).
        PortError::PortOwnerMismatch(bounded_port_error_message(text, max_error_message))
    } else {
        PortError::Other(bounded_port_error_message(text, max_error_message))
    }
}

/// Copy at most the configured byte limit without cutting a character.
pub(crate) fn bounded_port_error_message(text: &str, max: usize) -> String {
    let mut end = text.len().min(max);
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_owned()
}

/// One failed port fetch as a sandbox error.
///
/// A port that the local runtime gave to another Durable Object is a fixed
/// limit of `wrangler dev`, not a transient failure, so it becomes the typed
/// `SandboxError::LocalContainerPortLimit` (issue #1221). Every other port
/// error stays a retryable `unavailable`.
#[must_use]
pub fn port_fetch_error(
    error: &PortError,
) -> foundation_errstacks::ErrorTrace<crate::shared::error::SandboxError> {
    use crate::shared::error::SandboxError;
    match error {
        PortError::PortOwnerMismatch(_) => SandboxError::LocalContainerPortLimit.into(),
        _ => SandboxError::Rpc {
            code: "unavailable".to_string(),
            message: error.to_string(),
        }
        .into(),
    }
}
