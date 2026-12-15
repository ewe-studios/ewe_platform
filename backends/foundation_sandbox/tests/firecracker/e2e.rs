//! The real microVM tests (feature 05).
//!
//! Each test calls `probe()` first. A host without `/dev/kvm`, the
//! `firecracker` program or the slave program prints the report and returns.
//! The continuous integration (CI) job of feature 06 sets
//! `EWE_SANDBOX_E2E_REQUIRED=1`, so a skipped run fails there.

use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use foundation_context::Ctx;
use foundation_core::env;
use foundation_sandbox::native::artifacts::{ArtifactStore, sha256_hex};
use foundation_sandbox::native::firecracker::GuestNetworkConfig;
use foundation_sandbox::native::firecracker::driver::{FirecrackerDriver, boot_args};
use foundation_sandbox::shared::command::Command;
use foundation_sandbox::shared::control::{
    ManagerConfig, MemoryRecordStore, RecordStore as _, SandboxHandle, SandboxManager,
    SandboxProvider,
};
use foundation_sandbox::shared::driver::SandboxDriver;
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::host::{
    ChildProcess, HostConfig, ProcessSpawner, ProcessSpec, SandboxHost,
};
use foundation_sandbox::shared::spec::{GuestArch, NetworkMode, RootFs, RootMode, SandboxSpec};
use foundation_sandbox::shared::{BoxFuture, error::SandboxResult};

/// A host that can run a microVM, or `None` with the reason.
fn usable_host() -> Option<(Ctx, SandboxHost)> {
    crate::pool::pool();
    let ctx = Ctx::host();
    let effects = env::system(&ctx).ok()?;
    ctx.store(effects);
    let exe_dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    // The guest network helper is a binary of this package. Cargo gives its
    // path to an integration test as `CARGO_BIN_EXE_<name>`. The build puts it
    // outside the test binary's directory, so the sibling rule alone does not
    // find it. A value in the environment still wins.
    let config = HostConfig::discover(
        &foundation_sandbox::native::host::host_file_system().expect("open the test filesystem"),
        |name| {
            std::env::var(name).ok().or_else(|| match name {
                "EWE_FIRECRACKER_NET" => {
                    option_env!("CARGO_BIN_EXE_agent_sandbox").map(ToString::to_string)
                }
                _ => None,
            })
        },
        &exe_dir,
    );
    let host = SandboxHost::native(config);
    ctx.store(host.clone());
    ctx.store(
        foundation_sandbox::native::host::native_host_file_system()
            .expect("open fixture filesystem"),
    );
    let report = crate::pool::block_on(FirecrackerDriver::new().probe(ctx.clone()));
    if !report.usable {
        // In CI the environment variable turns a skip into a failure, so the
        // job cannot pass by running no microVM (feature 06, section 6.8).
        assert!(
            std::env::var("EWE_SANDBOX_E2E_REQUIRED").as_deref() != Ok("1"),
            "the CI runner cannot run Firecracker: {report:?}"
        );
        eprintln!("skip: the host cannot run Firecracker: {report:?}");
        return None;
    }
    Some((ctx, host))
}

/// The continuous integration root file system.
///
/// The kernel is fetched here too, outside the boot deadline. The driver then
/// finds both files in the cache, so a cold network does not count as a boot
/// time.
fn ci_rootfs(ctx: &Ctx, host: &SandboxHost) -> PathBuf {
    let store = ArtifactStore::new(ctx.clone(), host.config.cache_dir.clone());
    let _ =
        crate::pool::block_on(store.firecracker_kernel(GuestArch::host())).expect("the CI kernel");
    crate::pool::block_on(store.firecracker_ci_rootfs(GuestArch::host()))
        .expect("the CI root file system")
}

/// A manager with this driver.
fn manager(ctx: &Ctx, host: &SandboxHost) -> Arc<SandboxManager> {
    manager_with_driver(ctx, host, FirecrackerDriver::new())
}

fn manager_with_driver(
    ctx: &Ctx,
    host: &SandboxHost,
    driver: FirecrackerDriver,
) -> Arc<SandboxManager> {
    Arc::new(SandboxManager::new(
        ctx.clone(),
        vec![Arc::new(driver)],
        host.connector.clone(),
        Arc::new(MemoryRecordStore::default()),
        ManagerConfig::default(),
    ))
}

/// Creates one sandbox with the CI image.
fn create(host: &SandboxHost, manager: &SandboxManager, rootfs: &std::path::Path) -> SandboxHandle {
    create_spec(
        host,
        manager,
        SandboxSpec::new(RootFs::SquashfsImage(rootfs.to_path_buf())),
    )
}

/// Creates one sandbox, and prints why the start failed.
///
/// A failed launch removes its run directory (invariant I5). The error holds
/// the last bytes of `console.log` and `vmm.log`, so this function prints them
/// with the state directory and the two host devices. It then panics with the
/// error, as the test expects.
fn create_spec(host: &SandboxHost, manager: &SandboxManager, spec: SandboxSpec) -> SandboxHandle {
    match crate::pool::block_on(manager.create(spec)) {
        Ok(sandbox) => sandbox,
        Err(error) => {
            print_start_failure(host, error.current_context());
            panic!("the sandbox starts: {error}");
        }
    }
}

/// Prints the substrate log tail and the host state of a failed start.
fn print_start_failure(host: &SandboxHost, error: &SandboxError) {
    eprintln!("--- the sandbox did not start ---");
    match error {
        SandboxError::SubstrateExited { code, log_tail } => {
            eprintln!("the substrate exited with code {code:?}");
            eprintln!("--- console.log and vmm.log tail ---");
            eprintln!("{}", String::from_utf8_lossy(log_tail));
            eprintln!("--- end of the log tail ---");
        }
        SandboxError::BootTimeout { stage, log_tail } => {
            eprintln!("the boot timed out at stage {stage}");
            eprintln!("--- console.log and vmm.log tail ---");
            eprintln!("{}", String::from_utf8_lossy(log_tail));
            eprintln!("--- end of the log tail ---");
        }
        other => eprintln!("the start failed before a boot stage: {other:?}"),
    }
    eprintln!(
        "--- the state directory {} ---",
        host.config.state_dir.display()
    );
    match std::fs::read_dir(&host.config.state_dir) {
        Ok(entries) => {
            for entry in entries.flatten() {
                let path = entry.path();
                eprintln!("{}", path.display());
                if let Ok(files) = std::fs::read_dir(&path) {
                    for file in files.flatten() {
                        eprintln!("  {}", file.path().display());
                    }
                }
            }
        }
        Err(error) => eprintln!("cannot list the state directory: {error}"),
    }
    eprintln!("--- the host devices ---");
    for path in ["/dev/kvm", "/dev/net/tun"] {
        match std::fs::symlink_metadata(path) {
            Ok(metadata) => {
                use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
                eprintln!(
                    "{path}: mode {:o}, uid {}, gid {}",
                    metadata.permissions().mode(),
                    metadata.uid(),
                    metadata.gid()
                );
            }
            Err(error) => eprintln!("{path}: {error}"),
        }
    }
    eprintln!("--- end of the start report ---");
}

