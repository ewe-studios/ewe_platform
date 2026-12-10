//! `SandboxSpec`: what a caller wants, and its validation rules.

use std::collections::{BTreeMap, BTreeSet};
use std::net::SocketAddrV4;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::shared::driver::Capabilities;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::limits::SandboxLimits;
use crate::shared::serde_helpers::duration_millis_option;

/// How a Firecracker host starts its monitor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FirecrackerLaunch {
    /// Use the host launch policy. The linked product requires jailer confinement.
    #[default]
    HostDefault,
    /// Request the direct monitor. The host must allow this mode.
    Unjailed,
}

impl FirecrackerLaunch {
    /// Return whether the request leaves the launch choice to the host.
    #[must_use]
    pub fn is_default(&self) -> bool {
        *self == Self::HostDefault
    }

    /// Check the requested launch mode against the selected driver.
    ///
    /// # Errors
    /// Returns an invalid spec error if an explicit launch mode names another driver.
    pub fn validate(self, driver: Option<crate::shared::ids::DriverId>) -> SandboxResult<()> {
        if self == Self::Unjailed && driver != Some(crate::shared::ids::DriverId::Firecracker) {
            return Err(invalid(
                "firecracker_launch",
                "--unjailed requires the Firecracker driver",
            ));
        }
        Ok(())
    }
}

/// What runs a sandbox.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubstrateKind {
    /// A container, a micro virtual machine (VM) or another driver substrate.
    #[default]
    Container,
    /// Create a ready record without launching a substrate or a slave.
    None,
}

/// The work directory of a spec that does not name one.
///
/// It is the default of [`SandboxSpec::new`], the CLI default and the value
/// that an empty `workdir` means (issue #1031). A program runs in this
/// directory when it names no other one.
pub const DEFAULT_WORKDIR: &str = "/workspace";

/// The serde default of [`SandboxSpec::workdir`].
fn default_workdir() -> String {
    DEFAULT_WORKDIR.to_string()
}

/// The root file system of a sandbox.
///
/// A path is a path on the machine that runs the control plane. A remote
/// caller of `SandboxService` names paths of that machine.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RootFs {
    /// Use the chosen driver's default root on the control plane host.
    HostDefault,
    /// A directory on the control plane's host.
    Directory(PathBuf),
    /// A raw ext4 image file on the control plane's host.
    Ext4Image(PathBuf),
    /// A `SquashFS` image file on the control plane's host.
    SquashfsImage(PathBuf),
    /// A name that the driver understands, such as a Docker tag.
    ContainerImage(String),
    /// A sandbox image of feature 12.
    Image(ImageRef),
}

/// How the sandbox treats writes to its root.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RootMode {
    /// Writes go to a memory layer.
    Overlay,
    /// Only `/tmp`, `/run` and the work directory are writable.
    ReadOnly,
    /// The root file system is the image itself, mounted read-write.
    ///
    /// Only an [`RootFs::Ext4Image`] can use this mode. The driver holds an
    /// exclusive lock on the image file, so one sandbox writes it at a time.
    Writable,
}

/// The network mode of a sandbox.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NetworkMode {
    /// No network.
    None,
    /// The host network.
    Host,
}

/// One host directory that appears at a guest path.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostMount {
    /// The path on the control plane's host.
    pub host_path: PathBuf,
    /// The absolute path in the guest.
    pub guest_path: String,
    /// Whether the guest may write to the directory.
    pub read_only: bool,
}

/// Where the guest kernel comes from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum KernelSource {
    /// The driver's default kernel.
    Default,
    /// A kernel image file on the control plane's host.
    Path(PathBuf),
    /// A pinned kernel manifest name of feature 03, such as
    /// `firecracker-kernel-x86_64`.
    Named(String),
}

/// A sandbox image reference of feature 12.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageRef {
    /// A tag in the local image store.
    Tag(String),
    /// A content key in the local image store.
    Key(String),
}

/// One host TCP listener that relays to a guest service.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublishedTcpPort {
    /// The host loopback address and port. Docker allocates a port when this is zero.
    pub host: SocketAddrV4,
    /// The guest service port on its network interface.
    pub guest_port: u16,
}

