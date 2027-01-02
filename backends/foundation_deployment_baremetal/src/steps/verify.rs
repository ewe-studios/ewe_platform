//! Read-only bare-metal host verification audit.

use std::fmt::Write as _;

use foundation_context::Ctx;
use foundation_tasks::Cancellation;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::config::{BaremetalTarget, FirewallBackend};
use crate::error::{BaremetalError, BaremetalResult};
use crate::service::BaremetalSshService;
use crate::steps::{check_cancelled, privileged_command};

const STEP_NAME: &str = "verify";

/// Expected host properties checked during a read-only audit.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct BaremetalAuditExpectations {
    /// Firewall backend to inspect (`ufw` or `nftables`).
    pub firewall_backend: FirewallBackend,
    /// Optional expected effective SSH listening port from `sshd -T`.
    pub expected_ssh_port: Option<u16>,
    /// Require `passwordauthentication no` in effective `sshd -T` output.
    pub require_password_auth_disabled: bool,
    /// Require the configured firewall backend to report active status.
    pub require_firewall_active: bool,
    /// Require `/dev/kvm` to exist on the host.
    pub require_kvm: bool,
    /// Require `/dev/net/tun` to exist on the host.
    pub require_tun: bool,
    /// Require the `docker` systemd service to report `active`.
    pub require_docker: bool,
}

impl Default for BaremetalAuditExpectations {
    fn default() -> Self {
        Self {
            firewall_backend: FirewallBackend::Ufw,
            expected_ssh_port: None,
            require_password_auth_disabled: true,
            require_firewall_active: true,
            require_kvm: true,
            require_tun: true,
            require_docker: true,
        }
    }
}

/// Structured read-only audit report for a bare-metal Linux host.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct BaremetalAuditReport {
    /// Audited target host name or address.
    pub host: String,
    /// Effective `passwordauthentication` value from `sshd -T`.
    pub password_authentication: Option<String>,
    /// Effective `permitrootlogin` value from `sshd -T`.
    pub permit_root_login: Option<String>,
    /// Effective `kbdinteractiveauthentication` value from `sshd -T`.
    pub kbd_interactive_authentication: Option<String>,
    /// First effective listening `port` from `sshd -T`.
    pub ssh_port: Option<u16>,
    /// All effective listening `port` directives from `sshd -T`.
    pub ssh_ports: Vec<u16>,
    /// Whether the inspected firewall backend is active.
    pub firewall_active: bool,
    /// Firewall backend inspected during the audit.
    pub firewall_backend: FirewallBackend,
    /// Allowed inbound ports parsed from the active firewall rules.
    pub firewall_allowed_ports: Vec<String>,
    /// Whether `/dev/kvm` exists on the host.
    pub kvm_available: bool,
    /// Whether `/dev/net/tun` exists on the host.
    pub tun_available: bool,
    /// Whether the `docker` service is active.
    pub docker_active: bool,
    /// Logical Central Processing Unit (CPU) core count from `nproc`.
    pub cpu_cores: Option<u32>,
    /// Total Random Access Memory (RAM) in mebibytes (MiB).
    pub memory_total_mib: Option<u64>,
    /// Root filesystem usage summary from `df -h /`.
    pub disk_summary: Option<String>,
    /// Full effective `sshd -T` output for detailed diagnostics.
    pub sshd_raw_output: String,
    /// Full firewall status or ruleset output for detailed diagnostics.
    pub firewall_raw_output: String,
    /// Exact device permission lines from `ls -l /dev/kvm /dev/net/tun`.
    pub device_permissions: Option<String>,
    /// Docker version string from `docker --version`.
    pub docker_version: Option<String>,
    /// Raw system resource output lines for detailed diagnostics.
    pub resources_raw_output: String,
    /// List of failed audit expectations. Empty means all checks passed.
    pub issues: Vec<String>,
}

