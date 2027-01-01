//! Mock Secure Shell (SSH) backend tests for bare-metal provisioning, hardening,
//! firewall lockdown, host auditing, and `foundation_tasks` registration.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use foundation_context::Ctx;
use foundation_deployment_baremetal::steps::{firewall, provision, sshd_hardening, verify};
use foundation_deployment_baremetal::{
    task_set, BaremetalAuditExpectations, BaremetalError, BaremetalProvisionConfig,
    BaremetalSshService, BaremetalTarget, FirewallBackend, FirewallConfig, FirewallRule,
    RootLoginPolicy, SshHardeningConfig,
};
use foundation_sshkit::{Backend, Command, CommandResult, Host, SshKitResult};
use foundation_tasks::{Cancellation, TaskError, TaskRunner};

#[derive(Debug, Clone)]
struct RecordedCall {
    host: String,
    port: u16,
    user: String,
    has_password: bool,
    command: String,
}

type Responder = Box<dyn Fn(&Host, &str) -> CommandResult + Send + Sync>;

struct MockSshBackend {
    calls: Mutex<Vec<RecordedCall>>,
    responder: Responder,
}

impl MockSshBackend {
    fn new(responder: impl Fn(&Host, &str) -> CommandResult + Send + Sync + 'static) -> Arc<Self> {
        Arc::new(Self {
            calls: Mutex::new(Vec::new()),
            responder: Box::new(responder),
        })
    }

    fn calls(&self) -> Vec<RecordedCall> {
        self.calls.lock().unwrap().clone()
    }
}

impl Backend for MockSshBackend {
    fn execute(&self, host: &Host, cmd: &Command) -> SshKitResult<CommandResult> {
        let rendered = cmd.to_shell_command();
        self.calls.lock().unwrap().push(RecordedCall {
            host: host.hostname.clone(),
            port: host.port,
            user: host.user.clone(),
            has_password: host.password.is_some(),
            command: rendered.clone(),
        });
        Ok((self.responder)(host, &rendered))
    }

    fn upload(&self, _host: &Host, _local: &Path, _remote: &Path) -> SshKitResult<()> {
        Ok(())
    }

    fn download(&self, _host: &Host, _remote: &Path, _local: &Path) -> SshKitResult<()> {
        Ok(())
    }
}

fn ok_result(host: &Host, stdout: &str) -> CommandResult {
    CommandResult {
        exit_code: 0,
        stdout: stdout.to_owned(),
        stderr: String::new(),
        runtime: Duration::from_millis(1),
        host: host.hostname.clone(),
    }
}

fn err_result(host: &Host, exit_code: i32, stderr: &str) -> CommandResult {
    CommandResult {
        exit_code,
        stdout: String::new(),
        stderr: stderr.to_owned(),
        runtime: Duration::from_millis(1),
        host: host.hostname.clone(),
    }
}

fn healthy_host_responder(host: &Host, cmd: &str) -> CommandResult {
    if cmd == "sshd -T" {
        return ok_result(
            host,
            "port 22\npasswordauthentication no\npermitrootlogin prohibit-password\nkbdinteractiveauthentication no\n",
        );
    }
    if cmd == "ufw status" {
        return ok_result(host, "Status: active\n\nTo Action From\n22/tcp ALLOW Anywhere\n");
    }
    if cmd.contains("echo kvm=ok") {
        return ok_result(host, "kvm=ok\ntun=ok\n");
    }
    if cmd == "systemctl is-active docker" {
        return ok_result(host, "active\n");
    }
    if cmd.contains("mem_mib=") {
        return ok_result(host, "cpu=16\nmem_mib=65536\ndisk=42G/900G (5%)\n");
    }
    ok_result(host, "")
}