/// What the caller wants a sandbox to be.
///
/// The control plane does not change a spec after `create` takes it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxSpec {
    /// The driver to use, or `None` for the first usable driver in the
    /// configured order.
    pub driver: Option<crate::shared::ids::DriverId>,
    /// A Firecracker launch request, subject to the host policy.
    #[serde(default, skip_serializing_if = "FirecrackerLaunch::is_default")]
    pub firecracker_launch: FirecrackerLaunch,
    #[cfg(all(
        target_os = "linux",
        feature = "firecracker",
        feature = "cli",
        feature = "images"
    ))]
    #[serde(skip)]
    pub(crate) build_snapshot: Option<crate::native::firecracker::jailer::BuildSnapshot>,
    /// The parent sandbox of a nested child (feature 11).
    ///
    /// It is `Some` exactly when `driver` is `Some(Nested)`. Each path of the
    /// spec is a path in the parent container, because the inner control plane
    /// runs there.
    #[serde(default)]
    pub parent: Option<crate::shared::ids::SandboxId>,
    /// Whether this sandbox is a nested host: a container whose slave also
    /// serves the control plane (feature 11). Default `false`.
    #[serde(default)]
    pub nested_host: bool,
    /// The root file system. Required.
    pub rootfs: RootFs,
    /// How writes to the root are handled. Default [`RootMode::Overlay`].
    pub root_mode: RootMode,
    /// The number of virtual CPUs. Default 1. Must be at least 1.
    pub vcpus: u8,
    /// The memory in mebibytes. Default 512. Must be at least 64.
    pub memory_mib: u32,
    /// The network mode. Default [`NetworkMode::None`].
    pub network: NetworkMode,
    /// The host loopback ports to open for this Firecracker or Docker guest.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub published_tcp: Vec<PublishedTcpPort>,
    /// The DNS servers, used only with [`NetworkMode::Host`].
    pub dns: Vec<String>,
    /// The base environment of each command.
    pub env: Vec<(String, String)>,
    /// What runs the sandbox. Default [`SubstrateKind::Container`]. A `None`
    /// sandbox starts no driver and no slave.
    #[serde(default)]
    pub substrate: SubstrateKind,
    /// Free-form labels of this sandbox. A host or an application stores its
    /// own metadata here; the control plane copies them to the index entry.
    #[serde(default)]
    pub labels: BTreeMap<String, String>,
    /// The working directory that the slave creates. Default `/workspace`.
    ///
    /// An empty value means the default. A remote caller and an older record
    /// can carry an empty value; [`Self::effective_workdir`] gives the path
    /// that the control plane sends in `Prepare`.
    #[serde(default = "default_workdir")]
    pub workdir: String,
    /// Host directories that the guest sees.
    pub mounts: Vec<HostMount>,
    /// The kernel source, or `None` for the driver default.
    pub kernel: Option<KernelSource>,
    /// Every size and time limit.
    pub limits: SandboxLimits,
    /// The time after which the sandbox stops, whatever it does.
    ///
    /// `None` (the default) gives no lifetime limit, so an older client that
    /// sends no `ttl` gets today's behaviour. The control plane computes the
    /// deadline once at create and stores it, so a restart does not move it.
    #[serde(default, with = "duration_millis_option")]
    pub ttl: Option<Duration>,
}

pub(crate) const HOST_SLAVE_NAME_LABEL: &str = "ewe.host-slave-name";
pub(crate) const SANDBOX_NAME_LABEL: &str = "ewe.sandbox-name";

impl SandboxSpec {
    /// A request to launch a named process on the local Linux host.
    #[must_use]
    pub fn named_host(name: crate::shared::ids::SlaveName) -> Self {
        let mut spec = Self::new(RootFs::Directory("/".into()));
        spec.driver = Some(crate::shared::ids::DriverId::Host);
        spec.workdir = "/".to_string();
        spec.network = NetworkMode::Host;
        spec.dns.clear();
        spec.labels
            .insert(HOST_SLAVE_NAME_LABEL.to_string(), name.into());
        spec
    }

