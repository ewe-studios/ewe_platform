//! Tests for [`CliBackend`] using an injected mock process runner and simulated clock.

#![cfg(feature = "cli")]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use foundation_context::{Ctx, MinimumElement};
use foundation_core::valtron::SimulatedClock;
use foundation_sshkit::{
    Backend, CliBackend, CliBackendConfig, CliOutput, CliProcessRunner, Command, Host,
    HostKeyChecking, SshKitError, SshKitResult,
};

#[derive(Debug, Clone, PartialEq, Eq)]
struct RecordedCall {
    program: PathBuf,
    args: Vec<String>,
}

struct MockProcessRunner {
    calls: Mutex<Vec<RecordedCall>>,
    next_output: Mutex<CliOutput>,
    advance_clock: Option<(Arc<SimulatedClock>, Duration)>,
}

impl MockProcessRunner {
    fn new(output: CliOutput) -> Self {
        Self {
            calls: Mutex::new(Vec::new()),
            next_output: Mutex::new(output),
            advance_clock: None,
        }
    }

    fn with_clock_advance(mut self, clock: Arc<SimulatedClock>, delta: Duration) -> Self {
        self.advance_clock = Some((clock, delta));
        self
    }

    fn calls(&self) -> Vec<RecordedCall> {
        self.calls.lock().expect("mock calls lock").clone()
    }
}

impl CliProcessRunner for MockProcessRunner {
    fn run(
        &self,
        program: &Path,
        args: &[String],
        _max_output_bytes: usize,
    ) -> SshKitResult<CliOutput> {
        self.calls
            .lock()
            .expect("mock calls lock")
            .push(RecordedCall {
                program: program.to_path_buf(),
                args: args.to_vec(),
            });

        if let Some((ref clock, delta)) = self.advance_clock {
            clock.advance(delta);
        }

        Ok(self.next_output.lock().expect("mock output lock").clone())
    }
}

#[test]
fn execute_builds_exact_ssh_args_and_captures_output_and_duration() {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let runner = Arc::new(
        MockProcessRunner::new(CliOutput {
            exit_code: 0,
            stdout: "ok\n".to_string(),
            stderr: "warn\n".to_string(),
        })
        .with_clock_advance(clock.clone(), Duration::from_millis(250)),
    );

    let config = CliBackendConfig::new()
        .with_ssh_binary("/usr/bin/ssh")
        .with_connect_timeout(Duration::from_secs(15))
        .with_batch_mode(true)
        .with_host_key_checking(HostKeyChecking::Yes)
        .with_known_hosts_file("/tmp/known_hosts");

    let backend = CliBackend::new(config, clock, runner.clone());
    let jump = Host::parse("bastion@jump.example.com:2200");
    let host = Host::parse("deploy@app.internal:2222")
        .with_key("/keys/id_ed25519")
        .via(jump);
    let cmd = Command::new("uname").arg("-a");

    let result = backend.execute(&host, &cmd).expect("execute succeeds");

    assert_eq!(result.exit_code, 0);
    assert!(result.is_success());
    assert_eq!(result.stdout, "ok\n");
    assert_eq!(result.stderr, "warn\n");
    assert_eq!(result.runtime, Duration::from_millis(250));
    assert_eq!(result.host, "deploy@app.internal");

    let calls = runner.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].program, PathBuf::from("/usr/bin/ssh"));
    assert_eq!(
        calls[0].args,
        vec![
            "-o",
            "BatchMode=yes",
            "-o",
            "StrictHostKeyChecking=yes",
            "-o",
            "ConnectTimeout=15",
            "-o",
            "UserKnownHostsFile=/tmp/known_hosts",
            "-i",
            "/keys/id_ed25519",
            "-p",
            "2222",
            "-J",
            "bastion@jump.example.com:2200",
            "--",
            "deploy@app.internal",
            "uname -a",
        ]
    );
}

