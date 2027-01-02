//! `foundation_tasks` registration for bare-metal Linux host operations.

use std::fmt::Write as _;
use std::path::PathBuf;

use clap::{Args, ValueEnum};
use foundation_tasks::{OutputStream, TaskContext, TaskEnv, TaskError, TaskResult, TaskSet};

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
    /// Initial remote SSH Transmission Control Protocol (TCP) connection port.
    #[arg(long, default_value_t = 22)]
    pub port: u16,
    /// Desired hardened SSH TCP port (defaults to `--port`).
    #[arg(long)]
    pub target_ssh_port: Option<u16>,
    /// Private SSH key path for authentication.
    #[arg(long = "key")]
    pub key_paths: Vec<PathBuf>,
    /// Public SSH key line to install in `authorized_keys`.
    #[arg(long = "authorized-key")]
    pub authorized_public_keys: Vec<String>,
    /// Override `sudo -n` usage for privileged commands (auto-enabled when `--user` is not `root`).
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    pub use_sudo: Option<bool>,
}

impl TargetArgs {
    /// Return the effective target SSH port (`--target-ssh-port` or `--port`).
    #[must_use]
    pub fn effective_target_ssh_port(&self) -> u16 {
        self.target_ssh_port.unwrap_or(self.port)
    }

    fn to_target(&self) -> BaremetalTarget {
        let mut target = BaremetalTarget::new(&self.host)
            .with_user(&self.user)
            .with_port(self.port);
        if let Some(use_sudo) = self.use_sudo {
            target = target.with_use_sudo(use_sudo);
        }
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
#[allow(clippy::struct_excessive_bools)]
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
    /// Skip installation of native C/Rust build toolchain packages.
    #[arg(long = "no-build-toolchain", default_value_t = false)]
    pub no_build_toolchain: bool,
    /// Compatibility flag; native build toolchain packages install by default.
    #[arg(
        long = "with-build-toolchain",
        default_value_t = false,
        conflicts_with = "no_build_toolchain"
    )]
    pub with_build_toolchain: bool,
    /// Install `rustup` (minimal profile) idempotently for this POSIX user.
    #[arg(long = "install-rustup-user")]
    pub install_rustup_user: Option<String>,
    /// Print full diagnostic details in addition to the summary report.
    #[arg(long, default_value_t = false)]
    pub detailed: bool,
}

/// Arguments for the `baremetal:harden-ssh` task.
#[derive(Debug, Clone, Args)]
pub struct HardenSshArgs {
    /// Target host SSH connection flags.
    #[command(flatten)]
    pub target: TargetArgs,
    /// Firewall backend used for anti-lockout port migration (`ufw` or `nftables`).
    #[arg(long, value_enum, default_value_t = FirewallBackendArg::Ufw)]
    pub firewall_backend: FirewallBackendArg,
    /// Allowed CIDR ranges for SSH access during port migration.
    #[arg(long = "allow-ssh-cidr")]
    pub allowed_ssh_cidrs: Vec<String>,
    /// Root login policy for `sshd`.
    #[arg(long, value_enum, default_value_t = RootLoginPolicyArg::ProhibitPassword)]
    pub permit_root_login: RootLoginPolicyArg,
    /// Maximum authentication attempts per connection.
    #[arg(long, default_value_t = 3)]
    pub max_auth_tries: u8,
    /// Print full step-by-step details in addition to the summary report.
    #[arg(long, default_value_t = false)]
    pub detailed: bool,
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
    /// Print full firewall rules in addition to the summary report.
    #[arg(long, default_value_t = false)]
    pub detailed: bool,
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
    /// Skip installation of native C/Rust build toolchain packages.
    #[arg(long = "no-build-toolchain", default_value_t = false)]
    pub no_build_toolchain: bool,
    /// Compatibility flag; native build toolchain packages install by default.
    #[arg(
        long = "with-build-toolchain",
        default_value_t = false,
        conflicts_with = "no_build_toolchain"
    )]
    pub with_build_toolchain: bool,
    /// Install `rustup` (minimal profile) idempotently for this POSIX user.
    #[arg(long = "install-rustup-user")]
    pub install_rustup_user: Option<String>,
    /// Print full step-by-step details in addition to the summary report.
    #[arg(long, default_value_t = false)]
    pub detailed: bool,
}

