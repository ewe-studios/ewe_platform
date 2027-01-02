//! Integration tests for the `ewe_sandbox baremetal` command-line interface (CLI).

#![cfg(all(not(target_family = "wasm"), feature = "baremetal"))]

use std::path::Path;
use std::process::Command as ProcessCommand;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use foundation_context::Ctx;
use foundation_deployment_baremetal::BaremetalSshService;
use foundation_sandbox::cli::baremetal::{install_ssh_service, task_set};
use foundation_sshkit::{Backend, Command, CommandResult, Host, SshKitResult};
use foundation_tasks::TaskRunner;

#[derive(Debug, Clone)]
struct RecordedCall {
    host: String,
    port: u16,
    user: String,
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

fn healthy_host_responder(host: &Host, cmd: &str) -> CommandResult {
    if cmd.contains("sshd -T") {
        return ok_result(
            host,
            "port 22\npasswordauthentication no\npermitrootlogin prohibit-password\nkbdinteractiveauthentication no\n",
        );
    }
    if cmd.contains("ufw status") {
        return ok_result(host, "Status: active\n\nTo Action From\n22/tcp ALLOW Anywhere\n");
    }
    if cmd.contains("echo kvm=ok") {
        return ok_result(host, "kvm=ok\ntun=ok\n");
    }
    if cmd.contains("systemctl is-active docker") {
        return ok_result(host, "active\n");
    }
    if cmd.contains("mem_mib=") {
        return ok_result(host, "cpu=8\nmem_mib=32768\ndisk=12G/500G (3%)\n");
    }
    ok_result(host, "")
}

#[test]
fn task_runner_runs_baremetal_verify_with_injected_mock_ssh_service() {
    let backend = MockSshBackend::new(healthy_host_responder);
    let ctx = Ctx::host();
    ctx.store(BaremetalSshService::new(backend.clone()));

    // `install_ssh_service` must preserve the pre-injected mock backend.
    install_ssh_service(&ctx).expect("install_ssh_service preserves existing service");

    let argv = vec![
        "ewe_sandbox".into(),
        "baremetal".into(),
        "verify".into(),
        "--host".into(),
        "203.0.113.10".into(),
    ];
    let mut runner = TaskRunner::new(ctx, argv);
    runner
        .register(task_set().expect("baremetal task_set builds"))
        .expect("baremetal task_set registers");

    futures::executor::block_on(runner.run()).expect("baremetal verify succeeds");

    let calls = backend.calls();
    assert!(calls.iter().any(|call| call.host == "203.0.113.10" && call.port == 22));
    assert!(calls.iter().any(|call| call.command == "sshd -T"));
    assert!(calls.iter().any(|call| call.command == "ufw status"));
}

#[test]
fn task_runner_runs_baremetal_provision_with_injected_mock_ssh_service() {
    let backend = MockSshBackend::new(healthy_host_responder);
    let ctx = Ctx::host();
    ctx.store(BaremetalSshService::new(backend.clone()));
    install_ssh_service(&ctx).expect("install_ssh_service preserves existing service");

    let argv = vec![
        "ewe_sandbox".into(),
        "baremetal".into(),
        "provision".into(),
        "--host".into(),
        "203.0.113.20".into(),
        "--user".into(),
        "ubuntu".into(),
        "--use-sudo".into(),
        "--allow-port".into(),
        "51820/udp".into(),
    ];
    let mut runner = TaskRunner::new(ctx, argv);
    runner
        .register(task_set().expect("baremetal task_set builds"))
        .expect("baremetal task_set registers");

    futures::executor::block_on(runner.run()).expect("baremetal provision succeeds");

    let calls = backend.calls();
    assert!(calls.iter().all(|call| call.host == "203.0.113.20" && call.user == "ubuntu"));
    assert!(calls.iter().any(|call| call.command == "id -un"));
    assert!(calls
        .iter()
        .any(|call| call.command.contains("00-ewe-hardening.conf")));
    assert!(calls.iter().any(|call| call.command.contains("sshd -t")));
    assert!(calls
        .iter()
        .any(|call| call.command.contains("ufw allow 51820/udp")));
    assert!(calls
        .iter()
        .any(|call| call.command.contains("ufw --force enable")));
    assert!(calls
        .iter()
        .any(|call| call.command.contains("99-kvm4all.rules")));
}

#[test]
fn install_ssh_service_installs_default_cli_backend_when_absent() {
    let ctx = Ctx::host();
    assert!(BaremetalSshService::from_ctx(&ctx).is_err());

    install_ssh_service(&ctx).expect("install_ssh_service stores default CliBackend");
    assert!(BaremetalSshService::from_ctx(&ctx).is_ok());
}

#[test]
fn ewe_sandbox_help_lists_baremetal_and_subcommands() {
    let binary = env!("CARGO_BIN_EXE_ewe_sandbox");

    let top = ProcessCommand::new(binary)
        .arg("--help")
        .output()
        .expect("ewe_sandbox --help starts");
    assert!(top.status.success(), "{top:?}");
    let top_stdout = String::from_utf8(top.stdout).expect("top help is UTF-8");
    assert!(
        top_stdout
            .lines()
            .any(|line| line.split_whitespace().next() == Some("baremetal")),
        "expected baremetal in top-level help:\n{top_stdout}"
    );

    let sub = ProcessCommand::new(binary)
        .args(["baremetal", "--help"])
        .output()
        .expect("ewe_sandbox baremetal --help starts");
    assert!(sub.status.success(), "{sub:?}");
    let sub_stdout = String::from_utf8(sub.stdout).expect("baremetal help is UTF-8");
    for name in ["provision", "harden-ssh", "firewall", "prereqs", "verify"] {
        assert!(
            sub_stdout
                .lines()
                .any(|line| line.split_whitespace().next() == Some(name)),
            "expected {name} in baremetal help:\n{sub_stdout}"
        );
    }
    for leaked in ["--host-owner", "--host-user", "--local-transport"] {
        assert!(
            !sub_stdout.contains(leaked),
            "unexpected global flag {leaked} leaked into baremetal --help:\n{sub_stdout}"
        );
    }

    for subcommand in ["verify", "provision"] {
        let help = ProcessCommand::new(binary)
            .args(["baremetal", subcommand, "--help"])
            .output()
            .expect("ewe_sandbox baremetal subcommand --help starts");
        assert!(help.status.success(), "{help:?}");
        let stdout = String::from_utf8(help.stdout).expect("subcommand help is UTF-8");
        assert!(
            stdout.contains("--detailed"),
            "expected --detailed in baremetal {subcommand} --help:\n{stdout}"
        );
        assert!(
            stdout.contains("--target-ssh-port"),
            "expected --target-ssh-port in baremetal {subcommand} --help:\n{stdout}"
        );
        for leaked in ["--host-owner", "--host-user", "--local-transport"] {
            assert!(
                !stdout.contains(leaked),
                "unexpected global flag {leaked} leaked into baremetal {subcommand} --help:\n{stdout}"
            );
        }
    }

    // Global flags placed before `baremetal` must parse cleanly through the unified CLI.
    let with_global = ProcessCommand::new(binary)
        .args(["--host-owner", "owner@example.com", "baremetal", "verify", "--help"])
        .output()
        .expect("ewe_sandbox --host-owner ... baremetal verify --help starts");
    assert!(with_global.status.success(), "{with_global:?}");
}

#[test]
fn task_runner_auto_enables_sudo_n_for_non_root_user_without_flag() {
    let backend = MockSshBackend::new(healthy_host_responder);
    let ctx = Ctx::host();
    ctx.store(BaremetalSshService::new(backend.clone()));
    install_ssh_service(&ctx).expect("install_ssh_service preserves existing service");

    let argv = vec![
        "ewe_sandbox".into(),
        "baremetal".into(),
        "verify".into(),
        "--host".into(),
        "203.0.113.30".into(),
        "--user".into(),
        "oluwafemi_ewetumo".into(),
    ];
    let mut runner = TaskRunner::new(ctx, argv);
    runner
        .register(task_set().expect("baremetal task_set builds"))
        .expect("baremetal task_set registers");

    futures::executor::block_on(runner.run()).expect("non-root baremetal verify succeeds");

    let calls = backend.calls();
    assert!(!calls.is_empty());
    assert!(calls.iter().all(|call| {
        call.user == "oluwafemi_ewetumo" && call.command.starts_with("sudo -n sh -c ")
    }));
}
