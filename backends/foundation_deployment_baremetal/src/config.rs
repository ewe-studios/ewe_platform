//! Configuration types and builders for bare-metal Linux host provisioning.
//!
//! Every limit and default sits on its configuration struct with builder methods.

use std::fmt;
use std::net::IpAddr;
use std::path::PathBuf;

use foundation_sshkit::Host;
use serde::{Deserialize, Serialize};

use crate::error::{BaremetalError, BaremetalResult};

/// Connection settings for a target bare-metal Linux host.
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BaremetalTarget {
    /// Target hostname or Internet Protocol (IP) address.
    pub host: String,
    /// Secure Shell (SSH) Transmission Control Protocol (TCP) port.
    /// Defaults to `22` (OpenSSH default).
    pub port: u16,
    /// Remote login user name.
    /// Defaults to `"root"`.
    pub user: String,
    /// Private SSH identity file paths used for authentication.
    pub key_paths: Vec<PathBuf>,
    /// Optional initial password used only before key-based login is active.
    #[serde(default, skip_serializing)]
    pub password: Option<String>,
    /// Public SSH keys to install in the remote `authorized_keys` file.
    pub authorized_public_keys: Vec<String>,
    /// Prefix privileged commands with `sudo -n` when enabled.
    /// Defaults to `None`, which enables `sudo -n` when `user != "root"`.
    pub use_sudo: Option<bool>,
    /// Maximum number of standard error bytes kept in command error messages.
    /// Defaults to `4096` bytes.
    pub max_error_stderr_bytes: usize,
}

impl fmt::Debug for BaremetalTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BaremetalTarget")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("user", &self.user)
            .field("key_paths", &self.key_paths)
            .field("password", &self.password.as_ref().map(|_| "[REDACTED]"))
            .field("authorized_public_keys", &self.authorized_public_keys)
            .field("use_sudo", &self.use_sudo)
            .field("max_error_stderr_bytes", &self.max_error_stderr_bytes)
            .finish()
    }
}

impl BaremetalTarget {
    /// Create a target for `host` with OpenSSH defaults (`root`, port `22`).
    #[must_use]
    pub fn new(host: impl Into<String>) -> Self {
        Self {
            host: host.into(),
            port: 22,
            user: "root".to_owned(),
            key_paths: Vec::new(),
            password: None,
            authorized_public_keys: Vec::new(),
            use_sudo: None,
            max_error_stderr_bytes: 4096,
        }
    }

    /// Set the SSH TCP port.
    #[must_use]
    pub fn with_port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }

    /// Set the remote SSH login user name.
    #[must_use]
    pub fn with_user(mut self, user: impl Into<String>) -> Self {
        self.user = user.into();
        self
    }

    /// Add a private SSH key path.
    #[must_use]
    pub fn with_key_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.key_paths.push(path.into());
        self
    }

    /// Set an initial bootstrap password.
    #[must_use]
    pub fn with_password(mut self, password: impl Into<String>) -> Self {
        self.password = Some(password.into());
        self
    }

    /// Add an SSH public key to install into `authorized_keys`.
    #[must_use]
    pub fn with_authorized_public_key(mut self, key: impl Into<String>) -> Self {
        self.authorized_public_keys.push(key.into());
        self
    }

    /// Explicitly enable or disable `sudo -n` for privileged remote commands.
    #[must_use]
    pub fn with_use_sudo(mut self, use_sudo: bool) -> Self {
        self.use_sudo = Some(use_sudo);
        self
    }

    /// Return `true` when privileged remote commands must run through `sudo -n`.
    ///
    /// Uses the explicit `use_sudo` override when set. Otherwise enables
    /// `sudo -n` automatically whenever `user != "root"`.
    #[must_use]
    pub fn should_use_sudo(&self) -> bool {
        self.use_sudo
            .unwrap_or_else(|| self.user.trim() != "root")
    }

    /// Set the maximum standard error bytes kept in error messages.
    #[must_use]
    pub fn with_max_error_stderr_bytes(mut self, bytes: usize) -> Self {
        self.max_error_stderr_bytes = bytes;
        self
    }

    /// Validate all target connection fields.
    ///
    /// # Errors
    /// Returns [`BaremetalError::InvalidConfig`] when a required field is empty or zero.
    pub fn validate(&self) -> BaremetalResult<()> {
        if self.host.trim().is_empty() {
            return Err(BaremetalError::InvalidConfig {
                reason: "target host must not be empty".to_owned(),
            });
        }
        if self.user.trim().is_empty() {
            return Err(BaremetalError::InvalidConfig {
                reason: "target user must not be empty".to_owned(),
            });
        }
        if self.port == 0 {
            return Err(BaremetalError::InvalidConfig {
                reason: "target SSH port must be non-zero".to_owned(),
            });
        }
        if self.max_error_stderr_bytes == 0 {
            return Err(BaremetalError::InvalidConfig {
                reason: "max_error_stderr_bytes must be non-zero".to_owned(),
            });
        }
        for key in &self.authorized_public_keys {
            let trimmed = key.trim();
            if trimmed.is_empty() || trimmed.contains('\n') || trimmed.contains('\r') {
                return Err(BaremetalError::InvalidConfig {
                    reason: "authorized public key must be a single non-empty line".to_owned(),
                });
            }
        }
        Ok(())
    }

    /// Build a `foundation_sshkit::Host` including any configured bootstrap password.
    #[must_use]
    pub fn to_ssh_host(&self) -> Host {
        let mut host = Host {
            hostname: self.host.clone(),
            port: self.port,
            user: self.user.clone(),
            password: self.password.clone(),
            key_paths: self.key_paths.clone(),
            proxy: None,
            properties: serde_json::Value::Object(serde_json::Map::default()),
        };
        if host.port == 0 {
            host.port = 22;
        }
        host
    }

    /// Build a `foundation_sshkit::Host` that omits any password for key-only verification.
    #[must_use]
    pub fn to_key_only_ssh_host(&self) -> Host {
        let mut host = self.to_ssh_host();
        host.password = None;
        host
    }
}