    /// Validated name for a host slave request or record.
    ///
    /// # Errors
    /// Rejects a missing or invalid name.
    pub fn host_slave_name(&self) -> SandboxResult<crate::shared::ids::SlaveName> {
        self.labels
            .get(HOST_SLAVE_NAME_LABEL)
            .ok_or_else(|| SandboxError::InvalidSpec {
                field: "name".to_string(),
                reason: "the host driver requires a name".to_string(),
            })?
            .parse()
            .map_err(Into::into)
    }

    /// Add the name that identifies this sandbox within its host.
    #[must_use]
    pub fn with_name(mut self, name: crate::shared::ids::SlaveName) -> Self {
        if self.driver == Some(crate::shared::ids::DriverId::Host) {
            self.labels
                .insert(HOST_SLAVE_NAME_LABEL.to_string(), name.to_string());
        }
        self.labels
            .insert(SANDBOX_NAME_LABEL.to_string(), name.into());
        self
    }

    /// Read the requested name, including names from older host records.
    ///
    /// # Errors
    /// Returns an error when a stored name is invalid.
    pub fn sandbox_name(&self) -> SandboxResult<Option<crate::shared::ids::SlaveName>> {
        let name = self.labels.get(SANDBOX_NAME_LABEL);
        let host = self.labels.get(HOST_SLAVE_NAME_LABEL);
        if let (Some(name), Some(host)) = (name, host) {
            if name != host {
                return Err(invalid(
                    "name",
                    "the sandbox and host slave names must match",
                ));
            }
        }
        name.or(host)
            .map(|name| name.parse())
            .transpose()
            .map_err(Into::into)
    }

    /// Selects the exact driver for this request.
    ///
    /// A missing target keeps the driver that the caller already selected.
    /// A request with no driver uses the control plane's configured order.
    ///
    /// # Errors
    /// Returns an invalid specification error for conflicting drivers or
    /// a parent that is missing or given for the wrong driver.
    pub fn select_creation_target(
        &mut self,
        target: Option<crate::shared::ids::DriverId>,
    ) -> SandboxResult<()> {
        if let (Some(target), Some(requested)) = (target, self.driver) {
            if target != requested {
                return Err(SandboxError::InvalidSpec {
                    field: "driver".to_string(),
                    reason: format!(
                        "target driver {target} conflicts with requested driver {requested}"
                    ),
                }
                .into());
            }
        }
        let driver = target.or(self.driver);
        self.validate_parent(driver)?;
        self.firecracker_launch.validate(driver)?;
        self.driver = driver;
        Ok(())
    }

    /// Selects a Firecracker launch mode for the current driver.
    ///
    /// # Errors
    /// Returns an invalid specification error if the driver does not support the mode.
    pub fn select_firecracker_launch(&mut self, launch: FirecrackerLaunch) -> SandboxResult<()> {
        launch.validate(self.driver)?;
        self.firecracker_launch = launch;
        Ok(())
    }

    fn validate_parent(&self, driver: Option<crate::shared::ids::DriverId>) -> SandboxResult<()> {
        let nested = driver == Some(crate::shared::ids::DriverId::Nested);
        if self.parent.is_some() != nested {
            return Err(invalid(
                "parent",
                "parent is set exactly when driver is `nested`",
            ));
        }
        Ok(())
    }