/// Prints the console, helper and VMM logs of one running sandbox.
///
/// A failed command leaves the run directory in place, so these logs hold the
/// guest's last messages. The helper log is first: it names the step that the
/// runner refused (a TAP device, an `AF_PACKET` socket or the program start).
fn print_sandbox_logs(host: &SandboxHost, id: &foundation_sandbox::shared::ids::SandboxId) {
    let dir = host.config.state_dir.join(id.as_str());
    for name in ["helper.log", "network.log", "console.log", "vmm.log"] {
        let path = dir.join(name);
        match std::fs::read(&path) {
            Ok(bytes) => {
                // The console is quiet after boot; a helper error is its first
                // line, so print the head and the tail of a long stream.
                let tail = bytes.len().saturating_sub(8 * 1024);
                let head = bytes.len().min(1024);
                if tail > head {
                    eprintln!(
                        "--- {name} (first {head} bytes) ---\n{}",
                        String::from_utf8_lossy(&bytes[..head])
                    );
                }
                eprintln!(
                    "--- {name} ---\n{}--- end of {name} ---",
                    String::from_utf8_lossy(&bytes[tail..])
                );
            }
            Err(error) => eprintln!("cannot read {}: {error}", path.display()),
        }
    }
}

/// Prints the tail of each guest console and VMM log in the state directory.
///
/// A `Run` failure does not carry the guest logs, so a second call that times
/// out needs them to name the side that did not answer (issue #1457).
fn print_state_logs(host: &SandboxHost) {
    eprintln!("--- guest logs ---");
    match std::fs::read_dir(&host.config.state_dir) {
        Ok(entries) => {
            for entry in entries.flatten() {
                for name in ["console.log", "vmm.log"] {
                    let path = entry.path().join(name);
                    if let Ok(bytes) = std::fs::read(&path) {
                        let start = bytes.len().saturating_sub(8192);
                        eprintln!("--- {} ---", path.display());
                        eprintln!("{}", String::from_utf8_lossy(&bytes[start..]));
                    }
                }
            }
        }
        Err(error) => eprintln!("cannot list the state directory: {error}"),
    }
    eprintln!("--- end of the guest logs ---");
}

#[test]
fn e2e_command() {
    let Some((ctx, host)) = usable_host() else {
        return;
    };
    let rootfs = ci_rootfs(&ctx, &host);
    let manager = manager(&ctx, &host);
    let sandbox = create(&host, &manager, &rootfs);
    let output = crate::pool::block_on(sandbox.run(Command::new(["echo", "hello"])))
        .expect("the command runs");
    assert_eq!(output.stdout, b"hello\n");
    assert_eq!(output.status.exit_code(), Some(0));
    crate::pool::block_on(sandbox.stop()).expect("the sandbox stops");
}

#[test]
fn e2e_slave_is_pid1() {
    let Some((ctx, host)) = usable_host() else {
        return;
    };
    let rootfs = ci_rootfs(&ctx, &host);
    // Help and host commands must have no effect when the kernel starts the slave.
    let args = format!("{} -- --help serve", boot_args(GuestArch::host()));
    let driver = FirecrackerDriver::new().with_boot_args(args);
    let manager = manager_with_driver(&ctx, &host, driver);
    let sandbox = create(&host, &manager, &rootfs);
    let info = sandbox.info();
    let slave = info.slave.expect("the slave answered");
    assert!(slave.is_pid1, "the slave is the first process");
    let comm = crate::pool::block_on(sandbox.run(Command::new(["cat", "/proc/1/comm"])))
        .expect("the command runs");
    assert!(
        String::from_utf8_lossy(&comm.stdout).contains("agent_sandbox"),
        "the first process is the slave"
    );
    let cmdline = crate::pool::block_on(sandbox.run(Command::new(["cat", "/proc/1/cmdline"])))
        .expect("the command runs");
    assert_eq!(cmdline.stdout, b"/init\0slave\0--help\0serve\0");
    assert_eq!(cmdline.status.exit_code(), Some(0));
    crate::pool::block_on(sandbox.stop()).expect("the sandbox stops");
}

#[test]
fn e2e_image_not_changed() {
    let Some((ctx, host)) = usable_host() else {
        return;
    };
    let rootfs = ci_rootfs(&ctx, &host);
    let before = sha256_hex(&std::fs::read(&rootfs).expect("the image"));
    let manager = manager(&ctx, &host);
    let sandbox = create(&host, &manager, &rootfs);
    crate::pool::block_on(sandbox.run(Command::new(["sh", "-c", "echo x > /root/f"])))
        .expect("the command runs");
    crate::pool::block_on(sandbox.stop()).expect("the sandbox stops");
    let after = sha256_hex(&std::fs::read(&rootfs).expect("the image"));
    assert_eq!(before, after, "the image never changes");
}

#[test]
fn e2e_two_sandboxes_one_image() {
    let Some((ctx, host)) = usable_host() else {
        return;
    };
    let rootfs = ci_rootfs(&ctx, &host);
    let manager = manager(&ctx, &host);
    let first = create(&host, &manager, &rootfs);
    let second = create(&host, &manager, &rootfs);
    crate::pool::block_on(first.run(Command::new(["sh", "-c", "touch /tmp/a"])))
        .expect("the first writes");
    let output = crate::pool::block_on(second.run(Command::new(["sh", "-c", "test ! -e /tmp/a"])))
        .expect("the second runs");
    assert_eq!(
        output.status.exit_code(),
        Some(0),
        "the second does not see the write"
    );
    crate::pool::block_on(first.stop()).expect("the first stops");
    crate::pool::block_on(second.stop()).expect("the second stops");
}

#[test]
fn e2e_readonly_mode() {
    let Some((ctx, host)) = usable_host() else {
        return;
    };
    let rootfs = ci_rootfs(&ctx, &host);
    let manager = manager(&ctx, &host);
    let mut spec = SandboxSpec::new(RootFs::SquashfsImage(rootfs));
    spec.root_mode = RootMode::ReadOnly;
    // The read-only mode cannot make a mount point; a missing work directory
    // is a `RootSetupFailed` (feature 01, step 2b). The CI image has `/root`
    // and no `/workspace`.
    spec.workdir = "/root".to_string();
    let sandbox = create_spec(&host, &manager, spec);
    let denied = crate::pool::block_on(sandbox.run(Command::new(["sh", "-c", "touch /etc/x"])))
        .expect("the command runs");
    assert_ne!(denied.status.exit_code(), Some(0), "/etc is read-only");
    let allowed =
        crate::pool::block_on(sandbox.run(Command::new(["sh", "-c", "touch /tmp/x && touch x"])))
            .expect("the command runs");
    assert_eq!(
        allowed.status.exit_code(),
        Some(0),
        "/tmp and the work directory write"
    );
    crate::pool::block_on(sandbox.stop()).expect("the sandbox stops");
}