impl BaremetalAuditReport {
    /// Return `true` when the audit recorded no failing issues.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.issues.is_empty()
    }

    /// Format a structured summary report suitable for standard output.
    #[must_use]
    pub fn format_summary(&self) -> String {
        self.format_report(false, &[])
    }

    /// Format a structured report, optionally including detailed diagnostics and step logs.
    #[must_use]
    pub fn format_report(&self, detailed: bool, steps: &[String]) -> String {
        let mut out = String::new();
        let status = if self.is_ok() { "PASS" } else { "FAIL" };
        let ssh_port = if self.ssh_ports.is_empty() {
            self.ssh_port
                .map_or_else(|| "unknown".to_owned(), |port| port.to_string())
        } else {
            self.ssh_ports
                .iter()
                .map(u16::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        };
        let password_auth = self.password_authentication.as_deref().unwrap_or("unknown");
        let permit_root = self.permit_root_login.as_deref().unwrap_or("unknown");
        let fw_state = if self.firewall_active {
            "active"
        } else {
            "inactive"
        };
        let allowed_ports = if self.firewall_allowed_ports.is_empty() {
            "none".to_owned()
        } else {
            self.firewall_allowed_ports.join(", ")
        };
        let kvm_state = if self.kvm_available { "ok" } else { "missing" };
        let tun_state = if self.tun_available { "ok" } else { "missing" };
        let docker_state = if self.docker_active {
            "active"
        } else {
            "inactive"
        };
        let cpu = self
            .cpu_cores
            .map_or_else(|| "unknown".to_owned(), |cores| format!("{cores} cores"));
        let ram = self
            .memory_total_mib
            .map_or_else(|| "unknown".to_owned(), |mib| format!("{mib} MiB"));
        let disk = self.disk_summary.as_deref().unwrap_or("unknown");

        let _ = writeln!(out, "Bare-metal Host Report: {status}");
        let _ = writeln!(out, "  Host: {}", self.host);
        let _ = writeln!(out, "  SSH Port: {ssh_port}");
        let _ = writeln!(
            out,
            "  SSH Hardening: PasswordAuthentication={password_auth}, PermitRootLogin={permit_root}"
        );
        let _ = writeln!(
            out,
            "  Firewall: {} ({fw_state}) | Allowed ports: {allowed_ports}",
            self.firewall_backend.as_str()
        );
        let _ = writeln!(
            out,
            "  Devices: /dev/kvm={kvm_state}, /dev/net/tun={tun_state}"
        );
        let _ = writeln!(out, "  Docker: {docker_state}");
        let _ = writeln!(out, "  Resources: CPU={cpu}, RAM={ram}, Disk={disk}");
        let _ = writeln!(out, "  Result: {status}");

        if !self.issues.is_empty() {
            let _ = writeln!(out, "  Issues:");
            for issue in &self.issues {
                let _ = writeln!(out, "    - {issue}");
            }
        }

        if detailed {
            let _ = writeln!(out);
            let _ = writeln!(out, "Detailed Diagnostics:");
            if !steps.is_empty() {
                let _ = writeln!(out, "  Steps:");
                for (index, step) in steps.iter().enumerate() {
                    let _ = writeln!(out, "    {}. {step}", index + 1);
                }
            }
            write_indented_block(&mut out, "Effective sshd -T:", &self.sshd_raw_output);
            write_indented_block(
                &mut out,
                "Firewall Status / Rules:",
                &self.firewall_raw_output,
            );
            write_indented_block(
                &mut out,
                "Device Permissions:",
                self.device_permissions.as_deref().unwrap_or("(unavailable)"),
            );
            write_indented_block(
                &mut out,
                "Docker Version:",
                self.docker_version.as_deref().unwrap_or("(unavailable)"),
            );
            write_indented_block(&mut out, "System Resources:", &self.resources_raw_output);
        }

        out
    }
}

fn write_indented_block(out: &mut String, heading: &str, body: &str) {
    let _ = writeln!(out, "  {heading}");
    let trimmed = body.trim();
    if trimmed.is_empty() {
        let _ = writeln!(out, "    (empty)");
        return;
    }
    for line in trimmed.lines() {
        let _ = writeln!(out, "    {line}");
    }
}

/// Return [`BaremetalError::VerificationFailed`] when `report` contains any issue.
///
/// # Errors
/// Returns [`BaremetalError::VerificationFailed`] if `report.issues` is non-empty.
pub fn ensure_passed(report: &BaremetalAuditReport) -> BaremetalResult<()> {
    if report.is_ok() {
        return Ok(());
    }
    Err(BaremetalError::VerificationFailed {
        host: report.host.clone(),
        issues: report.issues.clone(),
    })
}