/// Arguments for the `baremetal:verify` task.
#[derive(Debug, Clone, Args)]
#[allow(clippy::struct_excessive_bools)]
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
    /// Print full diagnostic details in addition to the summary report.
    #[arg(long, default_value_t = false)]
    pub detailed: bool,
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
    let connect_port = target.port;
    let target_ssh_port = args.target.effective_target_ssh_port();

    let mut fw = FirewallConfig::default()
        .with_backend(args.firewall_backend.into())
        .with_ssh_port(target_ssh_port);
    for cidr in args.allowed_ssh_cidrs {
        fw = fw.with_allowed_ssh_cidr(cidr);
    }
    for spec in &args.allowed_ports {
        fw = fw.with_allowed_port(parse_port_rule(spec).map_err(map_error)?);
    }

    let ssh = SshHardeningConfig::default()
        .with_port(target_ssh_port)
        .with_permit_root_login(args.permit_root_login.into());
    let mut prereqs_cfg = HostPrereqsConfig::default()
        .with_install_docker(!args.no_docker)
        .with_require_kvm(!args.no_kvm)
        .with_configure_kvm_udev(!args.no_kvm)
        .with_install_build_toolchain(!args.no_build_toolchain);
    if let Some(user) = args.install_rustup_user {
        prereqs_cfg = prereqs_cfg.with_install_rustup_for_user(user);
    }

    let config = BaremetalProvisionConfig::new(target)
        .with_ssh_hardening(ssh)
        .with_firewall(fw)
        .with_prereqs(prereqs_cfg);

    let report = provision::run(ctx.context(), &config, ctx.cancellation())
        .await
        .map_err(map_error)?;

    let mut steps = vec![format!(
        "Verified key-only SSH login on port {connect_port}"
    )];
    if target_ssh_port == connect_port {
        steps.push(format!(
            "Wrote sshd hardening drop-in for port {target_ssh_port}, validated with sshd -t, and reloaded SSH"
        ));
        steps.push(format!(
            "Applied {} firewall rules for port {target_ssh_port}/tcp",
            config.firewall.backend.as_str()
        ));
    } else {
        steps.push(format!(
            "Opened firewall port {target_ssh_port}/tcp while keeping {connect_port}/tcp open"
        ));
        steps.push(format!(
            "Configured SSH to listen on ports {connect_port} and {target_ssh_port}, validated with sshd -t, and reloaded SSH"
        ));
        steps.push(format!(
            "Verified fresh key-only SSH login on port {target_ssh_port}"
        ));
        steps.push(format!(
            "Restricted SSH to port {target_ssh_port} only and closed previous port {connect_port}/tcp in firewall"
        ));
    }
    steps.push("Configured host prerequisites (KVM udev, devices, packages, services)".to_owned());
    steps.push(format!(
        "Completed read-only host audit on port {target_ssh_port}"
    ));

    let rendered = report.format_report(args.detailed, &steps);
    write_task_output(&ctx, &rendered).await
}

async fn run_harden_ssh(ctx: TaskContext, args: HardenSshArgs) -> TaskResult {
    let target = args.target.to_target();
    let connect_port = target.port;
    let target_ssh_port = args.target.effective_target_ssh_port();

    ssh_bootstrap::run(ctx.context(), &target, ctx.cancellation())
        .await
        .map_err(map_error)?;

    let ssh = SshHardeningConfig::default()
        .with_port(target_ssh_port)
        .with_permit_root_login(args.permit_root_login.into())
        .with_max_auth_tries(args.max_auth_tries);

    let mut steps = vec![format!(
        "Verified key-only SSH login on port {connect_port}"
    )];

    if target_ssh_port == connect_port {
        sshd_hardening::run(ctx.context(), &target, &ssh, ctx.cancellation())
            .await
            .map_err(map_error)?;
        steps.push(format!(
            "Wrote {} for port {target_ssh_port}, validated with sshd -t, and reloaded SSH",
            ssh.drop_in_path
        ));
    } else {
        migrate_ssh_port(&ctx, &target, &ssh, &args, connect_port, target_ssh_port, &mut steps)
            .await?;
    }

    let mut out = String::new();
    let _ = writeln!(out, "Bare-metal SSH Hardening Report: PASS");
    let _ = writeln!(out, "  Host: {}", target.host);
    let _ = writeln!(out, "  SSH Port: {target_ssh_port}");
    let _ = writeln!(
        out,
        "  SSH Hardening: PasswordAuthentication=no, PermitRootLogin={}",
        ssh.permit_root_login.as_sshd_value()
    );
    let _ = writeln!(out, "  Result: PASS");
    if args.detailed {
        write_step_details(&mut out, &steps);
        let _ = writeln!(out, "  Managed Drop-In ({}):", ssh.drop_in_path);
        for line in sshd_hardening::render_drop_in(&ssh).lines() {
            let _ = writeln!(out, "    {line}");
        }
    }
    write_task_output(&ctx, &out).await
}

