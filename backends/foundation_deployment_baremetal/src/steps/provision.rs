//! Full bare-metal host provisioning orchestrator.

use foundation_context::Ctx;
use foundation_tasks::Cancellation;
use tracing::{info, warn};

use crate::config::BaremetalProvisionConfig;
use crate::error::BaremetalResult;
use crate::steps::verify::{BaremetalAuditExpectations, BaremetalAuditReport};
use crate::steps::{
    check_cancelled, firewall, prereqs, ssh_bootstrap, sshd_hardening, verify,
};

const STEP_NAME: &str = "provision";

/// Provision a bare-metal Linux host in strict anti-lockout order.
///
/// When `ssh_hardening.port == target.port`:
/// 1. Install authorized keys and verify key-only SSH login.
/// 2. Write `sshd` hardening drop-in, validate with `sshd -t`, and reload SSH.
/// 3. Apply firewall rules (SSH allowed first) and enable firewall.
/// 4. Configure KVM udev rules, verify devices, install packages, Docker, and unattended upgrades.
/// 5. Run read-only host audit and fail if any required check fails.
///
/// When `ssh_hardening.port != target.port` (dual-port anti-lockout migration):
/// 1. Install authorized keys and verify key-only SSH login on `target.port`.
/// 2. Open `ssh_hardening.port/tcp` in firewall FIRST while keeping `target.port/tcp` open.
/// 3. Configure `sshd` and `ssh.socket` to listen on BOTH `target.port` and `ssh_hardening.port`.
/// 4. Verify fresh key-only SSH login on `ssh_hardening.port` BEFORE closing `target.port`.
/// 5. Drop `target.port` from `sshd` and `ssh.socket`, remove `target.port/tcp` from the firewall,
///    then run `prereqs` and `verify` on `ssh_hardening.port`.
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

    let connect_port = config.target.port;
    let target_ssh_port = config.ssh_hardening.port;
    info!(
        host = %config.target.host,
        connect_port,
        target_ssh_port,
        "starting bare-metal provisioning"
    );

    ssh_bootstrap::run(ctx, &config.target, cancellation).await?;
    check_cancelled(STEP_NAME, cancellation)?;

    let active_target = if target_ssh_port == connect_port {
        sshd_hardening::run(ctx, &config.target, &config.ssh_hardening, cancellation).await?;
        check_cancelled(STEP_NAME, cancellation)?;

        firewall::run(ctx, &config.target, &config.firewall, cancellation).await?;
        check_cancelled(STEP_NAME, cancellation)?;

        config.target.clone()
    } else {
        // Step 1: open target_ssh_port/tcp FIRST while keeping connect_port/tcp open.
        firewall::run_with_extra_ssh_port(
            ctx,
            &config.target,
            &config.firewall,
            Some(connect_port),
            cancellation,
        )
        .await?;
        check_cancelled(STEP_NAME, cancellation)?;

        // Step 2: listen on BOTH connect_port and target_ssh_port simultaneously.
        sshd_hardening::run_with_ports(
            ctx,
            &config.target,
            &config.ssh_hardening,
            &[connect_port, target_ssh_port],
            cancellation,
        )
        .await?;
        check_cancelled(STEP_NAME, cancellation)?;

        // Step 3: verify a fresh key-only SSH login on target_ssh_port BEFORE closing connect_port.
        let migrated_target = config.target.clone().with_port(target_ssh_port);
        if let Err(err) = ssh_bootstrap::verify_key_login(ctx, &migrated_target, cancellation).await
        {
            warn!(
                host = %config.target.host,
                connect_port,
                target_ssh_port,
                "key-only login verification on target SSH port failed; rolling back to connect_port"
            );
            let mut rollback_ssh = config.ssh_hardening.clone();
            rollback_ssh.port = connect_port;
            let _ = sshd_hardening::run_with_ports(
                ctx,
                &config.target,
                &rollback_ssh,
                &[connect_port],
                cancellation,
            )
            .await;
            let mut rollback_fw = config.firewall.clone();
            rollback_fw.ssh_port = connect_port;
            let _ = firewall::remove_ssh_port(
                ctx,
                &config.target,
                &rollback_fw,
                target_ssh_port,
                cancellation,
            )
            .await;
            return Err(err);
        }
        check_cancelled(STEP_NAME, cancellation)?;

        // Step 4: drop connect_port from sshd/ssh.socket, then remove connect_port/tcp from firewall.
        sshd_hardening::run(ctx, &migrated_target, &config.ssh_hardening, cancellation).await?;
        check_cancelled(STEP_NAME, cancellation)?;

        firewall::remove_ssh_port(
            ctx,
            &migrated_target,
            &config.firewall,
            connect_port,
            cancellation,
        )
        .await?;
        check_cancelled(STEP_NAME, cancellation)?;

        migrated_target
    };

    prereqs::run(ctx, &active_target, &config.prereqs, cancellation).await?;
    check_cancelled(STEP_NAME, cancellation)?;

    let expectations = BaremetalAuditExpectations {
        firewall_backend: config.firewall.backend,
        expected_ssh_port: Some(target_ssh_port),
        require_password_auth_disabled: !config.ssh_hardening.password_authentication,
        require_firewall_active: config.require_firewall_active,
        require_kvm: config.prereqs.require_kvm,
        require_tun: config.prereqs.require_tun,
        require_docker: config.prereqs.install_docker,
    };

    let report = verify::run(ctx, &active_target, &expectations, cancellation).await?;
    verify::ensure_passed(&report)?;
    Ok(report)
}