#[test]
fn provision_enforces_anti_lockout_command_order() {
    let backend = MockSshBackend::new(healthy_host_responder);
    let ctx = Ctx::host();
    ctx.store(BaremetalSshService::new(backend.clone()));

    let target = BaremetalTarget::new("203.0.113.10")
        .with_password("initial-bootstrap-secret")
        .with_key_path("/tmp/id_ed25519")
        .with_authorized_public_key("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAITestKey user@host");

    let config = BaremetalProvisionConfig::new(target).with_firewall(
        FirewallConfig::default()
            .with_ssh_port(22)
            .with_allowed_port(FirewallRule::udp(51820).with_comment("wireguard")),
    );

    let report =
        futures_lite::future::block_on(provision::run(&ctx, &config, &Cancellation::new()))
            .expect("provision must succeed");
    assert!(report.is_ok());
    assert_eq!(report.cpu_cores, Some(16));
    assert_eq!(report.memory_total_mib, Some(65_536));

    let calls = backend.calls();
    let idx_install_keys = calls
        .iter()
        .position(|c| c.command.contains("authorized_keys"))
        .expect("authorized_keys install recorded");
    let idx_key_verify = calls
        .iter()
        .position(|c| c.command == "id -un")
        .expect("key-only verification recorded");
    let idx_write_dropin = calls
        .iter()
        .position(|c| c.command.contains("99-ewe-hardening.conf"))
        .expect("sshd drop-in write recorded");
    let idx_sshd_test = calls
        .iter()
        .position(|c| c.command == "sshd -t")
        .expect("sshd -t recorded");
    let idx_sshd_reload = calls
        .iter()
        .position(|c| c.command.contains("systemctl reload ssh"))
        .expect("sshd reload recorded");
    let idx_ufw_ssh = calls
        .iter()
        .position(|c| c.command.contains("ufw allow 22/tcp"))
        .expect("ufw ssh allow recorded");
    let idx_ufw_wg = calls
        .iter()
        .position(|c| c.command.contains("ufw allow 51820/udp"))
        .expect("ufw wireguard allow recorded");
    let idx_ufw_enable = calls
        .iter()
        .position(|c| c.command == "ufw --force enable")
        .expect("ufw enable recorded");
    let idx_kvm_udev = calls
        .iter()
        .position(|c| c.command.contains("99-kvm4all.rules"))
        .expect("kvm udev rule recorded");

    // Key install uses bootstrap password; key verification must NOT use password.
    assert_eq!(calls[idx_install_keys].host, "203.0.113.10");
    assert_eq!(calls[idx_install_keys].port, 22);
    assert_eq!(calls[idx_install_keys].user, "root");
    assert!(calls[idx_install_keys].has_password);
    assert!(!calls[idx_key_verify].has_password);

    // Anti-lockout ordering invariants:
    assert!(idx_install_keys < idx_key_verify);
    assert!(idx_key_verify < idx_write_dropin);
    assert!(idx_write_dropin < idx_sshd_test);
    assert!(idx_sshd_test < idx_sshd_reload);
    assert!(idx_sshd_reload < idx_ufw_ssh);
    assert!(idx_ufw_ssh < idx_ufw_wg);
    assert!(idx_ufw_wg < idx_ufw_enable);
    assert!(idx_ufw_enable < idx_kvm_udev);
}

#[test]
fn sshd_hardening_rolls_back_drop_in_and_skips_reload_when_sshd_t_fails() {
    let backend = MockSshBackend::new(|host, cmd| {
        if cmd == "sshd -t" {
            return err_result(
                host,
                255,
                "/etc/ssh/sshd_config.d/99-ewe-hardening.conf line 2: Bad configuration option",
            );
        }
        ok_result(host, "")
    });

    let ctx = Ctx::host();
    ctx.store(BaremetalSshService::new(backend.clone()));

    let target = BaremetalTarget::new("203.0.113.11");
    let ssh_cfg = SshHardeningConfig::default().with_permit_root_login(RootLoginPolicy::No);

    let err = futures_lite::future::block_on(sshd_hardening::run(
        &ctx,
        &target,
        &ssh_cfg,
        &Cancellation::new(),
    ))
    .expect_err("sshd -t failure must fail hardening");

    match err {
        BaremetalError::SshdValidationFailed { rolled_back, .. } => {
            assert!(rolled_back, "drop-in rollback must succeed");
        }
        other => panic!("expected SshdValidationFailed, got {other:?}"),
    }

    let calls = backend.calls();
    assert!(
        calls
            .iter()
            .any(|c| c.command == "rm -f '/etc/ssh/sshd_config.d/99-ewe-hardening.conf'"),
        "rollback must remove managed drop-in"
    );
    assert!(
        !calls.iter().any(|c| c.command.contains("systemctl reload")),
        "sshd reload must not run after failed sshd -t"
    );
}