/// Allowed root login policy for OpenSSH daemon (`sshd`).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum RootLoginPolicy {
    /// Permit root login only with public-key authentication (`prohibit-password`).
    #[default]
    ProhibitPassword,
    /// Disable root login completely (`no`).
    No,
    /// Allow root login with any enabled authentication method (`yes`).
    Yes,
}

impl RootLoginPolicy {
    /// Return the OpenSSH `PermitRootLogin` directive value.
    #[must_use]
    pub const fn as_sshd_value(self) -> &'static str {
        match self {
            Self::ProhibitPassword => "prohibit-password",
            Self::No => "no",
            Self::Yes => "yes",
        }
    }
}

/// OpenSSH daemon hardening settings rendered to a managed drop-in file.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SshHardeningConfig {
    /// Listening TCP port for `sshd`.
    /// Defaults to `22` (OpenSSH default).
    pub port: u16,
    /// Root login policy.
    /// Defaults to [`RootLoginPolicy::ProhibitPassword`].
    pub permit_root_login: RootLoginPolicy,
    /// Enable password authentication when `true`.
    /// Defaults to `false`.
    pub password_authentication: bool,
    /// Enable keyboard-interactive authentication when `true`.
    /// Defaults to `false`.
    pub kbd_interactive_authentication: bool,
    /// Enable public-key authentication when `true`.
    /// Defaults to `true`.
    pub pubkey_authentication: bool,
    /// Maximum authentication attempts per connection.
    /// Defaults to `3` (Mozilla OpenSSH guidelines).
    pub max_auth_tries: u8,
    /// Managed drop-in configuration path on the remote host.
    /// Defaults to `"/etc/ssh/sshd_config.d/00-ewe-hardening.conf"` so it
    /// precedes Ubuntu cloud-init drop-ins under OpenSSH first-match-wins rules.
    pub drop_in_path: String,
    /// Managed systemd `ssh.socket` override path on hosts using socket activation.
    /// Defaults to `"/etc/systemd/system/ssh.socket.d/override.conf"`.
    pub ssh_socket_override_path: String,
}

impl Default for SshHardeningConfig {
    fn default() -> Self {
        Self {
            port: 22,
            permit_root_login: RootLoginPolicy::ProhibitPassword,
            password_authentication: false,
            kbd_interactive_authentication: false,
            pubkey_authentication: true,
            max_auth_tries: 3,
            drop_in_path: "/etc/ssh/sshd_config.d/00-ewe-hardening.conf".to_owned(),
            ssh_socket_override_path: "/etc/systemd/system/ssh.socket.d/override.conf".to_owned(),
        }
    }
}