async fn migrate_ssh_port(
    ctx: &TaskContext,
    target: &BaremetalTarget,
    ssh: &SshHardeningConfig,
    args: &HardenSshArgs,
    connect_port: u16,
    target_ssh_port: u16,
    steps: &mut Vec<String>,
) -> TaskResult {
    let mut fw = FirewallConfig::default()
        .with_backend(args.firewall_backend.into())
        .with_ssh_port(target_ssh_port);
    for cidr in &args.allowed_ssh_cidrs {
        fw = fw.with_allowed_ssh_cidr(cidr);
    }

    firewall::allow_ssh_port(
        ctx.context(),
        target,
        &fw,
        target_ssh_port,
        ctx.cancellation(),
    )
    .await
    .map_err(map_error)?;
    steps.push(format!(
        "Opened firewall port {target_ssh_port}/tcp while keeping {connect_port}/tcp open"
    ));

    sshd_hardening::run_with_ports(
        ctx.context(),
        target,
        ssh,
        &[connect_port, target_ssh_port],
        ctx.cancellation(),
    )
    .await
    .map_err(map_error)?;
    steps.push(format!(
        "Wrote {} for ports {connect_port} and {target_ssh_port}, validated with sshd -t, and reloaded SSH",
        ssh.drop_in_path
    ));

    let migrated_target = target.clone().with_port(target_ssh_port);
    if let Err(err) =
        ssh_bootstrap::verify_key_login(ctx.context(), &migrated_target, ctx.cancellation()).await
    {
        tracing::warn!(
            host = %target.host,
            connect_port,
            target_ssh_port,
            "key-only login verification on target SSH port failed; rolling back to connect_port"
        );
        let mut rollback_ssh = ssh.clone();
        rollback_ssh.port = connect_port;
        let _ = sshd_hardening::run_with_ports(
            ctx.context(),
            target,
            &rollback_ssh,
            &[connect_port],
            ctx.cancellation(),
        )
        .await;
        let mut rollback_fw = fw.clone();
        rollback_fw.ssh_port = connect_port;
        let _ = firewall::remove_ssh_port(
            ctx.context(),
            target,
            &rollback_fw,
            target_ssh_port,
            ctx.cancellation(),
        )
        .await;
        return Err(map_error(err));
    }
    steps.push(format!(
        "Verified fresh key-only SSH login on port {target_ssh_port}"
    ));

    sshd_hardening::run(ctx.context(), &migrated_target, ssh, ctx.cancellation())
        .await
        .map_err(map_error)?;
    steps.push(format!(
        "Restricted {} to port {target_ssh_port} only and reloaded SSH",
        ssh.drop_in_path
    ));

    firewall::remove_ssh_port(
        ctx.context(),
        &migrated_target,
        &fw,
        connect_port,
        ctx.cancellation(),
    )
    .await
    .map_err(map_error)?;
    steps.push(format!(
        "Closed previous SSH port {connect_port}/tcp in firewall"
    ));
    Ok(())
}

async fn run_firewall(ctx: TaskContext, args: FirewallArgs) -> TaskResult {
    let target = args.target.to_target();
    let ssh_port = args.target.effective_target_ssh_port();
    let mut fw = FirewallConfig::default()
        .with_backend(args.firewall_backend.into())
        .with_ssh_port(ssh_port);
    for cidr in args.allowed_ssh_cidrs {
        fw = fw.with_allowed_ssh_cidr(cidr);
    }
    for spec in &args.allowed_ports {
        fw = fw.with_allowed_port(parse_port_rule(spec).map_err(map_error)?);
    }
    firewall::run(ctx.context(), &target, &fw, ctx.cancellation())
        .await
        .map_err(map_error)?;

    let mut ports = vec![format!("{ssh_port}/tcp")];
    for rule in &fw.allowed_ports {
        ports.push(format!("{}/{}", rule.port, rule.protocol.as_str()));
    }
    let mut out = String::new();
    let _ = writeln!(out, "Bare-metal Firewall Report: PASS");
    let _ = writeln!(out, "  Host: {}", target.host);
    let _ = writeln!(out, "  SSH Port: {ssh_port}");
    let _ = writeln!(
        out,
        "  Firewall: {} (active) | Allowed ports: {}",
        fw.backend.as_str(),
        ports.join(", ")
    );
    let _ = writeln!(out, "  Result: PASS");
    if args.detailed {
        let steps = vec![format!(
            "Applied {} firewall rules for SSH port {ssh_port}/tcp",
            fw.backend.as_str()
        )];
        write_step_details(&mut out, &steps);
        let _ = writeln!(out, "  Applied Rules:");
        match fw.backend {
            FirewallBackend::Ufw => {
                for cmd in firewall::render_ufw_commands(&fw) {
                    let _ = writeln!(out, "    {cmd}");
                }
            }
            FirewallBackend::Nftables => {
                for line in firewall::render_nftables_ruleset(&fw).lines() {
                    let _ = writeln!(out, "    {line}");
                }
            }
        }
    }
    write_task_output(&ctx, &out).await
}