#[test]
fn e2e_no_network() {
    let Some((ctx, host)) = usable_host() else {
        return;
    };
    let rootfs = ci_rootfs(&ctx, &host);
    let manager = manager(&ctx, &host);
    let sandbox = create(&host, &manager, &rootfs);
    let output =
        crate::pool::block_on(sandbox.run(Command::new(["sh", "-c", "ls /sys/class/net"])))
            .expect("the command runs");
    assert_eq!(output.stdout, b"lo\n", "the only interface is lo");
    crate::pool::block_on(sandbox.stop()).expect("the sandbox stops");
}

/// `NetworkMode::Host`: the guest reaches a Transmission Control Protocol (TCP) server
/// in this process through the Ethernet TAP link.
///
/// Only the Kernel-based Virtual Machine (KVM) runner proves this row: it needs
/// `/dev/kvm`, `/dev/net/tun`, and unprivileged user and network namespaces. A host
/// without them prints the probe report and returns, and `EWE_SANDBOX_E2E_REQUIRED=1`
/// turns that skip into a failure.
#[test]
#[allow(
    clippy::too_many_lines,
    reason = "the test sets up the server, the driver and the guest link as one story"
)]
fn e2e_host_network() {
    use std::io::{Read as _, Write as _};
    use std::net::{SocketAddr, TcpListener};
    use std::time::Duration;

    let Some((ctx, host)) = usable_host() else {
        return;
    };
    let rootfs = ci_rootfs(&ctx, &host);

    // The link also needs the helper program, `/dev/net/tun`, and unprivileged user
    // namespaces. A host without them prints the reason; the continuous integration
    // (CI) runner sets `EWE_SANDBOX_E2E_REQUIRED=1`, which turns the skip into a
    // failure.
    let helper = host
        .config
        .firecracker_net_path
        .as_ref()
        .is_some_and(|path| path.is_file());
    let tun = std::path::Path::new("/dev/net/tun").exists();
    let namespaces = std::process::Command::new("unshare")
        .args(["-Urn", "true"])
        .status()
        .is_ok_and(|status| status.success());
    if !helper || !tun || !namespaces {
        assert!(
            std::env::var("EWE_SANDBOX_E2E_REQUIRED").as_deref() != Ok("1"),
            "the CI runner cannot make the guest network: helper={helper}, \
             /dev/net/tun={tun}, user namespaces={namespaces}"
        );
        eprintln!(
            "skip: the guest network needs the agent_sandbox fc_net helper (found={helper}), \
             /dev/net/tun (found={tun}) and unprivileged user namespaces \
             (found={namespaces})"
        );
        return;
    }

    // The tiny server in this process. It accepts one connection, reads one request
    // line and answers it. It stops after a minute, so a failed guest cannot hang the
    // test.
    let listener = TcpListener::bind("127.0.0.1:0").expect("the local server binds");
    let port = listener.local_addr().expect("the local address").port();
    listener
        .set_nonblocking(true)
        .expect("the server is non-blocking");
    let clock = ctx.clock();
    let server = std::thread::spawn(move || {
        let deadline = clock.now() + Duration::from_secs(60);
        while clock.now() < deadline {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let mut request = [0_u8; 512];
                    let _ = stream.read(&mut request);
                    let _ = stream.write_all(
                        b"HTTP/1.0 200 OK\r\ncontent-length: 6\r\nconnection: close\r\n\r\nfcnet!",
                    );
                    return;
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(_) => return,
            }
        }
    });

    let config = GuestNetworkConfig::default()
        .with_tcp_forward(port, SocketAddr::from(([127, 0, 0, 1], port)));
    let driver = FirecrackerDriver::new().with_network(config.clone());
    let manager = Arc::new(SandboxManager::new(
        ctx.clone(),
        vec![Arc::new(driver)],
        host.connector.clone(),
        Arc::new(MemoryRecordStore::default()),
        ManagerConfig::default(),
    ));
    let mut spec = SandboxSpec::new(RootFs::SquashfsImage(rootfs));
    spec.network = NetworkMode::Host;
    // The guest's bash connection and the relay need more than the five-second
    // default call deadline on a shared continuous integration (CI) runner.
    // The in-process server allows a minute.
    spec.limits = spec.limits.with_rpc_timeout(Duration::from_secs(60));
    let sandbox = create_spec(&host, &manager, spec);

    // The guest lists its interfaces and its route and address tables, then
    // opens one TCP connection through the link and reads the answer. Bash
    // opens `/dev/tcp` streams with its built-in redirection. The connection
    // has a time limit: a dead link must end the command with the state that
    // it printed, not consume the whole call deadline. One command runs all
    // the checks, because a network-enabled guest answered only one call on
    // the continuous integration (CI) runner (issue #1457). The six interface
    // counters before and after the connection say whether the guest received
    // any frame at all; the address table after it says whether it accepted the
    // reply.
    let counters = "for f in tx_packets rx_packets tx_errors rx_errors tx_dropped rx_dropped; \
                    do printf '%s=' \"$f\"; cat /sys/class/net/eth0/statistics/$f; done";
    let script = format!(
        "ls /sys/class/net; cat /proc/net/route; cat /proc/net/arp; {counters}; \
         timeout 15 bash -c 'exec 3<>/dev/tcp/{}/{}; \
         printf \"GET / HTTP/1.0\\r\\n\\r\\n\" >&3; cat <&3'; \
         echo after-the-connect; cat /proc/net/arp; {counters}",
        config.host_ip, port
    );
    let output = match crate::pool::block_on(sandbox.run(Command::new([
        "bash".to_string(),
        "-c".to_string(),
        script,
    ]))) {
        Ok(output) => output,
        Err(error) => {
            // The first command ran, so the failure is about the guest link or
            // the slave. The console and the VMM log name the cause.
            print_sandbox_logs(&host, sandbox.id());
            print_state_logs(&host);
            panic!("the command runs: {error}");
        }
    };
    let reply = String::from_utf8_lossy(&output.stdout);
    let errors = String::from_utf8_lossy(&output.stderr);
    // The guest printed its route and address-resolution-protocol (ARP) table,
    // so a missing reply is about the link. The logs say which side sent no
    // frame.
    if !reply.contains("fcnet!") {
        print_sandbox_logs(&host, sandbox.id());
    }
    assert!(
        reply.split_whitespace().any(|name| name == "eth0"),
        "the guest has eth0: {reply} / {errors}"
    );
    assert!(
        reply.contains("fcnet!"),
        "the guest reached the in-process server: {reply} / {errors}"
    );

    crate::pool::block_on(sandbox.stop()).expect("the sandbox stops");
    let _ = server.join();
}