impl SshHardeningConfig {
    /// Set the `sshd` listening port.
    #[must_use]
    pub fn with_port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }

    /// Set the `PermitRootLogin` policy.
    #[must_use]
    pub fn with_permit_root_login(mut self, policy: RootLoginPolicy) -> Self {
        self.permit_root_login = policy;
        self
    }

    /// Set `MaxAuthTries`.
    #[must_use]
    pub fn with_max_auth_tries(mut self, tries: u8) -> Self {
        self.max_auth_tries = tries;
        self
    }

    /// Set the managed drop-in file path.
    #[must_use]
    pub fn with_drop_in_path(mut self, path: impl Into<String>) -> Self {
        self.drop_in_path = path.into();
        self
    }

    /// Set the managed systemd `ssh.socket` override file path.
    #[must_use]
    pub fn with_ssh_socket_override_path(mut self, path: impl Into<String>) -> Self {
        self.ssh_socket_override_path = path.into();
        self
    }

    /// Validate all OpenSSH hardening settings.
    ///
    /// # Errors
    /// Returns [`BaremetalError::InvalidConfig`] when any setting is unsafe or invalid.
    pub fn validate(&self) -> BaremetalResult<()> {
        if self.port == 0 {
            return Err(BaremetalError::InvalidConfig {
                reason: "sshd port must be non-zero".to_owned(),
            });
        }
        if self.max_auth_tries == 0 {
            return Err(BaremetalError::InvalidConfig {
                reason: "max_auth_tries must be non-zero".to_owned(),
            });
        }
        if !self.pubkey_authentication && !self.password_authentication {
            return Err(BaremetalError::InvalidConfig {
                reason: "at least one SSH authentication method must remain enabled".to_owned(),
            });
        }
        if self.drop_in_path.trim().is_empty() || !self.drop_in_path.starts_with('/') {
            return Err(BaremetalError::InvalidConfig {
                reason: "drop_in_path must be an absolute path".to_owned(),
            });
        }
        if self.ssh_socket_override_path.trim().is_empty()
            || !self.ssh_socket_override_path.starts_with('/')
        {
            return Err(BaremetalError::InvalidConfig {
                reason: "ssh_socket_override_path must be an absolute path".to_owned(),
            });
        }
        Ok(())
    }
}

/// Supported Linux host firewall backends.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum FirewallBackend {
    /// Uncomplicated Firewall (UFW).
    #[default]
    Ufw,
    /// Linux netfilter tables (`nftables`).
    Nftables,
}

impl FirewallBackend {
    /// Return a lowercase backend name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ufw => "ufw",
            Self::Nftables => "nftables",
        }
    }
}

/// Transport-layer protocol for a firewall allow rule.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TransportProtocol {
    /// Transmission Control Protocol (TCP).
    Tcp,
    /// User Datagram Protocol (UDP).
    Udp,
}

impl TransportProtocol {
    /// Return the lowercase protocol token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Tcp => "tcp",
            Self::Udp => "udp",
        }
    }
}

/// Default packet policy for a firewall direction.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FirewallDefault {
    /// Drop or deny unmatched traffic.
    Deny,
    /// Accept or allow unmatched traffic.
    Allow,
}

impl FirewallDefault {
    /// Return the UFW policy keyword.
    #[must_use]
    pub const fn as_ufw_policy(self) -> &'static str {
        match self {
            Self::Deny => "deny",
            Self::Allow => "allow",
        }
    }

    /// Return the nftables chain policy keyword.
    #[must_use]
    pub const fn as_nft_policy(self) -> &'static str {
        match self {
            Self::Deny => "drop",
            Self::Allow => "accept",
        }
    }
}

/// Inbound firewall allow rule for a single port and protocol.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FirewallRule {
    /// Destination port number.
    pub port: u16,
    /// Transport protocol (`tcp` or `udp`).
    pub protocol: TransportProtocol,
    /// Optional Classless Inter-Domain Routing (CIDR) source restriction.
    pub source_cidr: Option<String>,
    /// Optional human-readable rule comment.
    pub comment: Option<String>,
}

impl FirewallRule {
    /// Create a TCP allow rule for `port`.
    #[must_use]
    pub fn tcp(port: u16) -> Self {
        Self {
            port,
            protocol: TransportProtocol::Tcp,
            source_cidr: None,
            comment: None,
        }
    }

