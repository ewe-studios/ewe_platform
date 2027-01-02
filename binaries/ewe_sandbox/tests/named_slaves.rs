//! Named slave routing with real Linux command processes.

#![cfg(all(target_os = "linux", feature = "operator-cli"))]

use std::io::Write as _;
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::OnceLock;
use std::time::Duration;

use foundation_context::Ctx;

/// The private configuration root of this test.
///
/// WHY: A shared registry lock makes the control plane answer "registry is busy".
/// WHAT: every process of this test uses the config root of its own directory.
static CONFIG_ROOT: OnceLock<PathBuf> = OnceLock::new();

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let base = Path::new("/tmp");
        for sequence in 0..100 {
            let path = base.join(format!("ewe-n-{}-{sequence}", std::process::id()));
            match std::fs::DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => panic!("create the host slave fixture: {error}"),
            }
        }
        panic!("no directory is available for the host slave test");
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Service(Child);

impl Service {
    fn stop(&mut self) {
        if self.0.try_wait().expect("read process state").is_none() {
            // SAFETY: This sends a stop signal to the child that the test owns.
            let result = unsafe { libc::kill(i32::try_from(self.0.id()).unwrap(), libc::SIGTERM) };
            assert_eq!(result, 0);
        }
        let ctx = Ctx::host();
        let deadline = ctx.clock().now() + Duration::from_secs(10);
        while self.0.try_wait().expect("refresh process state").is_none() {
            assert!(ctx.clock().now() < deadline, "the service did not stop");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn cli() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ewe_sandbox"));
    command
        .env(
            "EWE_SANDBOX_CONFIG_DIR",
            CONFIG_ROOT.get().expect("the test config root").as_os_str(),
        )
        .stdin(Stdio::null());
    command
}

fn spawn(mut command: Command, socket: &Path) -> Service {
    let mut service = Service(command.spawn().expect("start the sandbox service"));
    let ctx = Ctx::host();
    let deadline = ctx.clock().now() + Duration::from_secs(15);
    while !socket.exists() {
        assert!(
            service.0.try_wait().unwrap().is_none(),
            "the service exited before binding"
        );
        assert!(ctx.clock().now() < deadline, "the service did not bind");
        std::thread::sleep(Duration::from_millis(10));
    }
    service
}

fn slave(socket: &Path, name: &str, token: &Path) -> Service {
    let mut command = cli();
    command
        .args(["slave", "--name", name, "--listen"])
        .arg(format!("unix:{}", socket.display()))
        .arg("--token-file")
        .arg(token);
    spawn(command, socket)
}

fn control(socket: &Path, state: &Path, registrations: &[&str]) -> Command {
    let mut command = cli();
    command
        .env("EWE_SANDBOX_STATE_DIR", state)
        .args(["serve", "--listen"])
        .arg(format!("unix:{}", socket.display()));
    for registration in registrations {
        command.args(["--slave", registration]);
    }
    command
}

fn connect_args(socket: &Path, arguments: &[&str]) -> Vec<String> {
    let endpoint = format!("unix:{}", socket.display());
    let mut full = Vec::with_capacity(arguments.len() + 2);
    if let Some((command, rest)) = arguments.split_first() {
        full.push((*command).to_string());
        full.push("--connect".to_string());
        full.push(endpoint);
        full.extend(rest.iter().map(|arg| (*arg).to_string()));
    } else {
        full.push("--connect".to_string());
        full.push(endpoint);
    }
    full
}

fn call(socket: &Path, arguments: &[&str]) -> Output {
    cli()
        .args(connect_args(socket, arguments))
        .output()
        .expect("run the sandbox command")
}

fn text(output: Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("command text")
        .trim()
        .to_string()
}

fn parent_pid(socket: &Path, name: &str) -> u32 {
    text(call(
        socket,
        &["exec", "--name", name, "--", "/bin/sh", "-c", "echo $PPID"],
    ))
    .parse()
    .expect("slave process identifier")
}

fn assert_streamed_input(socket: &Path) {
    let mut exec = cli()
        .args(connect_args(
            socket,
            &["exec", "--name", "builder", "--", "/usr/bin/wc", "-c"],
        ))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("start the piped command");
    let input = vec![b'X'; 160 * 1024];
    exec.stdin
        .take()
        .expect("a writable input pipe")
        .write_all(&input)
        .expect("write several chunks and close the pipe");
    let output = text(
        exec.wait_with_output()
            .expect("wait for input EOF and exit"),
    );
    assert_eq!(output.parse::<usize>().expect("byte count"), input.len());
}

/// WHY: Registration and managed creation share one exact name namespace.
/// WHAT: Route to two named external processes, reject impersonation, and clean owned state.
#[test]
fn named_linux_slaves_use_exact_routes_and_ownership() {
    let dir = TestDirectory::new();
    CONFIG_ROOT
        .set(dir.0.clone())
        .expect("this test sets its config root once");
    let root = &dir.0;
    let a_socket = root.join("a.sock");
    let b_socket = root.join("b.sock");
    let c_socket = root.join("c.sock");
    let state = root.join("state");
    let key_a = root.join("a.key");
    let key_b = root.join("b.key");
    std::fs::write(&key_a, "sample-credential-a").unwrap();
    std::fs::write(&key_b, "sample-credential-b").unwrap();
    let mut a = slave(&a_socket, "builder", &key_a);
    let mut b = slave(&b_socket, "runner", &key_b);
    let register_a = format!(
        "address=unix:{},token-file={}",
        a_socket.display(),
        key_a.display()
    );
    let register_b = format!(
        "address=unix:{},token-file={}",
        b_socket.display(),
        key_b.display()
    );
    let wrong = format!(
        "address=unix:{},token-file={}",
        a_socket.display(),
        key_b.display()
    );
    assert!(!control(&c_socket, &state, &[&wrong])
        .output()
        .unwrap()
        .status
        .success());
    assert!(!c_socket.exists());

    let mut provider = spawn(
        control(&c_socket, &state, &[&register_a, &register_b]),
        &c_socket,
    );
    assert_eq!(parent_pid(&c_socket, "builder"), a.0.id());
    assert_eq!(parent_pid(&c_socket, "runner"), b.0.id());
    assert_streamed_input(&c_socket);
    let discover = text(call(&c_socket, &["list"]));
    assert!(discover.lines().any(|row| row.ends_with("name=builder")));
    assert!(discover.lines().any(|row| row.ends_with("name=runner")));

    let create = ["create", "--driver", "host", "--name", "builder"];
    assert!(!call(&c_socket, &create).status.success());

    assert_managed_lifecycle(&c_socket, &state);

    a.stop();
    assert!(!a_socket.exists(), "the stopped slave left its socket");
    let mut impostor = slave(&a_socket, "impostor", &key_a);
    assert!(
        !call(&c_socket, &["exec", "--name", "builder", "--", "/bin/true"])
            .status
            .success()
    );
    impostor.stop();
    assert!(!a_socket.exists(), "the stopped slave left its socket");
    let mut restarted = slave(&a_socket, "builder", &key_a);
    assert_eq!(parent_pid(&c_socket, "builder"), restarted.0.id());

    provider.stop();
    assert!(restarted.0.try_wait().unwrap().is_none());
    assert!(b.0.try_wait().unwrap().is_none());
    let mut new_control = spawn(
        control(&c_socket, &state, &[&register_a, &register_b]),
        &c_socket,
    );
    assert_eq!(parent_pid(&c_socket, "runner"), b.0.id());
    new_control.stop();
}

fn assert_managed_lifecycle(socket: &Path, state: &Path) {
    let id = text(call(
        socket,
        &["create", "--driver", "host", "--name", "managed"],
    ));
    let managed_pid = parent_pid(socket, "managed");
    let output = call(
        socket,
        &[
            "exec",
            id.as_str(),
            "--",
            "/bin/sh",
            "-c",
            "echo $PPID; exit 7",
        ],
    );
    assert_eq!(output.status.code(), Some(7));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout)
            .trim()
            .parse::<u32>()
            .unwrap(),
        managed_pid
    );
    text(call(socket, &["stop", "--require-clean", id.as_str()]));
    assert!(!state.join("host-slaves").join(&id).exists());
    // SAFETY: Signal zero checks a process identifier and sends no signal.
    assert_eq!(
        unsafe { libc::kill(i32::try_from(managed_pid).unwrap(), 0) },
        -1
    );

    let contenders = std::thread::scope(|scope| {
        let request = || call(socket, &["create", "--driver", "host", "--name", "race"]);
        let first = scope.spawn(request);
        let second = scope.spawn(request);
        [first.join().unwrap(), second.join().unwrap()]
    });
    assert_eq!(
        contenders
            .iter()
            .filter(|result| result.status.success())
            .count(),
        1
    );
    let winner = contenders
        .into_iter()
        .find(|result| result.status.success())
        .unwrap();
    let winner = text(winner);
    text(call(socket, &["stop", "--require-clean", &winner]));

    let failed = call(
        socket,
        &[
            "create",
            "--driver",
            "host",
            "--name",
            "retryable",
            "--workdir",
            "/proc/1/ewe-sandbox-inaccessible",
        ],
    );
    assert!(!failed.status.success());
    let recovered = text(call(
        socket,
        &["create", "--driver", "host", "--name", "retryable"],
    ));
    text(call(socket, &["stop", "--require-clean", &recovered]));
}
