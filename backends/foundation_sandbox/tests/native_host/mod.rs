//! The native side-effect tests (feature 05).
//!
//! The process spawner and the connector use the real operating system, with no
//! virtual machine. The tests run on Linux and macOS.

use std::io::{Read, Write};
use std::os::fd::AsRawFd as _;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
#[cfg(target_os = "linux")]
use std::sync::Arc;
use std::time::Duration;

use foundation_context::Ctx;
use foundation_core::env;
use foundation_sandbox::native::host::{parent_is_gone, NativeConnector, NativeProcessSpawner};
use foundation_sandbox::shared::control::SlaveClient;
use foundation_sandbox::shared::driver::SlaveEndpoint;
use foundation_sandbox::shared::host::{HostConfig, ProcessSpawner, ProcessSpec, SlaveConnector};
use foundation_sandbox::shared::limits::SandboxLimits;
use foundation_sandbox::shared::rpc::messages::SlaveInfo;

/// A native context with the real timer.
fn native_ctx() -> Ctx {
    crate::pool::pool();
    let ctx = Ctx::host();
    let env = env::system(&ctx).expect("the system environment builds");
    ctx.store(env);
    ctx
}

fn host_fs() -> foundation_nativeapis::shared::vfs::dynfs::DynFs {
    foundation_sandbox::native::host::host_file_system().expect("open the test filesystem")
}