#[test]
fn execute_returns_nonzero_exit_code_in_command_result() {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let runner = Arc::new(MockProcessRunner::new(CliOutput {
        exit_code: 42,
        stdout: String::new(),
        stderr: "command failed".to_string(),
    }));

    let backend = CliBackend::new(CliBackendConfig::default(), clock, runner);
    let host = Host::parse("deploy@app.internal");

    let result = backend
        .execute(&host, &Command::new("false"))
        .expect("nonzero remote exit code stays in CommandResult");

    assert_eq!(result.exit_code, 42);
    assert!(!result.is_success());
    assert_eq!(result.stderr, "command failed");
}

#[test]
fn upload_builds_exact_scp_args_and_succeeds() {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let runner = Arc::new(MockProcessRunner::new(CliOutput {
        exit_code: 0,
        stdout: String::new(),
        stderr: String::new(),
    }));

    let config = CliBackendConfig::new()
        .with_scp_binary("/usr/bin/scp")
        .with_known_hosts_file("/etc/ssh/custom_known_hosts");

    let backend = CliBackend::new(config, clock, runner.clone());
    let jump = Host::parse("ops@bastion.example.com");
    let host = Host::parse("deploy@10.0.0.5:2222")
        .with_key("/keys/deploy_key")
        .via(jump);

    backend
        .upload(&host, Path::new("/local/app.tar.gz"), Path::new("/srv/app.tar.gz"))
        .expect("upload succeeds");

    let calls = runner.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].program, PathBuf::from("/usr/bin/scp"));
    assert_eq!(
        calls[0].args,
        vec![
            "-o",
            "BatchMode=yes",
            "-o",
            "StrictHostKeyChecking=accept-new",
            "-o",
            "ConnectTimeout=30",
            "-o",
            "UserKnownHostsFile=/etc/ssh/custom_known_hosts",
            "-i",
            "/keys/deploy_key",
            "-P",
            "2222",
            "-o",
            "ProxyJump=ops@bastion.example.com",
            "--",
            "/local/app.tar.gz",
            "deploy@10.0.0.5:'/srv/app.tar.gz'",
        ]
    );
}

#[test]
fn upload_returns_error_on_nonzero_exit() {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let runner = Arc::new(MockProcessRunner::new(CliOutput {
        exit_code: 1,
        stdout: String::new(),
        stderr: "permission denied".to_string(),
    }));

    let backend = CliBackend::new(CliBackendConfig::default(), clock, runner);
    let host = Host::parse("deploy@10.0.0.5");

    let err = backend
        .upload(&host, Path::new("/local/file"), Path::new("/remote/file"))
        .expect_err("nonzero scp exit must return an error");

    assert!(matches!(err.current_context(), SshKitError::Operation(_)));
    let rendered = format!("{err}");
    assert!(rendered.contains("permission denied"), "got: {rendered}");
}

#[test]
fn download_builds_exact_scp_args_and_succeeds() {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let runner = Arc::new(MockProcessRunner::new(CliOutput {
        exit_code: 0,
        stdout: String::new(),
        stderr: String::new(),
    }));

    let config = CliBackendConfig::new().with_host_key_checking(HostKeyChecking::No);
    let backend = CliBackend::new(config, clock, runner.clone());
    let host = Host::parse("deploy@10.0.0.5:2202").with_key("/keys/id_rsa");

    backend
        .download(
            &host,
            Path::new("/var/log/app.log"),
            Path::new("/tmp/app.log"),
        )
        .expect("download succeeds");

    let calls = runner.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].program, PathBuf::from("scp"));
    assert_eq!(
        calls[0].args,
        vec![
            "-o",
            "BatchMode=yes",
            "-o",
            "StrictHostKeyChecking=no",
            "-o",
            "ConnectTimeout=30",
            "-i",
            "/keys/id_rsa",
            "-P",
            "2202",
            "--",
            "deploy@10.0.0.5:'/var/log/app.log'",
            "/tmp/app.log",
        ]
    );
}