    /// Create a UDP allow rule for `port`.
    #[must_use]
    pub fn udp(port: u16) -> Self {
        Self {
            port,
            protocol: TransportProtocol::Udp,
            source_cidr: None,
            comment: None,
        }
    }

    /// Restrict this rule to a source CIDR range.
    #[must_use]
    pub fn with_source_cidr(mut self, cidr: impl Into<String>) -> Self {
        self.source_cidr = Some(cidr.into());
        self
    }

    /// Attach a comment to this rule.
    #[must_use]
    pub fn with_comment(mut self, comment: impl Into<String>) -> Self {
        self.comment = Some(comment.into());
        self
    }
}

/// Host firewall configuration with anti-lockout defaults.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FirewallConfig {
    /// Firewall backend (`ufw` or `nftables`).
    /// Defaults to [`FirewallBackend::Ufw`].
    pub backend: FirewallBackend,
    /// SSH TCP port that must be allowed before enabling the firewall.
    /// Defaults to `22`.
    pub ssh_port: u16,
    /// Optional CIDR list restricting SSH access.
    /// Empty allows SSH from any source address.
    pub allowed_ssh_cidrs: Vec<String>,
    /// Additional inbound port rules (for example, `WireGuard` UDP).
    pub allowed_ports: Vec<FirewallRule>,
    /// Default incoming policy.
    /// Defaults to [`FirewallDefault::Deny`].
    pub default_incoming: FirewallDefault,
    /// Default outgoing policy.
    /// Defaults to [`FirewallDefault::Allow`].
    pub default_outgoing: FirewallDefault,
    /// Default forwarding policy for `nftables` `chain forward`.
    /// Defaults to [`FirewallDefault::Allow`] so Docker containers and microVM
    /// bridges or TAP devices can forward traffic.
    #[serde(default = "default_forward_policy")]
    pub forward_policy: FirewallDefault,
    /// Managed nftables ruleset file path.
    /// Defaults to `"/etc/nftables.conf"`.
    pub nftables_config_path: String,
}

const fn default_forward_policy() -> FirewallDefault {
    FirewallDefault::Allow
}

impl Default for FirewallConfig {
    fn default() -> Self {
        Self {
            backend: FirewallBackend::Ufw,
            ssh_port: 22,
            allowed_ssh_cidrs: Vec::new(),
            allowed_ports: Vec::new(),
            default_incoming: FirewallDefault::Deny,
            default_outgoing: FirewallDefault::Allow,
            forward_policy: FirewallDefault::Allow,
            nftables_config_path: "/etc/nftables.conf".to_owned(),
        }
    }
}

impl FirewallConfig {
    /// Select the firewall backend.
    #[must_use]
    pub fn with_backend(mut self, backend: FirewallBackend) -> Self {
        self.backend = backend;
        self
    }

    /// Set the SSH port to allow before enabling the firewall.
    #[must_use]
    pub fn with_ssh_port(mut self, port: u16) -> Self {
        self.ssh_port = port;
        self
    }

    /// Restrict SSH access to an additional source CIDR range.
    #[must_use]
    pub fn with_allowed_ssh_cidr(mut self, cidr: impl Into<String>) -> Self {
        self.allowed_ssh_cidrs.push(cidr.into());
        self
    }

    /// Add an additional inbound allow rule.
    #[must_use]
    pub fn with_allowed_port(mut self, rule: FirewallRule) -> Self {
        self.allowed_ports.push(rule);
        self
    }

    /// Set the managed nftables configuration path.
    #[must_use]
    pub fn with_nftables_config_path(mut self, path: impl Into<String>) -> Self {
        self.nftables_config_path = path.into();
        self
    }

    /// Set the default forwarding policy for `nftables` `chain forward`.
    #[must_use]
    pub fn with_forward_policy(mut self, policy: FirewallDefault) -> Self {
        self.forward_policy = policy;
        self
    }

