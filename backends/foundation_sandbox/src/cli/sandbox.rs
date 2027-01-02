//! The `agent_sandbox` command (feature 06).
//!
//! The command is a boundary: it parses arguments, calls one control plane and
//! copies bytes. It holds no rule about sandboxes (invariant I10). With no
//! `--connect`, `run` and `doctor` build a local manager; the other
//! sub-commands need a remote control plane, because a local sandbox ends with
//! the process.

#![allow(
    clippy::needless_pass_by_value,
    reason = "the program entry and its helpers take ownership of the parsed arguments"
)]

use std::io::{BufRead as _, BufReader, IsTerminal as _, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::str::FromStr as _;
use std::sync::Arc;

use clap::{Args, Parser, Subcommand, ValueEnum};
use foundation_context::Ctx;
use foundation_http::ShutdownSignal;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::OpenMode;
use foundation_nativeapis::signal::{signal_task, SignalEvent, SignalKind};
use futures::{FutureExt as _, StreamExt as _};

use crate::cli::{parse_connect, parse_listen};
#[cfg(feature = "deploy-cloudflare-cli")]
use crate::host_client::{HostName, NamedHostError};
#[cfg(all(unix, feature = "images"))]
use crate::native::docker::api::DockerApi;
use crate::native::host::local_manager;
#[cfg(all(unix, feature = "images"))]
use crate::native::images::build::executor::{BuildEvent, BuildProgress, ImageBuilder};
#[cfg(all(unix, feature = "images"))]
use crate::native::images::build::BuildOptions;
#[cfg(all(unix, feature = "images"))]
use crate::native::images::import::{
    ImageImporter, ImageSource, ImportEvent, ImportOptions, ImportProgress, ImportReport,
    ImportStream,
};
#[cfg(all(unix, feature = "images"))]
use crate::native::images::registry::{OciReference, RegistryAuth, RegistryOptions};
#[cfg(all(unix, feature = "images"))]
use crate::native::images::ImageStore;
use crate::native::serve::{bind_control, start_bound, ServeConfig, ServeError};
#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
use crate::native::serve::{bind_control_tls, TlsControl};
use crate::shared::command::{Command, ExecEvent, ExitStatus, StdinMode};
use crate::shared::control::run::{RunEnd, SandboxRun};
use crate::shared::control::{ExitReport, SandboxHandle, SandboxProvider, SandboxRpcClient};
use crate::shared::driver::CreateProgress;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::handles::{ExecEvents, ExecHandle};
#[cfg(any(feature = "artifacts-remote", all(unix, feature = "images")))]
use crate::shared::host::SandboxHost;
use crate::shared::ids::DriverId;
use crate::shared::images::is_image_key;
use crate::shared::limits::SandboxLimits;
use crate::shared::listen::ListenAddress;
use crate::shared::spec::{
    ImageRef, KernelSource, NetworkMode, PublishedTcpPort, RootFs, RootMode, SandboxSpec,
};
use crate::shared::Secret;

/// A usage error (sysexits.h `EX_USAGE`).
const EXIT_USAGE: i32 = 64;
/// A listener that another server holds (sysexits.h `EX_UNAVAILABLE`).
const EXIT_UNAVAILABLE: i32 = 69;
/// The sandbox or the control plane failed.
pub(super) const EXIT_FAILURE: i32 = 125;

/// The environment variable that names the control plane.
const CONNECT_ENV: &str = "EWE_SANDBOX_CONNECT";
/// The environment variable that holds the bearer token.
const TOKEN_ENV: &str = "EWE_SANDBOX_TOKEN";

/// The `agent_sandbox` program.
#[derive(Debug, Parser)]
#[command(name = "agent_sandbox", about = "Start and use sandboxes")]
pub struct SandboxCli {
    /// The sub-command.
    #[command(subcommand)]
    pub command: SandboxCommand,
}

/// The sub-commands.
#[derive(Debug, Subcommand)]
pub enum SandboxCommand {
    /// Administer a registered Cloudflare deployment.
    #[cfg(feature = "deploy-cloudflare-cli")]
    #[command(subcommand)]
    Cloudflare(crate::cli::personal_worker::CloudflareCommand),
    /// Deploy a sandbox control plane.
    #[cfg(feature = "deploy-cloudflare-cli")]
    Deploy(crate::cli::deploy::DeployArgs),
    /// Register a sandbox control plane.
    #[cfg(feature = "deploy-cloudflare-cli")]
    Hosts(crate::cli::hosts::HostsArgs),
    /// Inspect and recover saved operations.
    #[cfg(feature = "deploy-cloudflare-cli")]
    Tasks(crate::cli::task_history::TasksArgs),
    /// Install or check the tools for this host.
    #[cfg(feature = "installer")]
    Install(crate::cli::install::InstallArgs),
    /// Provision, harden, and audit bare-metal Linux hosts.
    #[cfg(feature = "baremetal")]
    Baremetal(crate::cli::baremetal::BaremetalArgs),
    /// Create one sandbox, run one command in it and print the output.
    Run(RunArgs),
    /// Serve the control plane on a Unix domain socket or TCP.
    Serve(ServeArgs),
    /// Issue a one-use invitation for an operator device.
    #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    Invite(InviteArgs),
    /// Create one sandbox and print its identifier.
    Create(CreateArgs),
    /// Run one command in an existing sandbox.
    Exec(ExecArgs),
    /// Read the retained output and status of a background command.
    ExecResult(ExecResultArgs),
    /// List the live sandboxes.
    List(HostConnectArgs),
    /// Stop one sandbox.
    Stop(StopArgs),
    /// Kill one sandbox.
    Kill(IdArgs),
    /// Bind existing native storage to this host.
    MigrateNativeStorage(crate::cli::storage::MigrateArgs),
    /// Report what this host can run.
    Doctor(DoctorArgs),
    /// Manage the local sandbox images (feature 13).
    #[cfg(feature = "images")]
    Image(ImageArgs),
    /// Build and register a Firecracker kernel on this host.
    #[cfg(feature = "artifacts-remote")]
    Kernel(KernelArgs),
}

/// The options of a sandbox request.
#[derive(Debug, Clone, Args)]
pub struct SpecArgs {
    /// Request an exact driver from the control plane.
    #[arg(long)]
    pub driver: Option<String>,
    /// The root file system: a directory, a `.ext4` file or a `.squashfs` file.
    #[arg(long, conflicts_with_all = ["image", "image_key"])]
    pub rootfs: Option<PathBuf>,
    /// An image name or a local image tag.
    #[arg(long, conflicts_with = "image_key")]
    pub image: Option<String>,
    /// The content key of an image in the control plane image store.
    #[arg(long)]
    pub image_key: Option<String>,
    /// A Linux kernel file on the control plane host.
    #[arg(long, conflicts_with = "kernel_name")]
    pub kernel: Option<PathBuf>,
    /// The name of a pinned or locally built Linux kernel.
    #[arg(long)]
    pub kernel_name: Option<String>,
    /// The number of virtual CPUs.
    #[arg(long, default_value_t = 1)]
    pub vcpus: u8,
    /// The memory in mebibytes.
    #[arg(long = "memory-mib", default_value_t = 512)]
    pub memory_mib: u32,
    /// The network mode: `none` or `host`.
    #[arg(long, default_value = "none")]
    pub network: String,
    /// The upstream DNS server IP address.
    #[arg(long, value_name = "IP")]
    pub dns: Option<std::net::IpAddr>,
    /// Publish one guest TCP port on the host loopback interface. Repeat for each port.
    #[arg(long, value_name = "LOOPBACK:HOST_PORT:GUEST_PORT")]
    pub publish: Vec<String>,
    /// A base environment entry, as `KEY=VALUE`. Repeat it for each entry.
    #[arg(long = "env", value_name = "KEY=VALUE")]
    pub env: Vec<String>,
    /// The working directory in the sandbox.
    #[arg(long, default_value = "/workspace")]
    pub workdir: String,
    /// Mount the root read only: only `/tmp`, `/run` and the work directory are
    /// writable.
    #[arg(long = "read-only")]
    pub read_only: bool,
    /// Select the direct Firecracker monitor when the host allows it.
    #[arg(long)]
    pub unjailed: bool,
}

/// Where the control plane is.
#[derive(Debug, Clone, Default, Args)]
pub struct ConnectArgs {
    /// The control plane: `unix:<path>`, `tcp:<host>:<port>` or
    /// `http(s)://<address>`. The default is `EWE_SANDBOX_CONNECT`.
    #[arg(long)]
    pub connect: Option<String>,
    /// The file whose first line holds the bearer token for the control plane.
    #[arg(long = "token-file")]
    pub token_file: Option<PathBuf>,
}

/// The named host or explicit control plane for a sandbox operation.
#[derive(Debug, Clone, Default, Args)]
pub struct HostConnectArgs {
    /// The control plane address and credentials.
    #[command(flatten)]
    pub direct: ConnectArgs,
    /// The registered control plane name, or local for this machine.
    #[cfg(feature = "deploy-cloudflare-cli")]
    #[arg(long, conflicts_with_all = ["connect", "token_file"])]
    pub host: Option<HostName>,
}

impl HostConnectArgs {
    fn uses_direct_endpoint(&self) -> bool {
        #[cfg(feature = "deploy-cloudflare-cli")]
        if self.host.is_some() {
            return false;
        }
        resolve_connect(&self.direct).is_some()
    }

    fn has_endpoint(&self) -> bool {
        #[cfg(feature = "deploy-cloudflare-cli")]
        if self.host.is_some() {
            return true;
        }
        self.uses_direct_endpoint()
    }

    #[cfg(feature = "deploy-cloudflare-cli")]
    fn uses_named_route(&self, ctx: &Ctx) -> bool {
        self.host.is_some()
            || (self.direct.connect.is_none()
                && self.direct.token_file.is_none()
                && ctx.get::<NamedRoutes>().is_some())
    }
}

/// Use saved names even when a legacy endpoint environment variable is set.
#[cfg(feature = "deploy-cloudflare-cli")]
pub struct NamedRoutes;

/// `run`: one sandbox, one command.
#[derive(Debug, Args)]
pub struct RunArgs {
    /// The sandbox request.
    #[command(flatten)]
    pub spec: SpecArgs,
    /// Where the control plane is.
    #[command(flatten)]
    pub connect: HostConnectArgs,
    /// The program and its arguments, after `--`. An imported local image can supply them.
    #[arg(last = true, num_args = 1..)]
    pub program: Vec<String>,
}

/// Create a sandbox through the control plane at `--connect`.
#[derive(Debug, Args)]
#[command(args_conflicts_with_subcommands = true)]
pub struct CreateArgs {
    /// Name for the new sandbox.
    #[arg(long)]
    pub name: Option<crate::shared::ids::SlaveName>,

    /// The sandbox request when no target subcommand is used.
    #[command(flatten)]
    pub spec: SpecArgs,
    /// The control plane address and credentials.
    #[command(flatten)]
    pub connect: HostConnectArgs,
    /// Seconds without advancing create work before reporting a stall.
    #[arg(long, global = true, value_name = "SECONDS")]
    pub create_idle_timeout: Option<u64>,
    /// Seconds allowed for one create stage without byte measurements.
    #[arg(long, global = true, value_name = "SECONDS")]
    pub create_opaque_timeout: Option<u64>,
    /// Total seconds allowed for the create operation.
    #[arg(long, global = true, value_name = "SECONDS")]
    pub create_timeout: Option<u64>,
    /// The execution target on the selected control plane.
    #[command(subcommand)]
    pub target: Option<Box<CreateTarget>>,
}

/// The options used by every create form.
#[derive(Debug, Args)]
pub struct CreateRequestArgs {
    /// Name for the new sandbox.
    #[arg(long)]
    pub name: Option<crate::shared::ids::SlaveName>,
    /// The sandbox request.
    #[command(flatten)]
    pub spec: SpecArgs,
    /// The control plane address and credentials.
    #[command(flatten)]
    pub connect: HostConnectArgs,
}

/// The execution driver requested from a control plane.
#[derive(Debug, Subcommand)]
pub enum CreateTarget {
    /// Start a Firecracker microVM.
    Firecracker(CreateRequestArgs),
    /// Start a libkrun microVM.
    Libkrun(CreateRequestArgs),
    /// Start a Linux Docker container.
    Docker(CreateRequestArgs),
    /// Select a Cloudflare execution target.
    #[command(args_conflicts_with_subcommands = true)]
    Cloudflare {
        /// Name of a new personal control plane.
        #[arg(long)]
        name: Option<String>,
        /// Save a new plane under this alias, or select its existing verified registration.
        #[arg(long)]
        host: Option<crate::host_client::HostName>,
        /// Exact owner email for the new control plane.
        #[arg(long)]
        email: Option<String>,
        /// Override the configured Cloudflare account for this creation.
        #[arg(long)]
        account_id: Option<String>,
        /// Protect the deployment with Cloudflare Access.
        #[arg(long)]
        with_cf_access: bool,
        /// Confirm a failed preliminary read for this pending container application.
        #[cfg(feature = "deploy-cloudflare-cli")]
        #[arg(long, requires = "with_cf_access")]
        confirm_container_prewrite_failure: Option<String>,
        /// Seconds to wait for the browser sign-in. The default is 180. The range is 1 to 3600.
        #[arg(long, default_value_t = 180, value_parser = clap::value_parser!(u64).range(1..=3600))]
        login_timeout: u64,
        /// Project root that contains the personal deployment plan.
        #[arg(long, default_value = ".")]
        project_root: PathBuf,
        /// The execution target of the Cloudflare control plane.
        #[command(subcommand)]
        target: Option<CloudflareCreateTarget>,
    },
}

/// The targets offered by the Cloudflare control plane.
#[derive(Debug, Subcommand)]
pub enum CloudflareCreateTarget {
    /// Start a Linux container managed by a Durable Object.
    Container(CreateRequestArgs),
}

impl CreateTarget {
    fn into_request(self) -> Option<(DriverId, CreateRequestArgs)> {
        Some(match self {
            Self::Firecracker(args) => (DriverId::Firecracker, args),
            Self::Libkrun(args) => (DriverId::Libkrun, args),
            Self::Docker(args) => (DriverId::Docker, args),
            Self::Cloudflare {
                target: Some(CloudflareCreateTarget::Container(args)),
                ..
            } => (DriverId::CloudflareContainer, args),
            Self::Cloudflare { target: None, .. } => return None,
        })
    }
}

/// `exec`: one command in an existing sandbox.
#[derive(Debug, Args)]
pub struct ExecArgs {
    /// Where the control plane is.
    #[command(flatten)]
    pub connect: HostConnectArgs,
    /// The sandbox identifier.
    #[arg(required_unless_present = "name")]
    pub sandbox_id: Option<String>,
    /// Run the command in this named sandbox.
    #[arg(long, conflicts_with = "sandbox_id")]
    pub name: Option<crate::shared::ids::SlaveName>,
    /// A command environment entry, as `KEY=VALUE`.
    #[arg(long = "env", value_name = "KEY=VALUE")]
    pub env: Vec<String>,
    /// The working directory of the command.
    #[arg(long)]
    pub workdir: Option<String>,
    /// Keep the accepted command running if this client disconnects.
    #[arg(long)]
    pub background: bool,
    /// Reuse this invocation identifier to retrieve the background result.
    #[arg(long, requires = "background")]
    pub exec_id: Option<crate::shared::ids::ExecId>,
    /// The execution budget in seconds, independent of the client connection.
    #[arg(long, requires = "background")]
    pub execution_timeout: Option<u64>,
    /// The program and its arguments, after `--`.
    #[arg(last = true, required = true, num_args = 1..)]
    pub program: Vec<String>,
}

/// `exec-result` selects one invocation.
#[derive(Debug, Args)]
pub struct ExecResultArgs {
    /// Where the control plane is.
    #[command(flatten)]
    pub connect: HostConnectArgs,
    /// The sandbox identifier.
    pub sandbox_id: String,
    /// The original invocation identifier.
    pub exec_id: crate::shared::ids::ExecId,
}

/// `stop` and `kill`.
#[derive(Debug, Args)]
pub struct IdArgs {
    /// Where the control plane is.
    #[command(flatten)]
    pub connect: HostConnectArgs,
    /// The sandbox identifier.
    #[arg(required_unless_present = "name")]
    pub sandbox_id: Option<String>,
    /// The sandbox name.
    #[arg(long, conflicts_with = "sandbox_id")]
    pub name: Option<crate::shared::ids::SlaveName>,
}

/// `stop` options.
#[derive(Debug, Args)]
pub struct StopArgs {
    /// The sandbox to stop.
    #[command(flatten)]
    pub target: IdArgs,
    /// Fail if the substrate does not exit with code zero on its own.
    #[arg(long)]
    pub require_clean: bool,
}

/// `serve`.
#[derive(Debug, Args)]
pub struct ServeArgs {
    /// Serve management only through the `WireGuard` overlay.
    #[cfg(all(unix, feature = "native-wireguard", feature = "deploy-cloudflare-cli"))]
    #[arg(long, requires_all = ["address", "port"], conflicts_with_all = ["tls_cert", "tls_key", "token_file"])]
    pub wireguard: bool,
    /// The control plane diagnostic level.
    #[arg(long, default_value = "debug")]
    pub log_level: tracing::level_filters::LevelFilter,
    /// The diagnostic level of slaves launched by this control plane.
    #[arg(long, default_value = "debug")]
    pub slave_log_level: tracing::level_filters::LevelFilter,
    /// The listen address. The operator defaults to its local socket.
    #[arg(long)]
    pub listen: Option<String>,
    /// Disable the private local management listener.
    #[arg(long, conflicts_with = "socket")]
    pub no_socket: bool,
    /// The path of the private Unix socket.
    #[arg(long)]
    pub socket: Option<PathBuf>,
    /// The local network address for a TLS listener.
    #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    #[arg(long, requires = "port", conflicts_with = "listen")]
    pub address: Option<std::net::IpAddr>,
    /// The local port of the TLS listener.
    #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    #[arg(long, requires = "address", value_parser = clap::value_parser!(u16).range(1..))]
    pub port: Option<u16>,
    /// The file whose first line is the token of a TCP listener.
    #[arg(long = "token-file")]
    pub token_file: Option<PathBuf>,
    /// The certificate chain of the HTTPS listener.
    #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    #[arg(long, requires_all = ["tls_key", "token_file"])]
    pub tls_cert: Option<PathBuf>,
    /// The private key of the HTTPS listener.
    #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    #[arg(long, requires = "tls_cert")]
    pub tls_key: Option<PathBuf>,
    /// The HTTPS origin advertised by a network listener.
    #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    #[arg(long)]
    pub endpoint: Option<String>,
    /// The driver order, as a comma list.
    #[arg(long = "driver-order")]
    pub driver_order: Option<String>,
    /// Use one native sandbox driver.
    #[arg(long, conflicts_with = "driver_order", value_parser = ["docker", "firecracker", "libkrun", "krun"])]
    pub driver: Option<String>,
    /// Register an existing slave. Repeat for multiple slaves.
    #[arg(long = "slave", value_name = "address=ADDRESS,token-file=PATH", value_parser = parse_slave_registration)]
    pub slaves: Vec<crate::native::connect::SlaveRegistration>,
}

/// The arguments for one enrollment invitation.
#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
#[derive(Debug, Args)]
pub struct InviteArgs {
    /// The HTTPS origin of the managed listener.
    #[arg(long)]
    pub(super) endpoint: String,
    /// The lifetime of the invitation in seconds.
    #[arg(long, default_value_t = 600)]
    pub(super) valid_for_seconds: u64,
}

/// `doctor`.
#[derive(Debug, Args)]
pub struct DoctorArgs {
    /// Check one driver or both virtualization drivers.
    #[arg(long, value_enum, conflicts_with = "driver_order")]
    pub driver: Option<DoctorDriverArg>,
    /// The driver order, as a comma list.
    #[arg(long = "driver-order")]
    pub driver_order: Option<String>,
}

/// The virtualization drivers that doctor can check.
#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum DoctorDriverArg {
    /// Check Firecracker.
    Firecracker,
    /// Check libkrun.
    Libkrun,
    /// Check both drivers.
    All,
}