    /// A spec with `rootfs` and every other field at its default.
    #[must_use]
    pub fn new(rootfs: RootFs) -> Self {
        Self {
            driver: None,
            firecracker_launch: FirecrackerLaunch::HostDefault,
            #[cfg(all(
                target_os = "linux",
                feature = "firecracker",
                feature = "cli",
                feature = "images"
            ))]
            build_snapshot: None,
            parent: None,
            nested_host: false,
            rootfs,
            root_mode: RootMode::Overlay,
            vcpus: 1,
            memory_mib: 512,
            network: NetworkMode::None,
            published_tcp: Vec::new(),
            dns: vec!["1.1.1.1".to_string(), "8.8.8.8".to_string()],
            env: Vec::new(),
            substrate: SubstrateKind::Container,
            labels: BTreeMap::new(),
            workdir: default_workdir(),
            mounts: Vec::new(),
            kernel: None,
            limits: SandboxLimits::default(),
            ttl: None,
        }
    }

    /// The work directory that the control plane sends in `Prepare`.
    ///
    /// An empty `workdir` means the default, [`DEFAULT_WORKDIR`]. A remote
    /// caller and an older record can carry an empty value. The slave refuses
    /// an empty work directory, because it cannot start a program in it.
    #[must_use]
    pub fn effective_workdir(&self) -> &str {
        if self.workdir.is_empty() {
            DEFAULT_WORKDIR
        } else {
            &self.workdir
        }
    }

    /// Checks the spec against the capabilities of one host.
    ///
    /// The rules run in the order of the feature design, and the function
    /// returns at the first failure.
    ///
    /// # Errors
    /// [`SandboxError::InvalidSpec`] for a wrong field,
    /// [`SandboxError::UnsupportedRootFs`], [`SandboxError::UnsupportedNetwork`]
    /// or [`SandboxError::UnsupportedMount`] when the host cannot do what the
    /// spec asks.
    pub fn validate(&self, caps: &Capabilities) -> SandboxResult<()> {
        if self.vcpus < 1 {
            return Err(invalid("vcpus", "vcpus must be at least 1"));
        }
        if self.memory_mib < 64 {
            return Err(invalid("memory_mib", "memory_mib must be at least 64"));
        }

        self.validate_parent(self.driver)?;
        self.firecracker_launch.validate(self.driver)?;

        // An empty workdir means the default (issue #1031); a value that the
        // caller gives must be absolute and must not leave the root.
        if !self.workdir.is_empty() && !absolute_without_parent(Path::new(&self.workdir)) {
            return Err(invalid(
                "workdir",
                &format!(
                    "workdir must be absolute and must not contain `..` (got {:?})",
                    self.workdir
                ),
            ));
        }
        for mount in &self.mounts {
            if !absolute_without_parent(Path::new(&mount.guest_path)) {
                return Err(invalid(
                    "mounts",
                    &format!(
                        "every guest_path must be absolute and must not contain `..` (got {:?})",
                        mount.guest_path
                    ),
                ));
            }
        }

        for (key, _) in &self.env {
            if key.is_empty() || key.contains('=') || key.as_bytes().contains(&0) {
                return Err(invalid(
                    "env",
                    "an environment key must not be empty and must not contain `=` or a zero byte",
                ));
            }
        }

        if self
            .dns
            .iter()
            .any(|dns| dns.parse::<std::net::IpAddr>().is_err())
        {
            return Err(invalid("dns", "every dns entry must be an IP address"));
        }

        if !self.rootfs_supported(caps) {
            return Err(SandboxError::UnsupportedRootFs.into());
        }

        if self.root_mode == RootMode::Writable && !matches!(self.rootfs, RootFs::Ext4Image(_)) {
            return Err(invalid(
                "root_mode",
                "the writable root mode needs an ext4 image root",
            ));
        }

        if !caps.root_modes.contains(&self.root_mode) {
            return Err(invalid(
                "root_mode",
                "the host does not support this root_mode",
            ));
        }

        let network_supported = match self.network {
            NetworkMode::None => caps.network_none,
            NetworkMode::Host => caps.network_host,
        };
        if !network_supported {
            return Err(SandboxError::UnsupportedNetwork.into());
        }

        self.validate_published_ports()?;

        if !self.mounts.is_empty() && !caps.host_mounts {
            return Err(SandboxError::UnsupportedMount.into());
        }

        if !self.limits.all_positive() {
            return Err(invalid("limits", "every limit must be more than zero"));
        }
        if self.limits.chunk_bytes > self.limits.max_message_bytes / 2 {
            return Err(invalid(
                "limits",
                "chunk_bytes must be at most half of max_message_bytes",
            ));
        }

        Ok(())
    }

    /// Checks which addresses this sandbox can publish on the host.
    fn validate_published_ports(&self) -> SandboxResult<()> {
        use crate::shared::ids::DriverId;
        if self.published_tcp.is_empty() {
            return Ok(());
        }
        let docker = self.driver == Some(DriverId::Docker);
        if self.network != NetworkMode::Host
            || !(docker || self.driver == Some(DriverId::Firecracker))
        {
            return Err(invalid(
                "published_tcp",
                "publishing a port requires Firecracker or Docker with host networking",
            ));
        }
        let mut addresses = BTreeSet::new();
        let mut ports = BTreeSet::new();
        for port in &self.published_tcp {
            let valid = if docker {
                port.host.ip() == &std::net::Ipv4Addr::LOCALHOST
                    && port.host.port() == 0
                    && ports.insert(port.guest_port)
            } else {
                port.host.ip().is_loopback() && port.host.port() != 0 && addresses.insert(port.host)
            };
            if !valid || port.guest_port == 0 {
                return Err(invalid(
                    "published_tcp",
                    "use distinct nonzero guest ports with Docker-assigned loopback ports or fixed Firecracker loopback ports",
                ));
            }
        }
        Ok(())
    }

    /// Whether the capabilities of the host allow this root file system kind.
    fn rootfs_supported(&self, caps: &Capabilities) -> bool {
        match &self.rootfs {
            RootFs::Directory(_) => caps.rootfs_directory,
            RootFs::Ext4Image(_) => caps.rootfs_ext4,
            RootFs::SquashfsImage(_) => caps.rootfs_squashfs,
            RootFs::ContainerImage(_) => caps.rootfs_container_image,
            // The control plane turns an `Image` into `Ext4Image` before it
            // calls `validate`. A spec that still holds one is not supported.
            RootFs::HostDefault | RootFs::Image(_) => false,
        }
    }
}

