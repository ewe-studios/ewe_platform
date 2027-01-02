//! Host firewall configuration for Uncomplicated Firewall (UFW) and `nftables`
//! with strict anti-lockout ordering.

use std::fmt::Write as _;

use foundation_context::Ctx;
use foundation_tasks::Cancellation;
use tracing::info;

use crate::config::{BaremetalTarget, FirewallBackend, FirewallConfig, FirewallRule};
use crate::error::{BaremetalError, BaremetalResult};
use crate::service::BaremetalSshService;
use crate::steps::{check_cancelled, privileged_command, shell_quote};

const STEP_NAME: &str = "firewall";

/// Render UFW commands in strict anti-lockout order.
///
/// Order: allow SSH port first, allow additional configured ports, set default
/// policies, and enable UFW last.
#[must_use]
pub fn render_ufw_commands(config: &FirewallConfig) -> Vec<String> {
    render_ufw_commands_with_extra_ssh_port(config, None)
}

/// Render UFW commands in strict anti-lockout order, optionally keeping an
/// additional transition SSH port open alongside `config.ssh_port`.
#[must_use]
pub fn render_ufw_commands_with_extra_ssh_port(
    config: &FirewallConfig,
    extra_ssh_port: Option<u16>,
) -> Vec<String> {
    let mut commands = Vec::new();

    push_ufw_ssh_allow_commands(&mut commands, config.ssh_port, &config.allowed_ssh_cidrs);
    if let Some(extra_port) = extra_ssh_port {
        if extra_port != config.ssh_port {
            push_ufw_ssh_allow_commands(&mut commands, extra_port, &config.allowed_ssh_cidrs);
        }
    }

    for rule in &config.allowed_ports {
        commands.push(render_ufw_rule(rule));
    }

    commands.push(format!(
        "ufw default {} incoming",
        config.default_incoming.as_ufw_policy()
    ));
    commands.push(format!(
        "ufw default {} outgoing",
        config.default_outgoing.as_ufw_policy()
    ));
    commands.push("ufw --force enable".to_owned());

    commands
}

fn push_ufw_ssh_allow_commands(commands: &mut Vec<String>, port: u16, cidrs: &[String]) {
    if cidrs.is_empty() {
        commands.push(format!("ufw allow {port}/tcp comment 'ssh'"));
    } else {
        for cidr in cidrs {
            commands.push(format!(
                "ufw allow from {} to any port {port} proto tcp comment 'ssh'",
                cidr.trim()
            ));
        }
    }
}

fn render_ufw_ssh_delete_commands(port: u16, cidrs: &[String]) -> Vec<String> {
    if cidrs.is_empty() {
        vec![format!("ufw --force delete allow {port}/tcp")]
    } else {
        cidrs
            .iter()
            .map(|cidr| {
                format!(
                    "ufw --force delete allow from {} to any port {port} proto tcp",
                    cidr.trim()
                )
            })
            .collect()
    }
}

fn render_ufw_rule(rule: &FirewallRule) -> String {
    let proto = rule.protocol.as_str();
    let mut cmd = if let Some(cidr) = &rule.source_cidr {
        format!(
            "ufw allow from {} to any port {} proto {proto}",
            cidr.trim(),
            rule.port
        )
    } else {
        format!("ufw allow {}/{proto}", rule.port)
    };
    if let Some(comment) = &rule.comment {
        let trimmed = comment.trim();
        if !trimmed.is_empty() {
            let _ = write!(cmd, " comment {}", shell_quote(trimmed));
        }
    }
    cmd
}

/// Render an atomic `nftables` ruleset with SSH allowed before default drop.
#[must_use]
pub fn render_nftables_ruleset(config: &FirewallConfig) -> String {
    render_nftables_ruleset_with_extra_ssh_port(config, None)
}