/// `image`: the local sandbox images.
#[cfg(feature = "images")]
#[derive(Debug, Args)]
pub struct ImageArgs {
    /// The image sub-command.
    #[command(subcommand)]
    pub command: ImageCommand,
}

/// The image sub-commands.
#[cfg(feature = "images")]
#[derive(Debug, Subcommand)]
pub enum ImageCommand {
    /// Create a fresh image from a prepared directory.
    Create(ImageCreateArgs),
    /// Import a Docker image, a tar file or the Alpine archive.
    Import(ImageImportArgs),
    /// List the local images.
    List,
    /// Remove one image by tag or key.
    Rm(ImageRmArgs),
    /// Verify the complete disk of one stored image.
    Verify {
        /// The tag or the 32-character key of the image.
        image: String,
    },
    /// Build an image from a Sandboxfile (feature 14).
    Build(ImageBuildArgs),
    /// Submit an image build that the control service owns.
    #[cfg(all(feature = "workload-delivery", feature = "workload-client"))]
    BuildRemote(super::image_build_service::SubmitArgs),
    /// Read the result of an accepted image build.
    #[cfg(all(feature = "workload-delivery", feature = "workload-client"))]
    BuildResult(super::image_build_service::OperationArgs),
    /// Cancel an accepted image build.
    #[cfg(all(feature = "workload-delivery", feature = "workload-client"))]
    BuildCancel(super::image_build_service::OperationArgs),
}

/// `image create` options.
#[cfg(feature = "images")]
#[derive(Debug, Args)]
pub struct ImageCreateArgs {
    /// The directory containing the files to copy into the image.
    #[arg(long)]
    pub from_dir: PathBuf,
    /// The guest disk capacity in mebibytes. Omit to size it from the input.
    #[arg(long = "guest-disk-size-mib", alias = "size-mib", default_value_t = 0)]
    pub size_mib: u32,
    /// The optional image tag.
    #[arg(long)]
    pub tag: Option<String>,
}

/// `image import`: one source becomes one sandbox image.
#[cfg(feature = "images")]
#[derive(Debug, Args)]
pub struct ImageImportArgs {
    /// The source: `docker:NAME`, `tar:PATH`, `alpine:VERSION` or
    /// `oci:REFERENCE`.
    pub source: String,
    /// The tag that the image gets.
    #[arg(long)]
    pub tag: Option<String>,
    /// The guest disk capacity in mebibytes. Omit to size it from the input.
    #[arg(long = "guest-disk-size-mib", alias = "size-mib")]
    pub size_mib: Option<u32>,
    /// A start command, as a JSON array of strings.
    #[arg(long)]
    pub cmd: Option<String>,
    /// A base environment entry, as `KEY=VALUE`. Repeat it for each entry.
    #[arg(long = "env", value_name = "KEY=VALUE")]
    pub env: Vec<String>,
    /// Do not pull a Docker image that the daemon does not have.
    #[arg(long = "no-pull")]
    pub no_pull: bool,
    /// The user name of the registry of an `oci:` source.
    #[arg(long)]
    pub username: Option<String>,
    /// Read the registry password from standard input.
    ///
    /// This keeps the password out of the process list and the shell history.
    #[arg(long = "password-stdin")]
    pub password_stdin: bool,
    /// A registry host that this command reaches with `http://`.
    ///
    /// Repeat it for each host. A local test registry needs it.
    #[arg(long = "insecure-registry", value_name = "HOST")]
    pub insecure_registry: Vec<String>,
}

/// `image rm`: one tag or key.
#[cfg(feature = "images")]
#[derive(Debug, Args)]
pub struct ImageRmArgs {
    /// The tag or the 32-character key of the image.
    pub image: String,
}

/// `image build`: one Sandboxfile becomes one image.
#[cfg(feature = "images")]
#[derive(Debug, Args)]
pub struct ImageBuildArgs {
    /// The build file. The default is `<context>/Sandboxfile`.
    #[arg(short = 'f', long)]
    pub file: Option<PathBuf>,
    /// The tag that the image gets.
    #[arg(long)]
    pub tag: Option<String>,
    /// The guest disk capacity in mebibytes. Omit to size a fresh base from its input.
    #[arg(long = "guest-disk-size-mib", alias = "size-mib")]
    pub size_mib: Option<u32>,
    /// Run every step after FROM, ignoring the cache.
    #[arg(long = "no-cache")]
    pub no_cache: bool,
    /// Request direct Firecracker for build guests. The host must permit it.
    #[arg(long)]
    pub unjailed: bool,
    /// Build the pinned release recipe in the package builder.
    #[arg(long, hide = true)]
    release_recipe: bool,
    /// The build context: the directory that ADD paths are relative to.
    #[arg(default_value = ".")]
    pub context: PathBuf,
}

/// The Firecracker kernel commands.
#[cfg(feature = "artifacts-remote")]
#[derive(Debug, Args)]
pub struct KernelArgs {
    #[command(subcommand)]
    command: KernelCommand,
}

#[cfg(feature = "artifacts-remote")]
#[derive(Debug, Subcommand)]
enum KernelCommand {
    /// Build a Kernelfile and export or tag verified kernels.
    Build {
        /// The recipe path.
        #[arg(short, long, default_value = "Kernelfile")]
        file: PathBuf,
        /// The optional name to use in the Sandboxfile.
        #[arg(long)]
        tag: Option<String>,
        /// Export both AMD64 and Arm64 kernels.
        #[arg(long, conflicts_with_all = ["amd64", "arm64"])]
        all: bool,
        /// Export an AMD64 kernel.
        #[arg(long, conflicts_with = "arm64")]
        amd64: bool,
        /// Export an Arm64 kernel.
        #[arg(long)]
        arm64: bool,
        /// The number of parallel make jobs per architecture.
        #[arg(short = 'j', long)]
        jobs: Option<usize>,
    },
}

#[cfg(feature = "artifacts-remote")]
async fn kernel_command(ctx: Ctx, args: KernelArgs) -> i32 {
    use crate::native::artifacts::{
        kernelfile::{KernelBuildOptions, KernelTargets, PortableKernelBuildOptions},
        ArtifactStore,
    };
    use crate::shared::spec::GuestArch;

    let KernelCommand::Build {
        file,
        tag,
        all,
        amd64,
        arm64,
        jobs,
    } = args.command;
    if let Err(error) = crate::cli::storage::open(&ctx).await {
        return failure(&error);
    }
    let host = match SandboxHost::from_ctx(&ctx) {
        Ok(host) => host,
        Err(error) => return failure(&error),
    };
    let path = match std::env::var("PATH") {
        Ok(path) => path,
        Err(error) => return usage(&format!("cannot read PATH: {error}")),
    };
    let jobs = jobs.unwrap_or_else(|| {
        std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get)
    });
    let targets = match (all, amd64, arm64) {
        (true, _, _) => KernelTargets::All,
        (_, true, _) => KernelTargets::One(GuestArch::X86_64),
        (_, _, true) => KernelTargets::One(GuestArch::Aarch64),
        (_, _, _) => KernelTargets::Recipe,
    };
    let store = match ArtifactStore::for_host(ctx).await {
        Ok(store) => store,
        Err(error) => return failure(&error),
    };
    let result = async {
        if let (KernelTargets::Recipe, Some(tag)) = (targets, tag.as_ref()) {
            return store
                .build_kernel(
                    &KernelBuildOptions {
                        file,
                        tag: tag.clone(),
                        path,
                        jobs,
                    },
                    &host,
                )
                .await
                .map(|kernel| vec![kernel]);
        }
        store
            .build_portable_kernels(
                &PortableKernelBuildOptions {
                    file,
                    targets,
                    output_dir: PathBuf::from("builds"),
                    tag,
                    path,
                    jobs,
                },
                &host,
            )
            .await
    }
    .await;
    match result {
        Ok(kernels) => {
            for (path, record) in kernels {
                println!("{}  {}", record.kernel_sha256, path.display());
            }
            0
        }
        Err(error) => failure(&error),
    }
}

/// Host services used by the local run and image import commands.
#[async_trait::async_trait]
pub trait LocalSandboxCommands: Send + Sync {
    /// Open the control plane for one local command.
    ///
    /// # Errors
    /// Returns an error if the local control plane is unavailable.
    async fn provider(&self, ctx: &Ctx) -> SandboxResult<Arc<dyn SandboxProvider>>;

    /// Open the Docker image source.
    ///
    /// # Errors
    /// Returns an error if the Docker client cannot use its configuration.
    #[cfg(all(unix, feature = "images"))]
    fn docker(&self) -> SandboxResult<Arc<dyn DockerApi>>;
}

/// The local sandbox command services supplied by the host entry point.
pub struct LocalSandboxCommandEnv(pub Arc<dyn LocalSandboxCommands>);

impl LocalSandboxCommandEnv {
    fn from_ctx(ctx: &Ctx) -> SandboxResult<Arc<Self>> {
        ctx.get::<Self>()
            .ok_or_else(|| SandboxError::HostNotConfigured.into())
    }
}

/// Run one sandbox command and return its process exit code.
#[must_use]
pub async fn run(ctx: Ctx, cli: SandboxCli) -> i32 {
    #[cfg(feature = "deploy-cloudflare-cli")]
    if let Some((host, workload, operation)) = command_task(&ctx, &cli.command) {
        let limits = SandboxLimits::default();
        let opened =
            crate::cli::task_history::start(&ctx, &limits, host.as_ref(), workload, operation)
                .await;
        let ctx = match opened {
            Ok(ctx) => ctx,
            Err(error) => {
                eprintln!("ewe_sandbox: {error}");
                return i32::from(error.exit_code());
            }
        };
        if let Err(error) = crate::native::task_history::record_step(
            &ctx,
            crate::shared::task_history::TaskStep::Execute,
            None,
        )
        .await
        {
            return named_failure(&error);
        }
        let status = Box::pin(dispatch(ctx.clone(), cli.command)).await;
        return match crate::cli::task_history::finish(&ctx, status == 0).await {
            Ok(()) => status,
            Err(error) => {
                eprintln!("ewe_sandbox: {error}");
                i32::from(error.exit_code())
            }
        };
    }
    Box::pin(dispatch(ctx, cli.command)).await
}

#[cfg(feature = "deploy-cloudflare-cli")]
fn command_task<'a>(
    ctx: &Ctx,
    command: &'a SandboxCommand,
) -> Option<(
    Option<HostName>,
    Option<&'a crate::shared::ids::SlaveName>,
    crate::shared::task_history::TaskOperation,
)> {
    use crate::shared::task_history::TaskOperation;

    let selection = match command {
        SandboxCommand::Create(args) => (
            args.connect
                .host
                .clone()
                .or_else(|| Some(HostName::local())),
            args.name.as_ref(),
            TaskOperation::Create,
        ),
        SandboxCommand::Run(args) => (
            args.connect
                .host
                .clone()
                .or_else(|| Some(HostName::local())),
            None,
            TaskOperation::Run,
        ),
        SandboxCommand::Exec(args) => (
            history_host(ctx, &args.connect),
            args.name.as_ref(),
            TaskOperation::Exec,
        ),
        SandboxCommand::ExecResult(args) => (
            args.connect
                .host
                .clone()
                .or_else(|| Some(HostName::local())),
            None,
            TaskOperation::Fetch,
        ),
        SandboxCommand::List(args) => (
            args.host.clone().or_else(|| Some(HostName::local())),
            None,
            TaskOperation::List,
        ),
        SandboxCommand::Stop(args) => (
            history_host(ctx, &args.target.connect),
            args.target.name.as_ref(),
            TaskOperation::Stop,
        ),
        SandboxCommand::Kill(args) => (
            history_host(ctx, &args.connect),
            args.name.as_ref(),
            TaskOperation::Kill,
        ),
        SandboxCommand::Hosts(args) => (Some(HostName::local()), None, args.task_operation()?),
        SandboxCommand::Cloudflare(_) => (Some(HostName::local()), None, TaskOperation::Register),
        #[cfg(feature = "artifacts-remote")]
        SandboxCommand::Kernel(_) => (Some(HostName::local()), None, TaskOperation::Build),
        #[cfg(feature = "images")]
        SandboxCommand::Image(args) => {
            let operation = match args.command {
                ImageCommand::List | ImageCommand::Verify { .. } => TaskOperation::List,
                ImageCommand::Rm(_) => TaskOperation::Remove,
                ImageCommand::Import(_) => TaskOperation::Upload,
                #[cfg(all(feature = "workload-delivery", feature = "workload-client"))]
                ImageCommand::BuildRemote(_)
                | ImageCommand::BuildResult(_)
                | ImageCommand::BuildCancel(_) => return None,
                _ => TaskOperation::Build,
            };
            (Some(HostName::local()), None, operation)
        }
        _ => return None,
    };
    Some(selection)
}

#[cfg(feature = "deploy-cloudflare-cli")]
fn history_host(ctx: &Ctx, connect: &HostConnectArgs) -> Option<HostName> {
    if connect.uses_named_route(ctx) {
        connect.host.clone()
    } else {
        Some(HostName::local())
    }
}