#[test]
fn firewall_renders_and_applies_ufw_and_nftables_with_cidr_ssh_and_wireguard() {
    let ufw_cfg = FirewallConfig::default()
        .with_backend(FirewallBackend::Ufw)
        .with_ssh_port(2222)
        .with_allowed_ssh_cidr("198.51.100.0/24")
        .with_allowed_port(FirewallRule::udp(51820).with_comment("wireguard"));

    let ufw_cmds = firewall::render_ufw_commands(&ufw_cfg);
    assert_eq!(
        ufw_cmds,
        vec![
            "ufw allow from 198.51.100.0/24 to any port 2222 proto tcp comment 'ssh'",
            "ufw allow 51820/udp comment 'wireguard'",
            "ufw default deny incoming",
            "ufw default allow outgoing",
            "ufw --force enable",
        ]
    );

    let nft_cfg = FirewallConfig::default()
        .with_backend(FirewallBackend::Nftables)
        .with_ssh_port(2222)
        .with_allowed_ssh_cidr("198.51.100.0/24")
        .with_allowed_ssh_cidr("2001:db8::/32")
        .with_allowed_port(FirewallRule::udp(51820));

    let ruleset = firewall::render_nftables_ruleset(&nft_cfg);
    assert!(ruleset.contains("policy drop;"));
    assert!(ruleset.contains("ip saddr 198.51.100.0/24 tcp dport 2222 accept"));
    assert!(ruleset.contains("ip6 saddr 2001:db8::/32 tcp dport 2222 accept"));
    assert!(ruleset.contains("udp dport 51820 accept"));

    let backend = MockSshBackend::new(|host, _| ok_result(host, ""));
    let ctx = Ctx::host();
    ctx.store(BaremetalSshService::new(backend.clone()));
    let target = BaremetalTarget::new("203.0.113.12").with_port(2222);

    futures_lite::future::block_on(firewall::run(&ctx, &target, &nft_cfg, &Cancellation::new()))
        .expect("nftables apply must succeed");

    let calls = backend.calls();
    let idx_write = calls
        .iter()
        .position(|c| c.command.contains("/etc/nftables.conf"))
        .expect("nftables config write");
    let idx_check = calls
        .iter()
        .position(|c| c.command == "nft -c -f '/etc/nftables.conf'")
        .expect("nftables syntax check");
    let idx_apply = calls
        .iter()
        .position(|c| c.command == "nft -f '/etc/nftables.conf'")
        .expect("nftables apply");
    let idx_enable = calls
        .iter()
        .position(|c| c.command == "systemctl enable --now nftables")
        .expect("nftables service enable");
    assert!(idx_write < idx_check && idx_check < idx_apply && idx_apply < idx_enable);
}

