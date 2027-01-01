//! Idempotent Secure Shell (SSH) key bootstrap and mandatory key-login verification.

use foundation_context::Ctx;
use foundation_sshkit::Command;
use foundation_tasks::Cancellation;
use tracing::info;

use crate::config::BaremetalTarget;
use crate::error::{BaremetalError, BaremetalResult};
use crate::service::BaremetalSshService;
use crate::steps::{check_cancelled, shell_quote};

const STEP_NAME: &str = "ssh_bootstrap";

/// Install configured public keys into `authorized_keys` and verify key-only SSH login.
///
/// This step always verifies key-based login before any hardening or firewall lockdown runs.
///
/// # Errors
/// Returns an error when configuration is invalid, the SSH service is missing,
/// key installation fails, key-only verification fails, or the task is cancelled.
#[allow(clippy::unused_async)]
pub async fn run(
    ctx: &Ctx,
    target: &BaremetalTarget,
    cancellation: &Cancellation,
) -> BaremetalResult<()> {
    check_cancelled(STEP_NAME, cancellation)?;
    target.validate()?;
    let service = BaremetalSshService::from_ctx(ctx)?;

    if !target.authorized_public_keys.is_empty() {
        let host = target.to_ssh_host();
        let script = render_install_authorized_keys_script(&target.authorized_public_keys);
        info!(host = %target.host, count = target.authorized_public_keys.len(), "installing ssh authorized keys");
        service.execute_checked(
            STEP_NAME,
            &host,
            &Command::new(script),
            target.max_error_stderr_bytes,
        )?;
    }

    verify_key_login_sync(service.as_ref(), target, cancellation)
}

/// Verify that key-only SSH login succeeds without using any password.
///
/// # Errors
/// Returns [`BaremetalError::KeyBootstrapVerificationFailed`] when key-only login fails.
#[allow(clippy::unused_async)]
pub async fn verify_key_login(
    ctx: &Ctx,
    target: &BaremetalTarget,
    cancellation: &Cancellation,
) -> BaremetalResult<()> {
    check_cancelled(STEP_NAME, cancellation)?;
    target.validate()?;
    let service = BaremetalSshService::from_ctx(ctx)?;
    verify_key_login_sync(service.as_ref(), target, cancellation)
}

fn verify_key_login_sync(
    service: &BaremetalSshService,
    target: &BaremetalTarget,
    cancellation: &Cancellation,
) -> BaremetalResult<()> {
    check_cancelled(STEP_NAME, cancellation)?;
    let key_only_host = target.to_key_only_ssh_host();
    let probe = Command::new("id -un");
    info!(host = %target.host, "verifying key-only ssh login before lockdown");
    let result = service
        .execute(STEP_NAME, &key_only_host, &probe)
        .map_err(|err| BaremetalError::KeyBootstrapVerificationFailed {
            host: target.host.clone(),
            details: err.to_string(),
        })?;

    if !result.is_success() {
        return Err(BaremetalError::KeyBootstrapVerificationFailed {
            host: target.host.clone(),
            details: format!(
                "key-only probe exited with status {}: {}",
                result.exit_code,
                result.stderr.trim()
            ),
        });
    }
    Ok(())
}

/// Render an idempotent shell script that installs keys with `0700` and `0600` permissions.
#[must_use]
pub fn render_install_authorized_keys_script(public_keys: &[String]) -> String {
    let mut lines = vec![
        "mkdir -p ~/.ssh".to_owned(),
        "chmod 700 ~/.ssh".to_owned(),
        "touch ~/.ssh/authorized_keys".to_owned(),
        "chmod 600 ~/.ssh/authorized_keys".to_owned(),
    ];
    for key in public_keys {
        let quoted = shell_quote(key.trim());
        lines.push(format!(
            "grep -qxF {quoted} ~/.ssh/authorized_keys || printf '%s\\n' {quoted} >> ~/.ssh/authorized_keys"
        ));
    }
    lines.join(" && ")
}