async fn dispatch(ctx: Ctx, command: SandboxCommand) -> i32 {
    let limits = SandboxLimits::default();
    match command {
        #[cfg(feature = "deploy-cloudflare-cli")]
        SandboxCommand::Deploy(args) => {
            match Box::pin(crate::cli::deploy::deploy(
                foundation_tasks::TaskContext::new(ctx),
                args,
            ))
            .await
            {
                Ok(()) => 0,
                Err(error) => {
                    eprintln!("agent_sandbox deploy: {error}");
                    i32::from(error.exit_code())
                }
            }
        }
        #[cfg(feature = "installer")]
        SandboxCommand::Install(args) => {
            match crate::cli::install::install(foundation_tasks::TaskContext::new(ctx), args).await
            {
                Ok(()) => 0,
                Err(error) => {
                    eprintln!("agent_sandbox install: {error}");
                    i32::from(error.exit_code())
                }
            }
        }
        #[cfg(feature = "baremetal")]
        SandboxCommand::Baremetal(_) => {
            usage("run baremetal commands through the top-level CLI or TaskRunner")
        }
        #[cfg(feature = "deploy-cloudflare-cli")]
        SandboxCommand::Cloudflare(args) => {
            crate::cli::personal_worker::administration(ctx, args, limits).await
        }
        #[cfg(feature = "deploy-cloudflare-cli")]
        SandboxCommand::Hosts(args) => crate::cli::hosts::run(ctx, args, limits).await,
        #[cfg(feature = "deploy-cloudflare-cli")]
        SandboxCommand::Tasks(args) => {
            crate::cli::task_history::dispatch(&ctx, args, &limits).await
        }
        SandboxCommand::Run(args) => run_command(ctx, args, limits).await,
        SandboxCommand::Serve(args) => Box::pin(serve_command(ctx, args, limits)).await,
        #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
        SandboxCommand::Invite(args) => invite_command(ctx, args, limits).await,
        SandboxCommand::Create(args) => create_command(ctx, args, limits).await,
        SandboxCommand::Exec(args) => exec_command(ctx, args, limits).await,
        SandboxCommand::ExecResult(args) => exec_result_command(ctx, args, limits).await,
        SandboxCommand::List(args) => list_command(ctx, args, limits).await,
        SandboxCommand::Stop(args) => {
            stop_or_kill(ctx, args.target, limits, false, args.require_clean).await
        }
        SandboxCommand::Kill(args) => stop_or_kill(ctx, args, limits, true, false).await,
        SandboxCommand::MigrateNativeStorage(args) => {
            crate::cli::storage::migrate(&ctx, args).await
        }
        SandboxCommand::Doctor(args) => doctor_command(ctx, args, limits).await,
        #[cfg(feature = "images")]
        SandboxCommand::Image(args) => image_command(ctx, args, &limits).await,
        #[cfg(feature = "artifacts-remote")]
        SandboxCommand::Kernel(args) => kernel_command(ctx, args).await,
    }
}

/// Prints a usage error and returns `EXIT_USAGE`.
pub(super) fn usage(message: &str) -> i32 {
    eprintln!("agent_sandbox: {message}");
    EXIT_USAGE
}

/// Prints a control-plane failure and returns `EXIT_FAILURE`.
pub(super) fn failure(error: &foundation_errstacks::ErrorTrace<SandboxError>) -> i32 {
    eprintln!("agent_sandbox: {error}");
    EXIT_FAILURE
}

#[cfg(feature = "deploy-cloudflare-cli")]
fn named_failure(error: &NamedHostError) -> i32 {
    if let NamedHostError::AmbiguousSandbox { hosts, .. } = error {
        let hosts = hosts
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        eprintln!("ewe_sandbox: {error}. Choose --host from {hosts}");
    } else {
        eprintln!("ewe_sandbox: {error}");
    }
    EXIT_FAILURE
}

/// `run`: create, execute, copy the output, stop.
async fn run_command(ctx: Ctx, args: RunArgs, limits: SandboxLimits) -> i32 {
    let local = !args.connect.has_endpoint();
    #[cfg(feature = "deploy-cloudflare-cli")]
    let local = local || (args.connect.host.is_none() && args.connect.uses_named_route(&ctx));
    let use_image_command = args.program.is_empty();
    if use_image_command && (!local || (args.spec.image.is_none() && args.spec.image_key.is_none()))
    {
        return usage("run needs a program after -- or a local imported image");
    }
    let provider = if local {
        match LocalSandboxCommandEnv::from_ctx(&ctx) {
            Ok(local) => local
                .0
                .provider(&ctx)
                .await
                .map_err(|error| failure(&error)),
            Err(error) => Err(failure(&error)),
        }
    } else {
        command_provider(&ctx, &args.connect, &limits).await
    };
    let provider = match provider {
        Ok(provider) => provider,
        Err(code) => return code,
    };
    let root = if local {
        RootSelection::LocalProcess
    } else {
        RootSelection::for_connect(&args.connect, &ctx, false)
    };
    let spec = match build_spec(&ctx, &args.spec, root).await {
        Ok(spec) => spec,
        Err(code) => return code,
    };
    if use_image_command && !matches!(spec.rootfs, RootFs::Image(_)) {
        return usage("run needs a program after -- or a local imported image");
    }
    let stdin = if std::io::stdin().is_terminal() {
        StdinMode::Null
    } else {
        StdinMode::Piped
    };
    eprintln!("agent_sandbox: creating the sandbox");
    let run = match SandboxRun::create(provider.as_ref(), spec, print_create_progress).await {
        Ok(run) => run,
        Err(error) => return failure(&error),
    };
    let signals = start_signal_task(&ctx);
    let drive = async move |handle| {
        run_events(ctx, handle, limits, signals, CommandScope::NewSandbox).await
    };
    let result = if use_image_command {
        run.execute_image(stdin, drive).await
    } else {
        let mut command = Command::new(args.program);
        command.stdin = stdin;
        run.execute(command, drive).await
    };
    let report = match result {
        Ok(report) => report,
        Err(error) => {
            if let Err(cleanup) = error.cleanup {
                eprintln!("agent_sandbox: the sandbox kill failed: {cleanup}");
            }
            return match error.cause.current_context() {
                SandboxError::InvalidSpec { field, reason }
                    if use_image_command && field == "cmd" =>
                {
                    usage(reason)
                }
                _ => failure(&error.cause),
            };
        }
    };
    match report.end {
        RunEnd::Exited(code) => match report.cleanup {
            Ok(_) => code,
            Err(error) => {
                eprintln!("agent_sandbox: the stop failed: {error}");
                EXIT_FAILURE
            }
        },
        RunEnd::Aborted(code) => {
            if let Err(error) = report.cleanup {
                eprintln!("agent_sandbox: the sandbox kill failed: {error}");
            }
            code
        }
    }
}

/// `serve`: bind, serve and stop every sandbox at the end.
fn parse_slave_registration(
    value: &str,
) -> Result<crate::native::connect::SlaveRegistration, String> {
    let pair = value
        .strip_prefix("address=")
        .and_then(|value| value.split_once(",token-file="));
    let (address, path) = pair.ok_or_else(|| "use address=ADDRESS,token-file=PATH".to_string())?;
    if path.is_empty() {
        return Err("the slave registration needs a credential file".to_string());
    }
    Ok(crate::native::connect::SlaveRegistration {
        address: crate::cli::parse_connect(address)?,
        token_file: PathBuf::from(path),
    })
}

async fn serve_command(ctx: Ctx, args: ServeArgs, limits: SandboxLimits) -> i32 {
    use crate::native::diagnostics::{ServerLog, ServerLogConfig};
    #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    if args.address.is_some()
        && args.token_file.is_some()
        && args.tls_cert.is_none()
        && args.tls_key.is_none()
    {
        return usage("--address and --port need managed TLS or both --tls-cert and --tls-key");
    }
    if let Err(error) = crate::cli::storage::open(&ctx).await {
        return failure(&error);
    }
    #[cfg(all(unix, feature = "images", feature = "workload-delivery"))]
    match LocalSandboxCommandEnv::from_ctx(&ctx).and_then(|env| env.0.docker()) {
        Ok(api) => ctx.store(crate::native::images::build::ImageBuildDocker(api)),
        Err(error) => tracing::debug!(
            kind = error.current_context().variant_name(),
            "Docker image source unavailable"
        ),
    }
    let root = crate::native::host::SandboxPaths::root_from_env(|key| std::env::var(key).ok());
    let Some(files) = ctx.get::<NativeFs>() else {
        eprintln!("ewe_sandbox: the host filesystem is not available");
        return EXIT_FAILURE;
    };
    let log = match ServerLog::open(
        &files,
        &root,
        ServerLogConfig {
            level: args.log_level,
            ..Default::default()
        },
    )
    .await
    {
        Ok(log) => log,
        Err(error) => {
            eprintln!(
                "ewe_sandbox: cannot open {}: {error}",
                ServerLog::path(&root).display()
            );
            return EXIT_FAILURE;
        }
    };
    log.event(tracing::Level::INFO, "startup", "begin").await;
    ctx.store(log.clone());
    if args.slave_log_level != tracing::level_filters::LevelFilter::DEBUG {
        ctx.store(crate::native::SlaveLogLevel(args.slave_log_level));
    }
    let code = serve_with_log(ctx, args, limits, &log).await;
    if code == 0 {
        log.event(tracing::Level::INFO, "shutdown", "complete")
            .await;
    } else {
        log.event(tracing::Level::ERROR, "serve", code).await;
    }
    code
}

async fn serve_with_log(
    ctx: Ctx,
    args: ServeArgs,
    limits: SandboxLimits,
    log: &crate::native::diagnostics::ServerLog,
) -> i32 {
    let shutdown = Arc::new(ShutdownSignal::new());
    let (listeners, display) =
        match bind_command_listeners(&ctx, &args, &limits, log, &shutdown).await {
            Ok(bound) => bound,
            Err(code) => return code,
        };
    #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    let publication = match crate::native::local_tls::LocalPublication::prepare(&ctx).await {
        Ok(publication) => publication,
        Err(error) => return named_failure(&error),
    };
    let manager = match serve_manager(&ctx, &args).await {
        Ok(manager) => manager,
        Err(code) => return code,
    };
    if let Err(code) = restore_serve_manager(&ctx, &manager, &limits, log).await {
        return code;
    }
    if let Err(code) = register_serve_slaves(&ctx, &manager, args.slaves, &limits, log).await {
        return code;
    }
    #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    if let Some(publication) = &publication {
        if let Err(code) =
            publish_local_listener(&ctx, &listeners, args.endpoint.as_deref(), publication).await
        {
            return code;
        }
    }
    log.event(tracing::Level::INFO, "listener", &display).await;
    eprintln!("agent_sandbox: listening on {display}");
    let served =
        run_bound_listeners(ctx, listeners, Arc::clone(&manager), limits, &shutdown, log).await;
    #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    if let Some(publication) = publication {
        if let Err(error) = publication.clear().await {
            eprintln!("ewe_sandbox: cannot remove local listener discovery: {error}");
        }
    }

    let Some(served) = served else {
        return EXIT_FAILURE;
    };
    log.event(tracing::Level::TRACE, "cleanup", "stop live sandboxes")
        .await;
    stop_live_sandboxes(manager.as_ref()).await;
    if served.is_err() {
        eprintln!("agent_sandbox: the control server exited without a result");
        return EXIT_FAILURE;
    }
    0
}

async fn bind_command_listeners(
    ctx: &Ctx,
    args: &ServeArgs,
    limits: &SandboxLimits,
    log: &crate::native::diagnostics::ServerLog,
    shutdown: &Arc<ShutdownSignal>,
) -> Result<(ServeListeners, String), i32> {
    #[cfg(all(windows, feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    if !args.no_socket && args.socket.is_none() && args.listen.is_none() && args.address.is_none() {
        if args.token_file.is_some() || args.tls_cert.is_some() || args.endpoint.is_some() {
            return Err(usage(
                "network credentials and endpoint require a network listener",
            ));
        }
        let bound = bind_windows_pipe(ctx, Arc::clone(shutdown), log).await?;
        let display = windows_pipe_label(&bound);
        return Ok((
            ServeListeners {
                bound,
                enrollment: None,
                socket: None,
                auth: None,
            },
            display,
        ));
    }

    let plan = resolve_serve_listen(ctx, args, log).await?;
    let listen = plan.primary;
    let security = serve_security(ctx, args, &listen, limits, log).await?;
    let uses_tls = security.uses_tls;
    #[cfg(all(target_os = "linux", feature = "slave"))]
    configure_host_slave(ctx)?;
    #[cfg(all(unix, feature = "native-wireguard", feature = "deploy-cloudflare-cli"))]
    let wireguard = args.wireguard;
    #[cfg(not(all(unix, feature = "native-wireguard", feature = "deploy-cloudflare-cli")))]
    let wireguard = false;
    let listeners = match bind_requested_listeners(
        ctx,
        wireguard,
        &listen,
        plan.local_socket,
        Arc::clone(shutdown),
        security,
    )
    .await
    {
        Ok(listeners) => listeners,
        Err(error) => {
            log.event(tracing::Level::ERROR, "bind", "listener bind failed")
                .await;
            return Err(report_bind_error(&listen, &error));
        }
    };
    #[cfg(all(windows, feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    let listeners = if args.no_socket {
        listeners
    } else {
        ServeListeners {
            socket: Some(bind_windows_pipe(ctx, Arc::clone(shutdown), log).await?),
            ..listeners
        }
    };
    let display = match listeners.bound.local_addr() {
        Some(addr) if uses_tls => format!("https://{addr}"),
        Some(addr) => format!("tcp:{addr}"),
        None => listen.to_string(),
    };
    Ok((listeners, display))
}

#[cfg(all(windows, feature = "native-lan", feature = "deploy-cloudflare-cli"))]
async fn bind_windows_pipe(
    ctx: &Ctx,
    shutdown: Arc<ShutdownSignal>,
    log: &crate::native::diagnostics::ServerLog,
) -> Result<crate::native::serve::Bound, i32> {
    let root = ctx
        .get::<crate::native::local_tls::LocalTlsRoot>()
        .ok_or_else(|| usage("missing local management configuration directory"))?;
    let pipe = crate::native::windows_pipe::for_config_root(ctx, root.root())
        .await
        .map_err(|error| failure(&error))?;
    match crate::native::serve::bind_control_pipe(pipe, shutdown, &ServeConfig::default()) {
        Ok(bound) => Ok(bound),
        Err(error) => {
            log.event(
                tracing::Level::ERROR,
                "bind",
                "local named pipe bind failed",
            )
            .await;
            eprintln!("agent_sandbox: {error}");
            Err(if matches!(error, ServeError::AddressInUse) {
                EXIT_UNAVAILABLE
            } else {
                EXIT_FAILURE
            })
        }
    }
}

#[cfg(all(windows, feature = "native-lan", feature = "deploy-cloudflare-cli"))]
fn windows_pipe_label(bound: &crate::native::serve::Bound) -> String {
    bound.pipe_name().map_or_else(
        || "named pipe".to_owned(),
        |name| format!("named pipe {}", name.as_str()),
    )
}

#[cfg(all(target_os = "linux", feature = "slave"))]
fn configure_host_slave(ctx: &Ctx) -> Result<(), i32> {
    let path = std::env::current_exe().map_err(|error| {
        eprintln!("agent_sandbox: cannot locate the native slave program: {error}");
        EXIT_FAILURE
    })?;
    ctx.store(crate::native::host_slave::HostSlaveDriver::new(path));
    Ok(())
}

async fn register_serve_slaves(
    ctx: &Ctx,
    manager: &crate::shared::control::SandboxManager,
    registrations: Vec<crate::native::connect::SlaveRegistration>,
    limits: &SandboxLimits,
    log: &crate::native::diagnostics::ServerLog,
) -> Result<(), i32> {
    for registration in registrations {
        if let Err(error) = registration
            .register(ctx.clone(), manager, limits.clone())
            .await
        {
            log.event(
                tracing::Level::ERROR,
                "slave_registration",
                "registration failed",
            )
            .await;
            return Err(failure(&error));
        }
    }
    Ok(())
}

async fn bind_requested_listeners(
    ctx: &Ctx,
    wireguard: bool,
    listen: &ListenAddress,
    socket: Option<PathBuf>,
    shutdown: Arc<ShutdownSignal>,
    security: ServeSecurity,
) -> Result<ServeListeners, ServeError> {
    let mut listeners =
        bind_serve_listeners(ctx, wireguard, listen, Arc::clone(&shutdown), security).await?;
    if let Some(path) = socket {
        listeners.socket = Some(bind_control(
            &ListenAddress::Unix { path },
            shutdown,
            &ServeConfig::default(),
        )?);
    }
    Ok(listeners)
}

async fn run_bound_listeners(
    ctx: Ctx,
    listeners: ServeListeners,
    manager: Arc<crate::shared::control::SandboxManager>,
    limits: SandboxLimits,
    shutdown: &ShutdownSignal,
    log: &crate::native::diagnostics::ServerLog,
) -> Option<Result<(), futures::channel::oneshot::Canceled>> {
    let ServeListeners {
        bound,
        enrollment,
        socket,
        auth,
    } = listeners;
    let signals = start_signal_task(&ctx);
    let control: Arc<dyn SandboxProvider> = manager;
    let mut running = Vec::new();
    for (listener, credential) in [(Some(bound), auth), (socket, None), (enrollment, None)] {
        if let Some(listener) = listener {
            match start_bound(
                ctx.clone(),
                Arc::clone(&control),
                listener,
                credential,
                limits.clone(),
            ) {
                Ok(done) => running.push(done),
                Err(error) => {
                    shutdown.turn_on();
                    let _ = futures::future::join_all(running).await;
                    log.event(tracing::Level::ERROR, "start", "control server failed")
                        .await;
                    eprintln!("agent_sandbox: {error}");
                    return None;
                }
            }
        }
    }
    let served = wait_for_servers(running, signals, shutdown).await;
    served
}