/// A path is absolute and has no `..` part.
///
/// `Path::is_absolute()` is false for `/workspace` on `wasm32-unknown-unknown`: the wasm
/// std path code needs a prefix, and wasm has none. `has_root()` is true for a leading
/// `/` on every target, so a Worker validates a guest path the same way a native host does.
fn absolute_without_parent(path: &Path) -> bool {
    path.has_root()
        && !path
            .components()
            .any(|component| component == Component::ParentDir)
}

/// Resolves one guest path against the work directory of its sandbox.
///
/// An absolute path is returned unchanged. A relative path joins `workdir` and
/// is normalised: `.` parts disappear, and a `..` part removes the part before
/// it. The result is `None` when the path is empty, when `workdir` is not
/// absolute, or when the path leaves the work directory (issue #1154). The
/// caller then applies [`absolute_without_parent`] to the result.
///
/// A guest path uses `/` on every host, so this function splits strings and
/// never uses [`std::path::Path`]: a host path separator would break the
/// result.
#[must_use]
pub fn resolve_guest_path(workdir: &str, path: &str) -> Option<String> {
    if path.is_empty() {
        return None;
    }
    // An absolute guest path is returned unchanged.
    if path.starts_with('/') {
        return Some(path.to_string());
    }
    // The work directory must be absolute.
    if !workdir.starts_with('/') {
        return None;
    }
    // The parts of the work directory.
    let base: Vec<&str> = workdir.split('/').filter(|part| !part.is_empty()).collect();
    let mut parts = base.clone();
    for part in path.split('/') {
        match part {
            // A `.` part and an empty part from a double slash change nothing.
            "" | "." => {}
            ".." => {
                // A `..` at the work directory leaves it.
                if parts == base {
                    return None;
                }
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    // The work directory itself is a directory, not a file.
    if parts == base {
        return None;
    }
    Some(format!("/{}", parts.join("/")))
}

/// The error for a wrong spec field.
fn invalid(field: &str, reason: &str) -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::InvalidSpec {
        field: field.to_string(),
        reason: reason.to_string(),
    }
    .into()
}

/// What the control plane sends in `Prepare`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RootSetup {
    /// Where the root comes from.
    pub source: RootSource,
    /// How writes to the root are handled.
    pub mode: RootMode,
}

/// The source of a prepared root.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RootSource {
    /// A block device with a file system.
    BlockDevice {
        /// The device path in the guest.
        device: String,
        /// The file system type.
        fstype: FsType,
    },
    /// A virtiofs share.
    VirtioFs {
        /// The share tag.
        tag: String,
    },
    /// The slave's own root, used as it is.
    Plain,
}

/// A file system type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FsType {
    /// The ext4 file system.
    Ext4,
    /// The `SquashFS` file system.
    Squashfs,
}

/// One guest mount that the control plane sends in `Prepare`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuestMount {
    /// The share tag.
    pub tag: String,
    /// The absolute path in the guest.
    pub guest_path: String,
    /// Whether the guest may write to the share.
    pub read_only: bool,
}

pub use foundation_sandbox_release::GuestArch;
