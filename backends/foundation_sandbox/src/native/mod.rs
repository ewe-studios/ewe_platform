//! Native adapters.
//!
//! Feature 01 adds the slave engine, feature 03 adds the guest-artifact store,
//! feature 04 adds the Firecracker API client, feature 05 adds the Firecracker
//! driver, feature 09 adds libkrun and feature 10 adds Docker.

/// The guest-artifact store: the cache of kernels, root file systems and
/// initramfs archives.
#[cfg(feature = "artifacts")]
pub mod artifacts;

/// The Firecracker API client (feature 04). Feature 05 adds the driver here.
#[cfg(feature = "firecracker")]
pub mod firecracker;

#[cfg(any(
    all(unix, feature = "control"),
    feature = "docker",
    all(any(target_os = "linux", target_os = "macos"), feature = "libkrun"),
    all(target_os = "linux", feature = "firecracker")
))]
mod driver_files;

/// The Firecracker guest network (spec 92, feature 02, task T11).
///
/// It is a host boundary, like [`host`]: it runs the user-space stack on the frame
/// channel of the private network namespace and relays guest traffic to host
/// services. The driver only calls it.
#[cfg(all(target_os = "linux", feature = "firecracker"))]
pub mod firecracker_network;

/// The Docker driver and the container control (feature 10).
#[cfg(feature = "docker")]
pub mod docker;

/// Inspect the requirements for native virtualization drivers.
#[cfg(feature = "control")]
pub mod doctor;

/// Provision a Cloudflare sandbox control plane.
#[cfg(feature = "deploy-cloudflare")]
pub mod deploy;

#[cfg(any(feature = "artifacts", all(unix, feature = "control")))]
mod publication;

/// Native host configuration, process and socket access.
pub mod host;
#[cfg(all(target_os = "linux", feature = "firecracker"))]
pub(crate) mod recovered_process;

/// Select the local operator facilities supported by the host.
pub mod operator;

/// Build and transfer a client-owned workload to a registered host.
#[cfg(feature = "workload-client")]
pub mod workload;

/// Durable operation records and recovery for the native client.
#[cfg(feature = "deployment-project-task")]
pub mod task_history;

/// The tools for a local or remote execution host.
#[cfg(feature = "installer-runtime")]
pub mod install;

/// The sandbox image store (feature 12). It starts `mkfs.ext4` and reads and
/// writes real files, so it is native Unix only.
#[cfg(all(unix, feature = "control"))]
pub mod images;

/// The libkrun driver and its runner (feature 09). The driver is native Unix
/// only; the runner compiles where `libkrun-runner` selects it.
#[cfg(all(
    any(target_os = "linux", target_os = "macos"),
    any(feature = "libkrun", feature = "libkrun-runner")
))]
pub mod libkrun;

/// The record store on disk (feature 10).
#[cfg(feature = "control")]
pub mod record;

/// Bind native sandbox records and files to the configured host.
#[cfg(feature = "control")]
pub mod storage;

/// The tar reader and applier of an image unpack (feature 12). It is portable
/// Unix code, so a test applies a tar to a temporary directory without root.
#[cfg(unix)]
pub mod unpack;

/// The native platform wrapper (feature 05).
#[cfg(feature = "control")]
pub mod platform;

/// The client of a remote control plane (feature 06).
#[cfg(feature = "control")]
pub mod connect;

#[cfg(all(
    unix,
    any(feature = "control", all(target_os = "linux", feature = "slave"))
))]
mod unix_socket;

/// The `SandboxService` server on a Unix domain socket or TCP (feature 06).
#[cfg(feature = "control")]
pub mod serve;

/// Stage and verify a native workload upload.
#[cfg(feature = "workload-delivery")]
pub mod workload_receive;

/// Private control plane diagnostics.
#[cfg(feature = "control")]
pub mod diagnostics;

/// Managed identity and client enrollment for native HTTPS.
#[cfg(feature = "native-lan")]
pub mod enrollment;

/// Same-account discovery and credentials for managed network listeners.
#[cfg(feature = "native-lan")]
pub mod local_tls;

/// The slave: the engine that serves `SlaveService` in the guest. It is a Linux
/// program: process control, signals and the PID 1 duties have no meaning on
/// another target.
#[cfg(all(target_os = "linux", feature = "slave"))]
pub mod slave;

#[cfg(any(feature = "control", all(target_os = "linux", feature = "slave")))]
mod rpc_auth;

/// The named Linux host slave driver.
#[cfg(all(target_os = "linux", feature = "control"))]
pub mod host_slave;

/// An optional guest setting which older slave executables can ignore.
pub const SLAVE_LOG_LEVEL_ENV: &str = "EWE_SANDBOX_SLAVE_LOG_LEVEL";

/// The log level passed to a newly launched slave.
#[derive(Clone, Copy, Debug)]
pub struct SlaveLogLevel(pub tracing::level_filters::LevelFilter);

impl Default for SlaveLogLevel {
    fn default() -> Self {
        Self(tracing::level_filters::LevelFilter::DEBUG)
    }
}

impl SlaveLogLevel {
    /// Read the requested launch setting from the host context.
    #[must_use]
    pub fn from_ctx(ctx: &foundation_context::Ctx) -> Self {
        ctx.get::<Self>().map_or_else(Self::default, |level| *level)
    }
}

/// The native `WireGuard` host adapter.
#[cfg(all(unix, feature = "native-wireguard"))]
pub mod wireguard;

/// The account-scoped control endpoint on Windows.
#[cfg(all(windows, feature = "control"))]
pub mod windows_pipe;