#[test]
// User steps and expected output are in the [local sandbox guide](../../docs/guides/how-to-run-local-sandboxes.md#firecracker-on-amd64-linux).
fn e2e_bad_listen_arg() {
    let Some((ctx, host)) = usable_host() else {
        return;
    };
    let rootfs = ci_rootfs(&ctx, &host);
    let args = boot_args(GuestArch::host()).replace("ewe.listen=vsock:1024", "ewe.listen=bad");
    let driver = FirecrackerDriver::new().with_boot_args(args);
    let manager = Arc::new(SandboxManager::new(
        ctx.clone(),
        vec![Arc::new(driver)],
        host.connector.clone(),
        Arc::new(MemoryRecordStore::default()),
        ManagerConfig::default(),
    ));
    let result =
        crate::pool::block_on(manager.create(SandboxSpec::new(RootFs::SquashfsImage(rootfs))));
    match result {
        Ok(_) => panic!("a guest with a bad listen address must fail"),
        Err(error) => {
            let text = format!("{error}");
            let log_tail = match error.current_context() {
                foundation_sandbox::shared::error::SandboxError::SubstrateExited {
                    log_tail,
                    ..
                }
                | foundation_sandbox::shared::error::SandboxError::BootTimeout {
                    log_tail, ..
                } => log_tail.clone(),
                other => panic!("expected a boot error, got {other:?}"),
            };
            let console = String::from_utf8_lossy(&log_tail);
            assert!(
                console.contains("the listen address must be vsock:<port>"),
                "the console tail reports the bad listen address: {text}\n{console}"
            );
        }
    }
}

#[test]
fn e2e_stop_is_clean() {
    let Some((ctx, host)) = usable_host() else {
        return;
    };
    let rootfs = ci_rootfs(&ctx, &host);
    let manager = manager(&ctx, &host);
    let sandbox = create(&host, &manager, &rootfs);
    let id = sandbox.id().clone();
    let report = crate::pool::block_on(sandbox.stop()).expect("the sandbox stops");
    assert!(!report.killed, "the guest powered itself off");
    assert!(
        !host.config.state_dir.join(id.as_str()).exists(),
        "the run directory is gone"
    );
}

#[test]
fn e2e_boot_time() {
    let Some((ctx, host)) = usable_host() else {
        return;
    };
    let rootfs = ci_rootfs(&ctx, &host);
    let manager = manager(&ctx, &host);
    let started = ctx.clock().now();
    let sandbox = create(&host, &manager, &rootfs);
    let elapsed = ctx.clock().now().saturating_duration_since(started);
    eprintln!("boot time: {} ms", elapsed.as_millis());
    assert!(
        elapsed < Duration::from_secs(10),
        "the create fits the boot timeout"
    );
    crate::pool::block_on(sandbox.stop()).expect("the sandbox stops");
}

#[test]
fn e2e_ext4_root() {
    if std::process::Command::new("mkfs.ext4")
        .arg("-V")
        .output()
        .is_err()
    {
        eprintln!("skip: mkfs.ext4 is not installed");
        return;
    }
    let Some((ctx, host)) = usable_host() else {
        return;
    };
    let store = ArtifactStore::new(ctx.clone(), host.config.cache_dir.clone());
    let tree =
        crate::pool::block_on(store.alpine_rootfs_dir(GuestArch::host())).expect("the Alpine tree");
    let image = host.config.cache_dir.join("test-root.ext4");
    let status = std::process::Command::new("mkfs.ext4")
        .args(["-q", "-F", "-d"])
        .arg(&tree)
        .arg(&image)
        .arg("64M")
        .status()
        .expect("mkfs.ext4 runs");
    assert!(status.success(), "mkfs.ext4 makes the image");
    let manager = manager(&ctx, &host);
    let sandbox = create_spec(
        &host,
        &manager,
        SandboxSpec::new(RootFs::Ext4Image(image.clone())),
    );
    let output = crate::pool::block_on(sandbox.run(Command::new(["echo", "ext4"])))
        .expect("the command runs");
    assert_eq!(output.stdout, b"ext4\n");
    crate::pool::block_on(sandbox.stop()).expect("the sandbox stops");
    let _ = std::fs::remove_file(&image);
}

