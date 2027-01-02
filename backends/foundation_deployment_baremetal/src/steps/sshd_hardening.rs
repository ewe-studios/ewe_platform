//! OpenSSH daemon (`sshd`) hardening with `sshd -t` validation and automatic rollback.

use std::fmt::Write as _;

use foundation_context::Ctx;
use foundation_tasks::Cancellation;
use tracing::{info, warn};

use crate::config::{BaremetalTarget, SshHardeningConfig};
use crate::error::{BaremetalError, BaremetalResult};
use crate::service::{truncate_bytes, BaremetalSshService};
use crate::steps::{check_cancelled, parent_dir_of, privileged_command, shell_quote};

const STEP_NAME: &str = "sshd_hardening";

/// Header line placed at the top of the managed OpenSSH drop-in file.
pub const DROP_IN_HEADER: &str = "# Managed by foundation_deployment_baremetal";

/// Render the managed OpenSSH drop-in configuration contents for `config.port`.
#[must_use]
pub fn render_drop_in(config: &SshHardeningConfig) -> String {
    render_drop_in_with_ports(config, &[config.port])
}

/// Render the managed OpenSSH drop-in configuration contents for one or more
/// Transmission Control Protocol (TCP) ports.
#[must_use]
pub fn render_drop_in_with_ports(config: &SshHardeningConfig, ports: &[u16]) -> String {
    let effective_ports = deduplicate_ports(ports, config.port);
    let mut out = String::new();
    let _ = writeln!(out, "{DROP_IN_HEADER}");
    for port in effective_ports {
        let _ = writeln!(out, "Port {port}");
    }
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

/// Render the managed systemd `ssh.socket` drop-in override contents for one port.
#[must_use]
pub fn render_ssh_socket_override(port: u16) -> String {
    render_ssh_socket_override_ports(&[port])
}

/// Render the managed systemd `ssh.socket` drop-in override contents for one or
/// more TCP ports.
///
/// Writes explicit IPv4 (`0.0.0.0:<port>`) and IPv6 (`[::]:<port>`) bindings
/// for each port so IPv4 remains reachable even when IPv6-only binding is set.
#[must_use]
pub fn render_ssh_socket_override_ports(ports: &[u16]) -> String {
    render_ssh_socket_override_ports_with_ipv6(ports, true)
}

/// Render the managed systemd `ssh.socket` drop-in override contents for one or
/// more TCP ports, emitting IPv6 (`[::]:<port>`) bindings only when `include_ipv6`
/// is `true`.
#[must_use]
pub fn render_ssh_socket_override_ports_with_ipv6(ports: &[u16], include_ipv6: bool) -> String {
    let mut out = String::from("[Socket]\nListenStream=\n");
    for port in deduplicate_ports_only(ports) {
        let _ = writeln!(out, "ListenStream=0.0.0.0:{port}");
        if include_ipv6 {
            let _ = writeln!(out, "ListenStream=[::]:{port}");
        }
    }
    out
}

/// Write the managed `sshd` drop-in file for `config.port`, update `ssh.socket`
/// when active, validate with `sshd -t`, and reload or restart SSH.
///
/// If `sshd -t` fails, this step removes both the managed drop-in file and any
/// written `ssh.socket` override file, then skips reload and restart.
///
/// # Errors
/// Returns an error when configuration is invalid, the SSH service is missing,
/// `sshd -t` fails, SSH reload or restart fails, or the task is cancelled.
pub async fn run(
    ctx: &Ctx,
    target: &BaremetalTarget,
    config: &SshHardeningConfig,
    cancellation: &Cancellation,
) -> BaremetalResult<()> {
    run_with_ports(ctx, target, config, &[config.port], cancellation).await
}

/// Write the managed `sshd` drop-in file for `ports`, update `ssh.socket` when
/// active, validate with `sshd -t`, and reload or restart SSH.
///
/// If `sshd -t` fails, this step removes both the managed drop-in file and any
/// written `ssh.socket` override file, then skips reload and restart.
///
/// # Errors
/// Returns an error when configuration or `ports` is invalid, the SSH service
/// is missing, `sshd -t` fails, SSH reload or restart fails, or the task is
/// cancelled.
#[allow(clippy::unused_async)]
pub async fn run_with_ports(
    ctx: &Ctx,
    target: &BaremetalTarget,
    config: &SshHardeningConfig,
    ports: &[u16],
    cancellation: &Cancellation,
) -> BaremetalResult<()> {
    check_cancelled(STEP_NAME, cancellation)?;
    target.validate()?;
    config.validate()?;
    let effective_ports = validate_ports(ports)?;
    let service = BaremetalSshService::from_ctx(ctx)?;
    let host = target.to_key_only_ssh_host();
    let use_sudo = target.should_use_sudo();

    info!(
        host = %target.host,
        path = %config.drop_in_path,
        ports = ?effective_ports,
        "writing sshd hardening drop-in"
    );
    write_managed_file(
        service.as_ref(),
        &host,
        use_sudo,
        &config.drop_in_path,
        "/etc/ssh/sshd_config.d",
        &render_drop_in_with_ports(config, &effective_ports),
        target.max_error_stderr_bytes,
    )?;

    check_cancelled(STEP_NAME, cancellation)?;
    let ssh_socket_active = is_ssh_socket_active(service.as_ref(), &host, use_sudo)?;
    if ssh_socket_active {
        check_cancelled(STEP_NAME, cancellation)?;
        let ipv6_available = is_ipv6_available(service.as_ref(), &host, use_sudo)?;
        info!(
            host = %target.host,
            path = %config.ssh_socket_override_path,
            ports = ?effective_ports,
            ipv6_available,
            "writing systemd ssh.socket override"
        );
        if let Err(err) = write_managed_file(
            service.as_ref(),
            &host,
            use_sudo,
            &config.ssh_socket_override_path,
            "/etc/systemd/system/ssh.socket.d",
            &render_ssh_socket_override_ports_with_ipv6(&effective_ports, ipv6_available),
            target.max_error_stderr_bytes,
        ) {
            warn!(
                host = %target.host,
                path = %config.drop_in_path,
                "failed to write ssh.socket override; rolling back drop-in"
            );
            let _ = rollback_managed_files(
                service.as_ref(),
                &host,
                use_sudo,
                &config.drop_in_path,
                None,
            );
            return Err(err);
        }
    }

    validate_and_reload_sshd(
        service.as_ref(),
        target,
        &host,
        use_sudo,
        config,
        ssh_socket_active,
        cancellation,
    )
}

fn validate_and_reload_sshd(
    service: &BaremetalSshService,
    target: &BaremetalTarget,
    host: &foundation_sshkit::Host,
    use_sudo: bool,
    config: &SshHardeningConfig,
    ssh_socket_active: bool,
    cancellation: &Cancellation,
) -> BaremetalResult<()> {
    let socket_override = ssh_socket_active.then_some(config.ssh_socket_override_path.as_str());

    check_cancelled(STEP_NAME, cancellation)?;
    info!(host = %target.host, "validating sshd configuration with sshd -t");
    let validation = service.execute(STEP_NAME, host, &privileged_command(use_sudo, "sshd -t"));
    let validation_failure = match validation {
        Ok(res) if res.is_success() => None,
        Ok(res) => Some(truncate_bytes(
            res.stderr.trim(),
            target.max_error_stderr_bytes,
        )),
        Err(err) => Some(err.to_string()),
    };

    if let Some(details) = validation_failure {
        warn!(host = %target.host, path = %config.drop_in_path, "sshd -t failed; rolling back managed SSH files");
        let rolled_back =
            rollback_managed_files(service, host, use_sudo, &config.drop_in_path, socket_override);
        return Err(BaremetalError::SshdValidationFailed {
            host: target.host.clone(),
            details,
            rolled_back,
        });
    }

    check_cancelled(STEP_NAME, cancellation)?;
    let reload_script = if ssh_socket_active {
        info!(host = %target.host, "restarting systemd ssh.socket and reloading ssh.service");
        "systemctl daemon-reload && systemctl restart ssh.socket && systemctl reload-or-restart ssh.service"
    } else {
        info!(host = %target.host, "reloading sshd service");
        "systemctl reload ssh || systemctl reload sshd"
    };
    if let Err(err) = service.execute_checked(
        STEP_NAME,
        host,
        &privileged_command(use_sudo, reload_script),
        target.max_error_stderr_bytes,
    ) {
        warn!(
            host = %target.host,
            path = %config.drop_in_path,
            "ssh reload or restart failed; restoring previous managed SSH files"
        );
        let _ =
            rollback_managed_files(service, host, use_sudo, &config.drop_in_path, socket_override);
        return Err(err);
    }

    cleanup_backup_files(service, host, use_sudo, &config.drop_in_path, socket_override);
    Ok(())
}

fn validate_ports(ports: &[u16]) -> BaremetalResult<Vec<u16>> {
    if ports.is_empty() {
        return Err(BaremetalError::InvalidConfig {
            reason: "at least one ssh port is required".to_owned(),
        });
    }
    if ports.contains(&0) {
        return Err(BaremetalError::InvalidConfig {
            reason: "ssh ports must be non-zero".to_owned(),
        });
    }
    Ok(deduplicate_ports_only(ports))
}

fn deduplicate_ports(ports: &[u16], fallback: u16) -> Vec<u16> {
    let unique = deduplicate_ports_only(ports);
    if unique.is_empty() {
        vec![fallback]
    } else {
        unique
    }
}

fn deduplicate_ports_only(ports: &[u16]) -> Vec<u16> {
    let mut unique = Vec::with_capacity(ports.len());
    for &port in ports {
        if !unique.contains(&port) {
            unique.push(port);
        }
    }
    unique
}

fn backup_path_for(path: &str) -> String {
    format!("{path}.ewe-bak")
}

fn write_managed_file(
    service: &BaremetalSshService,
    host: &foundation_sshkit::Host,
    use_sudo: bool,
    path: &str,
    fallback_dir: &str,
    content: &str,
    max_stderr_bytes: usize,
) -> BaremetalResult<()> {
    let quoted_path = shell_quote(path);
    let quoted_backup = shell_quote(&backup_path_for(path));
    let parent_dir = parent_dir_of(path, fallback_dir);
    let script = format!(
        "mkdir -p {} && if [ -e {quoted_path} ]; then cp -a {quoted_path} {quoted_backup}; else rm -f {quoted_backup}; fi && printf '%s' {} > {quoted_path} && chmod 644 {quoted_path}",
        shell_quote(parent_dir),
        shell_quote(content),
    );
    service.execute_checked(
        STEP_NAME,
        host,
        &privileged_command(use_sudo, &script),
        max_stderr_bytes,
    )?;
    Ok(())
}

fn is_ipv6_available(
    service: &BaremetalSshService,
    host: &foundation_sshkit::Host,
    use_sudo: bool,
) -> BaremetalResult<bool> {
    let probe = service.execute(
        STEP_NAME,
        host,
        &privileged_command(use_sudo, "test -f /proc/net/if_inet6"),
    )?;
    Ok(probe.is_success())
}

fn is_ssh_socket_active(
    service: &BaremetalSshService,
    host: &foundation_sshkit::Host,
    use_sudo: bool,
) -> BaremetalResult<bool> {
    let probe = service.execute(
        STEP_NAME,
        host,
        &privileged_command(
            use_sudo,
            "systemctl is-active ssh.socket 2>/dev/null || systemctl is-enabled ssh.socket 2>/dev/null",
        ),
    )?;
    Ok(probe.is_success()
        && matches!(
            probe.stdout.trim(),
            "active" | "enabled" | "enabled-runtime"
        ))
}

fn restore_or_remove_script(path: &str) -> String {
    let quoted_path = shell_quote(path);
    let quoted_backup = shell_quote(&backup_path_for(path));
    format!("if [ -e {quoted_backup} ]; then mv -f {quoted_backup} {quoted_path}; else rm -f {quoted_path}; fi")
}

fn rollback_managed_files(
    service: &BaremetalSshService,
    host: &foundation_sshkit::Host,
    use_sudo: bool,
    drop_in_path: &str,
    socket_override_path: Option<&str>,
) -> bool {
    let drop_in_restore = restore_or_remove_script(drop_in_path);
    let mut rolled_back = service
        .execute(
            STEP_NAME,
            host,
            &privileged_command(use_sudo, &drop_in_restore),
        )
        .is_ok_and(|res| res.is_success());
    if let Some(override_path) = socket_override_path {
        let override_restore = format!(
            "{} && systemctl daemon-reload",
            restore_or_remove_script(override_path)
        );
        rolled_back &= service
            .execute(
                STEP_NAME,
                host,
                &privileged_command(use_sudo, &override_restore),
            )
            .is_ok_and(|res| res.is_success());
    }
    rolled_back
}

fn cleanup_backup_files(
    service: &BaremetalSshService,
    host: &foundation_sshkit::Host,
    use_sudo: bool,
    drop_in_path: &str,
    socket_override_path: Option<&str>,
) {
    let mut targets = vec![shell_quote(&backup_path_for(drop_in_path))];
    if let Some(override_path) = socket_override_path {
        targets.push(shell_quote(&backup_path_for(override_path)));
    }
    let script = format!("rm -f {}", targets.join(" "));
    let _ = service.execute(STEP_NAME, host, &privileged_command(use_sudo, &script));
}

const fn yes_no(value: bool) -> &'static str {
    if value {
        "yes"
    } else {
        "no"
    }
}
