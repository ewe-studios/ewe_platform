//! `foundation_tasks` registration for bare-metal Linux host operations.

use std::path::PathBuf;

use clap::{Args, ValueEnum};
use foundation_tasks::{TaskContext, TaskError, TaskResult, TaskSet};

use crate::config::{
    BaremetalProvisionConfig, BaremetalTarget, FirewallBackend, FirewallConfig, FirewallRule,
    HostPrereqsConfig, RootLoginPolicy, SshHardeningConfig, TransportProtocol,
};
use crate::error::BaremetalError;
use crate::service::BaremetalSshService;
use crate::steps::verify::BaremetalAuditExpectations;
use crate::steps::{firewall, prereqs, provision, ssh_bootstrap, sshd_hardening, verify};

/// Shared SSH target arguments for bare-metal tasks.
#[derive(Debug, Clone, Args)]
pub struct TargetArgs {
    /// Target host name or Internet Protocol (IP) address.
    #[arg(long)]
    pub host: String,
    /// Remote SSH login user name.
    #[arg(long, default_value = "root")]
    pub user: String,
    /// Remote SSH Transmission Control Protocol (TCP) port.
    #[arg(long, default_value_t = 22)]
    pub port: u16,
    /// Private SSH key path for authentication.
    #[arg(long = "key")]
    pub key_paths: Vec<PathBuf>,
    /// Public SSH key line to install in `authorized_keys`.
    #[arg(long = "authorized-key")]
    pub authorized_public_keys: Vec<String>,
    /// Prefix privileged remote commands with `sudo`.
    #[arg(long, default_value_t = false)]
    pub use_sudo: bool,
}

impl TargetArgs {
    fn to_target(&self) -> BaremetalTarget {
        let mut target = BaremetalTarget::new(&self.host)
            .with_user(&self.user)
            .with_port(self.port)
            .with_use_sudo(self.use_sudo);
        for path in &self.key_paths {
            target = target.with_key_path(path);
        }
        for key in &self.authorized_public_keys {
            target = target.with_authorized_public_key(key);
        }
        target
    }
}

/// Command-line firewall backend selector.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum FirewallBackendArg {
    /// Uncomplicated Firewall (UFW).
    Ufw,
    /// Linux netfilter tables (`nftables`).
    Nftables,
}

impl From<FirewallBackendArg> for FirewallBackend {
    fn from(value: FirewallBackendArg) -> Self {
        match value {
            FirewallBackendArg::Ufw => Self::Ufw,
            FirewallBackendArg::Nftables => Self::Nftables,
        }
    }
}

/// Command-line root login policy selector.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum RootLoginPolicyArg {
    /// Allow root login with public keys only (`prohibit-password`).
    ProhibitPassword,
    /// Disable root login (`no`).
    No,
    /// Allow root login (`yes`).
    Yes,
}

impl From<RootLoginPolicyArg> for RootLoginPolicy {
    fn from(value: RootLoginPolicyArg) -> Self {
        match value {
            RootLoginPolicyArg::ProhibitPassword => Self::ProhibitPassword,
            RootLoginPolicyArg::No => Self::No,
            RootLoginPolicyArg::Yes => Self::Yes,
        }
    }
}

/// Arguments for the `baremetal:provision` task.
#[derive(Debug, Clone, Args)]
pub struct ProvisionArgs {
    /// Target host SSH connection flags.
    #[command(flatten)]
    pub target: TargetArgs,
    /// Firewall backend (`ufw` or `nftables`).
    #[arg(long, value_enum, default_value_t = FirewallBackendArg::Ufw)]
    pub firewall_backend: FirewallBackendArg,
    /// Allowed Classless Inter-Domain Routing (CIDR) ranges for SSH access.
    #[arg(long = "allow-ssh-cidr")]
    pub allowed_ssh_cidrs: Vec<String>,
    /// Additional inbound port rules formatted as `<port>/<tcp|udp>`.
    #[arg(long = "allow-port")]
    pub allowed_ports: Vec<String>,
    /// Root login policy for `sshd`.
    #[arg(long, value_enum, default_value_t = RootLoginPolicyArg::ProhibitPassword)]
    pub permit_root_login: RootLoginPolicyArg,
    /// Skip Docker Engine installation.
    #[arg(long, default_value_t = false)]
    pub no_docker: bool,
    /// Skip `/dev/kvm` requirement check.
    #[arg(long, default_value_t = false)]
    pub no_kvm: bool,
}