/// Run a read-only audit against `target` and return a [`BaremetalAuditReport`].
///
/// # Errors
/// Returns an error when configuration is invalid, the SSH service is missing,
/// a transport failure occurs, or the task is cancelled.
#[allow(clippy::unused_async)]
pub async fn run(
    ctx: &Ctx,
    target: &BaremetalTarget,
    expectations: &BaremetalAuditExpectations,
    cancellation: &Cancellation,
) -> BaremetalResult<BaremetalAuditReport> {
    check_cancelled(STEP_NAME, cancellation)?;
    target.validate()?;
    let service = BaremetalSshService::from_ctx(ctx)?;
    let host = target.to_key_only_ssh_host();
    let use_sudo = target.should_use_sudo();

    info!(host = %target.host, "running read-only bare-metal host audit");

    let sshd_res = service.execute(STEP_NAME, &host, &privileged_command(use_sudo, "sshd -T"))?;
    let (password_authentication, permit_root_login, kbd_interactive_authentication, ssh_ports) =
        if sshd_res.is_success() {
            parse_sshd_t(&sshd_res.stdout)
        } else {
            (None, None, None, Vec::new())
        };
    let ssh_port = ssh_ports.first().copied();
    let sshd_raw_output = sshd_res.stdout.trim().to_owned();

    check_cancelled(STEP_NAME, cancellation)?;
    let (firewall_active, firewall_allowed_ports, firewall_raw_output) =
        probe_firewall(service.as_ref(), &host, use_sudo, expectations.firewall_backend)?;

    check_cancelled(STEP_NAME, cancellation)?;
    let devices_res = service.execute(
        STEP_NAME,
        &host,
        &privileged_command(
            use_sudo,
            "test -e /dev/kvm && echo kvm=ok || echo kvm=missing; test -e /dev/net/tun && echo tun=ok || echo tun=missing",
        ),
    )?;
    let kvm_available = devices_res.stdout.lines().any(|l| l.trim() == "kvm=ok");
    let tun_available = devices_res.stdout.lines().any(|l| l.trim() == "tun=ok");

    check_cancelled(STEP_NAME, cancellation)?;
    let device_perms_res = service.execute(
        STEP_NAME,
        &host,
        &privileged_command(use_sudo, "ls -l /dev/kvm /dev/net/tun 2>/dev/null || true"),
    )?;
    let device_permissions = non_empty_trimmed(&device_perms_res.stdout);

    check_cancelled(STEP_NAME, cancellation)?;
    let docker_res = service.execute(
        STEP_NAME,
        &host,
        &privileged_command(use_sudo, "systemctl is-active docker"),
    )?;
    let docker_active = docker_res.is_success() && docker_res.stdout.trim() == "active";

    check_cancelled(STEP_NAME, cancellation)?;
    let docker_ver_res = service.execute(
        STEP_NAME,
        &host,
        &privileged_command(use_sudo, "docker --version 2>/dev/null || true"),
    )?;
    let docker_version = non_empty_trimmed(&docker_ver_res.stdout);

    check_cancelled(STEP_NAME, cancellation)?;
    let resources_res = service.execute(
        STEP_NAME,
        &host,
        &privileged_command(
            use_sudo,
            "printf 'cpu=%s\\n' \"$(nproc)\"; awk '/MemTotal/ {printf \"mem_mib=%d\\n\", int($2/1024)}' /proc/meminfo; df -h / | tail -n 1 | awk '{printf \"disk=%s/%s (%s)\\n\", $3, $2, $5}'",
        ),
    )?;
    let (cpu_cores, memory_total_mib, disk_summary) = parse_resources(&resources_res.stdout);
    let resources_raw_output = resources_res.stdout.trim().to_owned();

    let mut report = BaremetalAuditReport {
        host: target.host.clone(),
        password_authentication,
        permit_root_login,
        kbd_interactive_authentication,
        ssh_port,
        ssh_ports,
        firewall_active,
        firewall_backend: expectations.firewall_backend,
        firewall_allowed_ports,
        kvm_available,
        tun_available,
        docker_active,
        cpu_cores,
        memory_total_mib,
        disk_summary,
        sshd_raw_output,
        firewall_raw_output,
        device_permissions,
        docker_version,
        resources_raw_output,
        issues: Vec::new(),
    };
    report.issues = collect_issues(expectations, &report);

    Ok(report)
}

fn probe_firewall(
    service: &BaremetalSshService,
    host: &foundation_sshkit::Host,
    use_sudo: bool,
    backend: FirewallBackend,
) -> BaremetalResult<(bool, Vec<String>, String)> {
    match backend {
        FirewallBackend::Ufw => {
            let res =
                service.execute(STEP_NAME, host, &privileged_command(use_sudo, "ufw status"))?;
            let active = res.is_success()
                && res
                    .stdout
                    .lines()
                    .any(|l| l.trim().eq_ignore_ascii_case("status: active"));
            let ports = if res.is_success() {
                parse_ufw_allowed_ports(&res.stdout)
            } else {
                Vec::new()
            };
            Ok((active, ports, res.stdout.trim().to_owned()))
        }
        FirewallBackend::Nftables => {
            let res = service.execute(
                STEP_NAME,
                host,
                &privileged_command(use_sudo, "nft list ruleset"),
            )?;
            let active = res.is_success() && res.stdout.contains("table inet ewe_filter");
            let ports = if res.is_success() {
                parse_nft_allowed_ports(&res.stdout)
            } else {
                Vec::new()
            };
            Ok((active, ports, res.stdout.trim().to_owned()))
        }
    }
}

