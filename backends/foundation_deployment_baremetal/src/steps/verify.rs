//! Read-only bare-metal host verification audit.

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
    /// Effective listening `port` from `sshd -T`.
    pub ssh_port: Option<u16>,
    /// Whether the inspected firewall backend is active.
    pub firewall_active: bool,
    /// Firewall backend inspected during the audit.
    pub firewall_backend: FirewallBackend,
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
    /// List of failed audit expectations. Empty means all checks passed.
    pub issues: Vec<String>,
}

impl BaremetalAuditReport {
    /// Return `true` when the audit recorded no failing issues.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.issues.is_empty()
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

    info!(host = %target.host, "running read-only bare-metal host audit");

    let sshd_res = service.execute(
        STEP_NAME,
        &host,
        &privileged_command(target.use_sudo, "sshd -T"),
    )?;
    let (password_authentication, permit_root_login, kbd_interactive_authentication, ssh_port) =
        if sshd_res.is_success() {
            parse_sshd_t(&sshd_res.stdout)
        } else {
            (None, None, None, None)
        };

    check_cancelled(STEP_NAME, cancellation)?;
    let firewall_active = match expectations.firewall_backend {
        FirewallBackend::Ufw => {
            let res = service.execute(
                STEP_NAME,
                &host,
                &privileged_command(target.use_sudo, "ufw status"),
            )?;
            res.is_success() && res.stdout.lines().any(|l| l.trim().eq_ignore_ascii_case("status: active"))
        }
        FirewallBackend::Nftables => {
            let res = service.execute(
                STEP_NAME,
                &host,
                &privileged_command(target.use_sudo, "nft list ruleset"),
            )?;
            res.is_success() && res.stdout.contains("table inet ewe_filter")
        }
    };

    check_cancelled(STEP_NAME, cancellation)?;
    let devices_res = service.execute(
        STEP_NAME,
        &host,
        &privileged_command(
            target.use_sudo,
            "test -e /dev/kvm && echo kvm=ok || echo kvm=missing; test -e /dev/net/tun && echo tun=ok || echo tun=missing",
        ),
    )?;
    let kvm_available = devices_res.stdout.lines().any(|l| l.trim() == "kvm=ok");
    let tun_available = devices_res.stdout.lines().any(|l| l.trim() == "tun=ok");

    check_cancelled(STEP_NAME, cancellation)?;
    let docker_res = service.execute(
        STEP_NAME,
        &host,
        &privileged_command(target.use_sudo, "systemctl is-active docker"),
    )?;
    let docker_active = docker_res.is_success() && docker_res.stdout.trim() == "active";

    check_cancelled(STEP_NAME, cancellation)?;
    let resources_res = service.execute(
        STEP_NAME,
        &host,
        &privileged_command(
            target.use_sudo,
            "printf 'cpu=%s\\n' \"$(nproc)\"; awk '/MemTotal/ {printf \"mem_mib=%d\\n\", int($2/1024)}' /proc/meminfo; df -h / | tail -n 1 | awk '{printf \"disk=%s/%s (%s)\\n\", $3, $2, $5}'",
        ),
    )?;
    let (cpu_cores, memory_total_mib, disk_summary) = parse_resources(&resources_res.stdout);

    let mut report = BaremetalAuditReport {
        host: target.host.clone(),
        password_authentication,
        permit_root_login,
        kbd_interactive_authentication,
        ssh_port,
        firewall_active,
        firewall_backend: expectations.firewall_backend,
        kvm_available,
        tun_available,
        docker_active,
        cpu_cores,
        memory_total_mib,
        disk_summary,
        issues: Vec::new(),
    };
    report.issues = collect_issues(expectations, &report);

    Ok(report)
}

fn collect_issues(
    expectations: &BaremetalAuditExpectations,
    report: &BaremetalAuditReport,
) -> Vec<String> {
    let mut issues = Vec::new();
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

fn parse_sshd_t(stdout: &str) -> (Option<String>, Option<String>, Option<String>, Option<u16>) {
    let mut password_auth = None;
    let mut permit_root = None;
    let mut kbd_interactive = None;
    let mut port = None;

    for line in stdout.lines() {
        let mut parts = line.split_whitespace();
        let Some(key) = parts.next() else {
            continue;
        };
        let Some(value) = parts.next() else {
            continue;
        };
        match key.to_ascii_lowercase().as_str() {
            "passwordauthentication" => password_auth = Some(value.to_ascii_lowercase()),
            "permitrootlogin" => permit_root = Some(value.to_ascii_lowercase()),
            "kbdinteractiveauthentication" => kbd_interactive = Some(value.to_ascii_lowercase()),
            "port" if port.is_none() => {
                port = value.parse::<u16>().ok();
            }
            _ => {}
        }
    }

    (password_auth, permit_root, kbd_interactive, port)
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