/// Arguments for the `baremetal:harden-ssh` task.
#[derive(Debug, Clone, Args)]
pub struct HardenSshArgs {
    /// Target host SSH connection flags.
    #[command(flatten)]
    pub target: TargetArgs,
    /// Root login policy for `sshd`.
    #[arg(long, value_enum, default_value_t = RootLoginPolicyArg::ProhibitPassword)]
    pub permit_root_login: RootLoginPolicyArg,
    /// Maximum authentication attempts per connection.
    #[arg(long, default_value_t = 3)]
    pub max_auth_tries: u8,
}

/// Arguments for the `baremetal:firewall` task.
#[derive(Debug, Clone, Args)]
pub struct FirewallArgs {
    /// Target host SSH connection flags.
    #[command(flatten)]
    pub target: TargetArgs,
    /// Firewall backend (`ufw` or `nftables`).
    #[arg(long, value_enum, default_value_t = FirewallBackendArg::Ufw)]
    pub firewall_backend: FirewallBackendArg,
    /// Allowed CIDR ranges for SSH access.
    #[arg(long = "allow-ssh-cidr")]
    pub allowed_ssh_cidrs: Vec<String>,
    /// Additional inbound port rules formatted as `<port>/<tcp|udp>`.
    #[arg(long = "allow-port")]
    pub allowed_ports: Vec<String>,
}

/// Arguments for the `baremetal:prereqs` task.
#[derive(Debug, Clone, Args)]
#[allow(clippy::struct_excessive_bools)]
pub struct PrereqsArgs {
    /// Target host SSH connection flags.
    #[command(flatten)]
    pub target: TargetArgs,
    /// Skip Docker Engine installation.
    #[arg(long, default_value_t = false)]
    pub no_docker: bool,
    /// Skip `/dev/kvm` requirement check.
    #[arg(long, default_value_t = false)]
    pub no_kvm: bool,
    /// Skip `/dev/net/tun` requirement check.
    #[arg(long, default_value_t = false)]
    pub no_tun: bool,
    /// Skip `unattended-upgrades` setup.
    #[arg(long, default_value_t = false)]
    pub no_unattended_upgrades: bool,
}

/// Arguments for the `baremetal:verify` task.
#[derive(Debug, Clone, Args)]
pub struct VerifyArgs {
    /// Target host SSH connection flags.
    #[command(flatten)]
    pub target: TargetArgs,
    /// Firewall backend to audit (`ufw` or `nftables`).
    #[arg(long, value_enum, default_value_t = FirewallBackendArg::Ufw)]
    pub firewall_backend: FirewallBackendArg,
    /// Skip Docker active check.
    #[arg(long, default_value_t = false)]
    pub no_docker: bool,
    /// Skip `/dev/kvm` check.
    #[arg(long, default_value_t = false)]
    pub no_kvm: bool,
    /// Skip `/dev/net/tun` check.
    #[arg(long, default_value_t = false)]
    pub no_tun: bool,
}

/// Build the `foundation_tasks::TaskSet` under the `"baremetal"` namespace.
///
/// Registers `provision`, `harden-ssh`, `firewall`, `prereqs`, and `verify`.
///
/// # Errors
/// Returns [`TaskError`] if any task registration fails.
pub fn task_set() -> Result<TaskSet, TaskError> {
    let mut set = TaskSet::new("foundation_deployment_baremetal").with_namespace("baremetal");

    set.add(
        "provision",
        "Provision, harden, firewall, configure prerequisites, and audit a bare-metal host",
        run_provision,
    )?;
    set.add(
        "harden-ssh",
        "Verify key login, write sshd hardening drop-in, validate, and reload sshd",
        run_harden_ssh,
    )?;
    set.add(
        "firewall",
        "Apply anti-lockout UFW or nftables host firewall rules",
        run_firewall,
    )?;
    set.add(
        "prereqs",
        "Configure KVM udev rules, verify devices, and install host packages",
        run_prereqs,
    )?;
    set.add(
        "verify",
        "Run read-only audit of SSH hardening, firewall, KVM, TUN, Docker, and resources",
        run_verify,
    )?;

    Ok(set)
}