fn non_empty_trimmed(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

fn collect_issues(
    expectations: &BaremetalAuditExpectations,
    report: &BaremetalAuditReport,
) -> Vec<String> {
    let mut issues = Vec::new();
    if let Some(expected_port) = expectations.expected_ssh_port {
        if report.ssh_ports.as_slice() != [expected_port] {
            issues.push(format!(
                "sshd ports are {:?}, expected [{expected_port}]",
                report.ssh_ports
            ));
        }
    }
    if expectations.require_password_auth_disabled
        && report.password_authentication.as_deref() != Some("no")
    {
        issues.push(format!(
            "sshd passwordauthentication is {:?}, expected \"no\"",
            report.password_authentication
        ));
    }
    if expectations.require_firewall_active && !report.firewall_active {
        issues.push(format!(
            "firewall backend '{}' is not active",
            expectations.firewall_backend.as_str()
        ));
    }
    if expectations.require_kvm && !report.kvm_available {
        issues.push("/dev/kvm is missing".to_owned());
    }
    if expectations.require_tun && !report.tun_available {
        issues.push("/dev/net/tun is missing".to_owned());
    }
    if expectations.require_docker && !report.docker_active {
        issues.push("docker service is not active".to_owned());
    }
    issues
}

fn parse_ufw_allowed_ports(stdout: &str) -> Vec<String> {
    let mut ports = Vec::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if !trimmed.contains("ALLOW") {
            continue;
        }
        if let Some(target) = trimmed.split_whitespace().next() {
            let token = target.to_owned();
            if !ports.contains(&token) {
                ports.push(token);
            }
        }
    }
    ports
}

fn parse_nft_allowed_ports(stdout: &str) -> Vec<String> {
    let mut ports = Vec::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if !trimmed.contains("dport") || !trimmed.contains("accept") {
            continue;
        }
        let tokens: Vec<&str> = trimmed.split_whitespace().collect();
        for window in tokens.windows(3) {
            if matches!(window[0], "tcp" | "udp") && window[1] == "dport" {
                let entry = format!("{}/{}", window[2], window[0]);
                if !ports.contains(&entry) {
                    ports.push(entry);
                }
            }
        }
    }
    ports
}

fn parse_sshd_t(stdout: &str) -> (Option<String>, Option<String>, Option<String>, Vec<u16>) {
    let mut password_auth = None;
    let mut permit_root = None;
    let mut kbd_interactive = None;
    let mut ports = Vec::new();

    for line in stdout.lines() {
        let mut tokens = line.split_whitespace();
        let Some(key) = tokens.next() else {
            continue;
        };
        let Some(value) = tokens.next() else {
            continue;
        };
        match key.to_ascii_lowercase().as_str() {
            "passwordauthentication" => password_auth = Some(value.to_ascii_lowercase()),
            "permitrootlogin" => permit_root = Some(value.to_ascii_lowercase()),
            "kbdinteractiveauthentication" => kbd_interactive = Some(value.to_ascii_lowercase()),
            "port" => {
                if let Ok(parsed) = value.parse::<u16>() {
                    if !ports.contains(&parsed) {
                        ports.push(parsed);
                    }
                }
            }
            _ => {}
        }
    }

    (password_auth, permit_root, kbd_interactive, ports)
}

fn parse_resources(stdout: &str) -> (Option<u32>, Option<u64>, Option<String>) {
    let mut cpu = None;
    let mut mem = None;
    let mut disk = None;

    for line in stdout.lines() {
        let trimmed = line.trim();
        if let Some(val) = trimmed.strip_prefix("cpu=") {
            cpu = val.trim().parse::<u32>().ok();
        } else if let Some(val) = trimmed.strip_prefix("mem_mib=") {
            mem = val.trim().parse::<u64>().ok();
        } else if let Some(val) = trimmed.strip_prefix("disk=") {
            if !val.trim().is_empty() {
                disk = Some(val.trim().to_owned());
            }
        }
    }

    (cpu, mem, disk)
}