struct ServeListeners {
    bound: crate::native::serve::Bound,
    enrollment: Option<crate::native::serve::Bound>,
    socket: Option<crate::native::serve::Bound>,
    auth: Option<Secret>,
}

#[cfg_attr(
    not(all(unix, feature = "native-wireguard", feature = "deploy-cloudflare-cli")),
    allow(
        clippy::unused_async,
        reason = "the WireGuard listener prepares private state asynchronously"
    )
)]
async fn bind_serve_listeners(
    ctx: &Ctx,
    wireguard: bool,
    listen: &ListenAddress,
    shutdown: Arc<ShutdownSignal>,
    security: ServeSecurity,
) -> Result<ServeListeners, ServeError> {
    let _ = (ctx, wireguard);
    #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    if let Some((addr, tls)) = security.tls {
        #[cfg(all(unix, feature = "native-wireguard"))]
        if wireguard {
            return bind_wireguard_listeners(ctx, addr, shutdown, tls).await;
        }
        return Ok(ServeListeners {
            bound: bind_control_tls(addr, shutdown, tls)?,
            enrollment: None,
            socket: None,
            auth: security.auth,
        });
    }
    Ok(ServeListeners {
        bound: bind_control(listen, shutdown, &ServeConfig::default())?,
        enrollment: None,
        socket: None,
        auth: security.auth,
    })
}

#[cfg(all(unix, feature = "native-wireguard", feature = "deploy-cloudflare-cli"))]
async fn bind_wireguard_listeners(
    ctx: &Ctx,
    addr: std::net::SocketAddr,
    shutdown: Arc<ShutdownSignal>,
    tls: TlsControl,
) -> Result<ServeListeners, ServeError> {
    use crate::native::serve::{bind_control_tls_with_acceptor, TlsSurface};
    use crate::native::wireguard::WireGuardHost;
    use foundation_wireguard::native::overlay_acceptor::OverlayAcceptor;

    let origin = tls
        .enrollment_origin()
        .ok_or_else(|| ServeError::Tls("WireGuard enrollment requires managed TLS".into()))?
        .to_string();
    let pair = crate::native::storage::NativeDeploymentStore::from_ctx(ctx)
        .map_err(|error| ServeError::Start(error.to_string()))?;
    let fs = pair.state_files().clone();
    let overlay_port = url::Url::parse(&origin)
        .ok()
        .and_then(|url| url.port_or_known_default())
        .ok_or_else(|| ServeError::Tls("invalid WireGuard control origin".into()))?;
    let wireguard = WireGuardHost::open(ctx.clone(), fs, addr, origin)
        .await
        .map_err(|error| ServeError::Start(error.to_string()))?;
    let peer = wireguard.peer();
    let listener = peer.tcp_listen(overlay_port).map_err(ServeError::Bind)?;
    let acceptor = Arc::new(OverlayAcceptor::new(
        listener,
        peer.overlay_ip(),
        overlay_port,
    ));
    let enrollment = bind_control_tls(
        addr,
        Arc::clone(&shutdown),
        tls.clone().with_surface(TlsSurface::Enrollment),
    )?;
    let control =
        bind_control_tls_with_acceptor(acceptor, shutdown, tls.with_surface(TlsSurface::Control))?;
    ctx.store(wireguard);
    eprintln!("ewe_sandbox: WireGuard UDP {addr}, HTTPS enrollment only at {addr}");
    Ok(ServeListeners {
        bound: control,
        enrollment: Some(enrollment),
        socket: None,
        auth: None,
    })
}

struct ServeSecurity {
    auth: Option<Secret>,
    uses_tls: bool,
    #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    tls: Option<(std::net::SocketAddr, TlsControl)>,
}

#[cfg_attr(
    not(feature = "deploy-cloudflare-cli"),
    allow(
        clippy::unused_async,
        reason = "the managed deployment path prepares credentials asynchronously"
    )
)]
async fn serve_security(
    ctx: &Ctx,
    args: &ServeArgs,
    listen: &ListenAddress,
    limits: &SandboxLimits,
    log: &crate::native::diagnostics::ServerLog,
) -> Result<ServeSecurity, i32> {
    #[cfg(not(all(feature = "native-lan", feature = "deploy-cloudflare-cli")))]
    let _ = limits;
    #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    let tls = match prepare_tls(ctx, args, listen, limits).await {
        Ok(tls) => tls,
        Err(code) => {
            log.event(
                tracing::Level::ERROR,
                "tls",
                "listener credentials or endpoint unavailable",
            )
            .await;
            return Err(code);
        }
    };
    #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    let uses_tls = tls.is_some();
    #[cfg(not(all(feature = "native-lan", feature = "deploy-cloudflare-cli")))]
    let uses_tls = false;
    let auth = if uses_tls {
        None
    } else {
        match serve_auth(
            ctx,
            listen,
            args.token_file.as_deref(),
            limits.max_error_message,
        )
        .await
        {
            Ok(auth) => auth,
            Err(code) => {
                log.event(
                    tracing::Level::ERROR,
                    "authentication",
                    "cannot load listener credential",
                )
                .await;
                return Err(code);
            }
        }
    };
    Ok(ServeSecurity {
        auth,
        uses_tls,
        #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
        tls,
    })
}

#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
async fn publish_local_listener(
    ctx: &Ctx,
    listeners: &ServeListeners,
    advertised: Option<&str>,
    publication: &crate::native::local_tls::LocalPublication,
) -> Result<(), i32> {
    use crate::native::local_tls::{HttpsCredential, LocalEndpoint};
    let bound = &listeners.bound;
    let local = listeners.socket.as_ref().unwrap_or(bound);
    #[cfg(unix)]
    let socket = local.socket_path();
    #[cfg(not(unix))]
    let socket: Option<&std::path::Path> = None;
    #[cfg(windows)]
    let pipe = local.pipe_name();
    #[cfg(not(windows))]
    let has_pipe = false;
    #[cfg(windows)]
    let has_pipe = pipe.is_some();
    let managed = bound.managed_enrollment();
    let bearer = bound.bearer_identity().zip(bound.local_addr());
    let overlay = bound.overlay_origin().zip(bound.local_addr()).zip(
        listeners
            .enrollment
            .as_ref()
            .and_then(crate::native::serve::Bound::local_addr),
    );
    let plain = bound.local_addr().filter(|_| listeners.auth.is_some());
    if socket.is_none()
        && !has_pipe
        && managed.is_none()
        && bearer.is_none()
        && overlay.is_none()
        && plain.is_none()
    {
        return Ok(());
    }
    let mut endpoints = Vec::new();
    if let Some(path) = socket {
        let path = std::path::absolute(path)
            .map_err(|_| usage("cannot resolve the local Unix socket path"))?;
        endpoints.push(LocalEndpoint::Unix {
            path,
            identity: serve_identity(ctx)?,
        });
    }
    #[cfg(windows)]
    if let Some(name) = pipe {
        endpoints.push(LocalEndpoint::NamedPipe {
            name: name.as_str().to_owned(),
            identity: serve_identity(ctx)?,
            credential: crate::native::local_tls::NamedPipeCredential::SameWindowsAccount,
        });
    }
    if let Some(server) = managed {
        endpoints.push(
            publication
                .managed_endpoint(ctx, server, bound.local_addr())
                .await
                .map_err(|error| named_failure(&error))?,
        );
    }
    if let Some((identity, bind)) = bearer {
        endpoints.push(LocalEndpoint::Https {
            address: serve_https_origin(bind, advertised)?,
            bind: Some(bind),
            identity: identity.clone(),
            credential: HttpsCredential::AuthorizedSavedProfile,
        });
    }
    if let Some(((address, overlay_bind), udp_bind)) = overlay {
        endpoints.push(LocalEndpoint::WireGuardTls {
            address: address.to_owned(),
            overlay_bind,
            udp_bind,
            credential: "enrolled-wireguard-device".to_owned(),
        });
    }
    if let Some(bind) = plain {
        endpoints.push(LocalEndpoint::Tcp {
            address: (!bind.ip().is_unspecified()).then_some(bind),
            bind,
            credential: "explicit-bearer".to_owned(),
        });
    }
    publication
        .publish(endpoints)
        .await
        .map_err(|error| named_failure(&error))?;
    Ok(())
}

async fn restore_serve_manager(
    ctx: &Ctx,
    manager: &crate::shared::control::SandboxManager,
    limits: &SandboxLimits,
    log: &crate::native::diagnostics::ServerLog,
) -> Result<(), i32> {
    if let Err(error) = manager.restore().await {
        log.event(
            tracing::Level::ERROR,
            "restore",
            error.current_context().variant_name(),
        )
        .await;
        eprintln!("agent_sandbox: the restore failed: {error}");
    }
    #[cfg(feature = "workload-delivery")]
    if let Err(error) = restore_workload_selection(ctx, manager, limits).await {
        log.event(
            tracing::Level::ERROR,
            "restore_workload",
            error.current_context().variant_name(),
        )
        .await;
        return Err(failure(&error));
    }
    #[cfg(not(feature = "workload-delivery"))]
    let _ = (ctx, limits);
    Ok(())
}

#[cfg(feature = "workload-delivery")]
async fn restore_workload_selection(
    ctx: &Ctx,
    manager: &crate::shared::control::SandboxManager,
    limits: &SandboxLimits,
) -> crate::shared::error::SandboxResult<()> {
    use crate::native::workload_receive::NativeWorkloads;

    let host = crate::shared::host::SandboxHost::from_ctx(ctx)?;
    let pair = crate::native::storage::NativeDeploymentStore::from_ctx(ctx)?;
    if ctx
        .get::<crate::native::workload_receive::WorkloadStartupSecrets>()
        .is_none()
    {
        ctx.store(
            crate::native::workload_receive::WorkloadStartupSecrets::project_files(
                pair.state_files().clone(),
                pair.state_files().root().to_path_buf(),
                host.config.artifact_limits.max_error_message,
            ),
        );
    }
    let workloads = Arc::new(NativeWorkloads::new(
        pair.cache_files().clone(),
        host.config.artifact_limits.clone(),
    ));
    #[cfg(all(target_os = "linux", feature = "systemd-deploy"))]
    crate::native::workload_receive::install_systemd_runtime(ctx);
    workloads.restore(ctx, manager, limits).await?;
    drop(ctx.insert(workloads));
    Ok(())
}

async fn serve_manager(
    ctx: &Ctx,
    args: &ServeArgs,
) -> Result<Arc<crate::shared::control::SandboxManager>, i32> {
    let order = args
        .driver_order
        .as_deref()
        .map(parse_driver_order)
        .transpose()
        .map_err(|error| usage(&error))?;
    let mut config = crate::shared::control::ManagerConfig::default();
    if let Some(driver) = args.driver.as_deref() {
        config = config.with_only_driver(
            driver
                .parse()
                .map_err(|error: SandboxError| usage(&error.to_string()))?,
        );
    }
    crate::native::host::local_manager_configured(ctx, order, config)
        .await
        .map_err(|error| failure(&error))
}

async fn stop_live_sandboxes(manager: &dyn SandboxProvider) {
    if let Ok(sandboxes) = manager.list().await {
        for info in sandboxes {
            if let Ok(id) = info.id.parse() {
                let _ = manager.stop(id).await;
            }
        }
    }
}

async fn resolve_serve_listen(
    ctx: &Ctx,
    args: &ServeArgs,
    log: &crate::native::diagnostics::ServerLog,
) -> Result<crate::native::serve::NativeListenPlan, i32> {
    let requested = explicit_serve_listen(args)?;
    let _ = ctx;
    #[cfg(all(unix, feature = "deploy-cloudflare-cli"))]
    let default_socket = if args.no_socket
        || args.socket.is_some()
        || matches!(requested, Some(ListenAddress::Unix { .. }))
    {
        None
    } else {
        let socket = crate::cli::hosts::local_socket(ctx)
            .await
            .map_err(|error| named_failure(&error))?;
        let parent = socket
            .parent()
            .ok_or_else(|| usage("the local listener socket needs a parent directory"))?;
        let files = ctx
            .get::<foundation_nativeapis::native::vfs::NativeFs>()
            .ok_or_else(|| failure(&SandboxError::HostNotConfigured.into()))?;
        files
            .create_directory_tree_async(parent.to_path_buf(), 0o700)
            .await
            .map_err(|error| {
                failure(
                    &SandboxError::Io {
                        op: "open the local listener directory".into(),
                        message: error.to_string(),
                    }
                    .into(),
                )
            })?;
        Some(socket)
    };
    #[cfg(not(all(unix, feature = "deploy-cloudflare-cli")))]
    let default_socket = None;
    let result = crate::native::serve::NativeListenPlan::resolve(
        requested,
        args.socket.clone(),
        args.no_socket,
        default_socket,
    )
    .map_err(usage);
    if result.is_err() {
        log.event(
            tracing::Level::ERROR,
            "configuration",
            "invalid listen address",
        )
        .await;
    }
    result
}

fn explicit_serve_listen(args: &ServeArgs) -> Result<Option<ListenAddress>, i32> {
    #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    if let (Some(ip), Some(port)) = (args.address, args.port) {
        return Ok(Some(ListenAddress::Tcp {
            addr: std::net::SocketAddr::new(ip, port),
        }));
    }
    let Some(raw) = args.listen.as_deref() else {
        return Ok(None);
    };
    let listen = parse_listen(raw).map_err(|error| usage(&error))?;
    if matches!(listen, ListenAddress::Vsock { .. }) {
        return Err(usage("serve accepts a unix: or tcp: address"));
    }
    Ok(Some(listen))
}

fn report_bind_error(listen: &ListenAddress, error: &ServeError) -> i32 {
    match error {
        ServeError::SocketPathTooLong { .. } | ServeError::Unsupported(_) => {
            eprintln!(
                "agent_sandbox: {}",
                serve_error_text(listen, &listen.to_string())
            );
            EXIT_USAGE
        }
        ServeError::AddressInUse => {
            eprintln!("agent_sandbox: {error}");
            EXIT_UNAVAILABLE
        }
        _ => {
            eprintln!("agent_sandbox: {error}");
            EXIT_FAILURE
        }
    }
}

#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
fn serve_identity(ctx: &Ctx) -> Result<crate::host_client::HostIdentity, i32> {
    ctx.get::<crate::host_client::HostIdentity>()
        .map(|identity| (*identity).clone())
        .ok_or_else(|| usage("the verified listener identity is unavailable"))
}

#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
async fn prepare_tls(
    ctx: &Ctx,
    args: &ServeArgs,
    listen: &ListenAddress,
    limits: &SandboxLimits,
) -> Result<Option<(std::net::SocketAddr, TlsControl)>, i32> {
    if args.tls_cert.is_none() && args.tls_key.is_none() {
        return match listen {
            ListenAddress::Tcp { addr } if args.token_file.is_none() => {
                prepare_managed_tls(ctx, *addr, args.endpoint.as_deref(), limits)
                    .await
                    .map(Some)
            }
            _ if args.endpoint.is_some() => Err(usage("--endpoint needs a managed TCP listener")),
            _ => Ok(None),
        };
    }
    let (Some(cert), Some(key)) = (args.tls_cert.as_deref(), args.tls_key.as_deref()) else {
        return Err(usage("TLS needs both --tls-cert and --tls-key"));
    };
    let ListenAddress::Tcp { addr } = listen else {
        return Err(usage("TLS needs an explicit tcp: listen address"));
    };
    let token = args
        .token_file
        .as_deref()
        .ok_or_else(|| usage("TLS needs --token-file"))?;
    let maximum = limits.max_error_message;
    let files = ctx
        .get::<NativeFs>()
        .ok_or_else(|| failure(&SandboxError::HostNotConfigured.into()))?;
    let token = crate::project_deploy::tasks::read_private_token(&files, token, maximum)
        .await
        .map_err(|_| usage("the TLS token file must be private and contain a token"))?;
    let certificates = read_pem_file(ctx, cert, maximum, false).await?;
    let private_key = zeroize::Zeroizing::new(read_pem_file(ctx, key, maximum, true).await?);
    let identity = serve_identity(ctx)?;
    let config = TlsControl::from_pem(certificates, private_key, token, identity)
        .map_err(|_| usage("cannot use the TLS certificate and private key"))?;
    Ok(Some((*addr, config)))
}

#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
async fn prepare_managed_tls(
    ctx: &Ctx,
    addr: std::net::SocketAddr,
    endpoint: Option<&str>,
    limits: &SandboxLimits,
) -> Result<(std::net::SocketAddr, TlsControl), i32> {
    let endpoint = serve_https_origin(addr, endpoint)?;
    let server = enrollment_server(ctx, &endpoint, limits).await?;
    let pair = crate::native::storage::NativeDeploymentStore::from_ctx(ctx)
        .map_err(|error| failure(&error))?;
    if server.identity() != pair.managed_identity() {
        return Err(usage(
            "the listener does not use the verified managed enrollment identity",
        ));
    }
    eprintln!("ewe_sandbox: enrollment endpoint {endpoint}");
    let tls = TlsControl::managed(Arc::new(server)).map_err(|error| usage(&error.to_string()))?;
    Ok((addr, tls))
}