#[test]
fn download_returns_error_on_nonzero_exit() {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let runner = Arc::new(MockProcessRunner::new(CliOutput {
        exit_code: 1,
        stdout: String::new(),
        stderr: "no such file".to_string(),
    }));

    let backend = CliBackend::new(CliBackendConfig::default(), clock, runner);
    let host = Host::parse("deploy@10.0.0.5");

    let err = backend
        .download(&host, Path::new("/missing"), Path::new("/tmp/out"))
        .expect_err("nonzero scp exit must return an error");

    assert!(matches!(err.current_context(), SshKitError::Operation(_)));
    let rendered = format!("{err}");
    assert!(rendered.contains("no such file"), "got: {rendered}");
}

#[test]
fn password_only_host_in_batch_mode_fails_without_invoking_runner() {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let runner = Arc::new(MockProcessRunner::new(CliOutput {
        exit_code: 0,
        stdout: String::new(),
        stderr: String::new(),
    }));

    let backend = CliBackend::new(CliBackendConfig::default(), clock, runner.clone());
    let host = Host::parse("deploy@10.0.0.5").with_password("secret");

    let exec_err = backend
        .execute(&host, &Command::new("id"))
        .expect_err("password-only host must fail in batch mode");
    let upload_err = backend
        .upload(&host, Path::new("/a"), Path::new("/b"))
        .expect_err("password-only upload must fail in batch mode");
    let download_err = backend
        .download(&host, Path::new("/a"), Path::new("/b"))
        .expect_err("password-only download must fail in batch mode");

    assert!(matches!(
        exec_err.current_context(),
        SshKitError::Operation(_)
    ));
    assert!(matches!(
        upload_err.current_context(),
        SshKitError::Operation(_)
    ));
    assert!(matches!(
        download_err.current_context(),
        SshKitError::Operation(_)
    ));
    assert!(
        runner.calls().is_empty(),
        "runner must not be called for password-only host in batch mode"
    );
}

#[test]
fn password_host_with_identity_file_is_allowed_in_batch_mode() {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let runner = Arc::new(MockProcessRunner::new(CliOutput {
        exit_code: 0,
        stdout: "ok".to_string(),
        stderr: String::new(),
    }));

    let backend = CliBackend::new(CliBackendConfig::default(), clock, runner.clone());
    let host = Host::parse("deploy@10.0.0.5")
        .with_password("secret")
        .with_key("/keys/id_ed25519");

    let result = backend
        .execute(&host, &Command::new("id"))
        .expect("host with key file succeeds in batch mode");

    assert!(result.is_success());
    assert_eq!(runner.calls().len(), 1);
}

#[test]
fn from_ctx_missing_clock_returns_typed_error() {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let ctx = Ctx::incomplete_for_test(clock, MinimumElement::Clock);

    let Err(err) = CliBackend::from_ctx(&ctx) else {
        panic!("missing clock must return an error");
    };
    assert!(
        matches!(err.current_context(), SshKitError::MissingClock),
        "expected MissingClock, got {:?}",
        err.current_context()
    );
}

#[test]
fn from_ctx_with_clock_uses_default_config() {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let ctx = Ctx::fixed(clock);

    let backend = CliBackend::from_ctx(&ctx).expect("valid context builds CliBackend");
    assert_eq!(backend.config().ssh_binary, PathBuf::from("ssh"));
    assert_eq!(backend.config().scp_binary, PathBuf::from("scp"));
    assert_eq!(backend.config().connect_timeout, Duration::from_secs(30));
    assert!(backend.config().batch_mode);
    assert_eq!(
        backend.config().host_key_checking,
        HostKeyChecking::AcceptNew
    );
    assert!(backend.config().known_hosts_file.is_none());
    assert_eq!(backend.config().max_output_bytes, 16 * 1024 * 1024);
}