    /// Validate all firewall settings.
    ///
    /// # Errors
    /// Returns [`BaremetalError::InvalidConfig`] when a port, CIDR, or path is invalid.
    pub fn validate(&self) -> BaremetalResult<()> {
        if self.ssh_port == 0 {
            return Err(BaremetalError::InvalidConfig {
                reason: "firewall ssh_port must be non-zero".to_owned(),
            });
        }
        for cidr in &self.allowed_ssh_cidrs {
            validate_cidr_token(cidr)?;
        }
        for rule in &self.allowed_ports {
            if rule.port == 0 {
                return Err(BaremetalError::InvalidConfig {
                    reason: "firewall rule port must be non-zero".to_owned(),
                });
            }
            if let Some(cidr) = &rule.source_cidr {
                validate_cidr_token(cidr)?;
            }
        }
        if self.nftables_config_path.trim().is_empty()
            || !self.nftables_config_path.starts_with('/')
        {
            return Err(BaremetalError::InvalidConfig {
                reason: "nftables_config_path must be an absolute path".to_owned(),
            });
        }
        Ok(())
    }
}

/// Prerequisite package, device, and runtime setup configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct HostPrereqsConfig {
    /// Install the Kernel-based Virtual Machine (KVM) udev rule when `true`.
    /// Defaults to `true`.
    pub configure_kvm_udev: bool,
    /// Persist system control (`sysctl`) settings for unprivileged user namespaces when `true`.
    /// Defaults to `true`.
    #[serde(default = "default_true")]
    pub allow_unprivileged_userns: bool,
    /// Path to the managed KVM udev rules file.
    /// Defaults to `"/etc/udev/rules.d/99-kvm4all.rules"`.
    pub kvm_udev_rule_path: String,
    /// Octal permission mode written to the managed KVM udev rule.
    /// Defaults to `"0660"` with `GROUP="kvm"`.
    #[serde(default = "default_kvm_udev_mode")]
    pub kvm_udev_mode: String,
    /// Verify that `/dev/kvm` exists when `true`.
    /// Defaults to `true`.
    pub require_kvm: bool,
    /// Verify that `/dev/net/tun` exists when `true`.
    /// Defaults to `true`.
    pub require_tun: bool,
    /// Debian `apt-get` packages to install.
    /// Defaults to `["ca-certificates", "curl", "gnupg"]`.
    pub apt_packages: Vec<String>,
    /// Install and enable Docker Engine when `true`.
    /// Defaults to `true`.
    pub install_docker: bool,
    /// Install and enable `unattended-upgrades` when `true`.
    /// Defaults to `true`.
    pub enable_unattended_upgrades: bool,
    /// Install native C/Rust build toolchain packages when `true`.
    /// Defaults to `true`.
    #[serde(default = "default_install_build_toolchain")]
    pub install_build_toolchain: bool,
    /// Debian `apt-get` packages installed when `install_build_toolchain` is `true`.
    #[serde(default = "default_build_toolchain_packages")]
    pub build_toolchain_packages: Vec<String>,
    /// Optional POSIX user name for whom to install `rustup` (minimal profile).
    /// Defaults to `None`.
    #[serde(default)]
    pub install_rustup_for_user: Option<String>,
}

/// Default native build and CI baseline packages matching GitHub `ubuntu-latest`.
pub const DEFAULT_BUILD_TOOLCHAIN_PACKAGES: &[&str] = &[
    "build-essential",
    "clang",
    "lld",
    "libclang-dev",
    "cmake",
    "ninja-build",
    "pkg-config",
    "musl-tools",
    "protobuf-compiler",
    "libssl-dev",
    "git",
    "git-lfs",
    "python3",
    "python3-venv",
    "unzip",
    "zip",
    "zstd",
    "xz-utils",
    "rsync",
    "iproute2",
    "iptables",
    "sccache",
];

const fn default_true() -> bool {
    true
}

const fn default_install_build_toolchain() -> bool {
    true
}

fn default_kvm_udev_mode() -> String {
    "0660".to_owned()
}

fn default_build_toolchain_packages() -> Vec<String> {
    DEFAULT_BUILD_TOOLCHAIN_PACKAGES
        .iter()
        .map(|pkg| (*pkg).to_owned())
        .collect()
}

impl Default for HostPrereqsConfig {
    fn default() -> Self {
        Self {
            configure_kvm_udev: true,
            allow_unprivileged_userns: true,
            kvm_udev_rule_path: "/etc/udev/rules.d/99-kvm4all.rules".to_owned(),
            kvm_udev_mode: default_kvm_udev_mode(),
            require_kvm: true,
            require_tun: true,
            apt_packages: vec![
                "ca-certificates".to_owned(),
                "curl".to_owned(),
                "gnupg".to_owned(),
            ],
            install_docker: true,
            enable_unattended_upgrades: true,
            install_build_toolchain: true,
            build_toolchain_packages: default_build_toolchain_packages(),
            install_rustup_for_user: None,
        }
    }
}