#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
fn serve_https_origin(addr: std::net::SocketAddr, endpoint: Option<&str>) -> Result<String, i32> {
    use crate::native::enrollment::advertised_https_origin;

    let addresses: Vec<std::net::IpAddr> = if endpoint.is_none() && addr.ip().is_unspecified() {
        #[cfg(unix)]
        {
            crate::native::serve::preferred_interface_addresses(addr.is_ipv4()).map_err(
                |error| {
                    usage(&format!(
                    "cannot read network addresses: {error}. Supply --endpoint https://HOST:PORT"
                ))
                },
            )?
        }
        #[cfg(not(unix))]
        Vec::new()
    } else {
        Vec::new()
    };
    advertised_https_origin(addr, endpoint, addresses).map_err(|error| {
        if addr.ip().is_unspecified() && endpoint.is_none() && addr.port() != 0 {
            usage("cannot select one address for enrollment. Supply --endpoint https://HOST:PORT")
        } else {
            usage(&error.to_string())
        }
    })
}

#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
async fn enrollment_server(
    ctx: &Ctx,
    endpoint: &str,
    limits: &SandboxLimits,
) -> Result<crate::native::enrollment::EnrollmentServer, i32> {
    let pair = crate::native::storage::NativeDeploymentStore::from_ctx(ctx)
        .map_err(|error| failure(&error))?;
    let config = crate::native::enrollment::EnrollmentConfig {
        limits: limits.clone(),
        ..Default::default()
    };
    crate::native::enrollment::EnrollmentServer::open(
        ctx.clone(),
        pair.state_files().root(),
        endpoint,
        config,
    )
    .await
    .map_err(|error| usage(&error.to_string()))
}

#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
pub(super) async fn invite_command(ctx: Ctx, args: InviteArgs, limits: SandboxLimits) -> i32 {
    if let Err(error) = crate::cli::storage::open(&ctx).await {
        return failure(&error);
    }
    let pair = match crate::native::storage::NativeDeploymentStore::from_ctx(&ctx) {
        Ok(pair) => pair,
        Err(error) => return failure(&error),
    };
    let config = crate::native::enrollment::EnrollmentConfig {
        limits,
        ..Default::default()
    };
    match crate::native::enrollment::EnrollmentServer::issue_invite_from_state_for_seconds(
        ctx,
        pair.state_files().root(),
        &args.endpoint,
        config,
        args.valid_for_seconds,
    )
    .await
    {
        Ok(secret) => {
            println!("{}", secret.encode().as_str());
            0
        }
        Err(error) => usage(&error.to_string()),
    }
}

#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
async fn read_pem_file(
    ctx: &Ctx,
    path: &Path,
    maximum: usize,
    private: bool,
) -> Result<Vec<u8>, i32> {
    use foundation_nativeapis::shared::vfs::{AsyncVfsFile, AsyncVfsFileSystem, VfsFileType};

    let invalid = || {
        usage(if private {
            "cannot read the TLS private key file"
        } else {
            "cannot read the TLS certificate file"
        })
    };
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let leaf = path
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .ok_or_else(invalid)?;
    let filesystem = ctx
        .get::<NativeFs>()
        .ok_or_else(|| failure(&SandboxError::HostNotConfigured.into()))?;
    let root = filesystem
        .scope_directory_async(parent.to_path_buf())
        .await
        .map_err(|_| invalid())?;
    let file = root
        .open_async(format!("/{leaf}"), OpenMode::Read)
        .await
        .map_err(|_| invalid())?;
    let metadata = file.metadata_async().await.map_err(|_| invalid())?;
    if metadata.file_type != VfsFileType::Regular
        || cfg!(unix) && private && metadata.permissions & 0o077 != 0
    {
        return Err(usage(&format!(
            "TLS file {} needs the required permissions",
            path.display()
        )));
    }
    let size = usize::try_from(metadata.size).map_err(|_| invalid())?;
    if size > maximum {
        return Err(usage(&format!(
            "TLS file {} exceeds the size limit",
            path.display()
        )));
    }
    file.read_at_async(size, 0).await.map_err(|_| invalid())
}

async fn wait_for_servers(
    running: Vec<futures::channel::oneshot::Receiver<()>>,
    signals: Option<foundation_core::valtron::EventQueue<SignalEvent>>,
    shutdown: &ShutdownSignal,
) -> Option<Result<(), futures::channel::oneshot::Canceled>> {
    let first = futures::future::select_all(running);
    futures::pin_mut!(first);
    let (result, _, remaining) = if let Some(queue) = signals {
        let terminate = async move {
            loop {
                if matches!(
                    next_signal(queue.clone()).await.kind,
                    SignalKind::Interrupt | SignalKind::Terminate | SignalKind::Quit
                ) {
                    break;
                }
            }
        };
        futures::pin_mut!(terminate);
        match futures::future::select(&mut first, terminate).await {
            futures::future::Either::Left((done, _)) => done,
            futures::future::Either::Right(((), _)) => {
                shutdown.turn_on();
                first.await
            }
        }
    } else {
        first.await
    };
    shutdown.turn_on();
    for done in futures::future::join_all(remaining).await {
        if done.is_err() {
            return Some(done);
        }
    }
    Some(result)
}

/// The text of a bind failure that is a usage error.
fn serve_error_text(listen: &ListenAddress, raw: &str) -> String {
    match listen {
        ListenAddress::Vsock { .. } => "serve accepts a unix: or tcp: address".to_string(),
        _ => format!("the listen address is not usable: {raw}"),
    }
}

/// `create`: one sandbox, remote only.
async fn create_command(ctx: Ctx, args: CreateArgs, limits: SandboxLimits) -> i32 {
    #[cfg(feature = "deploy-cloudflare-cli")]
    {
        let mut args = args;
        args.target = match args.target.take().map(|target| *target) {
            Some(CreateTarget::Cloudflare {
                target: None,
                name,
                host,
                email,
                account_id,
                with_cf_access,
                confirm_container_prewrite_failure,
                login_timeout,
                project_root,
            }) => {
                return super::personal_worker::create(
                    ctx,
                    super::personal_worker::CreateArgs {
                        name,
                        alias: host,
                        email,
                        account_id,
                        with_cf_access,
                        confirm_container_prewrite_failure,
                        login_timeout,
                        project_root,
                    },
                    limits,
                )
                .await;
            }
            target => target.map(Box::new),
        };
        create_sandbox_command(ctx, args, limits).await
    }
    #[cfg(not(feature = "deploy-cloudflare-cli"))]
    create_sandbox_command(ctx, args, limits).await
}

async fn create_sandbox_command(ctx: Ctx, args: CreateArgs, limits: SandboxLimits) -> i32 {
    let (target, request) = match args.target {
        Some(target) => match (*target).into_request() {
            Some((driver, request)) => (Some(driver), request),
            None => {
                return usage("personal Cloudflare provisioning requires a native operator build");
            }
        },
        None => (
            None,
            CreateRequestArgs {
                name: args.name,
                spec: args.spec,
                connect: args.connect,
            },
        ),
    };
    if request.name.is_none() && !request.connect.has_endpoint() {
        return usage("create needs a named sandbox or a control plane");
    }
    let mut spec = match (request.spec.driver.as_deref(), request.name.clone()) {
        (Some("host"), Some(name)) => match host_create_spec(&request.spec, name) {
            Ok(spec) => spec,
            Err(code) => return code,
        },
        (Some("host"), None) => return usage("create --driver host needs --name"),
        _ => match build_spec(
            &ctx,
            &request.spec,
            RootSelection::for_connect(&request.connect, &ctx, request.name.is_some()),
        )
        .await
        {
            Ok(spec) => spec,
            Err(code) => return code,
        },
    };
    if let Err(error) = spec.select_creation_target(target) {
        return usage(&error.to_string());
    }
    let limits = limits
        .for_remote_create(spec.driver)
        .with_create_timeout_seconds(
            args.create_idle_timeout,
            args.create_opaque_timeout,
            args.create_timeout,
        );
    #[cfg(feature = "deploy-cloudflare-cli")]
    if let Some(name) = &request.name {
        if request.connect.uses_named_route(&ctx) {
            let host = request.connect.host.unwrap_or_else(HostName::local);
            let local = host.is_local();
            let client = match crate::cli::hosts::client(&ctx, &limits).await {
                Ok(client) => client,
                Err(error) => return named_failure(&error),
            };
            return match client
                .create_with_progress(host, name.clone(), spec, print_create_progress)
                .await
            {
                Ok(sandbox) => {
                    println!("{}", sandbox.id());
                    0
                }
                Err(error) => {
                    if local {
                        print_local_server_log(&ctx);
                    }
                    named_failure(&error)
                }
            };
        }
    }
    if let Some(name) = request.name {
        spec = spec.with_name(name);
    }
    let provider = match command_provider(&ctx, &request.connect, &limits).await {
        Ok(provider) => provider,
        Err(code) => return code,
    };
    match wait_create(provider.create_with_progress(spec)).await {
        Ok(sandbox) => {
            println!("{}", sandbox.id());
            0
        }
        Err(error) => failure(&error),
    }
}

#[cfg(feature = "deploy-cloudflare-cli")]
fn print_local_server_log(ctx: &Ctx) {
    use foundation_nativeapis::shared::vfs::{dynfs::DynFs, VfsFileType};
    let root = crate::native::host::SandboxPaths::root_from_env(|key| std::env::var(key).ok());
    let path = crate::native::diagnostics::ServerLog::path(&root);
    let has_log = ctx.get::<DynFs>().is_some_and(|fs| {
        fs.stat(&path.to_string_lossy())
            .is_ok_and(|entry| entry.file_type == VfsFileType::Regular)
    });
    if has_log {
        eprintln!("agent_sandbox: local control log {}", path.display());
    }
}

fn host_create_spec(
    args: &SpecArgs,
    name: crate::shared::ids::SlaveName,
) -> Result<SandboxSpec, i32> {
    if args.rootfs.is_some()
        || args.image.is_some()
        || args.image_key.is_some()
        || args.kernel.is_some()
        || args.kernel_name.is_some()
        || args.dns.is_some()
        || args.read_only
        || args.unjailed
        || !args.publish.is_empty()
        || args.vcpus != 1
        || args.memory_mib != 512
        || !matches!(args.network.as_str(), "none" | "host")
    {
        return Err(usage(
            "a host slave uses the host root and network without guest resources",
        ));
    }
    let mut spec = SandboxSpec::named_host(name);
    spec.env = parse_env(&args.env).map_err(|error| usage(&error))?;
    if args.workdir != "/workspace" {
        spec.workdir.clone_from(&args.workdir);
    }
    Ok(spec)
}

/// `exec`: one command in an existing sandbox.
async fn exec_command(ctx: Ctx, args: ExecArgs, limits: SandboxLimits) -> i32 {
    let sandbox = match select_sandbox(
        &ctx,
        &args.connect,
        &limits,
        args.name.as_ref(),
        args.sandbox_id.as_deref(),
    )
    .await
    {
        Ok(sandbox) => sandbox,
        Err(code) => return code,
    };
    #[cfg(feature = "deploy-cloudflare-cli")]
    if let Err(code) = record_remote_resource(
        &ctx,
        crate::shared::task_history::TaskStep::Execute,
        sandbox.id(),
    )
    .await
    {
        return code;
    }
    let mut command = Command::new(&args.program);
    command.env = match parse_env(&args.env) {
        Ok(env) => env,
        Err(error) => return usage(&error),
    };
    command.cwd = args.workdir;
    if args.background {
        return background_exec_command(
            &ctx,
            sandbox,
            command,
            args.exec_id,
            args.execution_timeout,
        )
        .await;
    }
    command.stdin = if std::io::stdin().is_terminal() {
        StdinMode::Null
    } else {
        StdinMode::Piped
    };
    let signals = start_signal_task(&ctx);
    let handle = match sandbox.exec(command).await {
        Ok(handle) => handle,
        Err(error) => return failure(&error),
    };
    match run_events(ctx, handle, limits, signals, CommandScope::ExistingSandbox).await {
        RunEnd::Exited(code) | RunEnd::Aborted(code) => code,
    }
}

async fn background_exec_command(
    ctx: &Ctx,
    sandbox: SandboxHandle,
    command: Command,
    id: Option<crate::shared::ids::ExecId>,
    execution_timeout: Option<u64>,
) -> i32 {
    use crate::shared::rpc::messages::{ExecEventKind, ExecRequest};
    let id = id.unwrap_or_else(|| crate::shared::ids::ExecId::generate(ctx));
    let request = ExecRequest {
        exec_id: id.to_string(),
        background: true,
        argv: command.argv,
        env: command.env,
        cwd: command.cwd,
        stdin: false,
        timeout_ms: execution_timeout.map(|seconds| seconds.saturating_mul(1000)),
        user: command.user,
    };
    eprintln!("ewe_sandbox: background invocation {id}");
    let mut events = match sandbox.calls().exec(request).await {
        Ok(events) => events,
        Err(error) => return failure(&error),
    };
    while let Some(event) = events.next().await {
        match event {
            Ok(event) => match event.event {
                ExecEventKind::Started { .. } => {}
                ExecEventKind::Stdout { data } => {
                    if let Err(error) = std::io::stdout().write_all(&data) {
                        return usage(&error.to_string());
                    }
                }
                ExecEventKind::Stderr { data } => {
                    if let Err(error) = std::io::stderr().write_all(&data) {
                        return usage(&error.to_string());
                    }
                }
                ExecEventKind::Exit { code, signal } => {
                    return code.unwrap_or_else(|| signal.map_or(1, |signal| 128 + signal))
                }
            },
            Err(error) => return failure(&error),
        }
    }
    failure(&SandboxError::StreamLost.into())
}

async fn exec_result_command(ctx: Ctx, args: ExecResultArgs, limits: SandboxLimits) -> i32 {
    use crate::shared::rpc::messages::{ExecResultEvent, ExecResultRequest};
    let sandbox =
        match select_sandbox(&ctx, &args.connect, &limits, None, Some(&args.sandbox_id)).await {
            Ok(sandbox) => sandbox,
            Err(code) => return code,
        };
    #[cfg(feature = "deploy-cloudflare-cli")]
    if let Err(code) = record_remote_resource(
        &ctx,
        crate::shared::task_history::TaskStep::ReadInvocation,
        sandbox.id(),
    )
    .await
    {
        return code;
    }
    let mut events = match sandbox
        .calls()
        .exec_result(ExecResultRequest {
            exec_id: args.exec_id.to_string(),
        })
        .await
    {
        Ok(events) => events,
        Err(error) => return failure(&error),
    };
    while let Some(event) = events.next().await {
        match event {
            Ok(ExecResultEvent::Stdout { data }) => {
                if let Err(error) = std::io::stdout().write_all(&data) {
                    return usage(&error.to_string());
                }
            }
            Ok(ExecResultEvent::Stderr { data }) => {
                if let Err(error) = std::io::stderr().write_all(&data) {
                    return usage(&error.to_string());
                }
            }
            Ok(ExecResultEvent::Running) => {
                println!("The background command is running.");
                return 0;
            }
            Ok(ExecResultEvent::Expired) => return usage("the background result expired"),
            Ok(ExecResultEvent::Finished {
                code,
                signal,
                timed_out,
                truncated,
            }) => {
                if truncated {
                    eprintln!("ewe_sandbox: the guest truncated retained output");
                }
                if timed_out {
                    return failure(&SandboxError::ExecTimeout.into());
                }
                return code.unwrap_or_else(|| signal.map_or(1, |signal| 128 + signal));
            }
            Err(error) => return failure(&error),
        }
    }
    failure(&SandboxError::StreamLost.into())
}

/// `list`: one line for each live sandbox.
async fn list_command(ctx: Ctx, args: HostConnectArgs, limits: SandboxLimits) -> i32 {
    let provider = match command_provider(&ctx, &args, &limits).await {
        Ok(provider) => provider,
        Err(code) => return code,
    };
    #[cfg(feature = "deploy-cloudflare-cli")]
    if !args.uses_direct_endpoint() {
        use crate::shared::task_history::{TaskEvidence, TaskStep};

        if let Err(error) = crate::native::task_history::record_step(
            &ctx,
            TaskStep::Read,
            Some(TaskEvidence::SandboxList),
        )
        .await
        {
            return named_failure(&error);
        }
    }
    match provider.list().await {
        Ok(sandboxes) => {
            for sandbox in sandboxes {
                let state = state_name(sandbox.state);
                if let Some(name) = match sandbox.name() {
                    Ok(name) => name,
                    Err(error) => return failure(&error),
                } {
                    println!("{} {} {state} name={name}", sandbox.id, sandbox.driver);
                } else {
                    println!("{} {} {state}", sandbox.id, sandbox.driver);
                }
            }
            0
        }
        Err(error) => failure(&error),
    }
}

