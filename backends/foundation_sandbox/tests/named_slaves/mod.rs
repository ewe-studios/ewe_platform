//! Named slave routing with real Linux command processes.

use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

struct Service(Child);

impl Service {
    fn stop(&mut self) {
        if self.0.try_wait().expect("read process state").is_none() {
            // SAFETY: This sends a stop signal to the child that the test owns.
            let result = unsafe { libc::kill(i32::try_from(self.0.id()).unwrap(), libc::SIGTERM) };
            assert_eq!(result, 0);
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        while self.0.try_wait().expect("refresh process state").is_none() {
            assert!(Instant::now() < deadline, "the service did not stop");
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
    let mut command = Command::new(env!("CARGO_BIN_EXE_agent_sandbox"));
    command.stdin(Stdio::null());
    command
}

fn spawn(mut command: Command, socket: &Path) -> Service {
    let mut service = Service(command.spawn().expect("start the sandbox service"));
    let deadline = Instant::now() + Duration::from_secs(15);
    while !socket.exists() {
        assert!(
            service.0.try_wait().unwrap().is_none(),
            "the service exited before binding"
        );
        assert!(Instant::now() < deadline, "the service did not bind");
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

fn call(socket: &Path, arguments: &[&str]) -> Output {
    cli()
        .env("EWE_SANDBOX_CONNECT", format!("unix:{}", socket.display()))
        .args(arguments)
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

/// WHY: Registration and managed creation share one exact name namespace.
/// WHAT: Route to two named external processes, reject impersonation, and clean owned state.
#[test]
fn named_linux_slaves_use_exact_routes_and_ownership() {
    let dir = tempfile::Builder::new()
        .prefix("ewe-n-")
        .tempdir_in("/tmp")
        .expect("a short local directory");
    let root = dir.path();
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
    let create = ["create", "--driver", "host", "--name", "builder"];
    assert!(!call(&c_socket, &create).status.success());

    let id = text(call(
        &c_socket,
        &["create", "--driver", "host", "--name", "managed"],
    ));
    let managed_pid = parent_pid(&c_socket, "managed");
    let output = call(
        &c_socket,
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
    text(call(&c_socket, &["stop", "--require-clean", id.as_str()]));
    assert!(!state.join("host-slaves").join(&id).exists());

    a.stop();
    let mut impostor = slave(&a_socket, "impostor", &key_a);
    assert!(
        !call(&c_socket, &["exec", "--name", "builder", "--", "/bin/true"])
            .status
            .success()
    );
    impostor.stop();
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