impl HostPrereqsConfig {
    /// Enable or disable KVM udev rule setup.
    #[must_use]
    pub fn with_configure_kvm_udev(mut self, enabled: bool) -> Self {
        self.configure_kvm_udev = enabled;
        self
    }

    /// Enable or disable persistent unprivileged user namespace `sysctl` setup.
    #[must_use]
    pub fn with_allow_unprivileged_userns(mut self, enabled: bool) -> Self {
        self.allow_unprivileged_userns = enabled;
        self
    }

    /// Set the managed KVM udev rule file path.
    #[must_use]
    pub fn with_kvm_udev_rule_path(mut self, path: impl Into<String>) -> Self {
        self.kvm_udev_rule_path = path.into();
        self
    }

    /// Set the octal permission mode for the managed KVM udev rule (for example, `"0660"` or `"0666"`).
    #[must_use]
    pub fn with_kvm_udev_mode(mut self, mode: impl Into<String>) -> Self {
        self.kvm_udev_mode = mode.into();
        self
    }

    /// Require `/dev/kvm` verification.
    #[must_use]
    pub fn with_require_kvm(mut self, required: bool) -> Self {
        self.require_kvm = required;
        self
    }

    /// Require `/dev/net/tun` verification.
    #[must_use]
    pub fn with_require_tun(mut self, required: bool) -> Self {
        self.require_tun = required;
        self
    }

    /// Replace the configured `apt-get` package list.
    #[must_use]
    pub fn with_apt_packages(mut self, packages: Vec<String>) -> Self {
        self.apt_packages = packages;
        self
    }

    /// Enable or disable Docker Engine installation.
    #[must_use]
    pub fn with_install_docker(mut self, enabled: bool) -> Self {
        self.install_docker = enabled;
        self
    }

    /// Enable or disable `unattended-upgrades` setup.
    #[must_use]
    pub fn with_enable_unattended_upgrades(mut self, enabled: bool) -> Self {
        self.enable_unattended_upgrades = enabled;
        self
    }

    /// Enable or disable installation of native build toolchain packages.
    #[must_use]
    pub fn with_install_build_toolchain(mut self, enabled: bool) -> Self {
        self.install_build_toolchain = enabled;
        self
    }

    /// Replace the configured native build toolchain `apt-get` package list.
    #[must_use]
    pub fn with_build_toolchain_packages(mut self, packages: Vec<String>) -> Self {
        self.build_toolchain_packages = packages;
        self
    }

    /// Configure an optional POSIX user name to install `rustup` (minimal profile) for.
    #[must_use]
    pub fn with_install_rustup_for_user(mut self, user: impl Into<String>) -> Self {
        self.install_rustup_for_user = Some(user.into());
        self
    }

    /// Validate prerequisite paths, package names, and user names.
    ///
    /// # Errors
    /// Returns [`BaremetalError::InvalidConfig`] when a path, package name, or user name is invalid.
    pub fn validate(&self) -> BaremetalResult<()> {
        if self.configure_kvm_udev {
            if self.kvm_udev_rule_path.trim().is_empty()
                || !self.kvm_udev_rule_path.starts_with('/')
            {
                return Err(BaremetalError::InvalidConfig {
                    reason: "kvm_udev_rule_path must be an absolute path".to_owned(),
                });
            }
            let mode = self.kvm_udev_mode.trim();
            if !(3..=4).contains(&mode.len())
                || !mode.bytes().all(|b| (b'0'..=b'7').contains(&b))
            {
                return Err(BaremetalError::InvalidConfig {
                    reason: format!("invalid kvm_udev_mode: {}", self.kvm_udev_mode),
                });
            }
        }
        for pkg in &self.apt_packages {
            validate_apt_package_name(pkg)?;
        }
        for pkg in &self.build_toolchain_packages {
            validate_apt_package_name(pkg)?;
        }
        if let Some(user) = &self.install_rustup_for_user {
            validate_posix_username(user)?;
        }
        Ok(())
    }
}

