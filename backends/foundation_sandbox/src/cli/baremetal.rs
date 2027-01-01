//! Bare-metal Linux host provisioning, hardening, firewall, and audit commands.

use std::sync::Arc;

use clap::{Args, Parser, Subcommand};
use foundation_context::Ctx;
use foundation_deployment_baremetal::tasks::{
    FirewallArgs, HardenSshArgs, PrereqsArgs, ProvisionArgs, VerifyArgs,
};
use foundation_deployment_baremetal::BaremetalSshService;
use foundation_sshkit::{CliBackend, SshKitResult};
use foundation_tasks::{TaskError, TaskSet};

/// Standalone parser for `ewe_sandbox baremetal` without global sandbox flags.
#[derive(Debug, Parser)]
#[command(
    name = "ewe_sandbox baremetal",
    about = "Provision, harden, and audit bare-metal Linux hosts"
)]
pub struct BaremetalCli {
    /// The bare-metal subcommand.
    #[command(flatten)]
    pub args: BaremetalArgs,
}

/// Provision, harden, and audit bare-metal Linux hosts.
#[derive(Debug, Args)]
pub struct BaremetalArgs {
    /// The bare-metal subcommand.
    #[command(subcommand)]
    pub command: BaremetalCommand,
}

/// Bare-metal host management subcommands.
#[derive(Debug, Subcommand)]
pub enum BaremetalCommand {
    /// Provision, harden, firewall, configure prerequisites, and audit a bare-metal host.
    Provision(ProvisionArgs),
    /// Verify key login, write sshd hardening drop-in, validate, and reload sshd.
    HardenSsh(HardenSshArgs),
    /// Apply anti-lockout UFW or nftables host firewall rules.
    Firewall(FirewallArgs),
    /// Configure KVM udev rules, verify devices, and install host packages.
    Prereqs(PrereqsArgs),
    /// Run read-only audit of SSH hardening, firewall, KVM, TUN, Docker, and resources.
    Verify(VerifyArgs),
}

/// Map a parsed bare-metal subcommand name to its static task path segment.
#[must_use]
pub fn subcommand_segment(name: &str) -> Option<&'static str> {
    match name {
        "provision" => Some("provision"),
        "harden-ssh" => Some("harden-ssh"),
        "firewall" => Some("firewall"),
        "prereqs" => Some("prereqs"),
        "verify" => Some("verify"),
        _ => None,
    }
}

/// Register the bare-metal tasks and expose them under `baremetal <subcommand>`.
///
/// # Errors
/// Returns [`TaskError`] if task registration or command exposure fails.
pub fn task_set() -> Result<TaskSet, TaskError> {
    let mut tasks = foundation_deployment_baremetal::task_set()?;
    tasks.describe_group(
        "baremetal",
        "Provision, harden, and audit bare-metal Linux hosts",
    );
    tasks.expose("provision", &["baremetal", "provision"])?;
    tasks.expose("harden-ssh", &["baremetal", "harden-ssh"])?;
    tasks.expose("firewall", &["baremetal", "firewall"])?;
    tasks.expose("prereqs", &["baremetal", "prereqs"])?;
    tasks.expose("verify", &["baremetal", "verify"])?;
    Ok(tasks)
}

/// Store the default command-line Secure Shell (SSH) service in `ctx` when absent.
///
/// Keeps an existing [`BaremetalSshService`] intact so tests can inject a mock backend.
///
/// # Errors
/// Returns an error if `ctx` has no clock for [`CliBackend::from_ctx`].
pub fn install_ssh_service(ctx: &Ctx) -> SshKitResult<()> {
    if ctx.get::<BaremetalSshService>().is_none() {
        let backend = CliBackend::from_ctx(ctx)?;
        ctx.store(BaremetalSshService::new(Arc::new(backend)));
    }
    Ok(())
}
