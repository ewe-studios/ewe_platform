//! The Firecracker driver simulation tests (feature 05).
//!
//! The driver runs against a fake API, a fake process spawner and an in-memory
//! host file system. No virtual machine starts, and no test waits on real time.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use crate::driver_files::DriverFiles;
use foundation_compact::Instant;
use foundation_context::env::{Env, Timer, TimerFuture};
use foundation_context::{Clock, Ctx};
use foundation_core::env;
use foundation_core::valtron::{block_on_future, SimulatedClock, Stream, TaskStatus};
use foundation_sandbox::native::firecracker::driver::{
    boot_args, fc_launch, machine_config, network_interface, sweep_stale_run_dirs, ConfigStep,
    FcHandle, FcLaunch, FcState, FirecrackerDriver, LaunchGuard,
};
use foundation_sandbox::native::firecracker::testing::{ApiCall, FakeFirecrackerApi};
use foundation_sandbox::native::firecracker::GuestNetworkConfig;
use foundation_sandbox::native::host::NativeConnector;
use foundation_sandbox::shared::control::testing::{FakeProcessSpawner, ProcessRecord};
use foundation_sandbox::shared::driver::{
    CreateProgress, HostReport, SandboxDriver, SlaveEndpoint, StoredRecord, Substrate,
    SubstrateHandle,
};
use foundation_sandbox::shared::error::{SandboxError, SandboxResult};
use foundation_sandbox::shared::host::{
    ChildProcess, ProcessSpawner, ProcessSpec, SandboxHost, SlaveConnector,
};
use foundation_sandbox::shared::ids::{DriverId, SandboxId};
use foundation_sandbox::shared::limits::{ArtifactLimits, SandboxLimits};
use foundation_sandbox::shared::spec::{HostMount, KernelSource, NetworkMode, RootFs, SandboxSpec};

/// One guard that runs the driver tests one at a time.
///
/// A launch blocks the calling thread while the pool drives its task. One test
/// at a time keeps a pool worker free and keeps the recorded waits unambiguous.
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A timer that answers a wait at or below `below` at once and parks a longer
/// wait.
struct ThresholdTimer {
    clock: Arc<SimulatedClock>,
    below: Duration,
    waits: Mutex<Vec<Duration>>,
    park_next: std::sync::atomic::AtomicBool,
}

impl ThresholdTimer {
    fn new(clock: Arc<SimulatedClock>, below: Duration) -> Arc<Self> {
        Arc::new(Self {
            clock,
            below,
            waits: Mutex::new(Vec::new()),
            park_next: std::sync::atomic::AtomicBool::new(false),
        })
    }

    fn park_preparation_timer(&self) {
        self.park_next
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }

    fn take_waits(&self) -> Vec<Duration> {
        std::mem::take(&mut *self.waits.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

impl Timer for ThresholdTimer {
    fn sleep_until(&self, _ctx: Ctx, deadline: Instant) -> TimerFuture {
        let wait = deadline.saturating_duration_since(Clock::now(self.clock.as_ref()));
        self.waits
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(wait);
        if !self
            .park_next
            .swap(false, std::sync::atomic::Ordering::Relaxed)
            && wait <= self.below
        {
            Box::pin(async {})
        } else {
            Box::pin(std::future::pending())
        }
    }
}

/// A context with a simulated clock, a seeded random number generator and a
/// timer with the given threshold.
fn sim_ctx(seed: u64, below: Duration) -> (Ctx, Arc<SimulatedClock>, Arc<ThresholdTimer>) {
    crate::pool::pool();
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let ctx = Ctx::with_seed(Arc::clone(&clock) as Arc<dyn Clock>, seed);
    let timer = ThresholdTimer::new(Arc::clone(&clock), below);
    let env: Env = env::simulated(&ctx, seed)
        .expect("the simulated environment builds")
        .with_timer(Arc::clone(&timer) as Arc<dyn Timer>);
    ctx.store(env);
    (ctx, clock, timer)
}

/// A host file system with the programs and files that a launch needs.
fn seeded_fs() -> DriverFiles {
    let fs = DriverFiles::new();
    fs.insert_file("/bin/firecracker", b"firecracker");
    fs.insert_file("/bin/agent_sandbox-x86_64", b"slave-bytes");
    fs.insert_file("/kernel", b"kernel");
    fs.insert_file("/rootfs.squashfs", b"rootfs");
    fs
}

fn host_config() -> foundation_sandbox::shared::host::HostConfig {
    foundation_sandbox::shared::host::HostConfig {
        state_dir: PathBuf::from("/state"),
        cache_dir: PathBuf::from("/cache"),
        registry_dir: PathBuf::from("/registry"),
        slave_path: Some(PathBuf::from("/bin/agent_sandbox-x86_64")),
        firecracker_path: Some(PathBuf::from("/bin/firecracker")),
        firecracker_net_path: None,
        krun_runner_path: None,
        libkrun_path: None,
        libkrun_probe_timeout: foundation_sandbox::shared::host::HostConfig::default()
            .libkrun_probe_timeout,
        terminate_grace: foundation_sandbox::shared::host::HostConfig::default().terminate_grace,
        mkfs_ext4_path: None,
        driver_order: vec![DriverId::Firecracker],
        artifact_limits: ArtifactLimits::default(),
        image_limits: foundation_sandbox::shared::limits::ImageLimits::default(),
    }
}

/// A connector that fails every call. The driver must not use it.
struct FailingConnector;

impl SlaveConnector for FailingConnector {
    fn connect(
        &self,
        _ctx: &Ctx,
        _endpoint: &SlaveEndpoint,
        _limits: &SandboxLimits,
    ) -> SandboxResult<Arc<dyn foundation_connectrpc::shared::transport::Transport>> {
        Err(SandboxError::Io {
            op: "connect".to_string(),
            message: "the driver must not call the slave".to_string(),
        }
        .into())
    }
}

/// Stores a `SandboxHost` of the fake parts in `ctx`.
fn install_host(
    ctx: &Ctx,
    fs: &DriverFiles,
    spawner: &FakeProcessSpawner,
    connector: Arc<dyn SlaveConnector>,
) {
    let host = SandboxHost {
        processes: Arc::new(spawner.clone()),
        connector,
        config: Arc::new(host_config()),
    };
    ctx.store(host);
    ctx.store(fs.native());
}

/// A spec with a squashfs root, an explicit kernel and no network.
fn sim_spec() -> SandboxSpec {
    let mut spec = SandboxSpec::new(RootFs::SquashfsImage(PathBuf::from("/rootfs.squashfs")));
    spec.kernel = Some(KernelSource::Path(PathBuf::from("/kernel")));
    spec
}

fn sandbox_id() -> SandboxId {
    "000000000001".parse().expect("the identifier parses")
}

fn run_dir() -> PathBuf {
    PathBuf::from("/state/000000000001")
}

/// Runs one launch to its one result and returns every item.
fn run_launch(
    driver: &FirecrackerDriver,
    ctx: &Ctx,
    spec: SandboxSpec,
    deadline: Instant,
) -> Vec<Stream<SandboxResult<Substrate>, CreateProgress>> {
    crate::pool::pool();
    let stream = driver.launch(ctx.clone(), sandbox_id(), spec, deadline);
    let mut items = Vec::new();
    for item in stream {
        let done = matches!(item, Stream::Next(_));
        items.push(item);
        if done {
            break;
        }
    }
    items
}

/// The one result of a launch.
fn result_of(
    items: Vec<Stream<SandboxResult<Substrate>, CreateProgress>>,
) -> SandboxResult<Substrate> {
    items
        .into_iter()
        .find_map(|item| match item {
            Stream::Next(result) => Some(result),
            _ => None,
        })
        .expect("the launch gives one result")
}

/// A driver with the fake API.
fn driver(api: &Arc<FakeFirecrackerApi>) -> FirecrackerDriver {
    FirecrackerDriver::with_api_factory(api.factory())
}

#[test]
fn cancel_each_firecracker_launch_stage() {
    let _guard = serial();
    for stage in [
        Some(CreateProgress::Preparing),
        Some(CreateProgress::SubstrateStarted),
        Some(CreateProgress::SubstrateConfigured),
        Some(CreateProgress::Booting),
        None,
    ] {
        let (ctx, _, _) = sim_ctx(42, Duration::from_millis(1));
        let fs = seeded_fs();
        let spawner = FakeProcessSpawner::new();
        install_host(&ctx, &fs, &spawner, Arc::new(NativeConnector));
        let mut state = FcState {
            launch: FcLaunch::Prepare {
                ctx: ctx.clone(),
                id: sandbox_id(),
                spec: sim_spec(),
                deadline: ctx.clock().now() + Duration::from_secs(10),
                boot_args: None,
                network: None,
            },
            guard: LaunchGuard::new(),
            api_factory: FakeFirecrackerApi::new().factory(),
        };
        loop {
            let (next, status) =
                block_on_future(fc_launch(ctx.clone(), state)).expect("launch has a next step");
            state = next;
            match status {
                TaskStatus::Pending(progress) if Some(progress) == stage => break,
                TaskStatus::Ready(Ok(_)) if stage.is_none() => break,
                TaskStatus::Ready(_) => panic!("launch completed before {stage:?}"),
                _ => {}
            }
        }
        assert!(fs.has_dir(&run_dir()), "run directory exists at {stage:?}");
        let child = spawner.last_child();
        assert_eq!(child.is_some(), stage != Some(CreateProgress::Preparing));
        drop(state);
        for _ in 0..200 {
            if !fs.has_dir(&run_dir()) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(!fs.has_dir(&run_dir()), "run directory survives {stage:?}");
        if let Some(child) = child {
            assert!(
                !child.is_live(),
                "monitor {} survives {stage:?}",
                child.pid()
            );
            assert_eq!(child.signals(), vec![libc::SIGKILL]);
        }
        if stage.is_none() {
            let deadline = ctx.clock().now() + Duration::from_secs(10);
            let driver = driver(&FakeFirecrackerApi::new());
            let guest = result_of(run_launch(&driver, &ctx, sim_spec(), deadline))
                .expect("the next launch succeeds");
            block_on_future(async move { guest.handle.cleanup().await })
                .expect("the next guest cleans up");
            assert!(!fs.has_dir(&run_dir()));
        }
    }
}

#[test]
fn fc_boot_args_x86_64() {
    assert_eq!(
        boot_args(foundation_sandbox::shared::spec::GuestArch::X86_64),
        "console=ttyS0 reboot=k panic=1 quiet ewe.listen=vsock:1024 pci=off i8042.noaux \
         i8042.nomux i8042.dumbkbd"
    );
}

#[test]
fn fc_boot_args_aarch64() {
    assert_eq!(
        boot_args(foundation_sandbox::shared::spec::GuestArch::Aarch64),
        "console=ttyS0 reboot=k panic=1 quiet ewe.listen=vsock:1024"
    );
}

#[test]
fn launch_ok() {
    let _guard = serial();
    let (ctx, _clock, _timer) = sim_ctx(7, Duration::from_millis(1));
    let fs = seeded_fs();
    let spawner = FakeProcessSpawner::new();
    install_host(&ctx, &fs, &spawner, Arc::new(NativeConnector));
    let api = FakeFirecrackerApi::new();
    let driver = driver(&api);
    let deadline = ctx.clock().now() + Duration::from_secs(10);
    let substrate =
        result_of(run_launch(&driver, &ctx, sim_spec(), deadline)).expect("the launch succeeds");

    assert_eq!(
        substrate.endpoint,
        SlaveEndpoint::FirecrackerVsock {
            uds: run_dir().join("v.sock"),
            port: 1024,
        }
    );
    let calls = api.calls();
    assert_eq!(calls.len(), 6);
    assert!(matches!(calls[0], ApiCall::Describe));
    match &calls[1] {
        ApiCall::MachineConfig(body) => {
            assert_eq!(body.vcpu_count, 1);
            assert_eq!(body.mem_size_mib, 512);
            assert_eq!(body.smt, Some(false));
        }
        other => panic!("expected machine-config, got {other:?}"),
    }
    match &calls[2] {
        ApiCall::BootSource(body) => {
            let expected = format!(
                "{} -- slave",
                boot_args(foundation_sandbox::shared::spec::GuestArch::host())
            );
            assert_eq!(body.kernel_image_path, "/kernel");
            assert!(body.initrd_path.is_some());
            assert_eq!(body.boot_args.as_deref(), Some(expected.as_str()));
        }
        other => panic!("expected boot-source, got {other:?}"),
    }
    match &calls[3] {
        ApiCall::Drive(body) => {
            assert_eq!(body.drive_id, "rootfs");
            assert_eq!(body.path_on_host.as_deref(), Some("/rootfs.squashfs"));
            assert!(!body.is_root_device);
            assert_eq!(body.is_read_only, Some(true));
        }
        other => panic!("expected drive, got {other:?}"),
    }
    match &calls[4] {
        ApiCall::Vsock(body) => {
            assert!((3..=2_147_483_647).contains(&body.guest_cid));
            assert_eq!(
                body.uds_path,
                run_dir().join("v.sock").display().to_string()
            );
        }
        other => panic!("expected vsock, got {other:?}"),
    }
    assert!(matches!(calls[5], ApiCall::Start));
    // The run directory has the pid file and the empty logs.
    assert!(fs.has_file(&run_dir().join("pid")));
    assert!(fs.has_dir(&run_dir()));
}

#[test]
fn process_spec() {
    let _guard = serial();
    let (ctx, _clock, _timer) = sim_ctx(8, Duration::from_millis(1));
    let fs = seeded_fs();
    let spawner = FakeProcessSpawner::new();
    install_host(&ctx, &fs, &spawner, Arc::new(NativeConnector));
    let api = FakeFirecrackerApi::new();
    let driver = driver(&api);
    let deadline = ctx.clock().now() + Duration::from_secs(10);
    let _ = result_of(run_launch(&driver, &ctx, sim_spec(), deadline)).expect("the launch");

    let specs = spawner.specs();
    let record: &ProcessRecord = specs.first().expect("one spawn");
    assert_eq!(record.program, PathBuf::from("/bin/firecracker"));
    assert!(record.args.iter().any(|arg| arg == "--api-sock"));
    assert!(
        !record.args.iter().any(|arg| arg == "--no-seccomp"),
        "the default seccomp filter stays on"
    );
    assert!(
        record.env.is_empty(),
        "the process gets an empty environment"
    );
    assert!(record.kill_with_parent);
}

#[test]
fn api_error_stops() {
    let _guard = serial();
    let (ctx, _clock, _timer) = sim_ctx(9, Duration::from_millis(1));
    let fs = seeded_fs();
    let spawner = FakeProcessSpawner::new();
    install_host(&ctx, &fs, &spawner, Arc::new(NativeConnector));
    let api = FakeFirecrackerApi::with_put_error(
        ConfigStep::Drive,
        SandboxError::SubstrateApi {
            status: 400,
            message: "bad drive".to_string(),
        },
    );
    let driver = driver(&api);
    let deadline = ctx.clock().now() + Duration::from_secs(10);
    let result = result_of(run_launch(&driver, &ctx, sim_spec(), deadline));
    match result {
        Err(error) => assert_eq!(
            error.current_context(),
            &SandboxError::SubstrateApi {
                status: 400,
                message: "bad drive".to_string(),
            }
        ),
        Ok(_) => panic!("the launch must fail"),
    }
    assert!(
        !api.calls()
            .iter()
            .any(|call| matches!(call, ApiCall::Start)),
        "instance_start is never called after a rejected setting"
    );
    let child = spawner.last_child().expect("one child");
    assert!(!child.is_live(), "the process got SIGKILL");
    assert!(child.signals().contains(&libc::SIGKILL));
    assert!(!fs.has_dir(&run_dir()), "no run directory is left");
}

#[test]
fn vmm_exit_early() {
    let _guard = serial();
    let (ctx, _clock, _timer) = sim_ctx(10, Duration::from_millis(1));
    let fs = seeded_fs();
    let spawner = FakeProcessSpawner::new();
    spawner.exit_next_with(152);
    install_host(&ctx, &fs, &spawner, Arc::new(NativeConnector));
    let storage = foundation_sandbox::native::storage::NativeDeploymentManager::from_ctx(&ctx)
        .expect("configure the test storage");
    crate::pool::block_on(storage.open()).expect("bind the roots before adding the console log");
    fs.insert_file(
        run_dir().join("console.log"),
        b"agent_sandbox slave: no listen address\n",
    );
    let api = FakeFirecrackerApi::with_describe_pending();
    let driver = driver(&api);
    let deadline = ctx.clock().now() + Duration::from_secs(10);
    let result = result_of(run_launch(&driver, &ctx, sim_spec(), deadline));
    match result {
        Err(error) => match error.current_context() {
            SandboxError::SubstrateExited { code, log_tail } => {
                assert_eq!(*code, Some(152));
                assert!(String::from_utf8_lossy(log_tail).contains("agent_sandbox"));
            }
            other => panic!("expected SubstrateExited, got {other:?}"),
        },
        Ok(_) => panic!("the launch must fail"),
    }
    assert!(!fs.has_dir(&run_dir()), "no run directory is left");
}

#[test]
fn api_never_answers() {
    let _guard = serial();
    // Let the native filesystem finish preparation before the API timer fires.
    let (ctx, _clock, timer) = sim_ctx(11, Duration::from_secs(11));
    timer.park_preparation_timer();
    let fs = seeded_fs();
    let spawner = FakeProcessSpawner::new();
    install_host(&ctx, &fs, &spawner, Arc::new(NativeConnector));
    let api = FakeFirecrackerApi::with_describe_pending();
    let driver = driver(&api);
    let deadline = ctx.clock().now() + Duration::from_secs(10);
    let result = result_of(run_launch(&driver, &ctx, sim_spec(), deadline));
    match result {
        Err(error) => match error.current_context() {
            SandboxError::BootTimeout { stage, .. } => assert_eq!(stage, "api"),
            other => panic!("expected BootTimeout, got {other:?}"),
        },
        Ok(_) => panic!("the launch must fail"),
    }
    assert!(!fs.has_dir(&run_dir()), "no run directory is left");
}

#[test]
fn await_api_backoff() {
    let _guard = serial();
    let (ctx, _clock, timer) = sim_ctx(12, Duration::from_millis(150));
    let fs = seeded_fs();
    let spawner = FakeProcessSpawner::new();
    install_host(&ctx, &fs, &spawner, Arc::new(NativeConnector));
    let api = FakeFirecrackerApi::with_describe_failures(4);
    let driver = driver(&api);
    let deadline = ctx.clock().now() + Duration::from_secs(10);
    let _ = result_of(run_launch(&driver, &ctx, sim_spec(), deadline)).expect("the launch");
    let waits = timer.take_waits();
    let short: Vec<u64> = waits
        .iter()
        .filter(|wait| **wait <= Duration::from_millis(150))
        .map(|wait| u64::try_from(wait.as_millis()).unwrap_or(u64::MAX))
        .collect();
    assert_eq!(short, vec![5, 10, 20, 40]);
}

#[test]
fn launch_uses_given_deadline() {
    let _guard = serial();
    // The API answers after 100 ms. Let preparation finish, then fire
    // its 50 ms deadline without waiting for wall time.
    let (ctx, _clock, timer) = sim_ctx(13, Duration::from_millis(60));
    timer.park_preparation_timer();
    let fs = seeded_fs();
    let spawner = FakeProcessSpawner::new();
    install_host(&ctx, &fs, &spawner, Arc::new(NativeConnector));
    let api = FakeFirecrackerApi::with_describe_delay(Duration::from_millis(100));
    let driver = driver(&api);
    let deadline = ctx.clock().now() + Duration::from_millis(50);
    let result = result_of(run_launch(&driver, &ctx, sim_spec(), deadline));
    match result {
        Err(error) => match error.current_context() {
            SandboxError::BootTimeout { stage, .. } => assert_eq!(stage, "api"),
            other => panic!("expected BootTimeout, got {other:?}"),
        },
        Ok(_) => panic!("the launch must fail at the given deadline"),
    }
}

#[test]
fn rejects_directory_rootfs() {
    let _guard = serial();
    let (ctx, _clock, _timer) = sim_ctx(14, Duration::from_millis(1));
    let fs = seeded_fs();
    let spawner = FakeProcessSpawner::new();
    install_host(&ctx, &fs, &spawner, Arc::new(NativeConnector));
    let api = FakeFirecrackerApi::new();
    let driver = driver(&api);
    let deadline = ctx.clock().now() + Duration::from_secs(10);
    let mut spec = sim_spec();
    spec.rootfs = RootFs::Directory(PathBuf::from("/root"));
    let result = result_of(run_launch(&driver, &ctx, spec, deadline));
    assert!(matches!(
        result,
        Err(error) if matches!(error.current_context(), SandboxError::UnsupportedRootFs)
    ));
    assert!(spawner.specs().is_empty(), "no process was spawned");
}

#[test]
fn rejects_odd_vcpus() {
    let _guard = serial();
    let (ctx, _clock, _timer) = sim_ctx(15, Duration::from_millis(1));
    let fs = seeded_fs();
    let spawner = FakeProcessSpawner::new();
    install_host(&ctx, &fs, &spawner, Arc::new(NativeConnector));
    let api = FakeFirecrackerApi::new();
    let driver = driver(&api);
    let deadline = ctx.clock().now() + Duration::from_secs(10);
    let mut spec = sim_spec();
    spec.vcpus = 3;
    let result = result_of(run_launch(&driver, &ctx, spec, deadline));
    assert!(matches!(
        result,
        Err(error) if matches!(error.current_context(), SandboxError::InvalidSpec { field, .. } if field == "vcpus")
    ));
    assert!(spawner.specs().is_empty(), "no process was spawned");
}

#[test]
fn rejects_host_network() {
    let _guard = serial();
    let (ctx, _clock, _timer) = sim_ctx(16, Duration::from_millis(1));
    let fs = seeded_fs();
    let spawner = FakeProcessSpawner::new();
    install_host(&ctx, &fs, &spawner, Arc::new(NativeConnector));
    let api = FakeFirecrackerApi::new();
    let driver = driver(&api);
    let deadline = ctx.clock().now() + Duration::from_secs(10);
    let mut spec = sim_spec();
    spec.network = NetworkMode::Host;
    let result = result_of(run_launch(&driver, &ctx, spec, deadline));
    assert!(matches!(
        result,
        Err(error) if matches!(error.current_context(), SandboxError::UnsupportedNetwork)
    ));
    assert!(spawner.specs().is_empty(), "no process was spawned");
}

/// The guest network has documented defaults, and the driver reports the capability
/// only when the caller gives it a configuration.
#[test]
fn published_tcp_bind_reports_in_use_and_releases_on_stop() {
    use std::net::{SocketAddr, TcpListener};
    use std::os::unix::net::UnixDatagram;

    use foundation_sandbox::native::firecracker_network::NetworkRuntime;
    use foundation_sandbox::shared::spec::PublishedTcpPort;

    let occupied = TcpListener::bind("127.0.0.1:0").expect("reserve a loopback port");
    let SocketAddr::V4(address) = occupied.local_addr().expect("host address") else {
        panic!("the host listener uses IPv4");
    };
    let mut config = GuestNetworkConfig::default();
    config.published_tcp.push(PublishedTcpPort {
        host: address,
        guest_port: 8080,
    });
    let context = foundation_context::Ctx::host();
    let (control, _helper) = UnixDatagram::pair().expect("frame channel");
    let error = NetworkRuntime::start(&config, control, &context, None)
        .expect_err("the host port is in use");
    assert!(matches!(error.current_context(), SandboxError::Io { .. }));

    drop(occupied);
    let (control, _helper) = UnixDatagram::pair().expect("frame channel");
    let runtime = NetworkRuntime::start(&config, control, &context, None).expect("publish");
    assert!(
        TcpListener::bind(address).is_err(),
        "the guest owns the host port"
    );
    drop(runtime);
    let _released = TcpListener::bind(address).expect("the guest released the host port");
}

#[test]
fn network_shutdown_flushes_diagnostics_and_returns_write_errors() {
    use std::os::unix::net::UnixDatagram;

    use foundation_sandbox::native::firecracker_network::NetworkRuntime;

    let _serial = serial();
    crate::pool::pool();
    let directory = DriverFiles::new();
    let context = Ctx::host();
    context.store(
        foundation_sandbox::native::host::native_host_file_system().expect("the test filesystem"),
    );
    let config = GuestNetworkConfig::default();
    let log = directory.root().join("network.log");
    let (control, _guest) = UnixDatagram::pair().expect("frame channel");
    let runtime = NetworkRuntime::start(&config, control, &context, Some(log.clone()))
        .expect("start the guest link");
    crate::pool::block_on(runtime.shutdown()).expect("flush the network log");
    assert_eq!(
        std::fs::read_to_string(&log).expect("the final log exists"),
        "frames_in=0 frames_out=0 accepted=0\n",
    );

    let linked = directory.root().join("linked.log");
    std::os::unix::fs::symlink(&log, &linked).expect("link to the valid log");
    let (control, _guest) = UnixDatagram::pair().expect("frame channel");
    let runtime = NetworkRuntime::start(&config, control, &context, Some(linked))
        .expect("diagnostics do not block link startup");
    let error = crate::pool::block_on(runtime.shutdown()).expect_err("reject the final link");
    assert!(matches!(
        error.current_context(),
        SandboxError::Io { op, .. } if op == "write the Firecracker network log",
    ));
    assert_eq!(
        std::fs::read_to_string(log).expect("the original log is unchanged"),
        "frames_in=0 frames_out=0 accepted=0\n",
    );
}

#[test]
fn network_configuration_is_opt_in() {
    use std::net::SocketAddr;

    let config = GuestNetworkConfig::default();
    assert_eq!(config.interface, "eth0");
    assert_eq!(config.tap, "fc-tap0");
    assert_eq!(config.host_ip.to_string(), "169.254.169.1");
    assert_eq!(config.guest_ip.to_string(), "169.254.169.2");
    assert_eq!(config.prefix_len, 30);
    assert_eq!(config.guest_mac_address(), "06:00:ac:10:00:02");
    assert_eq!(
        config.boot_args(),
        "net.ifnames=0 ewe.iface=eth0 ewe.net=169.254.169.2/30,169.254.169.1"
    );

    let forwarded = config.with_tcp_forward(8080, SocketAddr::from(([127, 0, 0, 1], 8080)));
    assert_eq!(forwarded.tcp_forwards.len(), 1);

    assert!(!FirecrackerDriver::new().has_network());
    assert!(FirecrackerDriver::new()
        .with_network(forwarded)
        .has_network());
}

#[test]
fn rejects_host_mounts() {
    let _guard = serial();
    let (ctx, _clock, _timer) = sim_ctx(17, Duration::from_millis(1));
    let fs = seeded_fs();
    let spawner = FakeProcessSpawner::new();
    install_host(&ctx, &fs, &spawner, Arc::new(NativeConnector));
    let api = FakeFirecrackerApi::new();
    let driver = driver(&api);
    let deadline = ctx.clock().now() + Duration::from_secs(10);
    let mut spec = sim_spec();
    spec.mounts = vec![HostMount {
        host_path: PathBuf::from("/tmp/share"),
        guest_path: "/mnt/share".to_string(),
        read_only: true,
    }];
    let result = result_of(run_launch(&driver, &ctx, spec, deadline));
    assert!(matches!(
        result,
        Err(error) if matches!(error.current_context(), SandboxError::UnsupportedMount)
    ));
    assert!(spawner.specs().is_empty(), "no process was spawned");
}

#[test]
fn driver_does_not_call_slave() {
    let _guard = serial();
    let (ctx, _clock, _timer) = sim_ctx(18, Duration::from_millis(1));
    let fs = seeded_fs();
    let spawner = FakeProcessSpawner::new();
    install_host(&ctx, &fs, &spawner, Arc::new(FailingConnector));
    let api = FakeFirecrackerApi::new();
    let driver = driver(&api);
    let deadline = ctx.clock().now() + Duration::from_secs(10);
    let substrate = result_of(run_launch(&driver, &ctx, sim_spec(), deadline))
        .expect("the driver does not need the slave");
    assert!(matches!(
        substrate.endpoint,
        SlaveEndpoint::FirecrackerVsock { .. }
    ));
}

#[test]
fn probe_missing_binary() {
    let _guard = serial();
    let (ctx, _clock, _timer) = sim_ctx(19, Duration::from_millis(1));
    let fs = DriverFiles::new();
    fs.insert_file("/bin/agent_sandbox-x86_64", b"slave");
    let spawner = FakeProcessSpawner::new();
    let mut config = host_config();
    config.firecracker_path = Some(PathBuf::from("/bin/missing-firecracker"));
    let host = SandboxHost {
        processes: Arc::new(spawner.clone()),
        connector: Arc::new(NativeConnector),
        config: Arc::new(config),
    };
    ctx.store(host);
    ctx.store(fs.native());
    let driver = FirecrackerDriver::new();
    let report: HostReport = crate::pool::block_on(driver.probe(ctx.clone()));
    assert!(!report.usable);
    let check = report
        .checks
        .iter()
        .find(|check| check.name == "firecracker")
        .expect("the firecracker check");
    assert!(!check.ok);
}

#[test]
fn probe_no_kvm() {
    let _guard = serial();
    let (ctx, _clock, _timer) = sim_ctx(20, Duration::from_millis(1));
    let fs = seeded_fs();
    let spawner = FakeProcessSpawner::new();
    script_native_probe(&spawner, fs.root(), "--version", "Firecracker v1.15.0\n");
    install_host(&ctx, &fs, &spawner, Arc::new(NativeConnector));
    let driver = FirecrackerDriver::new();
    let report: HostReport = crate::pool::block_on(driver.probe(ctx.clone()));
    assert!(!report.usable);
    let check = report
        .checks
        .iter()
        .find(|check| check.name == "kvm")
        .expect("the kvm check");
    assert!(!check.ok);
}

#[test]
fn attach_returns_none_and_removes_run_dir() {
    let _guard = serial();
    let (ctx, _clock, _timer) = sim_ctx(21, Duration::from_millis(1));
    let fs = seeded_fs();
    fs.insert_dir(run_dir());
    fs.insert_file(run_dir().join("pid"), b"123");
    let spawner = FakeProcessSpawner::new();
    install_host(&ctx, &fs, &spawner, Arc::new(NativeConnector));
    let driver = FirecrackerDriver::new();
    let record = StoredRecord {
        id: sandbox_id(),
        driver: DriverId::Firecracker,
        spec: sim_spec(),
        state: foundation_sandbox::shared::control::SandboxState::Ready,
        created_unix_ms: 0,
        expires_at_unix_ms: None,
        endpoint: None,
        manifest: None,
    };
    let attached =
        crate::pool::block_on(driver.attach(ctx.clone(), &record)).expect("attach succeeds");
    assert!(attached.is_none());
    assert!(!fs.has_dir(&run_dir()), "the run directory is removed");
}

#[test]
fn sweep_removes_dead() {
    let _guard = serial();
    let (ctx, _clock, _timer) = sim_ctx(22, Duration::from_millis(1));
    let fs = seeded_fs();
    fs.insert_dir("/state/000000000001");
    fs.insert_file("/state/000000000001/vmm.log", b"");
    fs.insert_file("/state/000000000001/pid", b"999999");
    let spawner = FakeProcessSpawner::new();
    install_host(&ctx, &fs, &spawner, Arc::new(NativeConnector));
    crate::pool::block_on(sweep_stale_run_dirs(&ctx, &SandboxLimits::default()))
        .expect("the sweep");
    assert!(!fs.has_dir(std::path::Path::new("/state/000000000001")));
}

#[test]
fn sweep_keeps_live() {
    let _guard = serial();
    let (ctx, _clock, _timer) = sim_ctx(23, Duration::from_millis(1));
    let fs = seeded_fs();
    fs.insert_dir("/state/000000000002");
    fs.insert_file("/state/000000000002/vmm.log", b"");
    let spawner = FakeProcessSpawner::new();
    let child = crate::pool::block_on(spawner.spawn(ProcessSpec {
        program: PathBuf::from("/bin/sleep"),
        args: vec!["60".to_string()],
        env: Vec::new(),
        cwd: PathBuf::from("/state"),
        stdout: PathBuf::from("/state/000000000002/out"),
        stderr: PathBuf::from("/state/000000000002/err"),
        kill_with_parent: true,
        extra_fds: Vec::new(),
    }))
    .expect("the child starts");
    fs.insert_file(
        "/state/000000000002/pid",
        child.pid().to_string().as_bytes(),
    );
    install_host(&ctx, &fs, &spawner, Arc::new(NativeConnector));
    crate::pool::block_on(sweep_stale_run_dirs(&ctx, &SandboxLimits::default()))
        .expect("the sweep");
    assert!(
        fs.has_dir(std::path::Path::new("/state/000000000002")),
        "a live process keeps its directory"
    );
}

#[test]
fn sweep_removes_old_without_pid() {
    let _guard = serial();
    let (ctx, _clock, _timer) = sim_ctx(24, Duration::from_millis(1));
    let fs = seeded_fs();
    fs.insert_dir("/state/000000000003");
    fs.insert_file("/state/000000000003/vmm.log", b"");
    fs.set_modified(
        "/state/000000000003",
        foundation_context::Clock::wall_now(ctx.clock().as_ref()) - Duration::from_secs(60),
    );
    for directory in [
        "/state/records",
        "/state/sandbox-enrollment",
        "/state/000000000004",
    ] {
        fs.insert_dir(directory);
        fs.set_modified(
            directory,
            foundation_context::Clock::wall_now(ctx.clock().as_ref()) - Duration::from_secs(60),
        );
    }
    // Docker uses the same sandbox identifier but has no Firecracker log.
    fs.insert_dir("/state/000000000005");
    fs.insert_file("/state/000000000005/slave.sock", b"");
    fs.set_modified(
        "/state/000000000005",
        foundation_context::Clock::wall_now(ctx.clock().as_ref()) - Duration::from_secs(60),
    );
    let spawner = FakeProcessSpawner::new();
    install_host(&ctx, &fs, &spawner, Arc::new(NativeConnector));
    crate::pool::block_on(sweep_stale_run_dirs(&ctx, &SandboxLimits::default()))
        .expect("the sweep");
    assert!(!fs.has_dir(std::path::Path::new("/state/000000000003")));
    for directory in [
        "/state/records",
        "/state/sandbox-enrollment",
        "/state/000000000004",
        "/state/000000000005",
    ] {
        assert!(fs.has_dir(std::path::Path::new(directory)));
    }
    assert!(fs.has_file(std::path::Path::new("/state/000000000005/slave.sock")));
}

#[test]
fn handle_model() {
    let _guard = serial();
    // A short grace answers at once, so terminate sends SIGTERM.
    let (ctx, _clock, timer) = sim_ctx(25, Duration::from_millis(100));
    let config = foundation_sandbox::shared::host::HostConfig::default()
        .with_terminate_grace(Duration::from_millis(20));
    ctx.store(foundation_sandbox::shared::host::SandboxHost::native(
        config,
    ));
    let fs = seeded_fs();
    fs.insert_dir(run_dir());
    let spawner = FakeProcessSpawner::new();
    let child = crate::pool::block_on(spawner.spawn(ProcessSpec {
        program: PathBuf::from("/bin/firecracker"),
        args: Vec::new(),
        env: Vec::new(),
        cwd: run_dir(),
        stdout: run_dir().join("console.log"),
        stderr: run_dir().join("console.log"),
        kill_with_parent: true,
        extra_fds: Vec::new(),
    }))
    .expect("the child starts");
    let control = spawner.last_child().expect("the child control");
    let handle = FcHandle::new(
        ctx.clone(),
        Arc::from(child),
        Arc::new(fs.native()),
        run_dir(),
        None,
        None,
    );

    // A terminate with a grace the timer answers at once forces the stop.
    let exit =
        crate::pool::block_on(handle.terminate(Duration::from_millis(10))).expect("terminate");
    assert!(exit.forced);
    assert_eq!(exit.signal, Some(libc::SIGTERM));
    let signals = control.signals();
    assert_eq!(signals, vec![libc::SIGTERM]);
    assert_eq!(
        timer.take_waits(),
        [Duration::from_millis(10), Duration::from_millis(20)]
    );

    // A kill after the exit sends no signal and returns the stored exit.
    let exit = crate::pool::block_on(handle.kill()).expect("kill after exit");
    assert_eq!(control.signals(), signals, "no signal after the exit");
    assert!(exit.forced);

    // Cleanup twice is safe, and the directory is gone.
    crate::pool::block_on(handle.cleanup()).expect("cleanup");
    crate::pool::block_on(handle.cleanup()).expect("cleanup again");
    assert!(!fs.has_dir(&run_dir()));
}

#[test]
fn machine_config_body() {
    let plan = foundation_sandbox::native::firecracker::driver::FcPlan {
        id: sandbox_id(),
        run_dir: run_dir(),
        jail_root: None,
        firecracker: PathBuf::from("/bin/firecracker"),
        kernel: PathBuf::from("/kernel"),
        initramfs: PathBuf::from("/initramfs"),
        rootfs: PathBuf::from("/rootfs.squashfs"),
        rootfs_type: foundation_sandbox::shared::spec::FsType::Squashfs,
        root_mode: foundation_sandbox::shared::spec::RootMode::Overlay,
        vcpus: 2,
        memory_mib: 256,
        guest_cid: 3,
        boot_args: String::new(),
        network: None,
        limits: SandboxLimits::default(),
        lock: None,
    };
    let body = machine_config(&plan);
    assert_eq!(body.vcpu_count, 2);
    assert_eq!(body.mem_size_mib, 256);
    assert_eq!(body.smt, Some(false));
}

/// The network interface request leaves `mtu` unset.
///
/// Firecracker 1.15.0, the minimum external release, rejects the unknown
/// `mtu` field with status 400 (issue #1446). The guest-network helper sets
/// the TAP MTU, and the guest interface keeps its default.
#[test]
fn network_interface_leaves_mtu_unset() {
    let plan = foundation_sandbox::native::firecracker::driver::FcPlan {
        id: sandbox_id(),
        run_dir: run_dir(),
        jail_root: None,
        firecracker: PathBuf::from("/bin/firecracker"),
        kernel: PathBuf::from("/kernel"),
        initramfs: PathBuf::from("/initramfs"),
        rootfs: PathBuf::from("/rootfs.squashfs"),
        rootfs_type: foundation_sandbox::shared::spec::FsType::Squashfs,
        root_mode: foundation_sandbox::shared::spec::RootMode::Overlay,
        vcpus: 1,
        memory_mib: 256,
        guest_cid: 3,
        boot_args: String::new(),
        network: Some(GuestNetworkConfig::default().with_mtu(1500)),
        limits: SandboxLimits::default(),
        lock: None,
    };
    let body = network_interface(&plan).expect("the plan has a network");
    let payload = serde_json::to_value(&body).expect("serialize the request body");
    assert!(
        payload.get("mtu").is_none(),
        "Firecracker 1.15 rejects the mtu field (#1446)"
    );
    assert_eq!(body.host_dev_name, "fc-tap0");
    assert_eq!(body.iface_id, "eth0");
}

#[test]
fn no_os_calls_outside_host() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/native/firecracker");
    let forbidden = [
        "std::fs::",
        "std::process::Command",
        "Command::new",
        "std::net::Tcp",
        "TcpStream",
        "TcpListener",
        "UnixStream",
        "UnixListener",
        "std::env::",
    ];
    for path in source_files(&root) {
        let text = std::fs::read_to_string(&path).expect("read a source file");
        for needle in forbidden {
            assert!(
                !text.contains(needle),
                "{} must not call {needle}",
                path.display()
            );
        }
    }
}

fn source_files(root: &std::path::Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let Ok(entries) = std::fs::read_dir(root) else {
        return files;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            // The generated API client is not control-side code.
            if path.file_name().is_some_and(|name| name == "generated") {
                continue;
            }
            files.extend(source_files(&path));
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    files
}

#[test]
fn dns_replies_follow_their_guest_source_ports() {
    use std::io;
    use std::net::{SocketAddr, UdpSocket};
    use std::os::unix::net::UnixDatagram;
    use std::time::Duration;

    use foundation_nativeapis::dataplane::tap::{FrameIo, TapDataPlane};
    use foundation_nativeapis::dataplane::{DataPlane, NetStackConfig};
    use foundation_sandbox::native::firecracker_network::NetworkRuntime;

    struct GuestWire(UnixDatagram);
    impl FrameIo for GuestWire {
        fn read_frame(&mut self, frame: &mut [u8]) -> io::Result<usize> {
            self.0.recv(frame)
        }

        fn write_frame(&mut self, frame: &[u8]) -> io::Result<usize> {
            self.0.send(frame)
        }

        fn mtu(&self) -> usize {
            1500
        }
    }

    // The upstream returns each DNS identifier to the socket that sent it.
    let upstream = UdpSocket::bind("127.0.0.1:0").expect("upstream binds");
    upstream
        .set_nonblocking(true)
        .expect("nonblocking upstream");
    let config = GuestNetworkConfig::default()
        .with_udp_forward(53, upstream.local_addr().expect("upstream address"));
    let context = foundation_context::Ctx::host();
    let (control, guest) = UnixDatagram::pair().expect("frame channel");
    guest.set_nonblocking(true).expect("nonblocking guest");
    let _runtime = NetworkRuntime::start(&config, control, &context, None).expect("DNS relay");
    let stack_config = NetStackConfig::new(config.guest_ip.into(), config.prefix_len)
        .with_ethernet(config.guest_mac);
    let mut guest = TapDataPlane::new(GuestWire(guest), stack_config, 64, &context);
    let mut stack = guest.stack().clone();
    let sources = [51_000, 51_001].map(|port| {
        stack
            .udp_bind(SocketAddr::new(config.guest_ip.into(), port))
            .expect("guest source binds")
    });
    let mut query = [0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, b'a', 0, 0, 1, 0, 1];
    let destination = SocketAddr::new(config.host_ip.into(), 53);
    for (id, socket) in [1, 2].into_iter().zip(&sources) {
        query[1] = id;
        socket.send_to(&query, destination).expect("send DNS query");
    }

    let clock = context.clock();
    let deadline = clock.now() + Duration::from_secs(5);
    let mut packets = Vec::new();
    let mut buffer = [0u8; 512];
    while packets.len() < 2 && clock.now() < deadline {
        guest.service(clock.now()).expect("drive guest frames");
        while let Ok((size, sender)) = upstream.recv_from(&mut buffer) {
            packets.push((buffer[..size].to_vec(), sender));
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(packets.len(), 2, "both queries reach the upstream");
    assert_ne!(
        packets[0].1, packets[1].1,
        "each guest socket has its own upstream peer"
    );

    for (mut packet, sender) in packets.into_iter().rev() {
        packet[2] |= 0x80;
        upstream
            .send_to(&packet, sender)
            .expect("reply to the source");
    }

    let deadline = clock.now() + Duration::from_secs(5);
    let mut replies = [None, None];
    while replies.iter().any(Option::is_none) && clock.now() < deadline {
        guest.service(clock.now()).expect("drive guest frames");
        for (socket, reply) in sources.iter().zip(&mut replies) {
            if let Ok((size, from)) = socket.recv_from(&mut buffer) {
                assert_eq!(from, destination);
                assert_eq!(size, query.len());
                assert!(
                    reply.replace(buffer[1]).is_none(),
                    "a socket receives only its own reply"
                );
            }
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(replies, [Some(1), Some(2)]);
}

#[test]
fn guest_boot_args_keep_kernel_and_init_arguments_in_order() {
    use foundation_sandbox::native::firecracker::driver::guest_boot_args;

    assert_eq!(
        guest_boot_args("ewe.listen=vsock:1024", None),
        "ewe.listen=vsock:1024 -- slave"
    );
    let custom = "console=ttyS0 param=\"some -- text\" -- --help extra";
    assert_eq!(
        guest_boot_args(custom, Some("ewe.iface=eth0")),
        "console=ttyS0 param=\"some -- text\" ewe.iface=eth0 -- slave --help extra"
    );
    assert_eq!(
        guest_boot_args(custom, None),
        "console=ttyS0 param=\"some -- text\" -- slave --help extra"
    );
}

#[test]
fn firecracker_preflight_rejects_a_missing_named_kernel() {
    let _guard = serial();
    let (ctx, _, _) = sim_ctx(28, Duration::from_millis(1));
    let fs = seeded_fs();
    let processes = FakeProcessSpawner::new();
    install_host(&ctx, &fs, &processes, Arc::new(NativeConnector));
    let error = crate::pool::block_on(FirecrackerDriver::new().check_kernel(
        ctx,
        Some(KernelSource::Named("missing-build-kernel".into())),
    ))
    .expect_err("the kernel variant must exist before launch");
    assert!(
        matches!(error.current_context(), SandboxError::BinaryNotFound { name } if name == "missing-build-kernel")
    );
}

fn script_native_probe(
    spawner: &FakeProcessSpawner,
    root: &Path,
    program: &str,
    text: &'static str,
) {
    let root = root.to_path_buf();
    spawner.with_native_probe_output(program, move |path| {
        let relative = path.strip_prefix("/").unwrap_or(path);
        std::fs::write(root.join(relative), text).map_err(|error| {
            foundation_sandbox::shared::error::SandboxError::Io {
                op: "write the probe fixture".to_string(),
                message: error.to_string(),
            }
            .into()
        })
    });
}

/// See ../../docs/guides/release/how-to-run-linked-firecracker.md#recover-a-surviving-guest.
#[test]
fn recover_only_the_monitor_that_owns_the_saved_endpoint() {
    use foundation_sandbox::native::firecracker::generated::default::InstanceInfoState;
    use foundation_sandbox::shared::control::testing::{in_memory_connector, ScriptedSlave};
    use foundation_sandbox::shared::control::{
        ManagerConfig, RecordStore, SandboxManager, SandboxProvider, SandboxState,
    };
    let _guard = serial();
    let (ctx, _clock, _timer) = sim_ctx(91, Duration::from_millis(1));
    let fs = seeded_fs();
    let spawner = FakeProcessSpawner::new();
    install_host(&ctx, &fs, &spawner, Arc::new(NativeConnector));
    let api = FakeFirecrackerApi::new();
    let original = result_of(run_launch(
        &driver(&api),
        &ctx,
        sim_spec(),
        ctx.clock().now() + Duration::from_secs(10),
    ))
    .expect("launch");
    let monitor = spawner.last_child().expect("monitor");
    let record = StoredRecord {
        id: sandbox_id(),
        driver: DriverId::Firecracker,
        spec: sim_spec(),
        state: foundation_sandbox::shared::control::SandboxState::Ready,
        created_unix_ms: 0,
        expires_at_unix_ms: None,
        endpoint: Some(original.endpoint.clone()),
        manifest: None,
    };
    let other_dir = PathBuf::from("/state/000000000002");
    fs.insert_dir(&other_dir);
    let other = spawn_unrelated_monitor(&spawner, &other_dir);
    let restarted = driver(&api);
    let attach = |saved: &StoredRecord| {
        crate::pool::block_on(restarted.attach(ctx.clone(), saved)).expect("probe")
    };
    api.set_instance("000000000002", InstanceInfoState::Running);
    assert!(attach(&record).is_none());
    api.set_instance(record.id.as_str(), InstanceInfoState::Paused);
    assert!(attach(&record).is_none());
    api.set_instance(record.id.as_str(), InstanceInfoState::Running);
    let mut stale = record.clone();
    stale.endpoint = Some(SlaveEndpoint::FirecrackerVsock {
        uds: other_dir.join("v.sock"),
        port: 1024,
    });
    assert!(attach(&stale).is_none());
    let mut networked = record.clone();
    networked.spec.network = NetworkMode::Host;
    assert!(attach(&networked).is_none());
    for value in [
        other.pid().to_string(),
        "0".into(),
        "1234567890123456".into(),
    ] {
        fs.insert_file(run_dir().join("pid"), value);
        assert!(attach(&record).is_none());
    }
    assert_eq!(monitor.signals(), [] as [i32; 0]);
    assert!(fs.has_dir(&run_dir()));
    fs.insert_file(run_dir().join("pid"), monitor.pid().to_string());
    let recovered = attach(&record).expect("matching guest");
    assert_eq!(recovered.endpoint, original.endpoint);
    assert_eq!(recovered.root, original.root);
    drop(recovered);

    let slave = Arc::new(ScriptedSlave::new());
    slave.with_info_prepared(true);
    let open_store = || crate::pool::block_on(crate::native_storage::configured_records(&ctx));
    crate::pool::block_on(open_store().put(record)).expect("save record");
    let manager = SandboxManager::new(
        ctx.clone(),
        vec![Arc::new(restarted)],
        in_memory_connector(Arc::clone(&slave)),
        open_store(),
        ManagerConfig::default(),
    );
    crate::pool::block_on(manager.restore()).expect("restore");
    let handle = crate::pool::block_on(manager.get(sandbox_id())).expect("restored guest");
    assert_eq!(handle.info().state, SandboxState::Ready);
    assert_eq!(slave.call_count("info"), 1);
    assert_eq!(slave.call_count("prepare"), 0);
    assert_eq!(spawner.specs().len(), 2);
    crate::pool::block_on(manager.kill(sandbox_id())).expect("stop selected guest");
    assert_eq!(monitor.signals(), [libc::SIGKILL]);
    assert!(!fs.has_dir(&run_dir()));
    assert!(other.try_wait().expect("other guest").is_none());
    assert!(fs.has_dir(&other_dir));
}

fn spawn_unrelated_monitor(spawner: &FakeProcessSpawner, run_dir: &Path) -> Box<dyn ChildProcess> {
    crate::pool::block_on(spawner.spawn(ProcessSpec {
        program: PathBuf::from("/bin/firecracker"),
        args: Vec::new(),
        env: Vec::new(),
        cwd: run_dir.to_path_buf(),
        stdout: run_dir.join("out"),
        stderr: run_dir.join("err"),
        kill_with_parent: false,
        extra_fds: Vec::new(),
    }))
    .expect("other guest")
}

/// Check the Linux process descriptor without a virtual machine.
/// See ../../docs/guides/release/how-to-run-linked-firecracker.md#recover-a-surviving-guest.
#[test]
fn recover_linux_socket_owner() {
    use foundation_sandbox::native::host::NativeProcessSpawner;
    use std::io::{BufRead as _, BufReader, Read as _, Write as _};
    use std::os::unix::net::UnixListener;
    use std::process::{Command, Stdio};

    // A separate process owns both listeners. Closing the input also ends the fixture.
    if let Some(root) = std::env::var_os("EWE_TEST_RECOVERY_LISTENERS") {
        let dir = PathBuf::from(root);
        let _api = UnixListener::bind(dir.join("fc.sock")).expect("monitor socket");
        let _guest = UnixListener::bind(dir.join("v.sock")).expect("guest socket");
        println!("listeners ready");
        std::io::stdout().flush().expect("announce listeners");
        assert_eq!(std::io::stdin().read(&mut [0]).expect("wait for parent"), 0);
        return;
    }
    let _guard = serial();
    let fs = DriverFiles::new();
    let api = fs.root().join("fc.sock");
    let guest = fs.root().join("v.sock");
    let foreign = fs.root().join("other.sock");
    let _other = UnixListener::bind(&foreign).expect("unrelated listener");
    let mut child = Command::new(std::env::current_exe().expect("test program"))
        .args([
            "--exact",
            "firecracker::driver::recover_linux_socket_owner",
            "--nocapture",
        ])
        .env("EWE_TEST_RECOVERY_LISTENERS", fs.root())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("listener process");
    let output = BufReader::new(child.stdout.take().expect("output"));
    assert!(output
        .lines()
        .any(|line| line.expect("line").contains("listeners ready")));
    let (ctx, _clock, _timer) = sim_ctx(92, Duration::from_millis(1));
    let spawner = NativeProcessSpawner::new();
    let interval = SandboxLimits::default().start_retry_backoff;
    assert!(spawner
        .recover(ctx.clone(), child.id(), &[&api, &foreign], interval)
        .expect("check owners")
        .is_none());
    assert!(child.try_wait().expect("check child").is_none());
    let handle = spawner
        .recover(ctx, child.id(), &[&api, &guest], interval)
        .expect("check sockets")
        .expect("recover process");
    assert!(handle.try_wait().expect("live").is_none());
    handle.signal(libc::SIGTERM).expect("stop pinned child");
    assert!(!child.wait().expect("collect child").success());
    assert!(handle.try_wait().expect("exited").is_some());
    assert!(crate::pool::block_on(handle.wait())
        .expect("wait")
        .code
        .is_none());
}

#[cfg(feature = "cli")]
#[test]
fn published_recovery_verifies_both_processes_and_the_commit() {
    use foundation_sandbox::native::host::{native_host_file_system, NativeProcessSpawner};
    use std::io::{BufRead as _, BufReader};

    let test_role = "EWE_TEST_PUBLISHED_RECOVERY_ROLE";
    if let Ok(role) = std::env::var(test_role) {
        published_recovery_fixture(test_role, &role);
        return;
    }

    let _serial = serial();
    let directory = tempfile::tempdir().expect("state directory");
    let mut config = host_config();
    config.state_dir = directory.path().to_path_buf();
    let host = SandboxHost {
        processes: Arc::new(NativeProcessSpawner::new()),
        connector: Arc::new(FailingConnector),
        config: Arc::new(config),
    };
    let (ctx, _, _) = sim_ctx(93, Duration::from_millis(1));
    ctx.store(native_host_file_system().expect("native file system"));
    let root = crate::pool::block_on(host.run_root(&ctx))
        .expect("socket root")
        .join(sandbox_id().as_str());
    std::fs::create_dir(&root).expect("guest run directory");
    ctx.store(host);

    let mut helper = published_recovery_child(test_role, "helper", &root, true);
    let mut stdout = BufReader::new(helper.stdout.take().expect("fixture announcements"));
    let (monitor, namespace) = (&mut stdout)
        .lines()
        .map(|line| line.expect("fixture line"))
        .find_map(|line| {
            let values = line.strip_prefix("published fixture: ")?;
            let (monitor, namespace) = values.split_once(' ')?;
            Some((monitor.parse::<u32>().ok()?, namespace.parse::<u32>().ok()?))
        })
        .expect("fixture starts its monitor");

    check_published_record(&ctx, &root, &mut helper, monitor, namespace);
}

#[cfg(feature = "cli")]
fn check_published_record(
    ctx: &Ctx,
    root: &Path,
    helper: &mut std::process::Child,
    monitor: u32,
    namespace: u32,
) {
    use foundation_sandbox::native::firecracker::generated::default::InstanceInfoState;
    use foundation_sandbox::shared::control::SandboxState;
    use foundation_sandbox::shared::spec::PublishedTcpPort;
    use std::os::unix::fs::MetadataExt as _;
    use std::os::unix::net::{UnixListener, UnixStream};

    let endpoint = SlaveEndpoint::FirecrackerVsock {
        uds: root.join("v.sock"),
        port: 1024,
    };
    let mut spec = sim_spec();
    spec.network = NetworkMode::Host;
    spec.published_tcp = vec![PublishedTcpPort {
        host: "127.0.0.1:18080".parse().expect("published address"),
        guest_port: 8080,
    }];
    let record = StoredRecord {
        id: sandbox_id(),
        driver: DriverId::Firecracker,
        spec,
        state: SandboxState::Ready,
        created_unix_ms: 0,
        expires_at_unix_ms: None,
        endpoint: Some(endpoint.clone()),
        manifest: None,
    };
    let helper_socket = std::fs::symlink_metadata(root.join("n.sock")).expect("published owner");
    let mut identity = serde_json::json!({
        "id": record.id,
        "helper": helper.id(),
        "device": helper_socket.dev(),
        "inode": helper_socket.ino(),
        "monitor": monitor,
        "namespace": namespace,
        "published": record.spec.published_tcp,
        "writable": false,
        "dns_proxy": null
    });
    let pending = root.join("network-start.json");
    let committed = root.join("network-owner.json");
    std::fs::write(
        &pending,
        serde_json::to_vec(&identity).expect("starting identity"),
    )
    .expect("save starting identity");

    let api = FakeFirecrackerApi::new();
    api.set_instance(record.id.as_str(), InstanceInfoState::Running);
    let driver = driver(&api);
    let attach = |saved: &StoredRecord| crate::pool::block_on(driver.attach(ctx.clone(), saved));
    assert!(
        attach(&record).is_err(),
        "a ready record cannot attach before commit"
    );
    std::fs::rename(pending, &committed).expect("commit fixture");

    let mut changed = record.clone();
    changed.spec.published_tcp[0].guest_port += 1;
    assert!(attach(&changed).is_err(), "reject altered published ports");
    let owned_socket = root.join("v.sock");
    let original_socket = root.join("saved.sock");
    std::fs::rename(&owned_socket, &original_socket).expect("move monitor socket");
    let foreign_socket = UnixListener::bind(&owned_socket).expect("foreign socket");
    assert!(attach(&record).is_err(), "reject a foreign monitor socket");
    UnixStream::connect(&owned_socket).expect("foreign socket still accepts connections");
    drop(foreign_socket);
    std::fs::remove_file(&owned_socket).expect("remove the foreign socket");
    std::fs::rename(original_socket, &owned_socket).expect("restore the monitor socket");

    identity["helper"] = serde_json::json!(std::process::id());
    std::fs::write(
        &committed,
        serde_json::to_vec(&identity).expect("stale owner"),
    )
    .expect("save stale owner");
    assert!(attach(&record).is_err(), "reject a foreign helper process");
    assert!(helper.try_wait().expect("helper status").is_none());
    identity["helper"] = serde_json::json!(helper.id());
    std::fs::write(
        &committed,
        serde_json::to_vec(&identity).expect("published identity"),
    )
    .expect("save verified owner");
    let substrate = attach(&record)
        .expect("verify the launch")
        .expect("reattach");
    assert_eq!(substrate.endpoint, endpoint);
    drop(substrate);
    assert!(
        helper.try_wait().expect("helper status").is_none(),
        "detach leaves the guest alive"
    );
    drop(helper.stdin.take());
    assert!(helper.wait().expect("collect the fixture helper").success());
    std::fs::rename(committed, root.join("network-start.json")).expect("restore starting identity");
    assert!(attach(&record)
        .expect("check the dead pending launch")
        .is_none());
}

#[cfg(feature = "cli")]
fn published_recovery_child(
    test_role: &str,
    role: &str,
    root: &Path,
    capture: bool,
) -> std::process::Child {
    use std::process::{Command, Stdio};

    Command::new(std::env::current_exe().expect("test program"))
        .args([
            "--exact",
            "firecracker::driver::published_recovery_verifies_both_processes_and_the_commit",
            "--nocapture",
        ])
        .env(test_role, role)
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(if capture {
            Stdio::piped()
        } else {
            Stdio::inherit()
        })
        .spawn()
        .expect("start one fixture process")
}

#[cfg(feature = "cli")]
fn published_recovery_fixture(test_role: &str, role: &str) {
    use std::io::{Read as _, Write as _};
    use std::os::unix::net::UnixListener;

    let wait_for_parent = || {
        assert_eq!(std::io::stdin().read(&mut [0]).expect("wait for parent"), 0);
    };
    if role == "monitor" {
        let _api = UnixListener::bind("fc.sock").expect("monitor API");
        let _vsock = UnixListener::bind("v.sock").expect("monitor guest socket");
        // SAFETY: This reads the fixture process's parent identifier.
        let parent = unsafe { libc::getppid() };
        println!("published fixture: {} {parent}", std::process::id());
        std::io::stdout().flush().expect("announce monitor");
        wait_for_parent();
        return;
    }
    let _owner = (role == "helper").then(|| UnixListener::bind("n.sock").expect("identity socket"));
    let child_role = if role == "helper" {
        "namespace"
    } else {
        "monitor"
    };
    let mut child = published_recovery_child(test_role, child_role, Path::new("."), false);
    wait_for_parent();
    drop(child.stdin.take());
    assert!(child.wait().expect("collect the child fixture").success());
}

#[cfg(feature = "cli")]
#[test]
fn commit_published_identity_survives_a_lost_acknowledgement() {
    use foundation_sandbox::native::firecracker::testing::commit_published_identity;
    use std::os::unix::net::UnixStream;

    let directory = tempfile::tempdir().expect("guest state");
    let starting = directory.path().join("network-start.json");
    let identity = b"verified owner";
    std::fs::write(&starting, identity).expect("save startup identity");
    let (mut helper, operator) = UnixStream::pair().expect("launch channel");
    drop(operator);
    commit_published_identity(directory.path(), &mut helper).expect("commit after operator exit");
    assert!(!starting.exists());
    assert_eq!(
        std::fs::read(directory.path().join("network-owner.json")).expect("committed identity"),
        identity,
    );
}

#[cfg(feature = "cli")]
#[test]
fn published_bootstrap_rejects_a_partial_request_at_deadline() {
    use foundation_sandbox::native::host::NativeProcessSpawner;
    use std::io::Write as _;
    use std::os::fd::AsRawFd as _;
    use std::os::unix::net::UnixStream;

    let _serial = serial();
    crate::pool::pool();
    let root = tempfile::tempdir().expect("private startup directory");
    let (mut parent, child) = UnixStream::pair().expect("startup channel");
    let descriptor = child.as_raw_fd();
    let child = crate::pool::block_on(NativeProcessSpawner::new().spawn(ProcessSpec {
        program: PathBuf::from(env!("CARGO_BIN_EXE_ewe_sandbox")),
        args: vec!["fc_publish".into(), descriptor.to_string(), "250".into()],
        env: Vec::new(),
        cwd: root.path().to_owned(),
        stdout: root.path().join("output"),
        stderr: root.path().join("error"),
        kill_with_parent: false,
        extra_fds: vec![(descriptor, child.into())],
    }))
    .expect("start the publication role");
    parent
        .write_all(&16u32.to_ne_bytes())
        .expect("request size");
    parent.write_all(b"{").expect("partial request");
    let ctx = Ctx::host();
    let deadline = ctx.clock().now() + Duration::from_secs(5);
    let status = loop {
        if let Some(status) = child.try_wait().expect("check the publication role") {
            break status;
        }
        if ctx.clock().now() >= deadline {
            child
                .signal(libc::SIGKILL)
                .expect("stop the timed-out fixture");
            crate::pool::block_on(child.wait()).expect("reap the fixture");
            panic!("the partial request did not expire");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert_eq!(status.code, Some(70));
    let error = std::fs::read_to_string(root.path().join("error")).expect("startup diagnostic");
    assert!(
        error.contains("the published guest launch channel expired"),
        "{error}"
    );
    assert!(!root.path().join("n.sock").exists());
}