/// Complete bare-metal host provisioning configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BaremetalProvisionConfig {
    /// Target host SSH connection settings.
    pub target: BaremetalTarget,
    /// OpenSSH daemon hardening settings.
    pub ssh_hardening: SshHardeningConfig,
    /// Host firewall settings.
    pub firewall: FirewallConfig,
    /// Host package, device, and runtime prerequisite settings.
    pub prereqs: HostPrereqsConfig,
    /// Require an active firewall during the final verification step.
    /// Defaults to `true`.
    pub require_firewall_active: bool,
}

impl BaremetalProvisionConfig {
    /// Create a full provisioning configuration for `target` with safe defaults.
    #[must_use]
    pub fn new(target: BaremetalTarget) -> Self {
        let port = target.port;
        Self {
            target,
            ssh_hardening: SshHardeningConfig::default().with_port(port),
            firewall: FirewallConfig::default().with_ssh_port(port),
            prereqs: HostPrereqsConfig::default(),
            require_firewall_active: true,
        }
    }

    /// Set the OpenSSH hardening configuration.
    #[must_use]
    pub fn with_ssh_hardening(mut self, config: SshHardeningConfig) -> Self {
        self.ssh_hardening = config;
        self
    }

    /// Set the firewall configuration.
    #[must_use]
    pub fn with_firewall(mut self, config: FirewallConfig) -> Self {
        self.firewall = config;
        self
    }

    /// Set the host prerequisites configuration.
    #[must_use]
    pub fn with_prereqs(mut self, config: HostPrereqsConfig) -> Self {
        self.prereqs = config;
        self
    }

    /// Validate all nested provisioning configurations.
    ///
    /// # Errors
    /// Returns [`BaremetalError::InvalidConfig`] when any sub-configuration is invalid
    /// or when the firewall SSH port does not match the hardened SSH port.
    pub fn validate(&self) -> BaremetalResult<()> {
        self.target.validate()?;
        self.ssh_hardening.validate()?;
        self.firewall.validate()?;
        self.prereqs.validate()?;
        if self.firewall.ssh_port != self.ssh_hardening.port {
            return Err(BaremetalError::InvalidConfig {
                reason: format!(
                    "firewall ssh_port ({}) must match ssh_hardening port ({})",
                    self.firewall.ssh_port, self.ssh_hardening.port
                ),
            });
        }
        Ok(())
    }
}

fn validate_apt_package_name(pkg: &str) -> BaremetalResult<()> {
    if pkg.is_empty()
        || pkg.starts_with('-')
        || !pkg
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'+' | b'_'))
    {
        return Err(BaremetalError::InvalidConfig {
            reason: format!("invalid apt package name: {pkg}"),
        });
    }
    Ok(())
}

fn validate_posix_username(user: &str) -> BaremetalResult<()> {
    let bytes = user.as_bytes();
    if bytes.is_empty()
        || bytes.len() > 32
        || !(bytes[0].is_ascii_alphabetic() || bytes[0] == b'_')
        || !bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    {
        return Err(BaremetalError::InvalidConfig {
            reason: format!("invalid POSIX user name: {user}"),
        });
    }
    Ok(())
}

fn validate_cidr_token(cidr: &str) -> BaremetalResult<()> {
    let trimmed = cidr.trim();
    if trimmed.is_empty() {
        return Err(BaremetalError::InvalidConfig {
            reason: format!("invalid CIDR address: {cidr}"),
        });
    }
    let (addr_str, prefix_opt) = match trimmed.split_once('/') {
        Some((addr, prefix)) => (addr, Some(prefix)),
        None => (trimmed, None),
    };
    let addr: IpAddr = addr_str.parse().map_err(|_| BaremetalError::InvalidConfig {
        reason: format!("invalid CIDR address: {cidr}"),
    })?;
    if let Some(prefix_str) = prefix_opt {
        let prefix: u8 = prefix_str
            .parse()
            .map_err(|_| BaremetalError::InvalidConfig {
                reason: format!("invalid CIDR prefix length in: {cidr}"),
            })?;
        let max_prefix = match addr {
            IpAddr::V4(_) => 32,
            IpAddr::V6(_) => 128,
        };
        if prefix > max_prefix {
            return Err(BaremetalError::InvalidConfig {
                reason: format!("CIDR prefix length exceeds {max_prefix} in: {cidr}"),
            });
        }
    }
    Ok(())
}