#[test]
fn e2e_kill_parent_kills_vm() {
    let Some((ctx, host)) = usable_host() else {
        return;
    };
    let dir = std::env::temp_dir().join(format!("ewe-e2e-parent-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the temporary directory");
    let pid_file = dir.join("firecracker.pid");
    let mut helper = std::process::Command::new(std::env::current_exe().expect("the test binary"))
        .args([
            "--exact",
            "firecracker::e2e::kill_parent_helper",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("EWE_TEST_E2E_PID_FILE", &pid_file)
        .spawn()
        .expect("the helper starts");
    let firecracker_pid = wait_for_pid(&ctx, &pid_file);
    helper.kill().expect("the helper is killed");
    let _ = helper.wait();
    let deadline = ctx.clock().now() + Duration::from_secs(2);
    while process_exists(firecracker_pid) {
        assert!(
            ctx.clock().now() < deadline,
            "the VM is still alive after its parent died"
        );
        std::thread::yield_now();
    }
    let _ = host;
    let _ = std::fs::remove_dir_all(&dir);
}

/// The helper of `e2e_kill_parent_kills_vm`.
#[test]
fn kill_parent_helper() {
    let Ok(pid_file) = std::env::var("EWE_TEST_E2E_PID_FILE") else {
        return;
    };
    let Some((ctx, host)) = usable_host() else {
        return;
    };
    let rootfs = ci_rootfs(&ctx, &host);
    let manager = manager(&ctx, &host);
    let sandbox = create(&host, &manager, &rootfs);
    let firecracker_pid = std::fs::read_to_string(
        host.config
            .state_dir
            .join(sandbox.id().as_str())
            .join("pid"),
    )
    .expect("the pid file");
    std::fs::write(&pid_file, firecracker_pid.trim()).expect("the pid file");
    loop {
        std::thread::park();
    }
}

fn wait_for_pid(ctx: &Ctx, path: &std::path::Path) -> u32 {
    let deadline = ctx.clock().now() + Duration::from_secs(600);
    loop {
        if let Ok(text) = std::fs::read_to_string(path) {
            if let Ok(pid) = text.trim().parse() {
                return pid;
            }
        }
        assert!(ctx.clock().now() < deadline, "the helper wrote no pid");
        // A real substrate test: the helper downloads the image first, so poll
        // with a short wait instead of a busy loop.
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Whether a process with `pid` exists.
///
/// A zombie has ended; only its unreaped entry remains. An init or a subreaper
/// that does not reap an orphan keeps that entry, and `kill(pid, 0)` still
/// succeeds, so the kernel state decides first.
fn process_exists(pid: u32) -> bool {
    if let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        if let Some(state) = stat
            .rsplit_once(')')
            .and_then(|(_, rest)| rest.split_whitespace().next())
        {
            if state == "Z" {
                return false;
            }
        }
    }
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return false;
    };
    // SAFETY: signal 0 checks for the process and sends nothing.
    unsafe { libc::kill(pid, 0) == 0 }
}

/// The restart procedure is in the linked Firecracker host guide.
/// See ../../docs/guides/how-to-run-linked-firecracker.md#recover-a-surviving-guest.
#[test]
fn e2e_recover_surviving_guests_after_operator_exit() {
    use std::io::Write as _;
    use std::process::{Command as HostCommand, Stdio};

    let Some((ctx, host)) = usable_host() else {
        return;
    };
    let state = tempfile::Builder::new()
        .prefix("ewe-recovery-")
        .tempdir()
        .expect("private operator state");
    let host = recovery_host(&ctx, host, state.path());
    let mut helper = HostCommand::new(std::env::current_exe().expect("test executable"))
        .args([
            "--exact",
            "firecracker::e2e::recovery_operator_helper",
            "--nocapture",
        ])
        .env("EWE_TEST_RECOVERY_STATE", state.path())
        .stdin(Stdio::piped())
        .spawn()
        .expect("start the first operator");
    let mut input = helper.stdin.take().expect("operator input");

    let ready = state.path().join("ready");
    let deadline = ctx.clock().now() + Duration::from_secs(600);
    while !ready.is_file() {
        assert!(helper.try_wait().expect("first operator status").is_none());
        assert!(
            ctx.clock().now() < deadline,
            "first operator did not boot two guests"
        );
        std::thread::sleep(Duration::from_millis(100));
    }

    let store = recovery_store(&ctx, &host);
    let records = crate::pool::block_on(store.list()).expect("load both saved records");
    assert_eq!(records.len(), 2);
    let run_root = crate::pool::block_on(host.run_root(&ctx)).expect("run root");
    let cleanup = RecoveryCleanup(
        records
            .iter()
            .map(|record| {
                let run_dir = run_root.join(record.id.as_str());
                let pid = std::fs::read_to_string(run_dir.join("pid"))
                    .expect("monitor process file")
                    .parse()
                    .expect("process identifier");
                host.processes
                    .recover(
                        ctx.clone(),
                        pid,
                        &[&run_dir.join("fc.sock"), &run_dir.join("v.sock")],
                        record.spec.limits.start_retry_backoff,
                    )
                    .expect("check monitor sockets")
                    .expect("original monitor")
            })
            .collect(),
    );

    input
        .write_all(b"r")
        .expect("request the first operator to exit");
    drop(input);
    assert!(helper.wait().expect("collect operator exit").success());
    assert!(
        cleanup
            .0
            .iter()
            .all(|process| process.try_wait().expect("monitor status").is_none())
    );

    let replacement = recovery_manager(&ctx, &host, store);
    crate::pool::block_on(replacement.restore()).expect("reconnect to both guests");
    let first = crate::pool::block_on(replacement.get(records[0].id.clone())).expect("first guest");
    let second =
        crate::pool::block_on(replacement.get(records[1].id.clone())).expect("second guest");
    assert_recovery_marker(&first);
    assert_recovery_marker(&second);
    crate::pool::block_on(first.stop()).expect("stop the selected guest");
    assert!(
        cleanup.0[0]
            .try_wait()
            .expect("first monitor status")
            .is_some()
    );
    assert!(
        cleanup.0[1]
            .try_wait()
            .expect("second monitor status")
            .is_none()
    );
    assert_recovery_marker(&second);
    crate::pool::block_on(second.stop()).expect("stop the second test guest");
}

/// Published direct guests keep their listeners across a hard operator exit.
/// See ../../docs/guides/how-to-run-linked-firecracker.md#recover-published-services.
#[test]
fn e2e_recover_published_services_after_operator_exit() {
    use std::os::unix::process::ExitStatusExt as _;

    let Some((ctx, host)) = usable_host() else {
        return;
    };
    if !published_recovery_prerequisites(&host) {
        assert!(
            std::env::var("EWE_SANDBOX_E2E_REQUIRED").as_deref() != Ok("1"),
            "the CI runner lacks the helper, TUN device, or user namespaces"
        );
        eprintln!("skip: published recovery needs fc_net, /dev/net/tun, and namespaces");
        return;
    }

    let first_port = available_loopback_port();
    let second_port = loop {
        let port = available_loopback_port();
        if port != first_port {
            break port;
        }
    };
    let ports = (first_port, second_port);
    let state = tempfile::Builder::new()
        .prefix("ewe-published-recovery-")
        .tempdir()
        .expect("private operator state");
    let mut helper = spawn_published_operator_helper(&ctx, state.path(), ports);
    let (first_id, second_id) = wait_for_published_helper(&ctx, &mut helper, state.path());
    let (host, store, monitors) =
        recover_published_monitors(&ctx, host, state.path(), [&first_id, &second_id]);
    let manager = published_recovery_manager(&ctx, &host, store, GuestNetworkConfig::default());
    let mut cleanup = PublishedRecoveryCleanup::new(
        manager,
        vec![first_id.clone(), second_id.clone()],
        monitors,
        vec![ports.0, ports.1],
    );

    eprintln!("published recovery phase: both guest listeners report ready");
    assert_published_services(&ctx, ports, [&first_id, &second_id], true);
    let status = helper.kill_hard();
    cleanup.active = true;
    assert_eq!(
        status.signal(),
        Some(libc::SIGKILL),
        "the original operator received a hard kill"
    );
    eprintln!("published recovery phase: original operator received SIGKILL");
    assert_published_services(&ctx, ports, [&first_id, &second_id], false);

    let (first, second) = restore_published_guests(&cleanup, &first_id, &second_id);
    assert_eq!(first.id(), &first_id, "the first id is unchanged");
    assert_eq!(second.id(), &second_id, "the second id is unchanged");
    assert_recovery_marker(&first);
    assert_recovery_marker(&second);
    assert_guest_resolver(&first, GuestNetworkConfig::default().host_ip);
    assert_guest_resolver(&second, GuestNetworkConfig::default().host_ip);
    eprintln!("published recovery phase: replacement reattached to both guest ids");
    assert_published_services(&ctx, ports, [&first_id, &second_id], false);

    crate::pool::block_on(first.stop()).expect("stop only the first guest");
    eprintln!("published recovery phase: first guest stopped");
    assert_published_port_available(&ctx, ports.0);
    assert_published_port_bound(ports.1);
    assert_published_reply(&ctx, ports.1, &format!("second:{second_id}"), false);
    crate::pool::block_on(second.stop()).expect("stop the second test guest");
    assert_published_port_available(&ctx, ports.1);
    cleanup.complete = true;
}

fn published_recovery_prerequisites(host: &SandboxHost) -> bool {
    let helper = host
        .config
        .firecracker_net_path
        .as_ref()
        .is_some_and(|path| path.is_file());
    let tun = std::path::Path::new("/dev/net/tun").exists();
    let namespaces = std::process::Command::new("unshare")
        .args(["-Urn", "true"])
        .status()
        .is_ok_and(|status| status.success());
    helper && tun && namespaces
}

fn spawn_published_operator_helper(
    ctx: &Ctx,
    state: &std::path::Path,
    ports: (u16, u16),
) -> RecoveryOperatorProcess {
    use std::process::{Command as HostCommand, Stdio};

    let child = HostCommand::new(std::env::current_exe().expect("test executable"))
        .args([
            "--exact",
            "firecracker::e2e::recovery_published_operator_helper",
            "--nocapture",
        ])
        .env("EWE_TEST_RECOVERY_STATE", state)
        .env(
            "EWE_TEST_RECOVERY_PUBLISHED_PORTS",
            format!("{},{}", ports.0, ports.1),
        )
        .stdin(Stdio::piped())
        .spawn()
        .expect("start the first operator");
    RecoveryOperatorProcess::new(ctx.clone(), child)
}

fn wait_for_published_helper(
    ctx: &Ctx,
    helper: &mut RecoveryOperatorProcess,
    state: &std::path::Path,
) -> (
    foundation_sandbox::shared::ids::SandboxId,
    foundation_sandbox::shared::ids::SandboxId,
) {
    let ready = state.join("ready");
    let deadline = ctx.clock().now() + Duration::from_secs(600);
    while !ready.is_file() {
        assert!(
            helper.is_running(),
            "the first operator exited before readiness"
        );
        assert!(
            ctx.clock().now() < deadline,
            "the first operator did not boot two published guests"
        );
        std::thread::sleep(Duration::from_millis(100));
    }

    let ready_ids = std::fs::read_to_string(ready).expect("both guest identifiers");
    let mut ready_ids = ready_ids.lines();
    let first = ready_ids
        .next()
        .expect("first guest identifier")
        .parse()
        .expect("valid first guest identifier");
    let second = ready_ids
        .next()
        .expect("second guest identifier")
        .parse()
        .expect("valid second guest identifier");
    assert_ne!(first, second, "the guests have distinct identifiers");
    assert!(ready_ids.next().is_none(), "the readiness file has two ids");
    (first, second)
}

fn recover_published_monitors(
    ctx: &Ctx,
    host: SandboxHost,
    state: &std::path::Path,
    ids: [&foundation_sandbox::shared::ids::SandboxId; 2],
) -> (
    SandboxHost,
    Arc<foundation_sandbox::native::record::FileRecordStore>,
    Vec<Arc<dyn ChildProcess>>,
) {
    let host = recovery_host(ctx, host, state);
    let store = recovery_store(ctx, &host);
    let records = crate::pool::block_on(store.list()).expect("load both saved records");
    assert_eq!(records.len(), 2, "both original guests are recorded");
    let run_root = crate::pool::block_on(host.run_root(ctx)).expect("run root");
    let monitors = ids
        .into_iter()
        .map(|id| {
            let record = records
                .iter()
                .find(|record| &record.id == id)
                .expect("saved guest record");
            let run_dir = run_root.join(id.as_str());
            let owner: serde_json::Value = serde_json::from_slice(
                &std::fs::read(run_dir.join("network-owner.json"))
                    .expect("published network owner record"),
            )
            .expect("published network owner JSON");
            assert_eq!(
                owner.get("id").and_then(serde_json::Value::as_str),
                Some(id.as_str()),
                "published network owner names the saved guest"
            );
            let pid = owner
                .get("monitor")
                .and_then(serde_json::Value::as_u64)
                .and_then(|pid| u32::try_from(pid).ok())
                .expect("published network owner monitor process identifier");
            host.processes
                .recover(
                    ctx.clone(),
                    pid,
                    &[&run_dir.join("fc.sock"), &run_dir.join("v.sock")],
                    record.spec.limits.start_retry_backoff,
                )
                .expect("check monitor sockets")
                .expect("original monitor")
        })
        .collect();
    (host, store, monitors)
}

fn assert_published_services(
    ctx: &Ctx,
    ports: (u16, u16),
    ids: [&foundation_sandbox::shared::ids::SandboxId; 2],
    retry_during_startup: bool,
) {
    let first_id = ids[0];
    let second_id = ids[1];
    assert_published_port_bound(ports.0);
    assert_published_port_bound(ports.1);
    assert_published_reply(
        ctx,
        ports.0,
        &format!("first:{first_id}"),
        retry_during_startup,
    );
    assert_published_reply(
        ctx,
        ports.1,
        &format!("second:{second_id}"),
        retry_during_startup,
    );
}

fn restore_published_guests(
    cleanup: &PublishedRecoveryCleanup,
    first_id: &foundation_sandbox::shared::ids::SandboxId,
    second_id: &foundation_sandbox::shared::ids::SandboxId,
) -> (SandboxHandle, SandboxHandle) {
    crate::pool::block_on(cleanup.manager.restore()).expect("reattach to both guests");
    let first = crate::pool::block_on(cleanup.manager.get(first_id.clone()))
        .expect("restore the original first guest");
    let second = crate::pool::block_on(cleanup.manager.get(second_id.clone()))
        .expect("restore the original second guest");
    (first, second)
}

/// Launch the two guests in a separate operator process.
#[test]
fn recovery_operator_helper() {
    use std::io::Read as _;
    let Some(state) = std::env::var_os("EWE_TEST_RECOVERY_STATE") else {
        return;
    };
    let (ctx, mut host) = usable_host().expect("the first operator can boot Firecracker");
    host = recovery_host(&ctx, host, &PathBuf::from(state));
    host.processes = Arc::new(SurvivingSpawner(Arc::clone(&host.processes)));
    ctx.store(host.clone());
    let manager = recovery_manager(&ctx, &host, recovery_store(&ctx, &host));
    let root = ci_rootfs(&ctx, &host);
    let mut guests = OperatorGuestCleanup(Vec::new());
    for _ in 0..2 {
        guests.0.push(create(&host, &manager, &root));
    }
    for guest in &guests.0 {
        let guest_id = guest.id();
        let output = crate::pool::block_on(guest.run(Command::new([
            "sh",
            "-c",
            &format!("echo {guest_id} > /tmp/recovery-id"),
        ])))
        .expect("write guest identity marker");
        assert_eq!(output.status.exit_code(), Some(0));
    }
    std::fs::write(host.config.state_dir.join("ready"), []).expect("announce both guests");
    let mut request = [0];
    let count = std::io::stdin()
        .read(&mut request)
        .expect("read restart request");
    if count == 1 && request == *b"r" {
        // The replacement operator now holds the cleanup handles.
        guests.0.clear();
    }
}

/// Launch two direct guests with distinct published services in another process.
#[test]
fn recovery_published_operator_helper() {
    use std::io::Read as _;
    use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
    let Some(state) = std::env::var_os("EWE_TEST_RECOVERY_STATE") else {
        return;
    };
    let ports =
        std::env::var("EWE_TEST_RECOVERY_PUBLISHED_PORTS").expect("the published host ports");
    let ports = ports
        .split(',')
        .map(|port| port.parse::<u16>().expect("a published host port"))
        .collect::<Vec<_>>();
    assert_eq!(ports.len(), 2, "two published host ports are required");

    let (ctx, mut host) = usable_host().expect("the first operator can boot Firecracker");
    host = recovery_host(&ctx, host, &PathBuf::from(state));
    let store = recovery_store(&ctx, &host);
    let root = ci_rootfs(&ctx, &host);
    let mut managers = Vec::new();
    let mut guests = OperatorGuestCleanup(Vec::new());
    for (index, (host_port, guest_port)) in ports.iter().copied().zip([8081, 8082]).enumerate() {
        let name = if index == 0 { "first" } else { "second" };
        let network = if index == 0 {
            GuestNetworkConfig::default().with_dns(Ipv4Addr::new(192, 0, 2, 53))
        } else {
            GuestNetworkConfig::default()
                .with_udp_forward(53, SocketAddr::new(Ipv4Addr::new(192, 0, 2, 53).into(), 53))
        };
        let manager = published_recovery_manager(&ctx, &host, Arc::clone(&store), network.clone());
        let mut spec = SandboxSpec::new(RootFs::SquashfsImage(root.clone()));
        spec.driver = Some(foundation_sandbox::shared::ids::DriverId::Firecracker);
        spec.firecracker_launch = foundation_sandbox::shared::spec::FirecrackerLaunch::HostDefault;
        spec.network = NetworkMode::Host;
        spec.published_tcp
            .push(foundation_sandbox::shared::spec::PublishedTcpPort {
                host: SocketAddrV4::new(Ipv4Addr::LOCALHOST, host_port),
                guest_port,
            });
        spec.limits = spec.limits.with_rpc_timeout(Duration::from_secs(60));
        let guest = create_spec(&host, &manager, spec);
        managers.push(manager);
        assert_guest_resolver(&guest, network.host_ip);
        let marker = format!("{name}:{}", guest.id());
        let output = crate::pool::block_on(guest.run(Command::new([
            "sh",
            "-c",
            &format!("printf '%s\\n' '{}' > /tmp/recovery-id", guest.id()),
        ])))
        .expect("write the guest identity marker");
        assert_eq!(output.status.exit_code(), Some(0));
        guests.0.push(guest);
        start_published_test_service(
            guests.0.last().expect("the guest was stored"),
            guest_port,
            &marker,
        );
    }

    let state = PathBuf::from(std::env::var_os("EWE_TEST_RECOVERY_STATE").expect("state path"));
    std::fs::write(
        state.join("ready"),
        format!("{}\n{}\n", guests.0[0].id(), guests.0[1].id()),
    )
    .expect("announce both published guests");
    let mut request = [0];
    let count = std::io::stdin()
        .read(&mut request)
        .expect("wait for the hard operator exit");
    if count == 1 && request == *b"r" {
        guests.0.clear();
    }
}

struct OperatorGuestCleanup(Vec<SandboxHandle>);

impl Drop for OperatorGuestCleanup {
    fn drop(&mut self) {
        for guest in &self.0 {
            if let Err(error) = crate::pool::block_on(guest.stop()) {
                eprintln!("cannot clean up test guest {}: {error}", guest.id());
            }
        }
    }
}

fn assert_recovery_marker(guest: &SandboxHandle) {
    let output = crate::pool::block_on(guest.run(Command::new(["cat", "/tmp/recovery-id"])))
        .expect("run a command through the replacement operator");
    assert_eq!(output.status.exit_code(), Some(0));
    assert_eq!(output.stdout, format!("{}\n", guest.id()).as_bytes());
}

fn assert_guest_resolver(guest: &SandboxHandle, expected: Ipv4Addr) {
    let output = crate::pool::block_on(guest.run(Command::new(["cat", "/etc/resolv.conf"])))
        .expect("read the guest resolver configuration");
    assert_eq!(output.status.exit_code(), Some(0));
    assert_eq!(
        output.stdout,
        format!("nameserver {expected}\n").as_bytes(),
        "the guest uses the private link DNS proxy"
    );
}

fn start_published_test_service(guest: &SandboxHandle, port: u16, reply: &str) {
    const SERVER: &str = concat!(
        "import socket, sys\n",
        "port = int(sys.argv[1])\n",
        "reply = sys.argv[2].encode('ascii') + b'\\n'\n",
        "ready_path = sys.argv[3]\n",
        "server = socket.socket()\n",
        "server.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)\n",
        "server.bind(('0.0.0.0', port))\n",
        "server.listen(16)\n",
        "with open(ready_path, 'w', encoding='ascii') as ready:\n",
        "    ready.write('ready\\n')\n",
        "while True:\n",
        "    connection, _ = server.accept()\n",
        "    with connection:\n",
        "        connection.recv(128)\n",
        "        connection.sendall(reply)\n",
    );
    const PROBE: &str = concat!(
        "import socket, sys\n",
        "expected = sys.argv[2].encode('ascii') + b'\\n'\n",
        "with socket.create_connection(('127.0.0.1', int(sys.argv[1])), timeout=2) as connection:\n",
        "    connection.sendall(b'probe\\n')\n",
        "    actual = connection.recv(128)\n",
        "if actual != expected:\n",
        "    raise SystemExit(f'guest service identity mismatch: {actual!r}')\n",
    );
    let command = Command::new(vec![
        "sh".to_string(),
        "-ec".to_string(),
        "rm -f \"$4\" \"$6\"; \
         nohup python3 -c \"$1\" \"$2\" \"$3\" \"$4\" \
           >\"$5\" 2>&1 </dev/null & \
         pid=$!; echo \"$pid\" > \"$6\"; \
         for attempt in $(seq 1 100); do \
           if [ -f \"$4\" ]; then \
             if kill -0 \"$pid\" 2>/dev/null; then \
               if python3 -c \"$7\" \"$2\" \"$3\"; then exit 0; fi; \
               tail -c 4096 \"$5\" >&2 || true; exit 1; \
             fi; \
             break; \
           fi; \
           if ! kill -0 \"$pid\" 2>/dev/null; then break; fi; \
           sleep 0.1; \
         done; \
         tail -c 4096 \"$5\" >&2 || true; exit 1"
            .to_string(),
        "start-recovery-service".to_string(),
        SERVER.to_string(),
        port.to_string(),
        reply.to_string(),
        format!("/tmp/recovery-service-{port}.ready"),
        format!("/tmp/recovery-service-{port}.log"),
        format!("/tmp/recovery-service-{port}.pid"),
        PROBE.to_string(),
    ]);
    let output = crate::pool::block_on(guest.run(command)).expect("start the guest TCP service");
    assert_eq!(
        output.status.exit_code(),
        Some(0),
        "start the guest TCP service: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn available_loopback_port() -> u16 {
    std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .expect("reserve an ephemeral loopback port")
        .local_addr()
        .expect("read the ephemeral loopback port")
        .port()
}

fn assert_published_port_bound(port: u16) {
    let result = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port));
    assert!(
        result.is_err_and(|error| error.kind() == std::io::ErrorKind::AddrInUse),
        "published port {port} remains bound"
    );
}

fn assert_published_port_available(ctx: &Ctx, port: u16) {
    use std::net::TcpListener;
    let address = (std::net::Ipv4Addr::LOCALHOST, port);
    let deadline = ctx.clock().now() + Duration::from_secs(30);
    loop {
        match TcpListener::bind(address) {
            Ok(listener) => {
                drop(listener);
                return;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => {
                assert!(
                    ctx.clock().now() < deadline,
                    "published port {port} was not released"
                );
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(error) => panic!("bind released published port {port}: {error}"),
        }
    }
}

fn assert_published_reply(ctx: &Ctx, port: u16, expected: &str, retry_during_startup: bool) {
    use std::io::{Read as _, Write as _};
    use std::net::{SocketAddr, TcpStream};
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    let deadline = ctx.clock().now() + Duration::from_secs(30);
    let expected = format!("{expected}\n");
    loop {
        let response = (|| {
            let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(2))?;
            stream.set_read_timeout(Some(Duration::from_secs(5)))?;
            stream.write_all(b"probe\n")?;
            let mut reply = Vec::new();
            stream.take(128).read_to_end(&mut reply)?;
            std::io::Result::Ok(reply)
        })();
        let retry_reason = match response {
            Ok(reply) => {
                let actual = String::from_utf8_lossy(&reply);
                if actual.is_empty() && retry_during_startup {
                    Some("empty startup response")
                } else {
                    assert_eq!(actual, expected, "port {port} reaches its original guest");
                    return;
                }
            }
            Err(_) if retry_during_startup => Some("connection or read error during startup"),
            Err(error) => panic!("published port {port} did not answer: {error:?}"),
        };
        assert!(
            retry_during_startup && ctx.clock().now() < deadline,
            "published port {port} did not become ready: {retry_reason:?}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn recovery_host(ctx: &Ctx, mut host: SandboxHost, state: &std::path::Path) -> SandboxHost {
    Arc::make_mut(&mut host.config).state_dir = state.to_path_buf();
    ctx.store(host.clone());
    host
}

fn recovery_store(
    ctx: &Ctx,
    host: &SandboxHost,
) -> Arc<foundation_sandbox::native::record::FileRecordStore> {
    use foundation_sandbox::native::{host::native_host_file_system, record::FileRecordStore};
    let fs = native_host_file_system().expect("open the record filesystem");
    Arc::new(
        crate::pool::block_on(FileRecordStore::new(ctx, &fs, &host.config.state_dir))
            .expect("open the operator record store"),
    )
}

fn recovery_manager(
    ctx: &Ctx,
    host: &SandboxHost,
    store: Arc<foundation_sandbox::native::record::FileRecordStore>,
) -> SandboxManager {
    use foundation_sandbox::shared::control::DropPolicy;
    SandboxManager::new(
        ctx.clone(),
        vec![Arc::new(FirecrackerDriver::new())],
        Arc::clone(&host.connector),
        store,
        ManagerConfig {
            on_drop: DropPolicy::Detach,
            ..ManagerConfig::default()
        },
    )
}

fn published_recovery_manager(
    ctx: &Ctx,
    host: &SandboxHost,
    store: Arc<foundation_sandbox::native::record::FileRecordStore>,
    network: GuestNetworkConfig,
) -> SandboxManager {
    use foundation_sandbox::shared::control::DropPolicy;
    SandboxManager::new(
        ctx.clone(),
        vec![Arc::new(FirecrackerDriver::new().with_network(network))],
        Arc::clone(&host.connector),
        store,
        ManagerConfig {
            on_drop: DropPolicy::Detach,
            ..ManagerConfig::default()
        },
    )
}

/// This fixture models a host that keeps its direct monitors across operator exit.
struct SurvivingSpawner(Arc<dyn ProcessSpawner>);

impl ProcessSpawner for SurvivingSpawner {
    fn spawn(&self, mut spec: ProcessSpec) -> BoxFuture<'_, SandboxResult<Box<dyn ChildProcess>>> {
        spec.kill_with_parent = false;
        self.0.spawn(spec)
    }

    fn is_running(&self, pid: u32) -> bool {
        self.0.is_running(pid)
    }
}

/// On a failed assertion, clean up only the monitors pinned by this test.
struct RecoveryCleanup(Vec<Arc<dyn ChildProcess>>);

impl Drop for RecoveryCleanup {
    fn drop(&mut self) {
        for process in &self.0 {
            if process.try_wait().is_ok_and(|exit| exit.is_none()) {
                if let Err(error) = process.signal(libc::SIGKILL) {
                    eprintln!("cannot clean up the test monitor: {error}");
                }
            }
        }
    }
}

struct RecoveryOperatorProcess {
    ctx: Ctx,
    child: std::process::Child,
    input: Option<std::process::ChildStdin>,
    exited: bool,
}

impl RecoveryOperatorProcess {
    fn new(ctx: Ctx, mut child: std::process::Child) -> Self {
        Self {
            ctx,
            input: child.stdin.take(),
            child,
            exited: false,
        }
    }

    fn is_running(&mut self) -> bool {
        self.child
            .try_wait()
            .expect("read the original operator status")
            .is_none()
    }

    fn kill_hard(&mut self) -> std::process::ExitStatus {
        self.input.take();
        self.child.kill().expect("send a hard kill to the operator");
        let status = self.child.wait().expect("collect the hard-killed operator");
        self.exited = true;
        status
    }
}

impl Drop for RecoveryOperatorProcess {
    fn drop(&mut self) {
        use std::io::Write as _;
        if self.exited {
            return;
        }
        if let Some(mut input) = self.input.take() {
            let _ = input.write_all(b"c");
        }
        let deadline = self.ctx.clock().now() + Duration::from_secs(10);
        loop {
            match self.child.try_wait() {
                Ok(Some(_)) => {
                    let _ = self.child.wait();
                    return;
                }
                Ok(None) if self.ctx.clock().now() < deadline => {
                    std::thread::sleep(Duration::from_millis(50));
                }
                Ok(None) | Err(_) => break,
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct PublishedRecoveryCleanup {
    manager: SandboxManager,
    ids: Vec<foundation_sandbox::shared::ids::SandboxId>,
    monitors: Vec<Arc<dyn ChildProcess>>,
    ports: Vec<u16>,
    active: bool,
    complete: bool,
}

impl PublishedRecoveryCleanup {
    fn new(
        manager: SandboxManager,
        ids: Vec<foundation_sandbox::shared::ids::SandboxId>,
        monitors: Vec<Arc<dyn ChildProcess>>,
        ports: Vec<u16>,
    ) -> Self {
        Self {
            manager,
            ids,
            monitors,
            ports,
            active: false,
            complete: false,
        }
    }
}

impl Drop for PublishedRecoveryCleanup {
    fn drop(&mut self) {
        if !self.active || self.complete {
            return;
        }
        if crate::pool::block_on(self.manager.restore()).is_ok() {
            for id in &self.ids {
                if let Ok(guest) = crate::pool::block_on(self.manager.get(id.clone())) {
                    let _ = crate::pool::block_on(guest.stop());
                }
            }
        }
        for process in &self.monitors {
            if process.try_wait().is_ok_and(|exit| exit.is_none()) {
                if let Err(error) = process.signal(libc::SIGKILL) {
                    eprintln!("cannot clean up the test monitor: {error}");
                }
            }
        }
        for port in &self.ports {
            if std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, *port)).is_err() {
                eprintln!("cleanup did not release published port {port}");
            }
        }
    }
}
