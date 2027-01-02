//! Mock Secure Shell (SSH) backend tests for bare-metal provisioning, hardening,
//! firewall lockdown, host auditing, and `foundation_tasks` registration.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use foundation_context::Ctx;
use foundation_deployment_baremetal::steps::{firewall, prereqs, provision, sshd_hardening, verify};
use foundation_deployment_baremetal::{
    task_set, BaremetalAuditExpectations, BaremetalError, BaremetalProvisionConfig,
    BaremetalSshService, BaremetalTarget, FirewallBackend, FirewallConfig, FirewallDefault,
    FirewallRule, HostPrereqsConfig, RootLoginPolicy, SshHardeningConfig,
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
        .position(|c| c.command.contains("00-ewe-hardening.conf"))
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
                "/etc/ssh/sshd_config.d/00-ewe-hardening.conf line 2: Bad configuration option",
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
        calls.iter().any(|c| {
            c.command
                .contains("mv -f '/etc/ssh/sshd_config.d/00-ewe-hardening.conf.ewe-bak' '/etc/ssh/sshd_config.d/00-ewe-hardening.conf'")
                && c.command
                    .contains("rm -f '/etc/ssh/sshd_config.d/00-ewe-hardening.conf'")
        }),
        "rollback must restore backup or remove managed drop-in"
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
    let idx_write_tmp = calls
        .iter()
        .position(|c| c.command.contains("/etc/nftables.conf.tmp") && c.command.contains("printf"))
        .expect("nftables temp config write");
    let idx_check = calls
        .iter()
        .position(|c| c.command == "nft -c -f '/etc/nftables.conf.tmp'")
        .expect("nftables temp syntax check");
    let idx_mv = calls
        .iter()
        .position(|c| c.command == "mv -f '/etc/nftables.conf.tmp' '/etc/nftables.conf'")
        .expect("nftables atomic mv");
    let idx_apply = calls
        .iter()
        .position(|c| c.command == "nft -f '/etc/nftables.conf'")
        .expect("nftables apply");
    let idx_enable = calls
        .iter()
        .position(|c| c.command == "systemctl enable --now nftables")
        .expect("nftables service enable");
    assert!(
        idx_write_tmp < idx_check
            && idx_check < idx_mv
            && idx_mv < idx_apply
            && idx_apply < idx_enable
    );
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

#[test]
fn auto_sudo_enables_sudo_n_for_non_root_and_skips_for_root() {
    // 1. Default root user does not use sudo.
    let root_target = BaremetalTarget::new("203.0.113.50");
    assert!(!root_target.should_use_sudo());

    let root_backend = MockSshBackend::new(healthy_host_responder);
    let root_ctx = Ctx::host();
    root_ctx.store(BaremetalSshService::new(root_backend.clone()));
    futures_lite::future::block_on(verify::run(
        &root_ctx,
        &root_target,
        &BaremetalAuditExpectations::default(),
        &Cancellation::new(),
    ))
    .expect("root verify succeeds");
    assert!(
        root_backend
            .calls()
            .iter()
            .all(|call| !call.command.starts_with("sudo ")),
        "root user commands must not use sudo"
    );

    // 2. Non-root user automatically enables `sudo -n` without explicit with_use_sudo(true).
    let non_root_target = BaremetalTarget::new("203.0.113.51").with_user("oluwafemi_ewetumo");
    assert!(non_root_target.should_use_sudo());

    let non_root_backend = MockSshBackend::new(|host, cmd| {
        if cmd.contains("sshd -T") {
            return ok_result(
                host,
                "port 22\npasswordauthentication no\npermitrootlogin prohibit-password\n",
            );
        }
        if cmd.contains("ufw status") {
            return ok_result(host, "Status: active\n22/tcp ALLOW Anywhere\n");
        }
        if cmd.contains("echo kvm=ok") {
            return ok_result(host, "kvm=ok\ntun=ok\n");
        }
        if cmd.contains("systemctl is-active docker") {
            return ok_result(host, "active\n");
        }
        if cmd.contains("mem_mib=") {
            return ok_result(host, "cpu=8\nmem_mib=16384\ndisk=10G/200G (5%)\n");
        }
        ok_result(host, "")
    });
    let non_root_ctx = Ctx::host();
    non_root_ctx.store(BaremetalSshService::new(non_root_backend.clone()));
    futures_lite::future::block_on(verify::run(
        &non_root_ctx,
        &non_root_target,
        &BaremetalAuditExpectations::default(),
        &Cancellation::new(),
    ))
    .expect("non-root verify succeeds with auto sudo -n");

    let calls = non_root_backend.calls();
    assert!(!calls.is_empty());
    assert!(
        calls
            .iter()
            .all(|call| call.command.starts_with("sudo -n sh -c ")),
        "non-root privileged commands must use sudo -n: {calls:?}"
    );

    // 3. Explicit override with_use_sudo(false) disables sudo even for non-root users.
    let disabled_target = BaremetalTarget::new("203.0.113.52")
        .with_user("oluwafemi_ewetumo")
        .with_use_sudo(false);
    assert!(!disabled_target.should_use_sudo());
}

fn socket_host_5600_responder(host: &Host, cmd: &str) -> CommandResult {
    if cmd.contains("is-active ssh.socket") {
        return ok_result(host, "active\n");
    }
    if cmd.contains("sshd -T") {
        return ok_result(
            host,
            "port 5600\npasswordauthentication no\npermitrootlogin prohibit-password\nkbdinteractiveauthentication no\n",
        );
    }
    if cmd.contains("ufw status") {
        return ok_result(
            host,
            "Status: active\n\nTo Action From\n5600/tcp ALLOW Anywhere\n",
        );
    }
    if cmd.contains("echo kvm=ok") {
        return ok_result(host, "kvm=ok\ntun=ok\n");
    }
    if cmd.contains("ls -l /dev/kvm") {
        return ok_result(
            host,
            "crw-rw-rw- 1 root kvm 10, 232 Jan 1 00:00 /dev/kvm\ncrw-rw-rw- 1 root root 10, 200 Jan 1 00:00 /dev/net/tun\n",
        );
    }
    if cmd.contains("systemctl is-active docker") {
        return ok_result(host, "active\n");
    }
    if cmd.contains("docker --version") {
        return ok_result(host, "Docker version 27.3.1, build ce12230\n");
    }
    if cmd.contains("mem_mib=") {
        return ok_result(host, "cpu=16\nmem_mib=65536\ndisk=42G/900G (5%)\n");
    }
    ok_result(host, "")
}

#[test]
fn ssh_socket_override_and_drop_in_render_explicit_dual_ports() {
    let cfg = SshHardeningConfig::default().with_port(5600);
    let drop_in = sshd_hardening::render_drop_in_with_ports(&cfg, &[22, 5600, 22]);
    assert!(drop_in.contains("Port 22\nPort 5600\n"));
    assert_eq!(drop_in.matches("Port 22").count(), 1);

    let socket_dual = sshd_hardening::render_ssh_socket_override_ports(&[22, 5600, 5600]);
    assert_eq!(
        socket_dual,
        "[Socket]\nListenStream=\nListenStream=0.0.0.0:22\nListenStream=[::]:22\nListenStream=0.0.0.0:5600\nListenStream=[::]:5600\n"
    );

    let socket_single = sshd_hardening::render_ssh_socket_override(5600);
    assert_eq!(
        socket_single,
        "[Socket]\nListenStream=\nListenStream=0.0.0.0:5600\nListenStream=[::]:5600\n"
    );
}

fn find_call(calls: &[RecordedCall], pred: impl Fn(&RecordedCall) -> bool, label: &str) -> usize {
    calls
        .iter()
        .position(pred)
        .unwrap_or_else(|| panic!("missing recorded call: {label}"))
}

#[test]
fn target_ssh_port_5600_enforces_four_step_anti_lockout_and_socket_override() {
    let backend = MockSshBackend::new(socket_host_5600_responder);

    let ctx = Ctx::host();
    ctx.store(BaremetalSshService::new(backend.clone()));

    let target = BaremetalTarget::new("203.0.113.60")
        .with_user("oluwafemi_ewetumo")
        .with_port(22);
    let config = BaremetalProvisionConfig::new(target)
        .with_ssh_hardening(SshHardeningConfig::default().with_port(5600))
        .with_firewall(FirewallConfig::default().with_ssh_port(5600));

    let report =
        futures_lite::future::block_on(provision::run(&ctx, &config, &Cancellation::new()))
            .expect("provision with target_ssh_port 5600 must succeed");
    assert!(report.is_ok());
    assert_eq!(report.ssh_port, Some(5600));

    let calls = backend.calls();
    let restart_cmd =
        "systemctl daemon-reload && systemctl restart ssh.socket && systemctl reload-or-restart ssh.service";

    let idx_initial_login = find_call(&calls, |c| c.port == 22 && c.command == "id -un", "initial login on 22");
    let idx_open_5600 = find_call(&calls, |c| c.port == 22 && c.command.contains("ufw allow 5600/tcp"), "open 5600/tcp");
    let idx_keep_22 = find_call(&calls, |c| c.port == 22 && c.command.contains("ufw allow 22/tcp"), "keep 22/tcp");
    let idx_write_dual_dropin = find_call(
        &calls,
        |c| c.port == 22 && c.command.contains("00-ewe-hardening.conf") && c.command.contains("Port 22") && c.command.contains("Port 5600"),
        "dual-port sshd drop-in",
    );
    let idx_write_dual_socket = find_call(
        &calls,
        |c| {
            c.port == 22
                && c.command.contains("/etc/systemd/system/ssh.socket.d/override.conf")
                && c.command.contains("ListenStream=0.0.0.0:22")
                && c.command.contains("ListenStream=[::]:22")
                && c.command.contains("ListenStream=0.0.0.0:5600")
                && c.command.contains("ListenStream=[::]:5600")
        },
        "dual-port ssh.socket override",
    );
    let idx_dual_sshd_t = find_call(&calls, |c| c.port == 22 && c.command.contains("sshd -t"), "dual sshd -t");
    let idx_dual_restart = find_call(&calls, |c| c.port == 22 && c.command.contains(restart_cmd), "dual socket restart");
    let idx_verify_5600_login = find_call(
        &calls,
        |c| c.port == 5600 && c.command == "id -un" && !c.has_password,
        "verify key-only login on 5600",
    );
    let idx_write_single_dropin = find_call(
        &calls,
        |c| c.port == 5600 && c.command.contains("00-ewe-hardening.conf") && c.command.contains("Port 5600") && !c.command.contains("Port 22"),
        "single-port sshd drop-in",
    );
    let idx_write_single_socket = find_call(
        &calls,
        |c| {
            c.port == 5600
                && c.command.contains("/etc/systemd/system/ssh.socket.d/override.conf")
                && c.command.contains("ListenStream=0.0.0.0:5600")
                && c.command.contains("ListenStream=[::]:5600")
                && !c.command.contains("ListenStream=0.0.0.0:22")
                && !c.command.contains("ListenStream=[::]:22")
        },
        "single-port ssh.socket override",
    );
    let idx_single_restart = find_call(&calls, |c| c.port == 5600 && c.command.contains(restart_cmd), "single socket restart");
    let idx_close_22 = find_call(&calls, |c| c.port == 5600 && c.command.contains("ufw --force delete allow 22/tcp"), "close 22/tcp");
    let idx_prereqs_5600 = find_call(&calls, |c| c.port == 5600 && c.command.contains("99-kvm4all.rules"), "prereqs on 5600");
    let idx_verify_5600 = find_call(&calls, |c| c.port == 5600 && c.command.contains("sshd -T"), "verify on 5600");

    assert!(idx_initial_login < idx_open_5600);
    assert!(idx_open_5600 < idx_write_dual_dropin);
    assert!(idx_keep_22 < idx_write_dual_dropin);
    assert!(idx_write_dual_dropin < idx_write_dual_socket);
    assert!(idx_write_dual_socket < idx_dual_sshd_t);
    assert!(idx_dual_sshd_t < idx_dual_restart);
    assert!(idx_dual_restart < idx_verify_5600_login);
    assert!(idx_verify_5600_login < idx_write_single_dropin);
    assert!(idx_write_single_dropin < idx_write_single_socket);
    assert!(idx_write_single_socket < idx_single_restart);
    assert!(idx_single_restart < idx_close_22);
    assert!(idx_close_22 < idx_prereqs_5600);
    assert!(idx_prereqs_5600 < idx_verify_5600);
}

#[test]
fn harden_ssh_task_uses_dual_port_migration_before_closing_old_port() {
    let backend = MockSshBackend::new(socket_host_5600_responder);
    let ctx = Ctx::host();
    ctx.store(BaremetalSshService::new(backend.clone()));

    let argv = vec![
        "platform".into(),
        "task".into(),
        "run".into(),
        "baremetal:harden-ssh".into(),
        "--host".into(),
        "203.0.113.62".into(),
        "--user".into(),
        "oluwafemi_ewetumo".into(),
        "--port".into(),
        "22".into(),
        "--target-ssh-port".into(),
        "5600".into(),
    ];
    let mut runner = TaskRunner::new(ctx, argv);
    runner
        .register(task_set().expect("task_set builds"))
        .expect("task_set registers");

    futures_lite::future::block_on(runner.run()).expect("harden-ssh port migration succeeds");

    let calls = backend.calls();
    let idx_open_5600 = calls
        .iter()
        .position(|c| c.port == 22 && c.command.contains("ufw allow 5600/tcp"))
        .expect("firewall opens 5600/tcp first");
    let idx_dual_socket = calls
        .iter()
        .position(|c| {
            c.port == 22
                && c.command.contains("ListenStream=0.0.0.0:22")
                && c.command.contains("ListenStream=[::]:22")
                && c.command.contains("ListenStream=0.0.0.0:5600")
                && c.command.contains("ListenStream=[::]:5600")
        })
        .expect("dual-port ssh.socket written on port 22");
    let idx_verify_5600 = calls
        .iter()
        .position(|c| c.port == 5600 && c.command == "id -un")
        .expect("fresh login verified on port 5600");
    let idx_single_socket = calls
        .iter()
        .position(|c| {
            c.port == 5600
                && c.command.contains("ListenStream=0.0.0.0:5600")
                && c.command.contains("ListenStream=[::]:5600")
                && !c.command.contains("0.0.0.0:22")
        })
        .expect("single-port ssh.socket written on port 5600");
    let idx_close_22 = calls
        .iter()
        .position(|c| c.port == 5600 && c.command.contains("ufw --force delete allow 22/tcp"))
        .expect("port 22 removed from firewall last");

    assert!(idx_open_5600 < idx_dual_socket);
    assert!(idx_dual_socket < idx_verify_5600);
    assert!(idx_verify_5600 < idx_single_socket);
    assert!(idx_single_socket < idx_close_22);
}

#[test]
fn sshd_hardening_rolls_back_both_drop_in_and_socket_override_on_sshd_t_failure() {
    let backend = MockSshBackend::new(|host, cmd| {
        if cmd.contains("is-active ssh.socket") {
            return ok_result(host, "active\n");
        }
        if cmd == "sshd -t" {
            return err_result(host, 255, "syntax error");
        }
        ok_result(host, "")
    });

    let ctx = Ctx::host();
    ctx.store(BaremetalSshService::new(backend.clone()));

    let target = BaremetalTarget::new("203.0.113.61");
    let ssh_cfg = SshHardeningConfig::default().with_port(5600);

    let err = futures_lite::future::block_on(sshd_hardening::run(
        &ctx,
        &target,
        &ssh_cfg,
        &Cancellation::new(),
    ))
    .expect_err("sshd -t failure must fail hardening");

    assert!(matches!(
        err,
        BaremetalError::SshdValidationFailed {
            rolled_back: true,
            ..
        }
    ));

    let calls = backend.calls();
    assert!(calls.iter().any(|c| {
        c.command
            .contains("mv -f '/etc/ssh/sshd_config.d/00-ewe-hardening.conf.ewe-bak' '/etc/ssh/sshd_config.d/00-ewe-hardening.conf'")
            && c.command
                .contains("rm -f '/etc/ssh/sshd_config.d/00-ewe-hardening.conf'")
    }));
    assert!(calls.iter().any(|c| {
        c.command
            .contains("mv -f '/etc/systemd/system/ssh.socket.d/override.conf.ewe-bak' '/etc/systemd/system/ssh.socket.d/override.conf'")
            && c.command.contains("systemctl daemon-reload")
    }));
    assert!(!calls.iter().any(|c| c.command.contains("restart ssh.socket")));
}

#[test]
fn report_formatting_distinguishes_summary_and_detailed_output() {
    let backend = MockSshBackend::new(|host, cmd| {
        if cmd == "sshd -T" {
            return ok_result(
                host,
                "port 5600\npasswordauthentication no\npermitrootlogin prohibit-password\nkbdinteractiveauthentication no\n",
            );
        }
        if cmd == "ufw status" {
            return ok_result(
                host,
                "Status: active\n\nTo Action From\n5600/tcp ALLOW Anywhere\n51820/udp ALLOW Anywhere\n",
            );
        }
        if cmd.contains("echo kvm=ok") {
            return ok_result(host, "kvm=ok\ntun=ok\n");
        }
        if cmd.contains("ls -l /dev/kvm") {
            return ok_result(
                host,
                "crw-rw-rw- 1 root kvm 10, 232 Jan 1 00:00 /dev/kvm\ncrw-rw-rw- 1 root root 10, 200 Jan 1 00:00 /dev/net/tun\n",
            );
        }
        if cmd == "systemctl is-active docker" {
            return ok_result(host, "active\n");
        }
        if cmd.contains("docker --version") {
            return ok_result(host, "Docker version 27.3.1, build ce12230\n");
        }
        if cmd.contains("mem_mib=") {
            return ok_result(host, "cpu=16\nmem_mib=65536\ndisk=42G/900G (5%)\n");
        }
        ok_result(host, "")
    });

    let ctx = Ctx::host();
    ctx.store(BaremetalSshService::new(backend));

    let target = BaremetalTarget::new("203.0.113.70").with_port(5600);
    let report = futures_lite::future::block_on(verify::run(
        &ctx,
        &target,
        &BaremetalAuditExpectations::default(),
        &Cancellation::new(),
    ))
    .expect("verify succeeds");

    let summary = report.format_report(false, &["Step 1".to_owned()]);
    assert!(summary.contains("Bare-metal Host Report: PASS"));
    assert!(summary.contains("Host: 203.0.113.70"));
    assert!(summary.contains("SSH Port: 5600"));
    assert!(summary.contains("PasswordAuthentication=no, PermitRootLogin=prohibit-password"));
    assert!(summary.contains("Firewall: ufw (active) | Allowed ports: 5600/tcp, 51820/udp"));
    assert!(summary.contains("Devices: /dev/kvm=ok, /dev/net/tun=ok"));
    assert!(summary.contains("Docker: active"));
    assert!(summary.contains("CPU=16 cores, RAM=65536 MiB, Disk=42G/900G (5%)"));
    assert!(summary.contains("Result: PASS"));
    assert!(!summary.contains("Detailed Diagnostics:"));
    assert!(!summary.contains("Docker version 27.3.1"));

    let detailed = report.format_report(true, &["Audited host on port 5600".to_owned()]);
    assert!(detailed.contains("Detailed Diagnostics:"));
    assert!(detailed.contains("1. Audited host on port 5600"));
    assert!(detailed.contains("Effective sshd -T:"));
    assert!(detailed.contains("kbdinteractiveauthentication no"));
    assert!(detailed.contains("Firewall Status / Rules:"));
    assert!(detailed.contains("Device Permissions:"));
    assert!(detailed.contains("crw-rw-rw- 1 root kvm"));
    assert!(detailed.contains("Docker Version:"));
    assert!(detailed.contains("Docker version 27.3.1, build ce12230"));
    assert!(detailed.contains("System Resources:"));
    assert!(detailed.contains("mem_mib=65536"));
}

#[test]
fn sshd_hardening_restores_backup_on_reload_failure_and_omits_ipv6_when_unavailable() {
    // 1. Reload failure restores prior drop-in and socket override backups.
    let reload_fail_backend = MockSshBackend::new(|host, cmd| {
        if cmd.contains("is-active ssh.socket") {
            return ok_result(host, "active\n");
        }
        if cmd.contains("test -f /proc/net/if_inet6") {
            return err_result(host, 1, "");
        }
        if cmd.contains("systemctl restart ssh.socket") {
            return err_result(host, 1, "Failed to restart ssh.socket");
        }
        ok_result(host, "")
    });
    let ctx = Ctx::host();
    ctx.store(BaremetalSshService::new(reload_fail_backend.clone()));

    let target = BaremetalTarget::new("203.0.113.80");
    let ssh_cfg = SshHardeningConfig::default().with_port(5600);
    let err = futures_lite::future::block_on(sshd_hardening::run(
        &ctx,
        &target,
        &ssh_cfg,
        &Cancellation::new(),
    ))
    .expect_err("reload failure must return error");
    assert!(matches!(err, BaremetalError::SshCommandFailed { .. }));

    let calls = reload_fail_backend.calls();
    // Backup created before overwriting drop-in.
    assert!(calls.iter().any(|c| {
        c.command.contains(
            "cp -a '/etc/ssh/sshd_config.d/00-ewe-hardening.conf' '/etc/ssh/sshd_config.d/00-ewe-hardening.conf.ewe-bak'",
        )
    }));
    // IPv6-disabled host only emits IPv4 ListenStream.
    assert!(calls.iter().any(|c| {
        c.command.contains("ListenStream=0.0.0.0:5600")
            && !c.command.contains("ListenStream=[::]:5600")
    }));
    // Reload failure restores both backups.
    assert!(calls.iter().any(|c| {
        c.command.contains(
            "mv -f '/etc/ssh/sshd_config.d/00-ewe-hardening.conf.ewe-bak' '/etc/ssh/sshd_config.d/00-ewe-hardening.conf'",
        )
    }));
    assert!(calls.iter().any(|c| {
        c.command.contains(
            "mv -f '/etc/systemd/system/ssh.socket.d/override.conf.ewe-bak' '/etc/systemd/system/ssh.socket.d/override.conf'",
        ) && c.command.contains("systemctl daemon-reload")
    }));
}

#[test]
fn dual_port_migration_rolls_back_sshd_and_firewall_when_target_port_login_fails() {
    let backend = MockSshBackend::new(|host, cmd| {
        if host.port == 5600 && cmd == "id -un" {
            return err_result(host, 255, "connection refused on port 5600");
        }
        if cmd.contains("is-active ssh.socket") {
            return ok_result(host, "active\n");
        }
        ok_result(host, "")
    });
    let ctx = Ctx::host();
    ctx.store(BaremetalSshService::new(backend.clone()));

    let target = BaremetalTarget::new("203.0.113.81").with_port(22);
    let config = BaremetalProvisionConfig::new(target)
        .with_ssh_hardening(SshHardeningConfig::default().with_port(5600))
        .with_firewall(FirewallConfig::default().with_ssh_port(5600));

    let err = futures_lite::future::block_on(provision::run(&ctx, &config, &Cancellation::new()))
        .expect_err("failed target port verification must fail provision");
    assert!(matches!(
        err,
        BaremetalError::KeyBootstrapVerificationFailed { .. }
    ));

    let calls = backend.calls();
    let idx_failed_verify = find_call(
        &calls,
        |c| c.port == 5600 && c.command == "id -un",
        "failed login on 5600",
    );
    let idx_rollback_sshd = find_call(
        &calls,
        |c| {
            c.port == 22
                && c.command.contains("00-ewe-hardening.conf")
                && c.command.contains("Port 22")
                && !c.command.contains("Port 5600")
        },
        "rollback sshd to port 22 only",
    );
    let idx_rollback_fw = find_call(
        &calls,
        |c| c.port == 22 && c.command.contains("ufw --force delete allow 5600/tcp"),
        "rollback firewall removing 5600/tcp",
    );
    assert!(idx_failed_verify < idx_rollback_sshd);
    assert!(idx_rollback_sshd < idx_rollback_fw);
}

#[test]
fn baremetal_target_redacts_password_in_debug_and_omits_in_json() {
    let secret = "super-secret-bootstrap-pass";
    let target = BaremetalTarget::new("203.0.113.82").with_password(secret);

    let debug_output = format!("{target:?}");
    assert!(
        debug_output.contains("Some(\"[REDACTED]\")"),
        "Debug must redact password: {debug_output}"
    );
    assert!(
        !debug_output.contains(secret),
        "Debug must never expose raw password"
    );

    let json = serde_json::to_string(&target).expect("serialize BaremetalTarget");
    assert!(
        !json.contains(secret) && !json.contains("\"password\""),
        "serialized JSON must omit password: {json}"
    );

    let no_pw = BaremetalTarget::new("203.0.113.82");
    assert!(format!("{no_pw:?}").contains("password: None"));
}

#[test]
fn config_validation_rejects_invalid_cidr_and_leading_dash_apt_packages() {
    for bad_cidr in ["::::////", "192.168.1.0/33", "2001:db8::/129", "not-an-ip/24"] {
        let fw = FirewallConfig::default().with_allowed_ssh_cidr(bad_cidr);
        assert!(
            fw.validate().is_err(),
            "expected invalid CIDR '{bad_cidr}' to be rejected"
        );
    }

    let valid_fw = FirewallConfig::default()
        .with_allowed_ssh_cidr("198.51.100.0/24")
        .with_allowed_ssh_cidr("2001:db8::/32")
        .with_allowed_ssh_cidr("203.0.113.5");
    assert!(valid_fw.validate().is_ok());

    for bad_pkg in ["-y", "--install-recommends", "-oDpkg::Options"] {
        let prereqs = HostPrereqsConfig::default().with_apt_packages(vec![bad_pkg.to_owned()]);
        assert!(
            prereqs.validate().is_err(),
            "expected leading-dash apt package '{bad_pkg}' to be rejected"
        );
    }
}

#[test]
fn nftables_forward_chain_accepts_container_traffic_and_cleans_up_temp_on_check_failure() {
    let default_nft = FirewallConfig::default().with_backend(FirewallBackend::Nftables);
    let default_ruleset = firewall::render_nftables_ruleset(&default_nft);
    assert!(default_ruleset.contains("chain forward {"));
    assert!(default_ruleset.contains("type filter hook forward priority 0; policy accept;"));
    assert!(default_ruleset.contains("ct state established,related accept"));

    let strict_nft = FirewallConfig::default()
        .with_backend(FirewallBackend::Nftables)
        .with_forward_policy(FirewallDefault::Deny);
    let strict_ruleset = firewall::render_nftables_ruleset(&strict_nft);
    assert!(strict_ruleset.contains("type filter hook forward priority 0; policy drop;"));
    assert!(strict_ruleset.contains("ct state established,related accept"));

    // Syntax check failure must remove temp file and never overwrite /etc/nftables.conf.
    let backend = MockSshBackend::new(|host, cmd| {
        if cmd == "nft -c -f '/etc/nftables.conf.tmp'" {
            return err_result(host, 1, "syntax error in ruleset");
        }
        ok_result(host, "")
    });
    let ctx = Ctx::host();
    ctx.store(BaremetalSshService::new(backend.clone()));
    let target = BaremetalTarget::new("203.0.113.83");

    let err = futures_lite::future::block_on(firewall::run(
        &ctx,
        &target,
        &default_nft,
        &Cancellation::new(),
    ))
    .expect_err("nft -c failure must abort apply");
    assert!(matches!(err, BaremetalError::FirewallFailed { .. }));

    let calls = backend.calls();
    assert!(calls
        .iter()
        .any(|c| c.command == "rm -f '/etc/nftables.conf.tmp'"));
    assert!(!calls
        .iter()
        .any(|c| c.command.contains("mv -f '/etc/nftables.conf.tmp'")));
    assert!(!calls
        .iter()
        .any(|c| c.command == "nft -f '/etc/nftables.conf'"));
}

#[test]
fn verify_collects_all_sshd_ports_and_prereqs_respects_custom_kvm_udev_path_and_mode() {
    let backend = MockSshBackend::new(|host, cmd| {
        if cmd == "sshd -T" {
            return ok_result(
                host,
                "port 5600\nport 22\npasswordauthentication no\npermitrootlogin prohibit-password\n",
            );
        }
        if cmd == "ufw status" {
            return ok_result(host, "Status: active\n5600/tcp ALLOW Anywhere\n");
        }
        if cmd.contains("echo kvm=ok") {
            return ok_result(host, "kvm=ok\ntun=ok\n");
        }
        if cmd == "systemctl is-active docker" {
            return ok_result(host, "active\n");
        }
        ok_result(host, "")
    });
    let ctx = Ctx::host();
    ctx.store(BaremetalSshService::new(backend.clone()));
    let target = BaremetalTarget::new("203.0.113.84").with_port(5600);

    let expectations = BaremetalAuditExpectations {
        expected_ssh_port: Some(5600),
        ..BaremetalAuditExpectations::default()
    };
    let report = futures_lite::future::block_on(verify::run(
        &ctx,
        &target,
        &expectations,
        &Cancellation::new(),
    ))
    .expect("verify runs");
    assert_eq!(report.ssh_ports, vec![5600, 22]);
    assert!(
        !report.is_ok(),
        "extra open SSH port 22 must fail expected_ssh_port=5600 audit"
    );

    // Default kvm_udev_mode is 0660; custom path creates its parent dir and supports 0666.
    assert_eq!(HostPrereqsConfig::default().kvm_udev_mode, "0660");
    let custom_prereqs = HostPrereqsConfig::default()
        .with_kvm_udev_rule_path("/run/udev/rules.d/99-kvm.rules")
        .with_kvm_udev_mode("0666")
        .with_apt_packages(Vec::new())
        .with_install_docker(false)
        .with_enable_unattended_upgrades(false);
    futures_lite::future::block_on(prereqs::run(
        &ctx,
        &target,
        &custom_prereqs,
        &Cancellation::new(),
    ))
    .expect("prereqs with custom udev path and mode succeeds");

    let calls = backend.calls();
    assert!(calls.iter().any(|c| {
        c.command.contains("mkdir -p '/run/udev/rules.d'")
            && c.command.contains(r#"GROUP="kvm", MODE="0666""#)
    }));
}

#[test]
fn prereqs_installs_build_toolchain_and_docker_plugins_by_default() {
    let default_cfg = HostPrereqsConfig::default();
    assert!(default_cfg.install_build_toolchain);
    assert!(default_cfg.install_rustup_for_user.is_none());
    let expected_baseline = [
        "build-essential",
        "clang",
        "lld",
        "libclang-dev",
        "cmake",
        "ninja-build",
        "pkg-config",
        "musl-tools",
        "protobuf-compiler",
        "libssl-dev",
        "git",
        "git-lfs",
        "python3",
        "python3-venv",
        "unzip",
        "zip",
        "zstd",
        "xz-utils",
        "rsync",
        "iproute2",
        "iptables",
        "sccache",
    ];
    for expected_pkg in expected_baseline {
        assert!(
            default_cfg
                .build_toolchain_packages
                .contains(&expected_pkg.to_owned()),
            "default build_toolchain_packages must include '{expected_pkg}'"
        );
    }

    for bad_user in ["", "-bad", "1user", "user;rm -rf /", "../root"] {
        let invalid = HostPrereqsConfig::default().with_install_rustup_for_user(bad_user);
        assert!(
            invalid.validate().is_err(),
            "expected invalid POSIX username '{bad_user}' to be rejected"
        );
    }

    let backend = MockSshBackend::new(|host, _| ok_result(host, ""));
    let ctx = Ctx::host();
    ctx.store(BaremetalSshService::new(backend.clone()));

    let argv = vec![
        "platform".into(),
        "task".into(),
        "run".into(),
        "baremetal:prereqs".into(),
        "--host".into(),
        "203.0.113.85".into(),
        "--install-rustup-user".into(),
        "runner".into(),
        "--no-kvm".into(),
        "--no-tun".into(),
        "--no-unattended-upgrades".into(),
    ];
    let mut runner = TaskRunner::new(ctx, argv);
    runner
        .register(task_set().expect("task_set builds"))
        .expect("task_set registers");
    futures_lite::future::block_on(runner.run())
        .expect("baremetal:prereqs with defaults succeeds");

    let calls = backend.calls();
    let apt_cmd = calls
        .iter()
        .find(|c| c.command.contains("apt-get install -y"))
        .expect("apt-get install command recorded");
    for pkg in expected_baseline
        .into_iter()
        .chain(["docker.io", "docker-compose-v2", "docker-buildx"])
    {
        assert!(
            apt_cmd.command.contains(pkg),
            "default apt-get install must include '{pkg}': {}",
            apt_cmd.command
        );
    }
    assert!(
        calls.iter().any(|c| {
            c.command.contains("mkdir -p '/var/cache/ewe-sccache'")
                && c.command.contains("chown -R 'runner:runner' '/var/cache/ewe-sccache'")
        }),
        "sccache cache dir must be created and owned by runner: {calls:?}"
    );
    assert!(
        calls.iter().any(|c| {
            c.command.contains("if [ ! -x ~runner/.cargo/bin/rustup ]; then")
                && c.command.contains("su - 'runner'")
                && c.command.contains("--profile minimal")
        }),
        "idempotent rustup minimal profile install must run for runner: {calls:?}"
    );
}

#[test]
fn prereqs_and_provision_respect_no_build_toolchain_opt_out_and_compat_flag() {
    // 1. --no-build-toolchain omits build toolchain packages on prereqs.
    let opt_out_backend = MockSshBackend::new(|host, _| ok_result(host, ""));
    let opt_out_ctx = Ctx::host();
    opt_out_ctx.store(BaremetalSshService::new(opt_out_backend.clone()));

    let opt_out_argv = vec![
        "platform".into(),
        "task".into(),
        "run".into(),
        "baremetal:prereqs".into(),
        "--host".into(),
        "203.0.113.86".into(),
        "--no-build-toolchain".into(),
        "--no-docker".into(),
        "--no-kvm".into(),
        "--no-tun".into(),
        "--no-unattended-upgrades".into(),
    ];
    let mut opt_out_runner = TaskRunner::new(opt_out_ctx, opt_out_argv);
    opt_out_runner
        .register(task_set().expect("task_set builds"))
        .expect("task_set registers");
    futures_lite::future::block_on(opt_out_runner.run())
        .expect("baremetal:prereqs with --no-build-toolchain succeeds");

    let opt_out_calls = opt_out_backend.calls();
    assert!(opt_out_calls.iter().any(|c| {
        c.command.contains("apt-get install -y")
            && !c.command.contains("build-essential")
            && !c.command.contains("lld")
            && !c.command.contains("sccache")
            && !c.command.contains("docker-compose-v2")
            && !c.command.contains("docker-buildx")
    }));
    assert!(
        !opt_out_calls
            .iter()
            .any(|c| c.command.contains("/var/cache/ewe-sccache")),
        "sccache cache dir setup must be skipped when --no-build-toolchain is passed"
    );

    // 2. --no-build-toolchain works on baremetal:provision while keeping Docker plugins.
    let provision_backend = MockSshBackend::new(healthy_host_responder);
    let provision_ctx = Ctx::host();
    provision_ctx.store(BaremetalSshService::new(provision_backend.clone()));

    let provision_argv = vec![
        "platform".into(),
        "task".into(),
        "run".into(),
        "baremetal:provision".into(),
        "--host".into(),
        "203.0.113.87".into(),
        "--no-build-toolchain".into(),
    ];
    let mut provision_runner = TaskRunner::new(provision_ctx, provision_argv);
    provision_runner
        .register(task_set().expect("task_set builds"))
        .expect("task_set registers");
    futures_lite::future::block_on(provision_runner.run())
        .expect("baremetal:provision with --no-build-toolchain succeeds");

    let provision_calls = provision_backend.calls();
    assert!(provision_calls.iter().any(|c| {
        c.command.contains("apt-get install -y")
            && !c.command.contains("build-essential")
            && !c.command.contains("lld")
            && !c.command.contains("sccache")
            && c.command.contains("docker.io")
            && c.command.contains("docker-compose-v2")
            && c.command.contains("docker-buildx")
    }));
    assert!(
        !provision_calls
            .iter()
            .any(|c| c.command.contains("/var/cache/ewe-sccache")),
        "provision with --no-build-toolchain must skip /var/cache/ewe-sccache setup"
    );
}

#[test]
fn prereqs_compat_flag_sets_sticky_sccache_dir_when_no_rustup_user_is_set() {
    let compat_backend = MockSshBackend::new(|host, _| ok_result(host, ""));
    let compat_ctx = Ctx::host();
    compat_ctx.store(BaremetalSshService::new(compat_backend.clone()));
    let compat_argv = vec![
        "platform".into(),
        "task".into(),
        "run".into(),
        "baremetal:prereqs".into(),
        "--host".into(),
        "203.0.113.88".into(),
        "--with-build-toolchain".into(),
        "--no-docker".into(),
        "--no-kvm".into(),
        "--no-tun".into(),
        "--no-unattended-upgrades".into(),
    ];
    let mut compat_runner = TaskRunner::new(compat_ctx, compat_argv);
    compat_runner
        .register(task_set().expect("task_set builds"))
        .expect("task_set registers");
    futures_lite::future::block_on(compat_runner.run())
        .expect("baremetal:prereqs accepts --with-build-toolchain compatibility flag");
    let compat_calls = compat_backend.calls();
    assert!(compat_calls.iter().any(|c| {
        c.command.contains("apt-get install -y")
            && c.command.contains("lld")
            && c.command.contains("sccache")
    }));
    assert!(compat_calls.iter().any(|c| {
        c.command.contains("mkdir -p '/var/cache/ewe-sccache'")
            && c.command.contains("chmod 1777 '/var/cache/ewe-sccache'")
    }));
}

#[test]
fn prereqs_persists_unprivileged_userns_sysctl_by_default_and_skips_when_disabled() {
    let default_cfg = HostPrereqsConfig::default();
    assert!(default_cfg.allow_unprivileged_userns);

    let minimal_json = r#"{
        "configure_kvm_udev": true,
        "kvm_udev_rule_path": "/etc/udev/rules.d/99-kvm4all.rules",
        "require_kvm": true,
        "require_tun": true,
        "apt_packages": [],
        "install_docker": false,
        "enable_unattended_upgrades": false
    }"#;
    let deserialized: HostPrereqsConfig =
        serde_json::from_str(minimal_json).expect("deserialize HostPrereqsConfig");
    assert!(
        deserialized.allow_unprivileged_userns,
        "allow_unprivileged_userns must default to true in serde"
    );

    // 1. Default prereqs writes /etc/sysctl.d/99-ewe-userns.conf and runs sysctl -w.
    let enabled_backend = MockSshBackend::new(|host, _| ok_result(host, ""));
    let enabled_ctx = Ctx::host();
    enabled_ctx.store(BaremetalSshService::new(enabled_backend.clone()));
    let target = BaremetalTarget::new("203.0.113.89");
    let enabled_cfg = HostPrereqsConfig::default()
        .with_configure_kvm_udev(false)
        .with_require_kvm(false)
        .with_require_tun(false)
        .with_apt_packages(Vec::new())
        .with_install_docker(false)
        .with_enable_unattended_upgrades(false)
        .with_install_build_toolchain(false);

    futures_lite::future::block_on(prereqs::run(
        &enabled_ctx,
        &target,
        &enabled_cfg,
        &Cancellation::new(),
    ))
    .expect("prereqs with default allow_unprivileged_userns succeeds");

    let enabled_calls = enabled_backend.calls();
    let idx_write_sysctl = find_call(
        &enabled_calls,
        |c| {
            c.command.contains(prereqs::USERNS_SYSCTL_PATH)
                && c.command.contains("kernel.apparmor_restrict_unprivileged_userns = 0")
                && c.command.contains("kernel.unprivileged_userns_clone = 1")
                && c.command.contains("chmod 644 '/etc/sysctl.d/99-ewe-userns.conf'")
        },
        "write /etc/sysctl.d/99-ewe-userns.conf",
    );
    let idx_sysctl_apparmor = find_call(
        &enabled_calls,
        |c| c.command == "sysctl -w kernel.apparmor_restrict_unprivileged_userns=0 || true",
        "sysctl -w apparmor_restrict_unprivileged_userns",
    );
    let idx_sysctl_clone = find_call(
        &enabled_calls,
        |c| c.command == "sysctl -w kernel.unprivileged_userns_clone=1 || true",
        "sysctl -w unprivileged_userns_clone",
    );
    assert!(idx_write_sysctl < idx_sysctl_apparmor);
    assert!(idx_write_sysctl < idx_sysctl_clone);

    // 2. Opting out via with_allow_unprivileged_userns(false) skips both the file and sysctl -w.
    let disabled_backend = MockSshBackend::new(|host, _| ok_result(host, ""));
    let disabled_ctx = Ctx::host();
    disabled_ctx.store(BaremetalSshService::new(disabled_backend.clone()));
    let disabled_cfg = enabled_cfg.with_allow_unprivileged_userns(false);

    futures_lite::future::block_on(prereqs::run(
        &disabled_ctx,
        &target,
        &disabled_cfg,
        &Cancellation::new(),
    ))
    .expect("prereqs with allow_unprivileged_userns=false succeeds");

    let disabled_calls = disabled_backend.calls();
    assert!(
        !disabled_calls
            .iter()
            .any(|c| c.command.contains(prereqs::USERNS_SYSCTL_PATH)),
        "must skip writing /etc/sysctl.d/99-ewe-userns.conf when allow_unprivileged_userns=false"
    );
    assert!(
        !disabled_calls
            .iter()
            .any(|c| c.command.contains("sysctl -w")),
        "must skip sysctl -w commands when allow_unprivileged_userns=false"
    );
}
