//! OpenSSH daemon (`sshd`) hardening with `sshd -t` validation and automatic rollback.

use std::fmt::Write as _;

use foundation_context::Ctx;
use foundation_tasks::Cancellation;
use tracing::{info, warn};

use crate::config::{BaremetalTarget, SshHardeningConfig};
use crate::error::{BaremetalError, BaremetalResult};
use crate::service::{truncate_bytes, BaremetalSshService};
use crate::steps::{check_cancelled, privileged_command, shell_quote};

const STEP_NAME: &str = "sshd_hardening";

/// Header line placed at the top of the managed OpenSSH drop-in file.
pub const DROP_IN_HEADER: &str = "# Managed by foundation_deployment_baremetal";

/// Render the managed OpenSSH drop-in configuration contents.
#[must_use]
pub fn render_drop_in(config: &SshHardeningConfig) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "{DROP_IN_HEADER}");
    let _ = writeln!(out, "Port {}", config.port);
    let _ = writeln!(
        out,
        "PubkeyAuthentication {}",
        yes_no(config.pubkey_authentication)
    );
    let _ = writeln!(
        out,
        "PasswordAuthentication {}",
        yes_no(config.password_authentication)
    );
    let _ = writeln!(
        out,
        "KbdInteractiveAuthentication {}",
        yes_no(config.kbd_interactive_authentication)
    );
    let _ = writeln!(out, "MaxAuthTries {}", config.max_auth_tries);
    let _ = writeln!(
        out,
        "PermitRootLogin {}",
        config.permit_root_login.as_sshd_value()
    );
    out
}

/// Write the managed `sshd` drop-in file, validate with `sshd -t`, and reload `sshd`.
///
/// If `sshd -t` fails, this step removes the managed drop-in file and skips reload.
///
/// # Errors
/// Returns an error when configuration is invalid, the SSH service is missing,
/// `sshd -t` fails, `sshd` reload fails, or the task is cancelled.
#[allow(clippy::unused_async)]
pub async fn run(
    ctx: &Ctx,
    target: &BaremetalTarget,
    config: &SshHardeningConfig,
    cancellation: &Cancellation,
) -> BaremetalResult<()> {
    check_cancelled(STEP_NAME, cancellation)?;
    target.validate()?;
    config.validate()?;
    let service = BaremetalSshService::from_ctx(ctx)?;
    let host = target.to_key_only_ssh_host();

    let drop_in_content = render_drop_in(config);
    let drop_in_path = shell_quote(&config.drop_in_path);
    let parent_dir = config
        .drop_in_path
        .rsplit_once('/')
        .map_or("/etc/ssh/sshd_config.d", |(dir, _)| {
            if dir.is_empty() {
                "/"
            } else {
                dir
            }
        });
    let write_script = format!(
        "mkdir -p {} && printf '%s' {} > {} && chmod 644 {}",
        shell_quote(parent_dir),
        shell_quote(&drop_in_content),
        drop_in_path,
        drop_in_path,
    );

    info!(host = %target.host, path = %config.drop_in_path, "writing sshd hardening drop-in");
    service.execute_checked(
        STEP_NAME,
        &host,
        &privileged_command(target.use_sudo, &write_script),
        target.max_error_stderr_bytes,
    )?;

    check_cancelled(STEP_NAME, cancellation)?;
    info!(host = %target.host, "validating sshd configuration with sshd -t");
    let validate_cmd = privileged_command(target.use_sudo, "sshd -t");
    let validation = service.execute(STEP_NAME, &host, &validate_cmd);

    let validation_failure = match validation {
        Ok(res) if res.is_success() => None,
        Ok(res) => Some(truncate_bytes(
            res.stderr.trim(),
            target.max_error_stderr_bytes,
        )),
        Err(err) => Some(err.to_string()),
    };

    if let Some(details) = validation_failure {
        warn!(host = %target.host, path = %config.drop_in_path, "sshd -t failed; rolling back drop-in");
        let rollback_cmd =
            privileged_command(target.use_sudo, &format!("rm -f {drop_in_path}"));
        let rolled_back = service
            .execute(STEP_NAME, &host, &rollback_cmd)
            .is_ok_and(|res| res.is_success());
        return Err(BaremetalError::SshdValidationFailed {
            host: target.host.clone(),
            details,
            rolled_back,
        });
    }

    check_cancelled(STEP_NAME, cancellation)?;
    info!(host = %target.host, "reloading sshd service");
    let reload_cmd = privileged_command(
        target.use_sudo,
        "systemctl reload ssh || systemctl reload sshd",
    );
    service.execute_checked(STEP_NAME, &host, &reload_cmd, target.max_error_stderr_bytes)?;
    Ok(())
}

const fn yes_no(value: bool) -> &'static str {
    if value {
        "yes"
    } else {
        "no"
    }
}