/// `stop` and `kill`.
async fn stop_or_kill(
    ctx: Ctx,
    args: IdArgs,
    limits: SandboxLimits,
    kill: bool,
    require_clean: bool,
) -> i32 {
    #[cfg(feature = "deploy-cloudflare-cli")]
    if let Some(name) = &args.name {
        if args.connect.uses_named_route(&ctx) {
            let client = match crate::cli::hosts::client(&ctx, &limits).await {
                Ok(client) => client,
                Err(error) => return named_failure(&error),
            };
            crate::cli::deploy::install_worker_deployer(&ctx, &limits);
            let report = crate::native::workload::stop_workload(
                &ctx,
                &client,
                args.connect.host.as_ref(),
                name,
                kill,
            )
            .await;
            return match report {
                Ok(report) => finish_report(&report, require_clean),
                Err(error) => named_failure(&error),
            };
        }
    }
    let provider = match command_provider(&ctx, &args.connect, &limits).await {
        Ok(provider) => provider,
        Err(code) => return code,
    };
    let id = match (args.name, args.sandbox_id) {
        (Some(name), _) => match provider.get_by_name(name).await {
            Ok(sandbox) => sandbox.id().clone(),
            Err(error) => return failure(&error),
        },
        (_, Some(id)) => match id.parse() {
            Ok(id) => id,
            Err(error) => return usage(&format!("the sandbox identifier is not valid: {error}")),
        },
        _ => return usage("supply a sandbox name or identifier"),
    };
    #[cfg(feature = "deploy-cloudflare-cli")]
    if let Err(code) =
        record_remote_resource(&ctx, crate::shared::task_history::TaskStep::Stop, &id).await
    {
        return code;
    }
    let result = if kill {
        provider.kill(id).await
    } else {
        provider.stop(id).await
    };
    match result {
        Ok(report) => finish_report(&report, require_clean),
        Err(error) => failure(&error),
    }
}

#[cfg(feature = "deploy-cloudflare-cli")]
async fn record_remote_resource(
    ctx: &Ctx,
    step: crate::shared::task_history::TaskStep,
    id: &crate::shared::ids::SandboxId,
) -> Result<(), i32> {
    crate::native::task_history::record_step(
        ctx,
        step,
        Some(crate::shared::task_history::TaskEvidence::SandboxTarget { id: id.clone() }),
    )
    .await
    .map_err(|error| named_failure(&error))
}

fn finish_report(report: &ExitReport, require_clean: bool) -> i32 {
    if require_clean && (report.killed || report.substrate_exit_code != Some(0)) {
        eprintln!(
            "agent_sandbox: the sandbox did not exit cleanly (forced: {}, exit code: {:?})",
            report.killed, report.substrate_exit_code
        );
        return EXIT_FAILURE;
    }
    0
}

/// `doctor`: report what each driver can do on this host.
async fn doctor_command(ctx: Ctx, args: DoctorArgs, limits: SandboxLimits) -> i32 {
    use crate::native::doctor::{diagnose, DoctorSelection};

    if let Some(driver) = args.driver {
        if let Err(error) = crate::cli::storage::open(&ctx).await {
            return failure(&error);
        }
        let selection = match driver {
            DoctorDriverArg::Firecracker => DoctorSelection::Firecracker,
            DoctorDriverArg::Libkrun => DoctorSelection::Libkrun,
            DoctorDriverArg::All => DoctorSelection::All,
        };
        return print_doctor_reports(&diagnose(ctx, selection, limits).await, None);
    }
    let order = match args.driver_order.as_deref().map(parse_driver_order) {
        Some(Err(error)) => return usage(&error),
        Some(Ok(order)) => Some(order),
        None => None,
    };
    let manager = match local_manager(&ctx, order).await {
        Ok(manager) => manager,
        Err(error) => return failure(&error),
    };
    let mut reports = match manager.probe().await {
        Ok(reports) => reports,
        Err(error) => return failure(&error),
    };
    let required =
        crate::native::doctor::complete(&ctx, &mut reports, &limits, args.driver_order.is_none())
            .await;
    print_doctor_reports(&reports, required)
}

fn print_doctor_reports(
    reports: &[crate::shared::driver::HostReport],
    required: Option<DriverId>,
) -> i32 {
    for report in reports {
        println!(
            "{}: {}",
            report.driver,
            if report.usable { "ok" } else { "not usable" }
        );
        for check in &report.checks {
            println!(
                "  {}: {} {}",
                check.name,
                if check.ok { "ok" } else { "failed" },
                check.message
            );
        }
    }
    i32::from(!crate::native::doctor::ready(reports, required))
}
/// The name of one sandbox state.
fn state_name(state: crate::shared::control::SandboxState) -> &'static str {
    use crate::shared::control::SandboxState;
    match state {
        SandboxState::Creating => "creating",
        SandboxState::Ready => "ready",
        SandboxState::Stopping => "stopping",
        SandboxState::Stopped => "stopped",
        SandboxState::Failed => "failed",
    }
}

/// `image`: import, list or remove a local sandbox image.
#[cfg(all(unix, feature = "images"))]
async fn image_command(ctx: Ctx, args: ImageArgs, limits: &SandboxLimits) -> i32 {
    match args.command {
        ImageCommand::Create(args) => image_create(&ctx, args).await,
        ImageCommand::Import(args) => image_import(&ctx, args, limits.max_message_bytes).await,
        ImageCommand::List => image_list(&ctx).await,
        ImageCommand::Rm(args) => image_remove(&ctx, &args.image).await,
        ImageCommand::Verify { image } => image_verify(&ctx, &image).await,
        ImageCommand::Build(args) => image_build(&ctx, args).await,
        #[cfg(all(feature = "workload-delivery", feature = "workload-client"))]
        ImageCommand::BuildRemote(args) => {
            super::image_build_service::submit(&ctx, args, limits).await
        }
        #[cfg(all(feature = "workload-delivery", feature = "workload-client"))]
        ImageCommand::BuildResult(args) => {
            super::image_build_service::result(&ctx, args, limits).await
        }
        #[cfg(all(feature = "workload-delivery", feature = "workload-client"))]
        ImageCommand::BuildCancel(args) => {
            super::image_build_service::cancel(&ctx, args, limits).await
        }
    }
}

/// The image store of this host.
#[cfg(all(not(unix), feature = "images"))]
fn image_command(
    _ctx: Ctx,
    _args: ImageArgs,
    _limits: &SandboxLimits,
) -> impl std::future::Future<Output = i32> {
    std::future::ready(failure(
        &crate::native::operator::LocalOperation::Image
            .unavailable()
            .into(),
    ))
}

#[cfg(all(unix, feature = "images"))]
async fn image_store(ctx: &Ctx) -> Result<ImageStore, i32> {
    ImageStore::open(ctx.clone())
        .await
        .map_err(|error| failure(&error))
}

/// `image create`: copy a directory into a new image.
#[cfg(all(unix, feature = "images"))]
async fn image_create(ctx: &Ctx, args: ImageCreateArgs) -> i32 {
    let store = match image_store(ctx).await {
        Ok(store) => store,
        Err(code) => return code,
    };
    let result = store
        .create_from_directory(&args.from_dir, args.size_mib, args.tag.as_deref())
        .await;
    match result {
        Ok(image) => {
            println!("{}", image_ref_text(&image));
            0
        }
        Err(error) => failure(&error),
    }
}

/// `image import`: one source becomes one sandbox image.
#[cfg(all(unix, feature = "images"))]
async fn image_import(ctx: &Ctx, args: ImageImportArgs, max_password_bytes: usize) -> i32 {
    let source = match ImageSource::parse(&args.source) {
        Ok(source) => source,
        Err(error) => return usage(&error),
    };
    let cmd = match parse_cmd(args.cmd.as_deref()) {
        Ok(cmd) => cmd,
        Err(code) => return code,
    };
    let env = match parse_env(&args.env) {
        Ok(env) => env,
        Err(error) => return usage(&error),
    };
    if let Err(error) = crate::cli::storage::open(ctx).await {
        return failure(&error);
    }
    let options = ImportOptions {
        tag: args.tag.clone(),
        size_mib: args.size_mib.unwrap_or(0),
        cmd,
        env,
        pull: !args.no_pull,
    };
    // A registry source has its own credentials and its own insecure hosts.
    let mut registry = None;
    let mut helper_present = false;
    let mut direct_credentials = false;
    if let ImageSource::Oci(text) = &source {
        let reference = match OciReference::parse(text) {
            Ok(reference) => reference,
            Err(error) => return usage(&error.to_string()),
        };
        let (auth, helpers) =
            match registry_auth(ctx, &args, &reference.registry, max_password_bytes).await {
                Ok(auth) => auth,
                Err(code) => return code,
            };
        helper_present = helpers;
        direct_credentials = auth.is_some();
        let auth = auth.map_or_default(|auth| vec![(reference.registry.clone(), auth)]);
        registry = Some(RegistryOptions {
            auth,
            allow_insecure: args.insecure_registry.clone(),
            ..RegistryOptions::default()
        });
    }
    let host = match SandboxHost::from_ctx(ctx) {
        Ok(host) => host,
        Err(error) => return failure(&error),
    };
    let store = match image_store(ctx).await {
        Ok(store) => store,
        Err(code) => return code,
    };
    let local = match LocalSandboxCommandEnv::from_ctx(ctx) {
        Ok(local) => local,
        Err(error) => return failure(&error),
    };
    let provider = match local.0.provider(ctx).await {
        Ok(provider) => provider,
        Err(error) => return failure(&error),
    };
    let docker = if matches!(source, ImageSource::Docker(_)) {
        match local.0.docker() {
            Ok(docker) => Some(docker),
            Err(error) => return failure(&error),
        }
    } else {
        None
    };
    let mut importer = ImageImporter::new(ctx.clone(), host, store, provider, docker);
    if let Some(registry) = registry {
        importer = importer.with_registry(registry);
    }
    let signals = start_signal_task(ctx);
    let report = import_report(importer.import_with_progress(source, options), signals).await;
    match report {
        Ok(report) => {
            println!("{}", image_ref_text(&report.image));
            if !report.dropped_config.is_empty() {
                eprintln!(
                    "agent_sandbox: the configuration fields not used: {}",
                    report.dropped_config.join(", ")
                );
            }
            0
        }
        Err(error) => {
            if helper_present
                && !direct_credentials
                && matches!(error.current_context(), SandboxError::Unauthorized)
            {
                eprintln!(
                    "agent_sandbox: the Docker configuration names a credential helper, and this command does not run one; pass --username and --password-stdin"
                );
            }
            failure(&error)
        }
    }
}

#[cfg(all(unix, feature = "images"))]
async fn import_report(
    mut stream: ImportStream,
    mut signals: Option<foundation_core::valtron::EventQueue<SignalEvent>>,
) -> crate::shared::error::SandboxResult<ImportReport> {
    loop {
        let event = if let Some(queue) = &signals {
            let event = stream.next().fuse();
            let signal = next_signal(queue.clone()).fuse();
            futures::pin_mut!(event, signal);
            futures::select! {
                item = event => Some(item),
                _ = signal => None,
            }
        } else {
            Some(stream.next().await)
        };
        let event = match event {
            Some(Some(event)) => event,
            Some(None) => break,
            None => {
                stream.cancel();
                signals = None;
                continue;
            }
        };
        match event {
            ImportEvent::Progress(progress) => {
                eprintln!("agent_sandbox: {}", progress_text(&progress));
            }
            ImportEvent::Done(result) => return *result,
        }
    }
    Err(SandboxError::StreamLost.into())
}

/// The credentials of the registry host of an `oci:` source.
///
/// The caller's `--username` and `--password-stdin` win over the Docker
/// configuration file. The second value says whether the Docker configuration
/// names a credential helper, which this command does not run.
#[cfg(all(unix, feature = "images"))]
async fn registry_auth(
    ctx: &Ctx,
    args: &ImageImportArgs,
    host: &str,
    max_password_bytes: usize,
) -> Result<(Option<RegistryAuth>, bool), i32> {
    if let Some(username) = &args.username {
        if !args.password_stdin {
            return Err(usage("--username needs --password-stdin"));
        }
        let password = password_from_stdin(max_password_bytes).await?;
        return Ok((
            Some(RegistryAuth::Basic {
                username: username.clone(),
                password,
            }),
            false,
        ));
    }
    if args.password_stdin {
        return Err(usage("--password-stdin needs --username"));
    }
    docker_auth(ctx, host).await
}

/// The password from standard input, without its line break.
#[cfg(all(unix, feature = "images"))]
async fn password_from_stdin(max_bytes: usize) -> Result<Secret, i32> {
    let (complete, password) = futures::channel::oneshot::channel();
    std::thread::Builder::new()
        .name("agent_sandbox-registry-password".to_string())
        .spawn(move || {
            let mut text = String::new();
            let result = std::io::stdin()
                .lock()
                .take((max_bytes as u64).saturating_add(1))
                .read_to_string(&mut text)
                .map(|_| text);
            let _ = complete.send(result);
        })
        .map_err(|error| usage(&format!("cannot start the password reader: {error}")))?;
    let text = password
        .await
        .map_err(|_| usage("the password reader exited without a result"))?
        .map_err(|error| usage(&format!("the standard input: {error}")))?;
    if text.len() > max_bytes {
        return Err(usage("--password-stdin exceeded the message size limit"));
    }
    let password = text.strip_suffix('\n').unwrap_or(&text);
    let password = password.strip_suffix('\r').unwrap_or(password);
    if password.is_empty() {
        return Err(usage("--password-stdin read an empty password"));
    }
    Ok(Secret::new(password))
}

/// The credentials of `host` from the Docker configuration file.
#[cfg(all(unix, feature = "images"))]
async fn docker_auth(ctx: &Ctx, host: &str) -> Result<(Option<RegistryAuth>, bool), i32> {
    let Some(path) = docker_config_path() else {
        return Ok((None, false));
    };
    let files = ctx
        .get::<NativeFs>()
        .ok_or_else(|| failure(&SandboxError::HostNotConfigured.into()))?;
    let Ok(file) = files.open_path_async(path, OpenMode::Read).await else {
        return Ok((None, false));
    };
    let Ok(config) = file
        .read_with_async(|input| {
            serde_json::from_reader(BufReader::new(input)).map_err(std::io::Error::other)
        })
        .await
    else {
        return Ok((None, false));
    };
    Ok(docker_auth_values(&config, host))
}

/// The path of the Docker configuration file.
///
/// `DOCKER_CONFIG` wins over `$HOME/.docker`. This read is at the command-line
/// boundary; the library never reads it (feature 15, section 4.5).
#[cfg(all(unix, feature = "images"))]
fn docker_config_path() -> Option<PathBuf> {
    if let Some(directory) = std::env::var_os("DOCKER_CONFIG") {
        return Some(PathBuf::from(directory).join("config.json"));
    }
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".docker/config.json"))
}

/// One `auths` entry of the Docker configuration file.
#[cfg(all(unix, feature = "images"))]
#[derive(serde::Deserialize)]
struct DockerConfigAuth {
    /// The base64 form of `user:password`.
    #[serde(default)]
    auth: Option<String>,
}

/// The part of the Docker configuration file that this command reads.
#[cfg(all(unix, feature = "images"))]
#[derive(serde::Deserialize)]
struct DockerConfigFile {
    /// The credentials, by registry key.
    #[serde(default)]
    auths: std::collections::HashMap<String, DockerConfigAuth>,
    /// The name of a credential helper program.
    #[serde(default, rename = "credsStore")]
    creds_store: Option<String>,
    /// A credential helper for one registry.
    #[serde(default, rename = "credHelpers")]
    cred_helpers: std::collections::HashMap<String, String>,
}

/// The credentials of `host` from one `~/.docker/config.json` text.
///
/// It reads `auths.<host>.auth` only; it never runs a credential helper. The
/// second value says whether the file names a helper, so the command can tell
/// the user that it does not read one.
#[cfg(all(unix, feature = "images"))]
#[must_use]
pub fn docker_auth_from_config(text: &str, host: &str) -> (Option<RegistryAuth>, bool) {
    let Ok(config) = serde_json::from_str::<DockerConfigFile>(text) else {
        return (None, false);
    };
    docker_auth_values(&config, host)
}

#[cfg(all(unix, feature = "images"))]
fn docker_auth_values(config: &DockerConfigFile, host: &str) -> (Option<RegistryAuth>, bool) {
    use base64::prelude::{Engine as _, BASE64_STANDARD};

    let helper_present = config.creds_store.is_some() || !config.cred_helpers.is_empty();
    let entry = docker_host_keys(host)
        .iter()
        .find_map(|key| config.auths.get(key));
    let auth = entry
        .and_then(|entry| entry.auth.as_deref())
        .and_then(|encoded| BASE64_STANDARD.decode(encoded).ok())
        .and_then(|decoded| String::from_utf8(decoded).ok())
        .and_then(|text| {
            let (username, password) = text.split_once(':')?;
            Some(RegistryAuth::Basic {
                username: username.to_string(),
                password: Secret::new(password),
            })
        });
    (auth, helper_present)
}

/// The Docker configuration keys that name `host`.
#[cfg(all(unix, feature = "images"))]
fn docker_host_keys(host: &str) -> Vec<String> {
    let mut keys = vec![
        host.to_string(),
        format!("https://{host}"),
        format!("http://{host}"),
        format!("https://{host}/"),
    ];
    if host.eq_ignore_ascii_case(crate::native::images::registry::DOCKER_HUB_REGISTRY) {
        for key in [
            "https://index.docker.io/v1/",
            "index.docker.io",
            "docker.io",
            "registry-1.docker.io",
        ] {
            keys.push(key.to_string());
        }
    }
    keys
}