#[test]
fn verify_audit_parses_passing_and_failing_hosts() {
    // Passing host
    let ok_backend = MockSshBackend::new(healthy_host_responder);
    let ok_ctx = Ctx::host();
    ok_ctx.store(BaremetalSshService::new(ok_backend));

    let target = BaremetalTarget::new("203.0.113.20");
    let expectations = BaremetalAuditExpectations::default();

    let report = futures_lite::future::block_on(verify::run(
        &ok_ctx,
        &target,
        &expectations,
        &Cancellation::new(),
    ))
    .expect("audit run succeeds");

    assert!(report.is_ok());
    assert_eq!(report.password_authentication.as_deref(), Some("no"));
    assert_eq!(
        report.permit_root_login.as_deref(),
        Some("prohibit-password")
    );
    assert_eq!(report.ssh_port, Some(22));
    assert!(report.firewall_active);
    assert!(report.kvm_available);
    assert!(report.tun_available);
    assert!(report.docker_active);
    assert_eq!(report.disk_summary.as_deref(), Some("42G/900G (5%)"));
    verify::ensure_passed(&report).expect("passing report passes ensure_passed");

    // Failing host: missing /dev/kvm and inactive UFW
    let bad_backend = MockSshBackend::new(|host, cmd| {
        if cmd == "sshd -T" {
            return ok_result(host, "passwordauthentication no\npermitrootlogin no\nport 22\n");
        }
        if cmd == "ufw status" {
            return ok_result(host, "Status: inactive\n");
        }
        if cmd.contains("echo kvm=ok") {
            return ok_result(host, "kvm=missing\ntun=ok\n");
        }
        if cmd == "systemctl is-active docker" {
            return ok_result(host, "active\n");
        }
        ok_result(host, "")
    });
    let bad_ctx = Ctx::host();
    bad_ctx.store(BaremetalSshService::new(bad_backend));

    let bad_report = futures_lite::future::block_on(verify::run(
        &bad_ctx,
        &target,
        &expectations,
        &Cancellation::new(),
    ))
    .expect("audit returns report even with failed checks");

    assert!(!bad_report.is_ok());
    assert!(!bad_report.kvm_available);
    assert!(!bad_report.firewall_active);
    assert!(bad_report.issues.iter().any(|i| i.contains("/dev/kvm")));
    assert!(bad_report.issues.iter().any(|i| i.contains("firewall")));

    let err = verify::ensure_passed(&bad_report).expect_err("failing report must fail");
    assert!(matches!(err, BaremetalError::VerificationFailed { .. }));
}

#[test]
fn task_set_registers_with_runner_and_returns_missing_service_error_without_ssh_backend() {
    // 1. Missing BaremetalSshService in Ctx returns typed TaskError::MissingService
    let empty_ctx = Ctx::host();
    let argv = vec![
        "platform".into(),
        "task".into(),
        "run".into(),
        "baremetal:verify".into(),
        "--host".into(),
        "203.0.113.30".into(),
    ];
    let mut runner = TaskRunner::new(empty_ctx, argv);
    runner
        .register(task_set().expect("task_set builds"))
        .expect("task_set registers");

    let err = futures_lite::future::block_on(runner.run())
        .expect_err("missing BaremetalSshService must fail");
    match err {
        TaskError::Task { task, source } => {
            assert_eq!(task, "baremetal:verify");
            assert!(
                matches!(*source, TaskError::MissingService(_)),
                "expected MissingService, got {source:?}"
            );
        }
        other => panic!("expected wrapped TaskError::MissingService, got {other:?}"),
    }

    // 2. Registered BaremetalSshService in Ctx executes baremetal:verify cleanly
    let ok_ctx = Ctx::host();
    ok_ctx.store(BaremetalSshService::new(MockSshBackend::new(
        healthy_host_responder,
    )));
    let argv = vec![
        "platform".into(),
        "task".into(),
        "run".into(),
        "baremetal:verify".into(),
        "--host".into(),
        "203.0.113.30".into(),
    ];
    let mut runner = TaskRunner::new(ok_ctx, argv);
    runner
        .register(task_set().expect("task_set builds"))
        .expect("task_set registers");

    futures_lite::future::block_on(runner.run()).expect("baremetal:verify succeeds with service");
}

#[test]
fn provision_stops_when_cancelled() {
    let backend = MockSshBackend::new(healthy_host_responder);
    let ctx = Ctx::host();
    ctx.store(BaremetalSshService::new(backend.clone()));

    let cancel = Cancellation::new();
    cancel.cancel();

    let config = BaremetalProvisionConfig::new(BaremetalTarget::new("203.0.113.40"));
    let err = futures_lite::future::block_on(provision::run(&ctx, &config, &cancel))
        .expect_err("cancelled provision must fail");
    assert!(matches!(err, BaremetalError::Cancelled { .. }));
    assert!(backend.calls().is_empty());
}
