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
    let mut commands = Vec::new();

    if config.allowed_ssh_cidrs.is_empty() {
        commands.push(format!("ufw allow {}/tcp comment 'ssh'", config.ssh_port));
    } else {
        for cidr in &config.allowed_ssh_cidrs {
            commands.push(format!(
                "ufw allow from {} to any port {} proto tcp comment 'ssh'",
                cidr.trim(),
                config.ssh_port
            ));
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

    if config.allowed_ssh_cidrs.is_empty() {
        let _ = writeln!(out, "        tcp dport {} accept", config.ssh_port);
    } else {
        for cidr in &config.allowed_ssh_cidrs {
            let trimmed = cidr.trim();
            let family = cidr_nft_family(trimmed);
            let _ = writeln!(
                out,
                "        {family} saddr {trimmed} tcp dport {} accept",
                config.ssh_port
            );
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
    let _ = writeln!(out, "        type filter hook forward priority 0; policy drop;");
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
#[allow(clippy::unused_async)]
pub async fn run(
    ctx: &Ctx,
    target: &BaremetalTarget,
    config: &FirewallConfig,
    cancellation: &Cancellation,
) -> BaremetalResult<()> {
    check_cancelled(STEP_NAME, cancellation)?;
    target.validate()?;
    config.validate()?;
    let service = BaremetalSshService::from_ctx(ctx)?;
    let host = target.to_key_only_ssh_host();

    match config.backend {
        FirewallBackend::Ufw => {
            let commands = render_ufw_commands(config);
            info!(host = %target.host, count = commands.len(), "applying ufw firewall rules");
            for cmd_str in commands {
                check_cancelled(STEP_NAME, cancellation)?;
                service
                    .execute_checked(
                        STEP_NAME,
                        &host,
                        &privileged_command(target.use_sudo, &cmd_str),
                        target.max_error_stderr_bytes,
                    )
                    .map_err(|err| BaremetalError::FirewallFailed {
                        host: target.host.clone(),
                        backend: config.backend.as_str().to_owned(),
                        details: err.to_string(),
                    })?;
            }
        }
        FirewallBackend::Nftables => {
            let ruleset = render_nftables_ruleset(config);
            let path = shell_quote(&config.nftables_config_path);
            info!(host = %target.host, path = %config.nftables_config_path, "applying nftables ruleset");

            let write_script = format!("printf '%s' {} > {path}", shell_quote(&ruleset));
            run_firewall_cmd(service.as_ref(), target, config, &host, &write_script)?;

            check_cancelled(STEP_NAME, cancellation)?;
            let check_script = format!("nft -c -f {path}");
            run_firewall_cmd(service.as_ref(), target, config, &host, &check_script)?;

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
            &privileged_command(target.use_sudo, script),
            target.max_error_stderr_bytes,
        )
        .map_err(|err| BaremetalError::FirewallFailed {
            host: target.host.clone(),
            backend: config.backend.as_str().to_owned(),
            details: err.to_string(),
        })?;
    Ok(())
}