/// `image build`: one Sandboxfile becomes one image.
#[cfg(all(unix, feature = "images"))]
async fn image_build(ctx: &Ctx, args: ImageBuildArgs) -> i32 {
    let file_path = args
        .file
        .clone()
        .unwrap_or_else(|| args.context.join("Sandboxfile"));
    let options = BuildOptions {
        tag: args.tag.clone(),
        size_mib: args.size_mib.unwrap_or_default(),
        no_cache: args.no_cache,
        release_recipe: args.release_recipe,
        firecracker_launch: if args.unjailed {
            crate::shared::spec::FirecrackerLaunch::Unjailed
        } else {
            crate::shared::spec::FirecrackerLaunch::HostDefault
        },
        ..BuildOptions::default()
    };
    let Some(files) = ctx.get::<NativeFs>() else {
        return failure(&SandboxError::HostNotConfigured.into());
    };
    let text = match read_build_file(&files, &file_path, options.limits.max_file_bytes).await {
        Ok(text) => text,
        Err(code) => return code,
    };
    let file = match crate::native::images::sandboxfile::Sandboxfile::parse_with_limits(
        &text,
        &options.limits,
    ) {
        Ok(file) => file,
        Err(error) => return failure(&error),
    };
    if let Err(error) = crate::cli::storage::open(ctx).await {
        return failure(&error);
    }
    let host = match SandboxHost::from_ctx(ctx) {
        Ok(host) => host,
        Err(error) => return failure(&error),
    };
    let store = match image_store(ctx).await {
        Ok(store) => store,
        Err(code) => return code,
    };
    let manager = match local_manager(ctx, None).await {
        Ok(manager) => manager,
        Err(error) => return failure(&error),
    };
    let docker = foundation_deployment_docker::DockerClient::connect_with_defaults()
        .ok()
        .map(|client| Arc::new(client) as Arc<dyn DockerApi>);
    let importer = ImageImporter::new(
        ctx.clone(),
        host.clone(),
        store.clone(),
        Arc::clone(&manager) as Arc<dyn SandboxProvider>,
        docker,
    );
    let builder = ImageBuilder::new(
        ctx.clone(),
        host,
        store,
        importer,
        Arc::clone(&manager) as Arc<dyn SandboxProvider>,
    );
    let output_dir = args.context.join("builds");
    let mut stream = builder.build_portable_with_progress(file, args.context, options, output_dir);
    let result = async {
        let mut printer = BuildPrinter::default();
        while let Some(event) = stream.next().await {
            match event {
                BuildEvent::Progress(progress) => printer.progress(&progress),
                BuildEvent::Done(result) => {
                    printer.finish();
                    return *result;
                }
            }
        }
        Err(SandboxError::StreamLost.into())
    }
    .await;
    match result {
        Ok(image) => {
            println!("{}", image_ref_text(&image));
            0
        }
        Err(error) => failure(&error),
    }
}

/// Reads a build file, within the configured size limit.
#[cfg(all(unix, feature = "images"))]
async fn read_build_file(files: &NativeFs, path: &Path, max_bytes: u64) -> Result<String, i32> {
    let bytes = files
        .read_file_prefix_async(path.to_path_buf(), max_bytes.saturating_add(1))
        .await
        .map_err(|error| {
            eprintln!("agent_sandbox: {}: {error}", path.display());
            EXIT_FAILURE
        })?;
    if bytes.len() as u64 > max_bytes {
        eprintln!(
            "agent_sandbox: {} is larger than the limit {max_bytes} bytes",
            path.display()
        );
        return Err(EXIT_FAILURE);
    }
    String::from_utf8(bytes).map_err(|_| {
        eprintln!("agent_sandbox: {} is not valid UTF-8 text", path.display());
        EXIT_FAILURE
    })
}

/// The progress printer of one build.
///
/// It keeps the step prefix across output chunks, so one line of output has
/// one prefix.
#[cfg(all(unix, feature = "images"))]
#[derive(Default)]
struct BuildPrinter {
    index: u32,
    total: u32,
    at_line_start: bool,
}

#[cfg(all(unix, feature = "images"))]
impl BuildPrinter {
    /// Prints one progress value.
    fn progress(&mut self, progress: &BuildProgress) {
        match progress {
            BuildProgress::StepStarted {
                index, total, text, ..
            } => {
                self.flush();
                self.index = *index;
                self.total = *total;
                eprintln!("[{index}/{total}] {text}");
            }
            BuildProgress::CacheHit { index } => {
                self.flush();
                eprintln!("[{index}/{}] cached", self.total.max(1));
            }
            BuildProgress::Output { index, data, .. } => {
                self.output(*index, data);
            }
            BuildProgress::StepDone { .. } => self.flush(),
            BuildProgress::Committing => {
                self.flush();
                eprintln!("agent_sandbox: committing the image");
            }
        }
    }

    /// Prints one output chunk with the step prefix.
    fn output(&mut self, index: u32, data: &[u8]) {
        if index != self.index {
            self.flush();
            self.index = index;
        }
        let prefix = format!("[{}/{}] ", self.index, self.total.max(1));
        let mut out = Vec::with_capacity(data.len() + 16);
        for byte in data {
            if self.at_line_start {
                out.extend_from_slice(prefix.as_bytes());
                self.at_line_start = false;
            }
            out.push(*byte);
            if *byte == b'\n' {
                self.at_line_start = true;
            }
        }
        let _ = std::io::stderr().write_all(&out);
    }

    /// Ends a partial output line.
    fn finish(&mut self) {
        self.flush();
    }

    fn flush(&mut self) {
        if !self.at_line_start {
            eprintln!();
            self.at_line_start = true;
        }
    }
}

/// `image list`: one line for each local image.
#[cfg(all(unix, feature = "images"))]
async fn image_list(ctx: &Ctx) -> i32 {
    let store = match image_store(ctx).await {
        Ok(store) => store,
        Err(code) => return code,
    };
    match store.list().await {
        Ok(manifests) => {
            for manifest in manifests {
                println!(
                    "{}\t{}\t{}",
                    manifest.key,
                    manifest.arch.as_str(),
                    manifest.source
                );
            }
            0
        }
        Err(error) => failure(&error),
    }
}

#[cfg(all(unix, feature = "images"))]
async fn image_verify(ctx: &Ctx, name: &str) -> i32 {
    let store = match image_store(ctx).await {
        Ok(store) => store,
        Err(code) => return code,
    };
    let image = if is_image_key(name) {
        ImageRef::Key(name.to_owned())
    } else {
        ImageRef::Tag(name.to_owned())
    };
    match store.verify(&image).await {
        Ok(()) => {
            println!("Verified image {name}");
            0
        }
        Err(error) => failure(&error),
    }
}

/// `image rm`: remove one tag or key.
#[cfg(all(unix, feature = "images"))]
async fn image_remove(ctx: &Ctx, name: &str) -> i32 {
    let image = if is_image_key(name) {
        ImageRef::Key(name.to_string())
    } else {
        ImageRef::Tag(name.to_string())
    };
    let store = match image_store(ctx).await {
        Ok(store) => store,
        Err(code) => return code,
    };
    match store.remove(&image).await {
        Ok(()) => 0,
        Err(error) => failure(&error),
    }
}

/// The text of one import progress value.
#[cfg(all(unix, feature = "images"))]
fn progress_text(progress: &ImportProgress) -> String {
    match progress {
        ImportProgress::Identifying => "identifying the image source".to_string(),
        ImportProgress::Pulling { done, total } => match total {
            Some(total) => format!("pulling the image: {done} of {total} bytes"),
            None => format!("pulling the image: {done} bytes"),
        },
        ImportProgress::CacheHit => "the image is already in the store".to_string(),
        ImportProgress::Filling { bytes } => format!("filling the image: {bytes} bytes"),
        ImportProgress::InputComplete => "building the image from complete input".to_string(),
        ImportProgress::Committing => "committing the image".to_string(),
    }
}

/// The command-line text of one image reference.
#[cfg(all(unix, feature = "images"))]
pub(super) fn image_ref_text(image: &ImageRef) -> String {
    match image {
        ImageRef::Tag(tag) => tag.clone(),
        ImageRef::Key(key) => key.clone(),
    }
}

/// Parses a `--cmd` value: a JSON array of strings.
#[cfg(all(unix, feature = "images"))]
fn parse_cmd(value: Option<&str>) -> Result<Option<Vec<String>>, i32> {
    match value {
        None => Ok(None),
        Some(text) => serde_json::from_str::<Vec<String>>(text)
            .map(Some)
            .map_err(|error| usage(&format!("--cmd must be a JSON array of strings: {error}"))),
    }
}

/// The local image reference of a `--image` value, when this host has it.
///
/// A local image is a tag or a 32-character key in the image store. A value
/// that names no local image stays a Docker container image name, so the
/// Docker driver of feature 10 keeps working (feature 13, section 6.5).
#[cfg(all(unix, feature = "images"))]
async fn local_image_reference(
    ctx: &Ctx,
    value: &str,
    local: bool,
) -> Result<Option<ImageRef>, i32> {
    if !local {
        return Ok(None);
    }
    let store = image_store(ctx).await?;
    let reference = if is_image_key(value) {
        ImageRef::Key(value.to_string())
    } else {
        ImageRef::Tag(value.to_string())
    };
    Ok(store.has(&reference).await.then_some(reference))
}

/// A build without the image feature has no local image.
#[cfg(not(all(unix, feature = "images")))]
#[allow(clippy::unused_async, reason = "matches the image-enabled entry point")]
async fn local_image_reference(
    _ctx: &Ctx,
    _value: &str,
    _local: bool,
) -> Result<Option<crate::shared::spec::ImageRef>, i32> {
    Ok(None)
}

/// The `--connect` value, or the environment variable.
fn resolve_connect(args: &ConnectArgs) -> Option<String> {
    args.connect
        .clone()
        .or_else(|| std::env::var(CONNECT_ENV).ok())
}

async fn command_provider(
    ctx: &Ctx,
    args: &HostConnectArgs,
    limits: &SandboxLimits,
) -> Result<Arc<dyn SandboxProvider>, i32> {
    #[cfg(feature = "deploy-cloudflare-cli")]
    if args.uses_named_route(ctx) {
        let client = crate::cli::hosts::client(ctx, limits)
            .await
            .map_err(|error| named_failure(&error))?;
        let host = args.host.clone().unwrap_or_else(HostName::local);
        return client
            .provider(&host)
            .await
            .map_err(|error| named_failure(&error));
    }
    control_plane(ctx, &args.direct, limits).await
}

async fn select_sandbox(
    ctx: &Ctx,
    args: &HostConnectArgs,
    limits: &SandboxLimits,
    name: Option<&crate::shared::ids::SlaveName>,
    id: Option<&str>,
) -> Result<SandboxHandle, i32> {
    #[cfg(feature = "deploy-cloudflare-cli")]
    if let Some(name) = name {
        if args.uses_named_route(ctx) {
            let client = crate::cli::hosts::client(ctx, limits)
                .await
                .map_err(|error| named_failure(&error))?;
            return client
                .lookup(args.host.as_ref(), name)
                .await
                .map_err(|error| named_failure(&error));
        }
    }
    let provider = command_provider(ctx, args, limits).await?;
    let result = if let Some(name) = name {
        provider.get_by_name(name.clone()).await
    } else if let Some(id) = id {
        let id = id
            .parse()
            .map_err(|error| usage(&format!("the sandbox identifier is not valid: {error}")))?;
        provider.get(id).await
    } else {
        return Err(usage("supply a sandbox name or identifier"));
    };
    result.map_err(|error| failure(&error))
}

/// The control plane of a call: remote when `--connect` names one, else local.
async fn control_plane(
    ctx: &Ctx,
    args: &ConnectArgs,
    limits: &SandboxLimits,
) -> Result<Arc<dyn SandboxProvider>, i32> {
    Ok(Arc::new(direct_rpc_client(ctx, args, limits).await?))
}

pub(super) async fn direct_rpc_client(
    ctx: &Ctx,
    args: &ConnectArgs,
    limits: &SandboxLimits,
) -> Result<SandboxRpcClient, i32> {
    open_direct_client(ctx, args, limits)
        .await
        .map(|connection| connection.0)
}

pub(super) async fn open_direct_client(
    ctx: &Ctx,
    args: &ConnectArgs,
    limits: &SandboxLimits,
) -> Result<
    (
        SandboxRpcClient,
        Option<crate::shared::task_history::TaskCaller>,
    ),
    i32,
> {
    use crate::native::connect::ConnectAddr;
    use crate::shared::task_history::TaskCaller;

    let Some(value) = resolve_connect(args) else {
        return Err(usage("--connect or EWE_SANDBOX_CONNECT is needed"));
    };
    let addr = parse_connect(&value).map_err(|error| usage(&error))?;
    let socket = matches!(addr, ConnectAddr::Unix(_));
    let mut client = SandboxRpcClient::connect(ctx.clone(), addr, limits.clone())
        .map_err(|error| failure(&error))?;
    let token = read_token(ctx, args.token_file.as_deref(), limits.max_error_message).await?;
    let caller = if socket {
        Some(TaskCaller::Local)
    } else {
        token.as_ref().map(|_| TaskCaller::Bearer)
    };
    if let Some(token) = token {
        client = client.with_token(token);
    }
    Ok((client, caller))
}

/// The bearer token: the file first, then the environment variable.
async fn read_token(ctx: &Ctx, path: Option<&Path>, maximum: usize) -> Result<Option<Secret>, i32> {
    if let Some(path) = path {
        let files = ctx
            .get::<NativeFs>()
            .ok_or_else(|| failure(&SandboxError::HostNotConfigured.into()))?;
        let file = files
            .open_path_async(path.to_path_buf(), OpenMode::Read)
            .await
            .map_err(|error| usage(&format!("the token file {}: {error}", path.display())))?;
        let text = file
            .read_with_async(move |input| {
                let mut line = String::new();
                let cap = (maximum as u64).saturating_add(1);
                BufReader::new(input.take(cap)).read_line(&mut line)?;
                Ok(line)
            })
            .await
            .map_err(|error| usage(&format!("the token file {}: {error}", path.display())))?;
        if text.len() > maximum {
            return Err(usage("the token file exceeds the credential size limit"));
        }
        let line = text.trim();
        if line.is_empty() {
            return Err(usage("the token file is empty"));
        }
        return Ok(Some(Secret::new(line)));
    }
    match std::env::var(TOKEN_ENV) {
        Ok(value) if !value.trim().is_empty() => Ok(Some(Secret::new(value.trim()))),
        _ => Ok(None),
    }
}

/// The token of a listener: a Unix socket needs none; TCP needs one.
async fn serve_auth(
    ctx: &Ctx,
    listen: &ListenAddress,
    token_file: Option<&Path>,
    maximum: usize,
) -> Result<Option<Secret>, i32> {
    match listen {
        ListenAddress::Unix { .. } => Ok(None),
        ListenAddress::Tcp { .. } => match read_token(ctx, token_file, maximum).await? {
            Some(token) => Ok(Some(token)),
            None => Err(usage(
                "a TCP listener needs --token-file (or EWE_SANDBOX_TOKEN)",
            )),
        },
        ListenAddress::Vsock { .. } => Err(usage("serve accepts a unix: or tcp: address")),
    }
}

/// Parses a comma list of driver identifiers.
fn parse_driver_order(value: &str) -> Result<Vec<DriverId>, String> {
    value
        .split(',')
        .filter(|entry| !entry.trim().is_empty())
        .map(|entry| DriverId::from_str(entry.trim()).map_err(|error| error.to_string()))
        .collect()
}

/// Parses `KEY=VALUE` entries.
fn parse_env(values: &[String]) -> Result<Vec<(String, String)>, String> {
    values
        .iter()
        .map(|entry| {
            let (key, value) = entry
                .split_once('=')
                .ok_or_else(|| format!("an environment entry must be KEY=VALUE: {entry}"))?;
            if key.is_empty() {
                return Err(format!("the environment key is empty: {entry}"));
            }
            Ok((key.to_string(), value.to_string()))
        })
        .collect()
}

/// Parses a loopback host address and a guest TCP port.
fn parse_publish(value: &str) -> Result<PublishedTcpPort, String> {
    let invalid = || format!("the published port must be LOOPBACK:HOST_PORT:GUEST_PORT: {value}");
    let (host, guest) = value.rsplit_once(':').ok_or_else(invalid)?;
    let host: std::net::SocketAddrV4 = host.parse().map_err(|_| invalid())?;
    let guest_port = guest.parse::<u16>().map_err(|_| invalid())?;
    if !host.ip().is_loopback() || host.port() == 0 || guest_port == 0 {
        return Err(invalid());
    }
    Ok(PublishedTcpPort { host, guest_port })
}

#[derive(Clone, Copy)]
enum RootSelection {
    LocalProcess,
    Direct,
    #[cfg(feature = "deploy-cloudflare-cli")]
    HostDefault,
}