async fn run_provision(ctx: TaskContext, args: ProvisionArgs) -> TaskResult {
    let target = args.target.to_target();
    let mut fw = FirewallConfig::default()
        .with_backend(args.firewall_backend.into())
        .with_ssh_port(target.port);
    for cidr in args.allowed_ssh_cidrs {
        fw = fw.with_allowed_ssh_cidr(cidr);
    }
    for spec in &args.allowed_ports {
        fw = fw.with_allowed_port(parse_port_rule(spec).map_err(map_error)?);
    }

    let ssh = SshHardeningConfig::default()
        .with_port(target.port)
        .with_permit_root_login(args.permit_root_login.into());
    let prereqs_cfg = HostPrereqsConfig::default()
        .with_install_docker(!args.no_docker)
        .with_require_kvm(!args.no_kvm)
        .with_configure_kvm_udev(!args.no_kvm);

    let config = BaremetalProvisionConfig::new(target)
        .with_ssh_hardening(ssh)
        .with_firewall(fw)
        .with_prereqs(prereqs_cfg);

    provision::run(ctx.context(), &config, ctx.cancellation())
        .await
        .map(|_| ())
        .map_err(map_error)
}

async fn run_harden_ssh(ctx: TaskContext, args: HardenSshArgs) -> TaskResult {
    let target = args.target.to_target();
    ssh_bootstrap::run(ctx.context(), &target, ctx.cancellation())
        .await
        .map_err(map_error)?;
    let ssh = SshHardeningConfig::default()
        .with_port(target.port)
        .with_permit_root_login(args.permit_root_login.into())
        .with_max_auth_tries(args.max_auth_tries);
    sshd_hardening::run(ctx.context(), &target, &ssh, ctx.cancellation())
        .await
        .map_err(map_error)
}

async fn run_firewall(ctx: TaskContext, args: FirewallArgs) -> TaskResult {
    let target = args.target.to_target();
    let mut fw = FirewallConfig::default()
        .with_backend(args.firewall_backend.into())
        .with_ssh_port(target.port);
    for cidr in args.allowed_ssh_cidrs {
        fw = fw.with_allowed_ssh_cidr(cidr);
    }
    for spec in &args.allowed_ports {
        fw = fw.with_allowed_port(parse_port_rule(spec).map_err(map_error)?);
    }
    firewall::run(ctx.context(), &target, &fw, ctx.cancellation())
        .await
        .map_err(map_error)
}

async fn run_prereqs(ctx: TaskContext, args: PrereqsArgs) -> TaskResult {
    let target = args.target.to_target();
    let cfg = HostPrereqsConfig::default()
        .with_install_docker(!args.no_docker)
        .with_require_kvm(!args.no_kvm)
        .with_configure_kvm_udev(!args.no_kvm)
        .with_require_tun(!args.no_tun)
        .with_enable_unattended_upgrades(!args.no_unattended_upgrades);
    prereqs::run(ctx.context(), &target, &cfg, ctx.cancellation())
        .await
        .map_err(map_error)
}

async fn run_verify(ctx: TaskContext, args: VerifyArgs) -> TaskResult {
    let target = args.target.to_target();
    let expectations = BaremetalAuditExpectations {
        firewall_backend: args.firewall_backend.into(),
        require_password_auth_disabled: true,
        require_firewall_active: true,
        require_kvm: !args.no_kvm,
        require_tun: !args.no_tun,
        require_docker: !args.no_docker,
    };
    let report = verify::run(ctx.context(), &target, &expectations, ctx.cancellation())
        .await
        .map_err(map_error)?;
    verify::ensure_passed(&report).map_err(map_error)
}

fn parse_port_rule(spec: &str) -> Result<FirewallRule, BaremetalError> {
    let (port_str, proto_str) =
        spec.split_once('/')
            .ok_or_else(|| BaremetalError::InvalidConfig {
                reason: format!("port rule '{spec}' must use <port>/<tcp|udp> format"),
            })?;
    let port = port_str
        .parse::<u16>()
        .map_err(|_| BaremetalError::InvalidConfig {
            reason: format!("invalid port number in rule '{spec}'"),
        })?;
    let protocol = match proto_str.to_ascii_lowercase().as_str() {
        "tcp" => TransportProtocol::Tcp,
        "udp" => TransportProtocol::Udp,
        _ => {
            return Err(BaremetalError::InvalidConfig {
                reason: format!("invalid protocol '{proto_str}' in rule '{spec}'"),
            });
        }
    };
    Ok(FirewallRule {
        port,
        protocol,
        source_cidr: None,
        comment: None,
    })
}

fn map_error(error: BaremetalError) -> TaskError {
    match error {
        BaremetalError::MissingSshService => {
            TaskError::MissingService(std::any::type_name::<BaremetalSshService>())
        }
        BaremetalError::Cancelled { .. } => TaskError::Cancelled,
        other => TaskError::operation(other),
    }
}
