//! Full bare-metal host provisioning orchestrator.

use foundation_context::Ctx;
use foundation_tasks::Cancellation;
use tracing::info;

use crate::config::BaremetalProvisionConfig;
use crate::error::BaremetalResult;
use crate::steps::verify::{BaremetalAuditExpectations, BaremetalAuditReport};
use crate::steps::{
    check_cancelled, firewall, prereqs, ssh_bootstrap, sshd_hardening, verify,
};

const STEP_NAME: &str = "provision";

/// Provision a bare-metal Linux host in strict anti-lockout order.
///
/// Order:
/// 1. Install authorized keys and verify key-only SSH login.
/// 2. Write `sshd` hardening drop-in, validate with `sshd -t`, and reload `sshd`.
/// 3. Apply firewall rules (SSH allowed first) and enable firewall.
/// 4. Configure KVM udev rules, verify devices, install packages, Docker, and unattended upgrades.
/// 5. Run read-only host audit and fail if any required check fails.
///
/// # Errors
/// Returns an error when any validation, provisioning, firewall, prerequisite,
/// verification, or cancellation check fails.
pub async fn run(
    ctx: &Ctx,
    config: &BaremetalProvisionConfig,
    cancellation: &Cancellation,
) -> BaremetalResult<BaremetalAuditReport> {
    check_cancelled(STEP_NAME, cancellation)?;
    config.validate()?;

    info!(host = %config.target.host, "starting bare-metal provisioning");

    ssh_bootstrap::run(ctx, &config.target, cancellation).await?;
    check_cancelled(STEP_NAME, cancellation)?;

    sshd_hardening::run(ctx, &config.target, &config.ssh_hardening, cancellation).await?;
    check_cancelled(STEP_NAME, cancellation)?;

    firewall::run(ctx, &config.target, &config.firewall, cancellation).await?;
    check_cancelled(STEP_NAME, cancellation)?;

    prereqs::run(ctx, &config.target, &config.prereqs, cancellation).await?;
    check_cancelled(STEP_NAME, cancellation)?;

    let expectations = BaremetalAuditExpectations {
        firewall_backend: config.firewall.backend,
        require_password_auth_disabled: !config.ssh_hardening.password_authentication,
        require_firewall_active: config.require_firewall_active,
        require_kvm: config.prereqs.require_kvm,
        require_tun: config.prereqs.require_tun,
        require_docker: config.prereqs.install_docker,
    };

    let report = verify::run(ctx, &config.target, &expectations, cancellation).await?;
    verify::ensure_passed(&report)?;
    Ok(report)
}