/// A unique temporary directory.
///
/// The socket tests use `/tmp` when it exists: a Unix socket address is short,
/// and the default macOS temporary directory is longer than that limit.
fn temp_dir(tag: &str) -> PathBuf {
    let base = if Path::new("/tmp").is_dir() {
        PathBuf::from("/tmp")
    } else {
        std::env::temp_dir()
    };
    let path = base.join(format!("ewe-nh-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("the temporary directory");
    path
}

/// A process spec whose output goes to `dir`.
fn spec(program: &str, args: &[&str], dir: &Path) -> ProcessSpec {
    ProcessSpec {
        program: PathBuf::from(program),
        args: args.iter().map(ToString::to_string).collect(),
        env: vec![("EWE_TEST".to_string(), "1".to_string())],
        cwd: dir.to_path_buf(),
        stdout: dir.join("out.log"),
        stderr: dir.join("err.log"),
        kill_with_parent: true,
        extra_fds: Vec::new(),
    }
}

/// A parent at process identifier 1 is a live parent.
///
/// A micro virtual machine (VM) and a container start the slave as process
/// identifier (PID) 1, so every child of the slave has parent PID 1. The
/// parent-death guard must not read PID 1 as a dead parent (issue #1439).
#[test]
fn a_process_identifier_1_parent_is_alive() {
    assert!(
        !parent_is_gone(1, 1),
        "a child of process identifier 1 keeps its live parent"
    );
    assert!(!parent_is_gone(42, 42), "an unchanged parent is alive");
    assert!(
        parent_is_gone(42, 1),
        "a different parent means the spawner died"
    );
    assert!(parent_is_gone(42, 43));
}

#[test]
fn spawn_env_is_empty() {
    let dir = temp_dir("env");
    let spawner = NativeProcessSpawner::new();
    let child = crate::pool::block_on(spawner.spawn(spec("/usr/bin/env", &[], &dir)))
        .expect("the child starts");
    let exit = crate::pool::block_on(child.wait()).expect("the child exits");
    assert_eq!(exit.code, Some(0));
    let output = std::fs::read_to_string(dir.join("out.log")).expect("the output");
    assert!(
        output.contains("EWE_TEST=1"),
        "the given environment is there"
    );
    assert!(!output.contains("HOME="), "the host environment is cleared");
    assert!(!output.contains("PATH="), "the host environment is cleared");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn spawn_inherits_a_descriptor_mapped_to_itself() {
    let dir = std::env::temp_dir().join(format!("ewe-nh-same-descriptor-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create the test directory");
    let input = dir.join("input");
    std::fs::write(&input, "inherited").expect("write the descriptor fixture");
    let file = std::fs::File::open(input).expect("open the fixture with close-on-exec");
    let fd = file.as_raw_fd();
    let path = format!("/dev/fd/{fd}");
    let mut child_spec = spec("/bin/cat", &[&path], &dir);
    child_spec.extra_fds.push((fd, file.into()));

    let spawner = NativeProcessSpawner::new();
    let child = crate::pool::block_on(spawner.spawn(child_spec)).expect("start the child");
    let exit = crate::pool::block_on(child.wait()).expect("wait for the child");
    let stdout = std::fs::read_to_string(dir.join("out.log")).expect("read the output");
    let stderr = std::fs::read_to_string(dir.join("err.log")).expect("read the error log");
    std::fs::remove_dir_all(dir).expect("remove the test directory");

    assert_eq!(exit.code, Some(0), "{stderr}");
    assert_eq!(stdout, "inherited");
}

#[test]
fn spawn_wait_and_signal() {
    let dir = temp_dir("signal");
    let spawner = NativeProcessSpawner::new();
    let child = crate::pool::block_on(spawner.spawn(spec("/bin/sh", &["-c", "exit 7"], &dir)))
        .expect("the child starts");
    let exit = crate::pool::block_on(child.wait()).expect("the child exits");
    assert_eq!(exit.code, Some(7));
    assert_eq!(exit.signal, None);

    let child = crate::pool::block_on(spawner.spawn(spec("/bin/sleep", &["60"], &dir)))
        .expect("the child starts");
    child.signal(libc::SIGKILL).expect("the signal");
    let exit = crate::pool::block_on(child.wait()).expect("the child exits");
    assert_eq!(exit.signal, Some(libc::SIGKILL));
    // A signal after the recorded exit is a no-op.
    child.signal(libc::SIGKILL).expect("the signal is ignored");
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(target_os = "linux")]
#[test]
fn spawn_kill_with_parent() {
    let dir = temp_dir("parent");
    let pid_file = dir.join("sleep.pid");
    let mut helper = std::process::Command::new(std::env::current_exe().expect("the test binary"))
        .args([
            "--exact",
            "native_host::helper_entry",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("EWE_TEST_PID_FILE", &pid_file)
        .spawn()
        .expect("the helper starts");
    let sleep_pid = wait_for_pid(&pid_file);
    helper.kill().expect("the helper is killed");
    let _ = helper.wait();

    let ctx = Ctx::host();
    let deadline = ctx.clock().now() + Duration::from_secs(2);
    while process_exists(sleep_pid) {
        assert!(
            ctx.clock().now() < deadline,
            "the grandchild is still alive after the parent died"
        );
        std::thread::yield_now();
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The helper of `spawn_kill_with_parent`.
///
/// It starts a `sleep` with the parent-death signal and writes its pid, then
/// parks. The test kills this process.
#[cfg(target_os = "linux")]
#[test]
fn helper_entry() {
    let Ok(pid_file) = std::env::var("EWE_TEST_PID_FILE") else {
        return;
    };
    let dir = PathBuf::from(&pid_file)
        .parent()
        .expect("the pid file has a directory")
        .to_path_buf();
    let spawner = NativeProcessSpawner::new();
    let child = crate::pool::block_on(spawner.spawn(ProcessSpec {
        program: PathBuf::from("/bin/sleep"),
        args: vec!["60".to_string()],
        env: Vec::new(),
        cwd: dir.clone(),
        stdout: dir.join("sleep.out"),
        stderr: dir.join("sleep.err"),
        kill_with_parent: true,
        extra_fds: Vec::new(),
    }))
    .expect("the sleep starts");
    std::fs::write(&pid_file, child.pid().to_string()).expect("the pid file");
    loop {
        std::thread::park();
    }
}

#[cfg(target_os = "linux")]
#[test]
fn spawn_survives_pool_thread_exit() {
    let dir = temp_dir("survives");
    let spawner = Arc::new(NativeProcessSpawner::new());
    let shared = Arc::clone(&spawner);
    let child_dir = dir.clone();
    let pid = std::thread::spawn(move || {
        let child = crate::pool::block_on(shared.spawn(spec("/bin/sleep", &["60"], &child_dir)))
            .expect("the child starts");
        child.pid()
    })
    .join()
    .expect("the short thread ends");
    assert!(process_exists(pid), "the child outlives the calling thread");
    if let Ok(pid) = libc::pid_t::try_from(pid) {
        // SAFETY: `pid` names the child that this process started.
        let _ = unsafe { libc::kill(pid, libc::SIGKILL) };
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(target_os = "linux")]
#[test]
fn dropping_an_unclaimed_delivery_stops_the_child() {
    let directory = temp_dir("unclaimed-child");
    let spawner = NativeProcessSpawner::new();
    let spec = spec(
        "/bin/sh",
        &["-c", r#"printf '%s\n' "$$"; exec sleep 60"#],
        &directory,
    );
    let prepared = crate::pool::block_on(spawner.prepare(spec)).expect("prepare child logs");
    let delivery = spawner.launch(prepared).expect("queue the prepared child");
    let pid = wait_for_pid(&directory.join("out.log"));
    let was_running = spawner.is_running(pid);
    drop(delivery);
    let ctx = Ctx::host();
    let deadline = ctx.clock().now() + Duration::from_secs(5);
    while spawner.is_running(pid) {
        assert!(
            ctx.clock().now() < deadline,
            "the unclaimed child is still running"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        was_running,
        "the child started before delivery was canceled"
    );
    std::fs::remove_dir_all(directory).expect("remove child fixture");
}

/// The last process identifier that a helper wrote.
#[cfg(target_os = "linux")]
fn wait_for_pid(path: &Path) -> u32 {
    let ctx = Ctx::host();
    let deadline = ctx.clock().now() + Duration::from_secs(5);
    loop {
        if let Ok(text) = std::fs::read_to_string(path) {
            if let Ok(pid) = text.trim().parse() {
                return pid;
            }
        }
        assert!(ctx.clock().now() < deadline, "the helper wrote no pid");
        std::thread::yield_now();
    }
}

/// Whether a process with `pid` exists and is not a zombie.
///
/// `kill(pid, 0)` succeeds for a zombie, so it reports an ended process as
/// live on a host whose init has not reaped the orphan yet (issue #1459). Read
/// the kernel state and treat `Z` as ended.
#[cfg(target_os = "linux")]
fn process_exists(pid: u32) -> bool {
    let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
        return false;
    };
    // The format is `pid (name) state ppid ...`, and the name can hold a space
    // and a parenthesis, so the state follows the last `)`.
    let Some(close) = stat.rfind(')') else {
        return false;
    };
    let state = stat[close + 1..].split_whitespace().next().unwrap_or("");
    state != "Z"
}

/// A Unix-socket HTTP server that reads a request and answers one response.
fn serve_http(path: &Path, response: Vec<u8>) -> std::thread::JoinHandle<Vec<u8>> {
    let listener = UnixListener::bind(path).expect("bind the socket");
    std::thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return Vec::new();
        };
        let mut request = Vec::new();
        let mut buffer = [0_u8; 1024];
        loop {
            match stream.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(count) => {
                    request.extend_from_slice(&buffer[..count]);
                    if request.windows(4).any(|window| window == b"\r\n\r\n") {
                        break;
                    }
                }
            }
        }
        let _ = stream.write_all(&response);
        let _ = stream.flush();
        request
    })
}

/// The HTTP response that carries one Connect JSON message.
fn connect_response(body: &[u8]) -> Vec<u8> {
    let mut response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\
         Connection: close\r\n\r\n",
        body.len()
    )
    .into_bytes();
    response.extend_from_slice(body);
    response
}

fn info_body() -> Vec<u8> {
    serde_json::to_vec(&SlaveInfo {
        name: None,
        slave_version: "test".to_string(),
        arch: "x86_64".to_string(),
        kernel: "test".to_string(),
        is_pid1: false,
        prepared: false,
        can_control: false,
    })
    .expect("the info message serializes")
}

#[test]
fn connector_unix() {
    let dir = temp_dir("unix");
    let socket = dir.join("slave.sock");
    let server = serve_http(&socket, connect_response(&info_body()));
    let ctx = native_ctx();
    let connector = NativeConnector;
    let transport = connector
        .connect(
            &ctx,
            &SlaveEndpoint::Unix {
                path: socket.clone(),
            },
            &SandboxLimits::default(),
        )
        .expect("the transport builds");
    let client =
        SlaveClient::new(ctx, transport, SandboxLimits::default()).expect("the client builds");
    let info = crate::pool::block_on(client.info(Duration::from_secs(5))).expect("the info call");
    assert_eq!(info.slave_version, "test");
    let request = server.join().expect("the server ends");
    let request = String::from_utf8_lossy(&request).to_lowercase();
    assert!(request.contains("info"), "the server saw the Info call");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A server for the vsock preamble tests.
fn serve_preamble(
    path: &Path,
    reply: &'static [u8],
    then_http: bool,
) -> std::thread::JoinHandle<Vec<u8>> {
    let listener = UnixListener::bind(path).expect("bind the socket");
    std::thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return Vec::new();
        };
        let mut preamble = Vec::new();
        let mut byte = [0_u8; 1];
        while let Ok(1) = stream.read(&mut byte) {
            preamble.push(byte[0]);
            if byte[0] == b'\n' {
                break;
            }
        }
        let _ = stream.write_all(reply);
        let _ = stream.flush();
        if !then_http {
            return preamble;
        }
        let mut request = Vec::new();
        let mut buffer = [0_u8; 1024];
        let _ = stream.read(&mut buffer);
        request.extend_from_slice(&buffer);
        let response = connect_response(&info_body());
        let _ = stream.write_all(&response);
        let _ = stream.flush();
        preamble
    })
}

fn info_call(
    ctx: Ctx,
    socket: &Path,
) -> foundation_sandbox::shared::error::SandboxResult<SlaveInfo> {
    let connector = NativeConnector;
    let transport = connector.connect(
        &ctx,
        &SlaveEndpoint::FirecrackerVsock {
            uds: socket.to_path_buf(),
            port: 1024,
        },
        &SandboxLimits::default(),
    )?;
    let client = SlaveClient::new(ctx, transport, SandboxLimits::default())?;
    crate::pool::block_on(client.info(Duration::from_secs(5)))
}

#[test]
fn connector_preamble_ok() {
    let dir = temp_dir("preamble-ok");
    let socket = dir.join("v.sock");
    let server = serve_preamble(&socket, b"OK 1073741824\n", true);
    let ctx = native_ctx();
    let info = info_call(ctx, &socket).expect("the info call");
    assert_eq!(info.slave_version, "test");
    let preamble = server.join().expect("the server ends");
    assert_eq!(preamble, b"CONNECT 1024\n".to_vec());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn connector_preamble_closed() {
    let dir = temp_dir("preamble-closed");
    let socket = dir.join("v.sock");
    let server = serve_preamble(&socket, b"", false);
    let ctx = native_ctx();
    let result = info_call(ctx, &socket);
    assert!(result.is_err(), "a closed connection fails the call");
    let _ = server.join();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn connector_preamble_bad_reply() {
    let dir = temp_dir("preamble-bad");
    let socket = dir.join("v.sock");
    let server = serve_preamble(&socket, b"NO\n", false);
    let ctx = native_ctx();
    let result = info_call(ctx, &socket);
    assert!(result.is_err(), "a wrong reply fails the call");
    let _ = server.join();
    let _ = std::fs::remove_dir_all(&dir);
}

// WHY: Settings discovery must see the filesystem supplied by the caller.
// WHAT: A legacy cache exists only in a memory filesystem and is selected.
#[test]
fn injected_filesystem_selects_legacy_cache() {
    use foundation_nativeapis::shared::vfs::{dynfs::DynFs, MemoryFs, VfsFileSystem};
    use foundation_sandbox::native::host::SandboxPaths;

    let fs = MemoryFs::new(native_ctx());
    fs.mkdir_all("/legacy/ewe-sandbox/tools")
        .expect("create legacy cache");
    let env = |key: &str| match key {
        "HOME" => Some("/client".to_string()),
        "XDG_CACHE_HOME" => Some("/legacy".to_string()),
        _ => None,
    };
    let paths = SandboxPaths::discover(&DynFs::new(std::sync::Arc::new(fs)), env);
    assert_eq!(paths.cache, PathBuf::from("/legacy/ewe-sandbox"));
}

#[test]
fn discover_order() {
    use foundation_sandbox::native::host::SandboxPaths;
    use foundation_sandbox::shared::{host::managed_guest, spec::GuestArch};

    let dir = temp_dir("discover");
    let firecracker = dir.join("firecracker");
    std::fs::write(&firecracker, b"binary").expect("the firecracker file");
    let environment = |name: &str| -> Option<String> {
        match name {
            "EWE_SANDBOX_STATE_DIR" => Some("/state/env".to_string()),
            "XDG_RUNTIME_DIR" => Some("/run/user".to_string()),
            "EWE_SANDBOX_CACHE_DIR" => Some("/cache/env".to_string()),
            "XDG_CACHE_HOME" => Some("/cache/xdg".to_string()),
            "HOME" => Some("/home/tester".to_string()),
            "EWE_SANDBOX_SLAVE" => Some("/slave/env".to_string()),
            "EWE_FIRECRACKER" => Some(firecracker.display().to_string()),
            "EWE_FIRECRACKER_NET" => Some("/net/env".to_string()),
            "EWE_SANDBOX_KRUN" => Some("/krun/env".to_string()),
            "EWE_LIBKRUN" => Some("/libkrun/env".to_string()),
            "EWE_SANDBOX_LIBKRUN_PROBE_TIMEOUT_SECONDS" => Some("45".to_string()),
            "EWE_SANDBOX_DRIVERS" => Some("docker, libkrun".to_string()),
            "UID" => Some("1000".to_string()),
            _ => None,
        }
    };
    let config = HostConfig::discover(&host_fs(), environment, Path::new("/exe"));
    assert_eq!(config.state_dir, PathBuf::from("/state/env"));
    assert_eq!(config.cache_dir, PathBuf::from("/cache/env"));
    assert_eq!(config.slave_path, Some(PathBuf::from("/slave/env")));
    assert_eq!(config.firecracker_path, Some(firecracker.clone()));
    assert_eq!(config.firecracker_net_path, Some(PathBuf::from("/net/env")));
    assert_eq!(config.krun_runner_path, Some(PathBuf::from("/krun/env")));
    assert_eq!(config.libkrun_path, Some(PathBuf::from("/libkrun/env")));
    assert_eq!(
        config.libkrun_probe_timeout,
        std::time::Duration::from_secs(45)
    );
    assert_eq!(
        config.driver_order,
        vec![
            foundation_sandbox::shared::ids::DriverId::Docker,
            foundation_sandbox::shared::ids::DriverId::Libkrun
        ]
    );

    let home = dir.join("home");
    let legacy_state = dir.join("run/ewe-sbx");
    let legacy_cache = dir.join("xdg-cache/ewe-sandbox");
    let legacy_registry = dir.join("xdg-config/ewe-sandbox");
    let environment = |name: &str| -> Option<String> {
        let path = match name {
            "HOME" => home.clone(),
            "XDG_RUNTIME_DIR" => legacy_state.parent()?.to_owned(),
            "XDG_CACHE_HOME" => legacy_cache.parent()?.to_owned(),
            "XDG_CONFIG_HOME" => legacy_registry.parent()?.to_owned(),
            _ => return None,
        };
        Some(path.display().to_string())
    };

    let root = home.join("config/ewe_sandbox");
    let paths = SandboxPaths::discover(&host_fs(), environment);
    assert_eq!(paths.root, root);
    assert_eq!(paths.state, root.join("state"));
    assert_eq!(paths.cache, root.join("cache"));
    assert_eq!(paths.registry, root.join("registry"));
    let config = HostConfig::discover(&host_fs(), environment, Path::new("/exe"));
    assert_eq!(
        config.slave_path,
        Some(managed_guest(&paths.cache, GuestArch::host()))
    );

    std::fs::create_dir_all(legacy_state.join("records")).expect("the existing records");
    std::fs::create_dir_all(legacy_registry.join("sandbox-hosts")).expect("the existing registry");
    let guest = managed_guest(&legacy_cache, GuestArch::host());
    std::fs::create_dir_all(guest.parent().expect("the guest parent")).expect("the existing tools");
    std::fs::write(&guest, b"guest").expect("the installed guest");
    let paths = SandboxPaths::discover(&host_fs(), environment);
    assert_eq!(paths.state, legacy_state);
    assert_eq!(paths.cache, legacy_cache);
    assert_eq!(paths.registry, legacy_registry);
    assert!(!paths.root.exists(), "discovery does not copy data");
    let config = HostConfig::discover(&host_fs(), environment, Path::new("/exe"));
    assert_eq!(config.slave_path, Some(guest));
    assert_eq!(config.firecracker_path, None);
    assert_eq!(config.krun_runner_path, None);
    assert_eq!(config.libkrun_path, None);
    let preferred = if cfg!(target_os = "macos") {
        foundation_sandbox::shared::ids::DriverId::Libkrun
    } else {
        foundation_sandbox::shared::ids::DriverId::Firecracker
    };
    assert_eq!(config.driver_order.first(), Some(&preferred));
    let _ = std::fs::remove_dir_all(&dir);
}

#[foundation_macros::valtron_test]
async fn long_state_uses_a_private_short_socket_root() {
    use std::os::unix::fs::PermissionsExt as _;

    use foundation_sandbox::shared::host::SandboxHost;

    let home = temp_dir("short-run");
    let state = home.join("a".repeat(100)).join("state");
    let host = SandboxHost::native(HostConfig {
        state_dir: state.clone(),
        ..HostConfig::default()
    });
    let ctx = foundation_context::Ctx::host();
    ctx.store(foundation_nativeapis::native::vfs::NativeFs::for_host(&home).unwrap());
    let runtime = host
        .run_root(&ctx)
        .await
        .expect("open the short run directory");
    assert_ne!(runtime, state);
    assert_eq!(host.config.state_dir, state);
    let socket = runtime.join("000000000000/slave.sock");
    foundation_sandbox::shared::ids::check_socket_path(&socket).expect("the socket path fits");
    let mode = std::fs::metadata(&runtime)
        .expect("the run directory")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o700);
    assert_eq!(
        host.run_root(&ctx).await.expect("reopen the run directory"),
        runtime
    );
    std::fs::remove_dir(&runtime).expect("remove the run directory");
    std::fs::remove_dir_all(home).expect("remove the fixture home");
}

#[test]
fn discover_uses_native_and_static_guest_programs_separately() {
    use foundation_sandbox::shared::ids::DriverId;
    use foundation_sandbox::shared::spec::GuestArch;

    let dir = temp_dir("discover-unified");
    let native = dir.join("agent_sandbox");
    let guest = dir.join(format!("agent_sandbox-{}", GuestArch::host().as_str()));
    std::fs::write(&native, b"host").expect("the native artifact");
    std::fs::write(&guest, b"guest").expect("the guest artifact");
    let config = HostConfig::discover(&host_fs(), |_| None, &dir);
    assert_eq!(config.slave_path.as_ref(), Some(&guest));
    #[cfg(all(feature = "firecracker", target_os = "linux"))]
    assert_eq!(config.firecracker_net_path.as_ref(), Some(&native));
    #[cfg(feature = "libkrun-runner")]
    assert_eq!(config.krun_runner_path.as_ref(), Some(&native));
    let config = HostConfig::discover(
        &host_fs(),
        |name| match name {
            "EWE_SANDBOX_DRIVERS" => Some("krun,firecracker".to_string()),
            "EWE_SANDBOX_SLAVE" => Some("custom-agent".to_string()),
            _ => None,
        },
        &dir,
    );
    assert_eq!(config.slave_path, Some(PathBuf::from("custom-agent")));
    assert_eq!(
        config.driver_order,
        vec![DriverId::Libkrun, DriverId::Firecracker]
    );
    std::fs::remove_dir_all(dir).expect("remove the artifact directory");
}

#[test]
fn discover_finds_installed_guest_and_firecracker() {
    use foundation_sandbox::shared::host::{managed_firecracker, managed_guest};
    use foundation_sandbox::shared::spec::GuestArch;

    let dir = temp_dir("discover-managed");
    let guest = managed_guest(&dir, GuestArch::host());
    let firecracker = managed_firecracker(&dir);
    std::fs::create_dir_all(guest.parent().expect("guest directory"))
        .expect("the managed artifact directory");
    std::fs::write(&guest, b"guest").expect("the installed guest");
    std::fs::write(&firecracker, b"firecracker").expect("the installed Firecracker");
    let config = HostConfig::discover(
        &host_fs(),
        |name| (name == "EWE_SANDBOX_CACHE_DIR").then(|| dir.display().to_string()),
        &dir,
    );
    assert_eq!(config.slave_path.as_ref(), Some(&guest));
    assert_eq!(config.firecracker_path.as_ref(), Some(&firecracker));
    std::fs::remove_dir_all(dir).expect("remove the managed artifact directory");
}

mod filesystem_boundary;
mod record;

#[cfg(feature = "control")]
#[test]
fn local_manager_requires_the_injected_host() {
    use foundation_sandbox::native::host::local_manager;
    use foundation_sandbox::shared::error::SandboxError;

    let error = foundation_core::valtron::block_on_future_scoped(local_manager(&Ctx::host(), None))
        .err()
        .expect("a host is required before opening the record store");
    assert!(matches!(
        error.current_context(),
        SandboxError::HostNotConfigured
    ));
}