#[test]
fn scp_shell_quotes_remote_paths_with_spaces_and_single_quotes() {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let runner = Arc::new(MockProcessRunner::new(CliOutput {
        exit_code: 0,
        stdout: String::new(),
        stderr: String::new(),
    }));

    let backend = CliBackend::new(CliBackendConfig::default(), clock, runner.clone());
    let host = Host::parse("deploy@10.0.0.5");

    backend
        .upload(
            &host,
            Path::new("/local/a.bin"),
            Path::new("/srv/my dir/it's.bin"),
        )
        .expect("upload succeeds");
    backend
        .download(
            &host,
            Path::new("/srv/my dir/it's.bin"),
            Path::new("/local/b.bin"),
        )
        .expect("download succeeds");

    let calls = runner.calls();
    assert_eq!(calls.len(), 2);
    let ul_sep = calls[0]
        .args
        .iter()
        .position(|arg| arg == "--")
        .expect("upload args contain -- separator");
    assert_eq!(calls[0].args[ul_sep + 1], "/local/a.bin");
    assert_eq!(
        calls[0].args[ul_sep + 2],
        "deploy@10.0.0.5:'/srv/my dir/it'\\''s.bin'"
    );

    let dl_sep = calls[1]
        .args
        .iter()
        .position(|arg| arg == "--")
        .expect("download args contain -- separator");
    assert_eq!(
        calls[1].args[dl_sep + 1],
        "deploy@10.0.0.5:'/srv/my dir/it'\\''s.bin'"
    );
    assert_eq!(calls[1].args[dl_sep + 2], "/local/b.bin");
}

#[test]
fn rejects_leading_dash_and_whitespace_in_user_hostname_or_proxy() {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let runner = Arc::new(MockProcessRunner::new(CliOutput {
        exit_code: 0,
        stdout: String::new(),
        stderr: String::new(),
    }));
    let backend = CliBackend::new(CliBackendConfig::default(), clock, runner.clone());

    let bad_hosts = [
        Host::parse("deploy@-oProxyCommand=evil"),
        Host::parse("-oProxyCommand=evil@app.internal"),
        Host::parse("deploy@bad host.internal"),
        Host::parse("bad user@app.internal"),
        Host::parse("deploy@app.internal").via(Host::parse("ops@-oProxyCommand=evil")),
    ];

    for bad_host in &bad_hosts {
        let exec_err = backend
            .execute(bad_host, &Command::new("id"))
            .expect_err("invalid host must fail execute");
        assert!(matches!(
            exec_err.current_context(),
            SshKitError::Operation(_)
        ));

        let upload_err = backend
            .upload(bad_host, Path::new("/a"), Path::new("/b"))
            .expect_err("invalid host must fail upload");
        assert!(matches!(
            upload_err.current_context(),
            SshKitError::Operation(_)
        ));

        let download_err = backend
            .download(bad_host, Path::new("/a"), Path::new("/b"))
            .expect_err("invalid host must fail download");
        assert!(matches!(
            download_err.current_context(),
            SshKitError::Operation(_)
        ));
    }

    assert!(
        runner.calls().is_empty(),
        "runner must not be called for invalid host identifiers"
    );
}

#[test]
fn max_output_bytes_bounds_captured_stdout_and_stderr() {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let runner = Arc::new(MockProcessRunner::new(CliOutput {
        exit_code: 0,
        stdout: "0123456789abcdef".to_string(),
        stderr: "fedcba9876543210".to_string(),
    }));

    let config = CliBackendConfig::new().with_max_output_bytes(6);
    let backend = CliBackend::new(config, clock, runner);
    let host = Host::parse("deploy@10.0.0.5");

    let result = backend
        .execute(&host, &Command::new("echo").arg("hi"))
        .expect("execute succeeds with bounded output");
    assert_eq!(result.stdout, "012345");
    assert_eq!(result.stderr, "fedcba");
}

#[cfg(unix)]
#[test]
fn system_process_runner_bounds_stdout_and_stderr_pipes() {
    use foundation_sshkit::SystemProcessRunner;

    let runner = SystemProcessRunner::new();
    let args = vec![
        "-c".to_string(),
        "printf '0123456789'; printf 'abcdefghij' >&2".to_string(),
    ];
    let output = runner
        .run(Path::new("/bin/sh"), &args, 4)
        .expect("system runner executes /bin/sh");
    assert_eq!(output.exit_code, 0);
    assert_eq!(output.stdout, "0123");
    assert_eq!(output.stderr, "abcd");
}