/// Render an atomic `nftables` ruleset, optionally keeping an additional
/// transition SSH port open alongside `config.ssh_port`.
#[must_use]
pub fn render_nftables_ruleset_with_extra_ssh_port(
    config: &FirewallConfig,
    extra_ssh_port: Option<u16>,
) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "#!/usr/sbin/nft -f");
    let _ = writeln!(out, "# Managed by foundation_deployment_baremetal");
    let _ = writeln!(out, "table inet ewe_filter");
    let _ = writeln!(out, "delete table inet ewe_filter");
    let _ = writeln!(out, "table inet ewe_filter {{");
    let _ = writeln!(out, "    chain input {{");
    let _ = writeln!(
        out,
        "        type filter hook input priority 0; policy {};",
        config.default_incoming.as_nft_policy()
    );
    let _ = writeln!(out, "        iif \"lo\" accept");
    let _ = writeln!(out, "        ct state established,related accept");

    write_nft_ssh_rules(&mut out, config.ssh_port, &config.allowed_ssh_cidrs);
    if let Some(extra_port) = extra_ssh_port {
        if extra_port != config.ssh_port {
            write_nft_ssh_rules(&mut out, extra_port, &config.allowed_ssh_cidrs);
        }
    }

    for rule in &config.allowed_ports {
        let proto = rule.protocol.as_str();
        if let Some(cidr) = &rule.source_cidr {
            let trimmed = cidr.trim();
            let family = cidr_nft_family(trimmed);
            let _ = writeln!(
                out,
                "        {family} saddr {trimmed} {proto} dport {} accept",
                rule.port
            );
        } else {
            let _ = writeln!(out, "        {proto} dport {} accept", rule.port);
        }
    }

    let _ = writeln!(out, "    }}");
    let _ = writeln!(out, "    chain forward {{");
    let _ = writeln!(
        out,
        "        type filter hook forward priority 0; policy {};",
        config.forward_policy.as_nft_policy()
    );
    let _ = writeln!(out, "        ct state established,related accept");
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out, "    chain output {{");
    let _ = writeln!(
        out,
        "        type filter hook output priority 0; policy {};",
        config.default_outgoing.as_nft_policy()
    );
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out, "}}");
    out
}

fn write_nft_ssh_rules(out: &mut String, port: u16, cidrs: &[String]) {
    if cidrs.is_empty() {
        let _ = writeln!(out, "        tcp dport {port} accept");
    } else {
        for cidr in cidrs {
            let trimmed = cidr.trim();
            let family = cidr_nft_family(trimmed);
            let _ = writeln!(
                out,
                "        {family} saddr {trimmed} tcp dport {port} accept"
            );
        }
    }
}

fn cidr_nft_family(cidr: &str) -> &'static str {
    if cidr.contains(':') {
        "ip6"
    } else {
        "ip"
    }
}

/// Apply host firewall rules using the selected backend (`ufw` or `nftables`).
///
/// # Errors
/// Returns an error when configuration is invalid, the SSH service is missing,
/// a firewall command fails, or the task is cancelled.
pub async fn run(
    ctx: &Ctx,
    target: &BaremetalTarget,
    config: &FirewallConfig,
    cancellation: &Cancellation,
) -> BaremetalResult<()> {
    run_with_extra_ssh_port(ctx, target, config, None, cancellation).await
}

/// Apply host firewall rules while optionally keeping `extra_ssh_port` open
/// during an anti-lockout SSH port migration.
///
/// # Errors
/// Returns an error when configuration is invalid, the SSH service is missing,
/// a firewall command fails, or the task is cancelled.
#[allow(clippy::unused_async)]
pub async fn run_with_extra_ssh_port(
    ctx: &Ctx,
    target: &BaremetalTarget,
    config: &FirewallConfig,
    extra_ssh_port: Option<u16>,
    cancellation: &Cancellation,
) -> BaremetalResult<()> {
    check_cancelled(STEP_NAME, cancellation)?;
    target.validate()?;
    config.validate()?;
    let service = BaremetalSshService::from_ctx(ctx)?;
    let host = target.to_key_only_ssh_host();

    match config.backend {
        FirewallBackend::Ufw => {
            let commands = render_ufw_commands_with_extra_ssh_port(config, extra_ssh_port);
            info!(host = %target.host, count = commands.len(), "applying ufw firewall rules");
            for cmd_str in commands {
                check_cancelled(STEP_NAME, cancellation)?;
                run_firewall_cmd(service.as_ref(), target, config, &host, &cmd_str)?;
            }
        }
        FirewallBackend::Nftables => {
            let ruleset = render_nftables_ruleset_with_extra_ssh_port(config, extra_ssh_port);
            let path = shell_quote(&config.nftables_config_path);
            let tmp_path_raw = format!("{}.tmp", config.nftables_config_path);
            let tmp_path = shell_quote(&tmp_path_raw);
            info!(host = %target.host, path = %config.nftables_config_path, "applying nftables ruleset");

            let write_script = format!("printf '%s' {} > {tmp_path}", shell_quote(&ruleset));
            run_firewall_cmd(service.as_ref(), target, config, &host, &write_script)?;

            check_cancelled(STEP_NAME, cancellation)?;
            let check_script = format!("nft -c -f {tmp_path}");
            if let Err(err) =
                run_firewall_cmd(service.as_ref(), target, config, &host, &check_script)
            {
                let cleanup_script = format!("rm -f {tmp_path}");
                let _ = service.execute(
                    STEP_NAME,
                    &host,
                    &privileged_command(target.should_use_sudo(), &cleanup_script),
                );
                return Err(err);
            }

            check_cancelled(STEP_NAME, cancellation)?;
            let mv_script = format!("mv -f {tmp_path} {path}");
            run_firewall_cmd(service.as_ref(), target, config, &host, &mv_script)?;

            check_cancelled(STEP_NAME, cancellation)?;
            let apply_script = format!("nft -f {path}");
            run_firewall_cmd(service.as_ref(), target, config, &host, &apply_script)?;

            check_cancelled(STEP_NAME, cancellation)?;
            run_firewall_cmd(
                service.as_ref(),
                target,
                config,
                &host,
                "systemctl enable --now nftables",
            )?;
        }
    }

    Ok(())
}