impl RootSelection {
    fn for_connect(connect: &HostConnectArgs, ctx: &Ctx, named: bool) -> Self {
        #[cfg(feature = "deploy-cloudflare-cli")]
        if connect.host.is_some() || (named && connect.uses_named_route(ctx)) {
            return RootSelection::HostDefault;
        }
        #[cfg(not(feature = "deploy-cloudflare-cli"))]
        let _ = (connect, ctx, named);
        RootSelection::Direct
    }
}

fn spec_driver(args: &SpecArgs) -> Result<Option<DriverId>, i32> {
    let mut driver = match args.driver.as_deref() {
        Some(value) => match DriverId::from_str(value) {
            Ok(driver) => Some(driver),
            Err(error) => return Err(usage(&error.to_string())),
        },
        None => None,
    };
    if args.unjailed && driver.is_none() {
        driver = Some(DriverId::Firecracker);
    }
    Ok(driver)
}

/// Builds a sandbox request from the arguments.
async fn build_spec(ctx: &Ctx, args: &SpecArgs, root: RootSelection) -> Result<SandboxSpec, i32> {
    if usize::from(args.rootfs.is_some())
        + usize::from(args.image.is_some())
        + usize::from(args.image_key.is_some())
        > 1
    {
        return Err(usage("--rootfs, --image and --image-key are alternatives"));
    }
    if args.kernel.is_some() && args.kernel_name.is_some() {
        return Err(usage("--kernel and --kernel-name are alternatives"));
    }
    let mut driver = spec_driver(args)?;
    let published_tcp = args
        .publish
        .iter()
        .map(|value| parse_publish(value))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| usage(&error))?;
    if !published_tcp.is_empty() {
        if args.network != "host" || driver.is_some_and(|id| id != DriverId::Firecracker) {
            return Err(usage("--publish requires Firecracker and --network host"));
        }
        driver = Some(DriverId::Firecracker);
    }
    let rootfs = if let Some(path) = &args.rootfs {
        rootfs_from_path(ctx, path).await?
    } else if let Some(key) = &args.image_key {
        if !is_image_key(key) {
            return Err(usage(
                "--image-key needs 32 lower-case hexadecimal characters",
            ));
        }
        RootFs::Image(ImageRef::Key(key.clone()))
    } else if let Some(image) = &args.image {
        // A local image tag or key wins over a Docker container image name.
        let reference =
            local_image_reference(ctx, image, matches!(root, RootSelection::LocalProcess)).await?;
        match reference {
            Some(reference) => RootFs::Image(reference),
            None => RootFs::ContainerImage(image.clone()),
        }
    } else {
        match root {
            RootSelection::LocalProcess => {
                // The local run command retains its original Firecracker image.
                if matches!(driver, Some(id) if id != DriverId::Firecracker) {
                    return Err(usage("this driver needs --rootfs or --image"));
                }
                RootFs::SquashfsImage(default_rootfs(ctx).await?)
            }
            RootSelection::Direct => {
                return Err(usage(
                    "run and create with --connect need --rootfs, --image or --image-key",
                ));
            }
            #[cfg(feature = "deploy-cloudflare-cli")]
            RootSelection::HostDefault => RootFs::HostDefault,
        }
    };
    let network = match args.network.as_str() {
        "none" => NetworkMode::None,
        "host" => NetworkMode::Host,
        other => return Err(usage(&format!("the network must be none or host: {other}"))),
    };
    let env = parse_env(&args.env).map_err(|error| usage(&error))?;
    let mut spec = SandboxSpec::new(rootfs);
    spec.driver = driver;
    if args.unjailed {
        spec.select_firecracker_launch(crate::shared::spec::FirecrackerLaunch::Unjailed)
            .map_err(|error| usage(&error.to_string()))?;
    }
    spec.kernel = args
        .kernel
        .clone()
        .map(KernelSource::Path)
        .or_else(|| args.kernel_name.clone().map(KernelSource::Named));
    spec.root_mode = if args.read_only {
        RootMode::ReadOnly
    } else {
        RootMode::Overlay
    };
    spec.vcpus = args.vcpus;
    spec.memory_mib = args.memory_mib;
    spec.network = network;
    if let Some(dns) = args.dns {
        spec.dns = vec![dns.to_string()];
    }
    spec.published_tcp = published_tcp;
    spec.env = env;
    spec.workdir.clone_from(&args.workdir);
    Ok(spec)
}

/// The root file system that a path names.
async fn rootfs_from_path(ctx: &Ctx, path: &Path) -> Result<RootFs, i32> {
    use foundation_nativeapis::native::vfs::NativeFs;
    use foundation_nativeapis::shared::vfs::VfsFileType;

    let files = ctx
        .get::<NativeFs>()
        .ok_or_else(|| usage("the host file system is not configured"))?;
    if files
        .stat_path_async(path.to_path_buf())
        .await
        .is_ok_and(|metadata| metadata.file_type == VfsFileType::Directory)
    {
        return Ok(RootFs::Directory(path.to_path_buf()));
    }
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("ext4") => Ok(RootFs::Ext4Image(path.to_path_buf())),
        Some("squashfs") => Ok(RootFs::SquashfsImage(path.to_path_buf())),
        _ => Err(usage(&format!(
            "--rootfs needs a directory, a .ext4 file or a .squashfs file: {}",
            path.display()
        ))),
    }
}

/// The default continuous integration (CI) root file system of Firecracker.
#[cfg(all(feature = "artifacts", target_os = "linux"))]
async fn default_rootfs(ctx: &Ctx) -> Result<PathBuf, i32> {
    eprintln!("agent_sandbox: fetching the default kernel and root file system");
    crate::native::artifacts::firecracker_default_root(ctx)
        .await
        .map_err(|error| failure(&error))
}

/// Another build or target has no default image.
#[cfg(not(all(feature = "artifacts", target_os = "linux")))]
fn default_rootfs(_ctx: &Ctx) -> impl std::future::Future<Output = Result<PathBuf, i32>> {
    std::future::ready(Err(usage(
        "this build has no default image; give --rootfs or --image",
    )))
}

/// Drives a create stream and prints its progress.
async fn wait_create(
    stream: crate::shared::handles::CreateStream,
) -> Result<SandboxHandle, foundation_errstacks::ErrorTrace<SandboxError>> {
    stream.finish(print_create_progress).await
}

fn print_create_progress(progress: CreateProgress) {
    match progress {
        CreateProgress::Heartbeat { .. } => {}
        CreateProgress::Artifact {
            artifact,
            stage,
            done,
            total: Some(total),
        } => {
            eprintln!("agent_sandbox: {artifact:?} {stage:?} {done}/{total} bytes");
        }
        CreateProgress::Artifact {
            artifact,
            stage,
            done,
            total: None,
        } => {
            eprintln!("agent_sandbox: {artifact:?} {stage:?} {done} bytes");
        }
        stage => eprintln!("agent_sandbox: {stage:?}"),
    }
}

enum CommandScope {
    NewSandbox,
    ExistingSandbox,
}

/// Runs one command and copies its output, with signal handling.
async fn run_events(
    ctx: Ctx,
    mut handle: ExecHandle,
    limits: SandboxLimits,
    signals: Option<foundation_core::valtron::EventQueue<SignalEvent>>,
    scope: CommandScope,
) -> RunEnd<i32> {
    let stdin = handle.stdin();
    let chunk_bytes = limits.chunk_bytes;
    let output = command_output(&ctx, scope, &mut handle, signals, &limits);
    let input = async move {
        if let Some(stdin) = stdin {
            forward_input(stdin, chunk_bytes).await;
        }
        std::future::pending::<std::convert::Infallible>().await
    };
    futures::pin_mut!(output, input);
    match futures::future::select(output, input).await {
        futures::future::Either::Left((code, _)) => code,
        futures::future::Either::Right((never, _)) => match never {},
    }
}

async fn command_output(
    ctx: &Ctx,
    scope: CommandScope,
    handle: &mut ExecHandle,
    signals: Option<foundation_core::valtron::EventQueue<SignalEvent>>,
    limits: &SandboxLimits,
) -> RunEnd<i32> {
    let mut events = handle.events();
    loop {
        let next = match &signals {
            Some(queue) => next_event_or_signal(&mut events, queue).await,
            None => Next::Event(events.next().await),
        };
        match next {
            Next::Event(Some(Ok(ExecEvent::Stdout(data)))) => write_stdout(&data),
            Next::Event(Some(Ok(ExecEvent::Stderr(data)))) => write_stderr(&data),
            Next::Event(Some(Ok(ExecEvent::Exit(status)))) => {
                return RunEnd::Exited(exit_code(status));
            }
            Next::Event(Some(Err(error))) => {
                eprintln!("agent_sandbox: {error}");
                return RunEnd::Aborted(EXIT_FAILURE);
            }
            Next::Event(None) => {
                eprintln!("agent_sandbox: the event stream ended without an exit");
                return RunEnd::Aborted(EXIT_FAILURE);
            }
            Next::Signal(event) => {
                return interrupted(
                    ctx,
                    scope,
                    handle,
                    &mut events,
                    signals.as_ref(),
                    event,
                    limits,
                )
                .await;
            }
        }
    }
}

/// Forward standard input to the command with one chunk in flight.
async fn forward_input(mut stdin: crate::shared::handles::ExecStdin, chunk_bytes: usize) {
    let (chunks, mut stream) = futures::channel::mpsc::unbounded();
    // A native read can wait for user input. Keep that wait off the runtime.
    let reader = std::thread::Builder::new()
        .name("agent_sandbox-stdin".to_string())
        .spawn(move || {
            let mut input = std::io::stdin().lock();
            let mut buffer = vec![0_u8; chunk_bytes];
            loop {
                let count = match input.read(&mut buffer) {
                    Ok(0) => return,
                    Ok(count) => count,
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(error) => {
                        eprintln!("agent_sandbox: cannot read standard input: {error}");
                        return;
                    }
                };
                let (written, wait) = std::sync::mpsc::channel();
                if chunks
                    .unbounded_send((buffer[..count].to_vec(), written))
                    .is_err()
                    || wait.recv().is_err()
                {
                    return;
                }
            }
        });
    if let Err(error) = reader {
        eprintln!("agent_sandbox: cannot start the standard input reader: {error}");
    }
    while let Some((chunk, written)) = stream.next().await {
        if stdin.write(&chunk).await.is_err() {
            return;
        }
        let _ = written.send(());
    }
    let _ = stdin.close().await;
}

/// Handles a signal for one command.
async fn interrupted(
    ctx: &Ctx,
    scope: CommandScope,
    handle: &ExecHandle,
    events: &mut ExecEvents,
    signals: Option<&foundation_core::valtron::EventQueue<SignalEvent>>,
    event: SignalEvent,
    limits: &SandboxLimits,
) -> RunEnd<i32> {
    let original = event.kind;
    if let Err(error) = handle.signal(15).await {
        eprintln!("agent_sandbox: the signal failed: {error}");
        return RunEnd::Aborted(EXIT_FAILURE);
    }
    let deadline = ctx
        .require_env()
        .ok()
        .map(|_| ctx.clock().now() + limits.shutdown_grace);
    loop {
        let next = match signals {
            Some(queue) => {
                next_event_signal_or_timeout(events, queue, signal_grace_until(ctx, deadline)).await
            }
            None => match events.next().await {
                Some(item) => Timed::Event(Some(item)),
                None => Timed::Event(None),
            },
        };
        match next {
            Timed::Event(Some(Ok(ExecEvent::Stdout(data)))) => write_stdout(&data),
            Timed::Event(Some(Ok(ExecEvent::Stderr(data)))) => write_stderr(&data),
            Timed::Event(Some(Ok(ExecEvent::Exit(_)))) => {
                return RunEnd::Exited(interrupted_code(original));
            }
            Timed::Event(Some(Err(error))) => {
                eprintln!("agent_sandbox: {error}");
                return RunEnd::Aborted(EXIT_FAILURE);
            }
            Timed::Event(None) => return RunEnd::Aborted(interrupted_code(original)),
            Timed::Signal => {
                eprintln!("agent_sandbox: a second signal; forcing shutdown");
                force_existing_command_shutdown(scope, handle).await;
                return RunEnd::Aborted(EXIT_FAILURE);
            }
            Timed::Timeout => {
                eprintln!("agent_sandbox: the program did not stop; forcing shutdown");
                force_existing_command_shutdown(scope, handle).await;
                return RunEnd::Aborted(interrupted_code(original));
            }
        }
    }
}

/// Forces the program to exit in a sandbox that belongs to a different invocation.
async fn force_existing_command_shutdown(scope: CommandScope, handle: &ExecHandle) {
    let CommandScope::ExistingSandbox = scope else {
        return;
    };
    if let Err(error) = handle.signal(9).await {
        eprintln!("agent_sandbox: the program kill failed: {error}");
    }
}

/// The future of the shutdown grace. It never finishes when the context has no
/// timer or no deadline.
fn signal_grace_until(
    ctx: &Ctx,
    deadline: Option<foundation_compact::Instant>,
) -> impl std::future::Future<Output = ()> + Send {
    let ctx = ctx.clone();
    async move {
        let Some(deadline) = deadline else {
            futures::future::pending::<()>().await;
            return;
        };
        let Ok(timer) = ctx.try_timer() else {
            futures::future::pending::<()>().await;
            return;
        };
        timer.sleep_until(ctx.clone(), deadline).await;
    }
}

/// The exit code of a run that a signal ended: `128 + the signal`.
fn interrupted_code(kind: SignalKind) -> i32 {
    let number = match kind {
        SignalKind::Interrupt => 2,
        SignalKind::Terminate => 15,
        SignalKind::Quit => 3,
        SignalKind::Hangup => 1,
    };
    128 + number
}

/// The exit code of the program.
fn exit_code(status: ExitStatus) -> i32 {
    status
        .exit_code()
        .unwrap_or_else(|| 128 + status.terminating_signal().unwrap_or(0))
}

/// Writes bytes to standard output and ignores a closed pipe.
fn write_stdout(data: &[u8]) {
    let _ = std::io::stdout().write_all(data);
    let _ = std::io::stdout().flush();
}

/// Writes bytes to standard error and ignores a closed pipe.
fn write_stderr(data: &[u8]) {
    let _ = std::io::stderr().write_all(data);
    let _ = std::io::stderr().flush();
}

/// The next item of a run: an event or a signal.
enum Next {
    Event(Option<Result<ExecEvent, foundation_errstacks::ErrorTrace<SandboxError>>>),
    Signal(SignalEvent),
}

/// The next item of a run that is waiting for the program to stop.
enum Timed {
    Event(Option<Result<ExecEvent, foundation_errstacks::ErrorTrace<SandboxError>>>),
    Signal,
    Timeout,
}

/// Waits for the next event or signal.
async fn next_event_or_signal(
    events: &mut ExecEvents,
    queue: &foundation_core::valtron::EventQueue<SignalEvent>,
) -> Next {
    let event = events.next().fuse();
    let signal = next_signal(queue.clone()).fuse();
    futures::pin_mut!(event, signal);
    futures::select! {
        item = event => Next::Event(item),
        event = signal => Next::Signal(event),
    }
}

/// Waits for the next event, signal or the grace timeout.
async fn next_event_signal_or_timeout(
    events: &mut ExecEvents,
    queue: &foundation_core::valtron::EventQueue<SignalEvent>,
    grace: impl std::future::Future<Output = ()>,
) -> Timed {
    let event = events.next().fuse();
    let signal = next_signal(queue.clone()).fuse();
    let grace = grace.fuse();
    futures::pin_mut!(event, signal, grace);
    futures::select! {
        item = event => Timed::Event(item),
        _event = signal => Timed::Signal,
        () = grace => Timed::Timeout,
    }
}

/// Waits for one signal on the bus queue.
fn next_signal(
    queue: foundation_core::valtron::EventQueue<SignalEvent>,
) -> impl std::future::Future<Output = SignalEvent> + Send {
    use foundation_core::valtron::{EventReadiness as _, ReadinessWaker};
    futures::future::poll_fn(move |context| {
        if let Ok(event) = queue.pop() {
            return std::task::Poll::Ready(event);
        }
        let readiness = queue.readiness();
        if readiness.is_ready(None) {
            if let Ok(event) = queue.pop() {
                return std::task::Poll::Ready(event);
            }
        }
        let _ = readiness.register(&ReadinessWaker::from_waker(context.waker().clone()));
        match queue.pop() {
            Ok(event) => std::task::Poll::Ready(event),
            Err(_) => std::task::Poll::Pending,
        }
    })
}

/// Starts the signal task on the pool and gives its queue.
fn start_signal_task(ctx: &Ctx) -> Option<foundation_core::valtron::EventQueue<SignalEvent>> {
    if !foundation_core::valtron::multi::is_pool_initialized() {
        return None;
    }
    match signal_task(ctx.clone()) {
        Ok((task, bus)) => {
            if foundation_core::valtron::send(task).is_err() {
                return None;
            }
            Some(bus.subscribe_events())
        }
        Err(error) => {
            eprintln!("agent_sandbox: the signal handlers are not available: {error}");
            None
        }
    }
}