async fn run_prereqs(ctx: TaskContext, args: PrereqsArgs) -> TaskResult {
    let target = args.target.to_target();
    let mut cfg = HostPrereqsConfig::default()
        .with_install_docker(!args.no_docker)
        .with_require_kvm(!args.no_kvm)
        .with_configure_kvm_udev(!args.no_kvm)
        .with_require_tun(!args.no_tun)
        .with_enable_unattended_upgrades(!args.no_unattended_upgrades)
        .with_install_build_toolchain(!args.no_build_toolchain);
    if let Some(user) = args.install_rustup_user {
        cfg = cfg.with_install_rustup_for_user(user);
    }
    prereqs::run(ctx.context(), &target, &cfg, ctx.cancellation())
        .await
        .map_err(map_error)?;

    let mut out = String::new();
    let _ = writeln!(out, "Bare-metal Prerequisites Report: PASS");
    let _ = writeln!(out, "  Host: {}", target.host);
    let _ = writeln!(out, "  SSH Port: {}", target.port);
    let _ = writeln!(
        out,
        "  Devices: /dev/kvm={}, /dev/net/tun={}",
        if cfg.require_kvm { "checked" } else { "skipped" },
        if cfg.require_tun { "checked" } else { "skipped" }
    );
    let _ = writeln!(
        out,
        "  Docker: {}",
        if cfg.install_docker {
            "enabled"
        } else {
            "skipped"
        }
    );
    let _ = writeln!(out, "  Result: PASS");
    if args.detailed {
        let mut steps = Vec::new();
        if cfg.configure_kvm_udev {
            steps.push(format!("Installed KVM udev rule at {}", cfg.kvm_udev_rule_path));
        }
        if cfg.require_kvm {
            steps.push("Verified /dev/kvm exists".to_owned());
        }
        if cfg.require_tun {
            steps.push("Verified /dev/net/tun exists".to_owned());
        }
        if !cfg.apt_packages.is_empty() {
            steps.push(format!("Installed packages: {}", cfg.apt_packages.join(", ")));
        }
        if cfg.install_docker {
            steps.push("Enabled docker service".to_owned());
        }
        if cfg.enable_unattended_upgrades {
            steps.push("Enabled unattended-upgrades".to_owned());
        }
        if cfg.install_build_toolchain {
            steps.push(format!(
                "Installed build toolchain packages: {}",
                cfg.build_toolchain_packages.join(", ")
            ));
        }
        if let Some(user) = &cfg.install_rustup_for_user {
            steps.push(format!("Ensured rustup minimal profile for user {user}"));
        }
        write_step_details(&mut out, &steps);
    }
    write_task_output(&ctx, &out).await
}

async fn run_verify(ctx: TaskContext, args: VerifyArgs) -> TaskResult {
    let target = args.target.to_target();
    let expectations = BaremetalAuditExpectations {
        firewall_backend: args.firewall_backend.into(),
        expected_ssh_port: args.target.target_ssh_port,
        require_password_auth_disabled: true,
        require_firewall_active: true,
        require_kvm: !args.no_kvm,
        require_tun: !args.no_tun,
        require_docker: !args.no_docker,
    };
    let report = verify::run(ctx.context(), &target, &expectations, ctx.cancellation())
        .await
        .map_err(map_error)?;
    verify::ensure_passed(&report).map_err(map_error)?;

    let steps = vec![
        format!("Queried effective sshd -T on {}:{}", target.host, target.port),
        format!(
            "Checked {} firewall status",
            expectations.firewall_backend.as_str()
        ),
        "Checked /dev/kvm and /dev/net/tun devices and permissions".to_owned(),
        "Checked docker service status and version".to_owned(),
        "Collected CPU, RAM, and disk summaries".to_owned(),
    ];
    let rendered = report.format_report(args.detailed, &steps);
    write_task_output(&ctx, &rendered).await
}

fn write_step_details(out: &mut String, steps: &[String]) {
    let _ = writeln!(out);
    let _ = writeln!(out, "Detailed Diagnostics:");
    let _ = writeln!(out, "  Steps:");
    for (index, step) in steps.iter().enumerate() {
        let _ = writeln!(out, "    {}. {step}", index + 1);
    }
}

async fn write_task_output(ctx: &TaskContext, text: &str) -> TaskResult {
    if let Some(env) = ctx.context().get::<TaskEnv>() {
        env.output
            .write(OutputStream::Stdout, text.as_bytes())
            .await
            .map_err(TaskError::operation)?;
        env.output.flush().await.map_err(TaskError::operation)?;
    } else {
        print!("{text}");
    }
    Ok(())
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