/// Open `port/tcp` in the firewall while keeping the current connection port open.
///
/// # Errors
/// Returns an error when configuration is invalid, the SSH service is missing,
/// a firewall command fails, or the task is cancelled.
#[allow(clippy::unused_async)]
pub async fn allow_ssh_port(
    ctx: &Ctx,
    target: &BaremetalTarget,
    config: &FirewallConfig,
    port: u16,
    cancellation: &Cancellation,
) -> BaremetalResult<()> {
    check_cancelled(STEP_NAME, cancellation)?;
    target.validate()?;
    config.validate()?;
    let service = BaremetalSshService::from_ctx(ctx)?;
    let host = target.to_key_only_ssh_host();

    match config.backend {
        FirewallBackend::Ufw => {
            let mut commands = Vec::new();
            push_ufw_ssh_allow_commands(&mut commands, port, &config.allowed_ssh_cidrs);
            info!(host = %target.host, port, "opening target SSH port in ufw before sshd reload");
            for cmd_str in commands {
                check_cancelled(STEP_NAME, cancellation)?;
                run_firewall_cmd(service.as_ref(), target, config, &host, &cmd_str)?;
            }
            Ok(())
        }
        FirewallBackend::Nftables => {
            let mut migrated = config.clone();
            migrated.ssh_port = port;
            run_with_extra_ssh_port(ctx, target, &migrated, Some(target.port), cancellation).await
        }
    }
}

/// Remove a previous SSH port from the firewall after the new port is verified.
///
/// # Errors
/// Returns an error when configuration is invalid, the SSH service is missing,
/// a firewall command fails, or the task is cancelled.
#[allow(clippy::unused_async)]
pub async fn remove_ssh_port(
    ctx: &Ctx,
    target: &BaremetalTarget,
    config: &FirewallConfig,
    old_port: u16,
    cancellation: &Cancellation,
) -> BaremetalResult<()> {
    check_cancelled(STEP_NAME, cancellation)?;
    target.validate()?;
    config.validate()?;
    let service = BaremetalSshService::from_ctx(ctx)?;
    let host = target.to_key_only_ssh_host();

    match config.backend {
        FirewallBackend::Ufw => {
            let commands = render_ufw_ssh_delete_commands(old_port, &config.allowed_ssh_cidrs);
            info!(host = %target.host, old_port, "removing previous SSH port from ufw");
            for cmd_str in commands {
                check_cancelled(STEP_NAME, cancellation)?;
                run_firewall_cmd(service.as_ref(), target, config, &host, &cmd_str)?;
            }
            Ok(())
        }
        FirewallBackend::Nftables => {
            run_with_extra_ssh_port(ctx, target, config, None, cancellation).await
        }
    }
}

fn run_firewall_cmd(
    service: &BaremetalSshService,
    target: &BaremetalTarget,
    config: &FirewallConfig,
    host: &foundation_sshkit::Host,
    script: &str,
) -> BaremetalResult<()> {
    service
        .execute_checked(
            STEP_NAME,
            host,
            &privileged_command(target.should_use_sudo(), script),
            target.max_error_stderr_bytes,
        )
        .map_err(|err| BaremetalError::FirewallFailed {
            host: target.host.clone(),
            backend: config.backend.as_str().to_owned(),
            details: err.to_string(),
        })?;
    Ok(())
}
