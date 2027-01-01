//! Create progress and deadlines over a native control socket.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use foundation_context::Ctx;
use foundation_http::ShutdownSignal;
use foundation_sandbox::shared::control::testing::{
    in_memory_connector, spec, ScriptedSlave, SimDriver,
};
use foundation_sandbox::shared::control::{
    ManagerConfig, MemoryRecordStore, SandboxManager, SandboxProvider, SandboxRpcClient,
};
use foundation_sandbox::shared::driver::{
    CreateArtifact, CreateArtifactStage, CreateProgress, HostReport, LaunchStream, SandboxDriver,
    StoredRecord, Substrate,
};
use foundation_sandbox::shared::error::{SandboxError, SandboxResult};
use foundation_sandbox::shared::ids::{DriverId, SandboxId};
use foundation_sandbox::shared::limits::SandboxLimits;
use foundation_sandbox::shared::listen::ListenAddress;
use foundation_sandbox::shared::spec::{RootFs, SandboxSpec};
use foundation_sandbox::shared::BoxFuture;
use futures::SinkExt;

use super::{bind_control, serve_bound, ConnectAddr, ServeConfig, SocketPath};

struct PreparationDriver {
    inner: SimDriver,
    work: Work,
    done: Arc<AtomicBool>,
}

#[derive(Clone, Copy)]
enum Work {
    Advancing,
    Repeated,
    Silent,
    Deadline,
}

impl PreparationDriver {
    async fn report_download(
        &self,
        ctx: Ctx,
        progress: &mut futures::channel::mpsc::Sender<CreateProgress>,
        artifact: CreateArtifact,
    ) {
        let timer = ctx.timer();
        let clock = ctx.clock();
        for part in 0..8 {
            if part == 0 || !matches!(self.work, Work::Silent) {
                progress
                    .send(CreateProgress::Artifact {
                        artifact,
                        stage: CreateArtifactStage::Downloading,
                        done: if matches!(self.work, Work::Repeated) {
                            1
                        } else {
                            part + 1
                        },
                        total: Some(8),
                    })
                    .await
                    .expect("send progress before cancellation");
            }
            timer
                .sleep_until(ctx.clone(), clock.now() + Duration::from_millis(85))
                .await;
        }
        self.done.store(true, Ordering::SeqCst);
    }
}

impl SandboxDriver for PreparationDriver {
    fn id(&self) -> DriverId {
        self.inner.id()
    }

    fn probe(&self, ctx: Ctx) -> BoxFuture<'static, HostReport> {
        self.inner.probe(ctx)
    }

    fn default_root_with_progress<'a>(
        &'a self,
        ctx: Ctx,
        progress: &'a mut futures::channel::mpsc::Sender<CreateProgress>,
    ) -> BoxFuture<'a, SandboxResult<RootFs>> {
        Box::pin(async move {
            self.report_download(ctx, progress, CreateArtifact::RootFileSystem)
                .await;
            Ok(spec().rootfs)
        })
    }

    #[cfg(feature = "workload-delivery")]
    fn check_kernel_with_progress<'a>(
        &'a self,
        ctx: Ctx,
        _: Option<foundation_sandbox::shared::spec::KernelSource>,
        progress: &'a mut futures::channel::mpsc::Sender<CreateProgress>,
    ) -> BoxFuture<'a, SandboxResult<()>> {
        Box::pin(async move {
            self.report_download(ctx, progress, CreateArtifact::Kernel)
                .await;
            Ok(())
        })
    }

    fn launch(
        &self,
        ctx: Ctx,
        id: SandboxId,
        spec: SandboxSpec,
        deadline: foundation_compact::Instant,
    ) -> LaunchStream {
        self.inner.launch(ctx, id, spec, deadline)
    }

    fn attach(
        &self,
        ctx: Ctx,
        record: &StoredRecord,
    ) -> BoxFuture<'_, SandboxResult<Option<Substrate>>> {
        self.inner.attach(ctx, record)
    }
}

#[test]
fn create_progress_resets_work_idle_but_duplicates_and_heartbeats_do_not() {
    let _serial = crate::control::support::serial();
    super::with_watchdog(|| {
        for work in [
            Work::Advancing,
            Work::Repeated,
            Work::Silent,
            Work::Deadline,
        ] {
            check_create(work);
        }
    });
}

fn create_limits(work: Work) -> SandboxLimits {
    let heartbeat = if matches!(work, Work::Silent) {
        Duration::from_secs(5)
    } else {
        Duration::from_millis(65)
    };
    let mut limits = SandboxLimits::default()
        .with_rpc_timeout(Duration::from_millis(300))
        .with_create_heartbeat_interval(heartbeat)
        .with_create_idle_timeout(Duration::from_millis(440))
        .with_create_silence_timeout(Duration::from_millis(350));
    if matches!(work, Work::Deadline) {
        limits = limits.with_create_timeout(Duration::from_millis(330));
    }
    limits
}

fn check_create(work: Work) {
    let ctx = super::ctx(1730);
    let slave = Arc::new(ScriptedSlave::new());
    let driver = SimDriver::new(DriverId::Firecracker);
    slave.with_shutdown_exit(driver.substrate());
    let finished = Arc::new(AtomicBool::new(false));
    let control: Arc<dyn SandboxProvider> = Arc::new(SandboxManager::new(
        ctx.clone(),
        vec![Arc::new(PreparationDriver {
            inner: driver,
            work,
            done: Arc::clone(&finished),
        })],
        in_memory_connector(slave),
        Arc::new(MemoryRecordStore::default()),
        ManagerConfig::default(),
    ));
    let socket = SocketPath::new("create-progress");
    let shutdown = Arc::new(ShutdownSignal::new());
    let bound = bind_control(
        &ListenAddress::Unix {
            path: socket.0.clone(),
        },
        Arc::clone(&shutdown),
        &ServeConfig::default(),
    )
    .expect("bind test socket");
    let limits = create_limits(work);
    let server_limits = limits.clone();
    let server_ctx = ctx.clone();
    let server = std::thread::spawn(move || {
        serve_bound(&server_ctx, control, &bound, None, &server_limits);
    });
    let client = SandboxRpcClient::connect(ctx, ConnectAddr::Unix(socket.0.clone()), limits)
        .expect("connect");
    let mut request = spec().with_name("create-progress-proof".parse().expect("name"));
    request.rootfs = RootFs::HostDefault;
    let first_during_preparation = Arc::new(AtomicBool::new(false));
    let kernel_progress_seen = Arc::new(AtomicBool::new(false));
    let root_seen = Arc::clone(&first_during_preparation);
    let kernel_seen = Arc::clone(&kernel_progress_seen);
    let result =
        crate::pool::block_on(client.create_with_progress(request).finish(
            move |event| match event {
                CreateProgress::Artifact {
                    artifact: CreateArtifact::RootFileSystem,
                    done: 1,
                    ..
                } if !finished.load(Ordering::SeqCst) => root_seen.store(true, Ordering::SeqCst),
                CreateProgress::Artifact {
                    artifact: CreateArtifact::Kernel,
                    done: 1,
                    ..
                } => kernel_seen.store(true, Ordering::SeqCst),
                _ => {}
            },
        ));
    if let Ok(sandbox) = &result {
        crate::pool::block_on(sandbox.stop()).expect("stop only this sandbox");
    }
    shutdown.turn_on();
    server.join().expect("join test server");
    assert!(
        first_during_preparation.load(Ordering::SeqCst),
        "observe first progress before work finishes"
    );
    match work {
        Work::Advancing => {
            result.expect("longer advancing create succeeds");
            if cfg!(feature = "workload-delivery") {
                assert!(
                    kernel_progress_seen.load(Ordering::SeqCst),
                    "observe the kernel download start after root preparation"
                );
            }
        }
        Work::Repeated | Work::Silent => {
            let error = result.err().expect("the create stalls");
            assert!(
                matches!(
                    error.current_context(),
                    SandboxError::CreateStalled { name, done: 1, silence, .. }
                        if name == "create-progress-proof" && *silence == matches!(work, Work::Silent)
                ),
                "{error:?}"
            );
        }
        Work::Deadline => {
            let error = result
                .err()
                .expect("fixed deadline expires despite advancing bytes");
            assert!(
                matches!(error.current_context(), SandboxError::Rpc { code, .. } if code == "deadline_exceeded"),
                "{error:?}"
            );
        }
    }
}

#[cfg(feature = "workload-delivery")]
mod cutover {
    use super::*;
    use foundation_sandbox::shared::control::{
        create::HostCreate, ExitReport, SandboxHandle, SandboxInfo,
    };
    use foundation_sandbox::shared::guest_deploy::WorkloadActivationEvent;
    use foundation_sandbox::shared::handles::CreateStream;
    use foundation_sandbox::shared::ids::SlaveName;
    use futures::{channel::oneshot, StreamExt as _};

    struct Probe {
        manager: SandboxManager,
        gate: std::sync::Mutex<Option<Gate>>,
    }

    struct Gate {
        after_write: bool,
        entered: oneshot::Sender<()>,
        release: oneshot::Receiver<()>,
        completed: oneshot::Sender<bool>,
    }

    pub(super) struct Check {
        gate: Gate,
        entered: oneshot::Receiver<()>,
        release: oneshot::Sender<()>,
        completed: oneshot::Receiver<bool>,
    }

    impl Check {
        fn new(after_write: bool) -> Self {
            let (entered, entry) = oneshot::channel();
            let (resume, release) = oneshot::channel();
            let (completed, completion) = oneshot::channel();
            Self {
                gate: Gate {
                    after_write,
                    entered,
                    release,
                    completed,
                },
                entered: entry,
                release: resume,
                completed: completion,
            }
        }

        pub(super) fn wrap(self, manager: SandboxManager) -> (Arc<dyn SandboxProvider>, Observer) {
            let Self {
                gate,
                entered,
                release,
                completed,
            } = self;
            let observer = Observer {
                after_write: gate.after_write,
                entered,
                release,
                completed,
            };
            (
                Arc::new(Probe {
                    manager,
                    gate: std::sync::Mutex::new(Some(gate)),
                }),
                observer,
            )
        }
    }

    pub(super) struct Observer {
        after_write: bool,
        entered: oneshot::Receiver<()>,
        release: oneshot::Sender<()>,
        completed: oneshot::Receiver<bool>,
    }

    impl SandboxProvider for Probe {
        fn probe(&self) -> BoxFuture<'_, SandboxResult<Vec<HostReport>>> {
            self.manager.probe()
        }

        fn create(&self, spec: SandboxSpec) -> BoxFuture<'_, SandboxResult<SandboxHandle>> {
            self.manager.create(spec)
        }

        fn create_with_progress(&self, spec: SandboxSpec) -> CreateStream {
            self.manager.create_with_progress(spec)
        }

        fn create_on_host_with_progress(
            &self,
            spec: SandboxSpec,
            progress: futures::channel::mpsc::Sender<CreateProgress>,
        ) -> BoxFuture<'_, SandboxResult<HostCreate>> {
            self.manager.create_on_host_with_progress(spec, progress)
        }

        fn commit_workload_name(
            &self,
            name: SlaveName,
            expected: Option<SandboxId>,
            candidate: SandboxId,
            durable: BoxFuture<'static, SandboxResult<()>>,
        ) -> BoxFuture<'static, SandboxResult<()>> {
            let gate = self.gate.lock().unwrap().take().unwrap();
            let Gate {
                after_write,
                entered,
                release,
                completed,
            } = gate;
            let commit = self.manager.commit_workload_name(
                name,
                expected,
                candidate,
                Box::pin(async move {
                    if after_write {
                        durable.await?;
                        entered.send(()).unwrap();
                        release.await.unwrap();
                        Ok(())
                    } else {
                        entered.send(()).unwrap();
                        release.await.unwrap();
                        durable.await
                    }
                }),
            );
            Box::pin(async move {
                let result = commit.await;
                completed.send(result.is_ok()).unwrap();
                result
            })
        }

        fn get(&self, id: SandboxId) -> BoxFuture<'_, SandboxResult<SandboxHandle>> {
            self.manager.get(id)
        }

        fn list(&self) -> BoxFuture<'_, SandboxResult<Vec<SandboxInfo>>> {
            self.manager.list()
        }

        fn stop(&self, id: SandboxId) -> BoxFuture<'_, SandboxResult<ExitReport>> {
            self.manager.stop(id)
        }

        fn kill(&self, id: SandboxId) -> BoxFuture<'_, SandboxResult<ExitReport>> {
            self.manager.kill(id)
        }
    }

    #[test]
    fn deadline_before_cutover_cannot_publish_later() {
        let _serial = crate::control::support::serial();
        super::super::with_watchdog(|| {
            check_workload_activation(Work::Advancing, None, Some(Check::new(false)));
        });
    }

    #[test]
    fn deadline_after_cutover_starts_reports_its_actual_result() {
        let _serial = crate::control::support::serial();
        super::super::with_watchdog(|| {
            check_workload_activation(Work::Advancing, None, Some(Check::new(true)));
        });
    }

    impl Observer {
        pub(super) async fn check(self, client: &SandboxRpcClient, ctx: &Ctx) {
            let receipt = client
                .workload_stage(crate::workload_receive::guest_upload(), None)
                .await
                .unwrap();
            let mut events = client.workload_activate(receipt, None).await.unwrap();
            self.entered
                .await
                .expect("reach the durable cutover gate before the deadline");
            if self.after_write {
                ctx.timer()
                    .sleep_until(ctx.clone(), ctx.clock().now() + Duration::from_secs(3))
                    .await;
                self.release.send(()).unwrap();
                assert!(self.completed.await.unwrap());
                loop {
                    if let WorkloadActivationEvent::Ready(result) =
                        events.next().await.unwrap().unwrap()
                    {
                        assert_eq!(client.list().await.unwrap()[0].id, result.id.as_str());
                        client.stop(result.id).await.unwrap();
                        break;
                    }
                }
            } else {
                let error = loop {
                    match events.next().await.unwrap() {
                        Ok(WorkloadActivationEvent::Progress(_)) => {}
                        Ok(WorkloadActivationEvent::Ready(_)) => {
                            panic!("the deadline must stop preparation")
                        }
                        Err(error) => break error,
                    }
                };
                assert!(
                    matches!(error.current_context(), SandboxError::Rpc { code, .. } if code == "deadline_exceeded")
                );
                self.release.send(()).unwrap();
                let committed = self.completed.await.unwrap();
                if committed {
                    for record in client.list().await.unwrap() {
                        client.stop(record.id.parse().unwrap()).await.unwrap();
                    }
                }
                assert!(
                    !committed,
                    "a timed out operation published when the write gate reopened"
                );
            }
        }
    }
}

#[cfg(feature = "workload-delivery")]
#[test]
fn workload_activation_enforces_idle_and_total_deadlines() {
    let _serial = crate::control::support::serial();
    super::with_watchdog(|| {
        for work in [Work::Advancing, Work::Repeated, Work::Deadline] {
            check_workload_activation(work, None, None);
        }
    });
}

#[cfg(feature = "workload-delivery")]
#[test]
fn workload_activation_outlives_a_disconnected_or_timed_out_caller() {
    let _serial = crate::control::support::serial();
    super::with_watchdog(|| {
        check_workload_activation(Work::Advancing, Some(false), None);
        check_workload_activation(Work::Advancing, Some(true), None);
    });
}

#[cfg(feature = "workload-delivery")]
fn check_workload_activation(
    work: Work,
    caller_times_out: Option<bool>,
    cutover: Option<cutover::Check>,
) {
    use foundation_sandbox::native::{
        host::native_host_file_system, serve::start_bound, workload_receive::NativeWorkloads,
    };
    use foundation_sandbox::shared::host::{HostConfig, SandboxHost};
    use foundation_sandbox::shared::limits::ArtifactLimits;

    let ctx = super::ctx(1753);
    let root = WorkloadTestDirectory(
        std::env::temp_dir().join(format!("ewe-activation-{}", SandboxId::generate(&ctx))),
    );
    std::fs::create_dir_all(&root.0).unwrap();
    let config = HostConfig {
        state_dir: root.0.join("state"),
        cache_dir: root.0.join("cache"),
        registry_dir: root.0.join("registry"),
        ..HostConfig::default()
    };
    ctx.store(SandboxHost::native(config));
    ctx.store(native_host_file_system().unwrap());
    crate::pool::block_on(crate::native_storage::bind_fixture(&ctx));
    ctx.store(NativeWorkloads::open(&root.0.join("cache"), ArtifactLimits::default()).unwrap());
    let driver = SimDriver::new(DriverId::Firecracker);
    let slave = Arc::new(ScriptedSlave::new());
    slave.with_shutdown_exit(driver.substrate());
    let finished = Arc::new(AtomicBool::new(false));
    let manager = SandboxManager::new(
        ctx.clone(),
        vec![Arc::new(PreparationDriver {
            inner: driver,
            work,
            done: Arc::clone(&finished),
        })],
        in_memory_connector(slave),
        Arc::new(MemoryRecordStore::default()),
        ManagerConfig::default(),
    );
    let (control, observer): (Arc<dyn SandboxProvider>, _) = match cutover {
        Some(check) => {
            let (control, observer) = check.wrap(manager);
            (control, Some(observer))
        }
        None => (Arc::new(manager), None),
    };
    let socket = SocketPath::new("activation-progress");
    let shutdown = Arc::new(ShutdownSignal::new());
    let bound = bind_control(
        &ListenAddress::Unix {
            path: socket.0.clone(),
        },
        Arc::clone(&shutdown),
        &ServeConfig::default(),
    )
    .unwrap();
    let limits = super::client_limits()
        .with_create_heartbeat_interval(Duration::from_millis(65))
        .with_create_idle_timeout(Duration::from_millis(440));
    let client = SandboxRpcClient::connect(
        ctx.clone(),
        ConnectAddr::Unix(socket.0.clone()),
        limits.clone(),
    )
    .unwrap();
    // Keep the host budget separate from the original 330 ms caller deadline.
    let host_limits = if matches!(work, Work::Deadline) {
        limits.with_create_timeout(Duration::from_millis(250))
    } else {
        limits.with_create_timeout(Duration::from_secs(3))
    };
    let done = start_bound(ctx.clone(), control, bound, None, host_limits).unwrap();
    crate::pool::block_on(async move {
        if let Some(observer) = observer {
            observer.check(&client, &ctx).await;
        } else if let Some(times_out) = caller_times_out {
            check_activation_reconnect(client, ctx, &socket, &finished, times_out).await;
        } else {
            check_activation_events(&client, work, &finished).await;
            assert!(client.list().await.unwrap().is_empty());
        }
        shutdown.turn_on();
        done.await.unwrap();
    });
}

#[cfg(feature = "workload-delivery")]
async fn check_activation_reconnect(
    client: SandboxRpcClient,
    ctx: Ctx,
    socket: &SocketPath,
    finished: &AtomicBool,
    times_out: bool,
) {
    use foundation_sandbox::shared::guest_deploy::{WorkloadActivationEvent, WorkloadUpload};
    use futures::{stream, StreamExt as _};

    let mut upload = crate::workload_receive::guest_upload();
    let Some(WorkloadUpload::Begin(begin)) = upload.next().await else {
        panic!("workload fixture must send a header first");
    };
    let name = begin.requirements.name.clone();
    let digest = begin.sha256.clone();
    let upload = stream::once(async move { WorkloadUpload::Begin(begin) }).chain(upload);
    let receipt = client.workload_stage(Box::pin(upload), None).await.unwrap();
    let deadline = times_out.then(|| Duration::from_millis(260));
    let mut events = client
        .workload_activate(receipt.clone(), deadline)
        .await
        .unwrap();
    loop {
        match events.next().await.unwrap().unwrap() {
            WorkloadActivationEvent::Progress(CreateProgress::Artifact { .. }) => break,
            WorkloadActivationEvent::Progress(_) => {}
            WorkloadActivationEvent::Ready(_) => panic!("activation finished before its progress"),
        }
    }
    if times_out {
        loop {
            match events
                .next()
                .await
                .expect("the caller deadline ends the response")
            {
                Ok(WorkloadActivationEvent::Progress(_)) => {}
                Ok(WorkloadActivationEvent::Ready(_)) => {
                    panic!("caller deadline must arrive first")
                }
                Err(error) => {
                    assert!(
                        matches!(error.current_context(), SandboxError::Rpc { code, .. }
                        if code == "deadline_exceeded"),
                        "{error:?}"
                    );
                    break;
                }
            }
        }
    }
    assert!(
        !finished.load(Ordering::SeqCst),
        "host work is still pending"
    );
    drop(events);
    drop(client);

    let reopened = SandboxRpcClient::connect(
        ctx.clone(),
        ConnectAddr::Unix(socket.0.clone()),
        super::client_limits(),
    )
    .unwrap();
    let until = ctx.clock().now() + Duration::from_secs(3);
    let id = loop {
        let records = reopened.list().await.unwrap();
        if let [record] = records.as_slice() {
            if record.state == foundation_sandbox::shared::control::SandboxState::Ready
                && record.name().unwrap().as_ref() == Some(&name)
            {
                assert_eq!(record.labels.get("ewe.workload.sha256"), Some(&digest));
                break record.id.parse().unwrap();
            }
        }
        assert!(
            ctx.clock().now() < until,
            "accepted activation must publish one workload"
        );
        ctx.timer()
            .sleep_until(ctx.clone(), ctx.clock().now() + Duration::from_millis(20))
            .await;
    };
    assert!(finished.load(Ordering::SeqCst));
    let rejection = match reopened.workload_activate(receipt, None).await {
        Ok(mut events) => events
            .next()
            .await
            .expect("the stream reports the receipt rejection")
            .expect_err("replaying the receipt must not activate again"),
        Err(error) => error,
    };
    assert!(matches!(
        rejection.current_context(),
        SandboxError::Unauthorized
    ));
    reopened.stop(id).await.unwrap();
    assert!(reopened.list().await.unwrap().is_empty());
}

#[cfg(feature = "workload-delivery")]
async fn check_activation_events(client: &SandboxRpcClient, work: Work, finished: &AtomicBool) {
    use foundation_sandbox::shared::guest_deploy::WorkloadActivationEvent;
    use futures::StreamExt as _;

    let receipt = client
        .workload_stage(crate::workload_receive::guest_upload(), None)
        .await
        .unwrap();
    let timeout = matches!(work, Work::Deadline).then(|| Duration::from_millis(330));
    let mut progress = client.workload_activate(receipt, timeout).await.unwrap();
    let mut heartbeat = false;
    let result = loop {
        match progress.next().await.expect("one terminal event") {
            Ok(WorkloadActivationEvent::Progress(CreateProgress::Heartbeat { .. })) => {
                heartbeat = true;
            }
            Ok(WorkloadActivationEvent::Progress(_)) => {}
            Ok(WorkloadActivationEvent::Ready(result)) => break Ok(result),
            Err(error) => break Err(error),
        }
    };
    drop(progress);
    assert!(heartbeat, "report heartbeats during slow activation");
    match work {
        Work::Advancing => {
            let result = result.expect("work longer than an idle budget succeeds");
            client.stop(result.id).await.unwrap();
        }
        Work::Repeated | Work::Deadline => {
            let error = result.expect_err("heartbeat does not extend the deadline");
            assert!(
                matches!(
                    error.current_context(),
                    SandboxError::CreateStalled {
                        done: 1,
                        silence: false,
                        ..
                    }
                ) || matches!(error.current_context(), SandboxError::Rpc { code, .. }
                    if code == "deadline_exceeded"),
                "{error:?}"
            );
            assert!(
                !finished.load(Ordering::SeqCst),
                "cancel the artifact operation"
            );
        }
        Work::Silent => unreachable!(),
    }
}

#[cfg(feature = "workload-delivery")]
struct WorkloadTestDirectory(std::path::PathBuf);

#[cfg(feature = "workload-delivery")]
impl Drop for WorkloadTestDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(feature = "workload-delivery")]
mod receipt_replay {
    // See ../../docs/guides/hosts/how-to-deploy-a-remote-workload.md#check-an-activation-after-the-client-stops-waiting.
    use super::*;
    use foundation_sandbox::native::{
        host::native_host_file_system, serve::start_bound, workload_receive::NativeWorkloads,
    };
    use foundation_sandbox::shared::guest_deploy::{WorkloadActivationEvent, WorkloadReceipt};
    use foundation_sandbox::shared::host::{HostConfig, SandboxHost};
    use foundation_sandbox::shared::limits::ArtifactLimits;
    use foundation_sandbox::shared::spec::KernelSource;
    use futures::{channel::oneshot, StreamExt as _};
    use std::sync::{atomic::AtomicUsize, Mutex};

    struct ActivationGate {
        entered: oneshot::Sender<()>,
        release: oneshot::Receiver<SandboxResult<()>>,
    }

    struct ReceiptDriver {
        inner: SimDriver,
        attempts: Arc<AtomicUsize>,
        gate: Mutex<Option<ActivationGate>>,
    }

    impl SandboxDriver for ReceiptDriver {
        fn id(&self) -> DriverId {
            self.inner.id()
        }

        fn probe(&self, ctx: Ctx) -> BoxFuture<'static, HostReport> {
            self.inner.probe(ctx)
        }

        fn check_kernel_with_progress<'a>(
            &'a self,
            _: Ctx,
            _: Option<KernelSource>,
            _: &'a mut futures::channel::mpsc::Sender<CreateProgress>,
        ) -> BoxFuture<'a, SandboxResult<()>> {
            Box::pin(async move {
                self.attempts.fetch_add(1, Ordering::SeqCst);
                let gate = self
                    .gate
                    .lock()
                    .unwrap()
                    .take()
                    .expect("only one activation");
                gate.entered.send(()).unwrap();
                gate.release.await.unwrap()
            })
        }

        fn launch(
            &self,
            ctx: Ctx,
            id: SandboxId,
            spec: SandboxSpec,
            deadline: foundation_compact::Instant,
        ) -> LaunchStream {
            self.inner.launch(ctx, id, spec, deadline)
        }

        fn attach(
            &self,
            ctx: Ctx,
            record: &StoredRecord,
        ) -> BoxFuture<'_, SandboxResult<Option<Substrate>>> {
            self.inner.attach(ctx, record)
        }
    }

    #[test]
    fn in_flight_receipt_replay_cannot_begin_another_activation() {
        let _serial = crate::control::support::serial();
        super::super::with_watchdog(|| check_receipt_replay(false));
    }

    #[test]
    fn failed_activation_receipt_cannot_begin_another_activation() {
        let _serial = crate::control::support::serial();
        super::super::with_watchdog(|| check_receipt_replay(true));
    }

    fn check_receipt_replay(fail: bool) {
        let ctx = super::super::ctx(1754);
        let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        let config = HostConfig {
            state_dir: root.path().join("state"),
            cache_dir: root.path().join("cache"),
            registry_dir: root.path().join("registry"),
            ..HostConfig::default()
        };
        ctx.store(SandboxHost::native(config));
        ctx.store(native_host_file_system().unwrap());
        crate::pool::block_on(crate::native_storage::bind_fixture(&ctx));
        ctx.store(
            NativeWorkloads::open(&root.path().join("cache"), ArtifactLimits::default()).unwrap(),
        );

        let driver = SimDriver::new(DriverId::Firecracker);
        let slave = Arc::new(ScriptedSlave::new());
        slave.with_shutdown_exit(driver.substrate());
        let attempts = Arc::new(AtomicUsize::new(0));
        let (entered, entry) = oneshot::channel();
        let (resume, release) = oneshot::channel();
        let manager = SandboxManager::new(
            ctx.clone(),
            vec![Arc::new(ReceiptDriver {
                inner: driver,
                attempts: Arc::clone(&attempts),
                gate: Mutex::new(Some(ActivationGate { entered, release })),
            })],
            in_memory_connector(slave),
            Arc::new(MemoryRecordStore::default()),
            ManagerConfig::default(),
        );
        let socket = SocketPath::new("activation-replay");
        let shutdown = Arc::new(ShutdownSignal::new());
        let bound = bind_control(
            &ListenAddress::Unix {
                path: socket.0.clone(),
            },
            Arc::clone(&shutdown),
            &ServeConfig::default(),
        )
        .unwrap();
        let limits = super::super::client_limits();
        let done =
            start_bound(ctx.clone(), Arc::new(manager), bound, None, limits.clone()).unwrap();
        let client = SandboxRpcClient::connect(
            ctx.clone(),
            ConnectAddr::Unix(socket.0.clone()),
            limits.clone(),
        )
        .unwrap();
        let replay_client =
            SandboxRpcClient::connect(ctx, ConnectAddr::Unix(socket.0.clone()), limits).unwrap();
        crate::pool::block_on(async move {
            verify_receipt_replay(&client, &replay_client, entry, resume, &attempts, fail).await;
            shutdown.turn_on();
            done.await.unwrap();
        });
    }

    async fn verify_receipt_replay(
        client: &SandboxRpcClient,
        replay_client: &SandboxRpcClient,
        entry: oneshot::Receiver<()>,
        resume: oneshot::Sender<SandboxResult<()>>,
        attempts: &AtomicUsize,
        fail: bool,
    ) {
        let receipt = client
            .workload_stage(crate::workload_receive::guest_upload(), None)
            .await
            .unwrap();
        let mut original = client
            .workload_activate(receipt.clone(), None)
            .await
            .unwrap();
        entry
            .await
            .expect("first activation reaches kernel preparation");
        assert_eq!(attempts.load(Ordering::SeqCst), 1);

        if fail {
            resume
                .send(Err(SandboxError::UnsupportedRootFs.into()))
                .unwrap();
            loop {
                match original
                    .next()
                    .await
                    .expect("first activation reports its failure")
                {
                    Ok(WorkloadActivationEvent::Progress(_)) => {}
                    Ok(WorkloadActivationEvent::Ready(_)) => {
                        panic!("the injected failure must end activation")
                    }
                    Err(error) => {
                        assert!(matches!(
                            error.current_context(),
                            SandboxError::UnsupportedRootFs
                        ));
                        break;
                    }
                }
            }
            assert_rejected(replay_client, receipt).await;
        } else {
            assert_rejected(replay_client, receipt).await;
            assert_eq!(
                attempts.load(Ordering::SeqCst),
                1,
                "duplicate cannot reach the gate"
            );
            resume.send(Ok(())).unwrap();
            let selected = loop {
                match original
                    .next()
                    .await
                    .expect("first activation completes")
                    .unwrap()
                {
                    WorkloadActivationEvent::Progress(_) => {}
                    WorkloadActivationEvent::Ready(result) => break result.id,
                }
            };
            let records = replay_client.list().await.unwrap();
            assert_eq!(records.len(), 1);
            assert_eq!(records[0].id, selected.as_str());
            replay_client.stop(selected).await.unwrap();
        }

        assert_eq!(attempts.load(Ordering::SeqCst), 1);
        assert!(replay_client.list().await.unwrap().is_empty());
    }

    async fn assert_rejected(client: &SandboxRpcClient, receipt: WorkloadReceipt) {
        let rejected = match client.workload_activate(receipt, None).await {
            Ok(mut events) => match events.next().await {
                Some(Err(error)) => error,
                _ => panic!("the repeated receipt must fail before any progress"),
            },
            Err(error) => error,
        };
        assert!(matches!(
            rejected.current_context(),
            SandboxError::Unauthorized
        ));
    }

    mod restart {
        use super::*;
        use foundation_sandbox::host_client::HostIdentity;
        use foundation_sandbox::native::storage::NativeDeploymentStore;
        use std::io::{BufRead as _, BufReader, Write as _};
        use std::path::Path;
        use std::process::{Child, ChildStdout, Command, Stdio};

        const ROOT: &str = "EWE_TEST_ACTIVATION_RESTART_ROOT";
        const SOCKET: &str = "EWE_TEST_ACTIVATION_RESTART_SOCKET";
        const READY: &str = "ewe-activation-listener-ready ";

        struct HostProcess {
            child: Child,
            output: BufReader<ChildStdout>,
        }

        impl HostProcess {
            fn start(root: &Path, socket: &SocketPath) -> (Self, HostIdentity) {
                let mut child = Command::new(std::env::current_exe().expect("the test executable"))
                    .args([
                        "--exact",
                        "serve::create_progress::receipt_replay::restart::workload_restart_child",
                        "--ignored",
                        "--nocapture",
                        "--test-threads=1",
                    ])
                    .env(ROOT, root)
                    .env(SOCKET, &socket.0)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .spawn()
                    .expect("start the host process");
                let output = BufReader::new(child.stdout.take().unwrap());
                let mut host = Self { child, output };
                let identity = loop {
                    let mut line = String::new();
                    assert_ne!(
                        host.output.read_line(&mut line).unwrap(),
                        0,
                        "host readiness"
                    );
                    if let Some((_, identity)) = line.split_once(READY) {
                        break identity.trim().parse().expect("verified host identity");
                    }
                };
                (host, identity)
            }

            fn shutdown(mut self) {
                drop(self.child.stdin.take());
                assert!(self.child.wait().expect("reap the host").success());
            }
        }

        impl Drop for HostProcess {
            fn drop(&mut self) {
                drop(self.child.stdin.take());
                if matches!(self.child.try_wait(), Ok(None)) {
                    let _ = self.child.kill();
                    let _ = self.child.wait();
                }
            }
        }

        #[test]
        fn completed_receipt_is_denied_after_restart_before_the_next_upload() {
            let _serial = crate::control::support::serial();
            crate::serve::with_watchdog(|| {
                let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
                let socket = SocketPath::new("activation-restart");
                let ctx = crate::serve::ctx(1755);
                let connect = || {
                    SandboxRpcClient::connect(
                        ctx.clone(),
                        ConnectAddr::Unix(socket.0.clone()),
                        crate::serve::client_limits(),
                    )
                    .unwrap()
                };

                let (first, identity) = HostProcess::start(root.path(), &socket);
                let first_pid = first.child.id();
                let spent = crate::pool::block_on(activate_and_stop(connect()));
                first.shutdown();

                let (second, reopened_identity) = HostProcess::start(root.path(), &socket);
                assert_ne!(second.child.id(), first_pid);
                assert_eq!(reopened_identity, identity);
                crate::pool::block_on(async {
                    let reopened = connect();
                    assert!(reopened.list().await.unwrap().is_empty());
                    assert_rejected(&reopened, spent.clone()).await;
                    assert!(reopened.list().await.unwrap().is_empty());

                    // A fresh receipt proves the restarted listener still accepts deployments.
                    let fresh = activate_and_stop(reopened).await;
                    assert_ne!(
                        fresh.id, spent.id,
                        "ordinary host restart reused an issued receipt (#2578)"
                    );
                });
                second.shutdown();
            });
        }

        async fn activate_and_stop(client: SandboxRpcClient) -> WorkloadReceipt {
            let receipt = client
                .workload_stage(crate::workload_receive::guest_upload(), None)
                .await
                .unwrap();
            let mut events = client
                .workload_activate(receipt.clone(), None)
                .await
                .unwrap();
            let selected = loop {
                match events
                    .next()
                    .await
                    .expect("activation reports its result")
                    .unwrap()
                {
                    WorkloadActivationEvent::Progress(_) => {}
                    WorkloadActivationEvent::Ready(result) => break result.id,
                }
            };
            let records = client.list().await.unwrap();
            assert_eq!(records.len(), 1);
            assert_eq!(records[0].id, selected.as_str());
            client.stop(selected).await.unwrap();
            assert!(client.list().await.unwrap().is_empty());
            receipt
        }

        #[test]
        #[ignore = "run by the workload restart test"]
        fn workload_restart_child() {
            let Some(root) = std::env::var_os(ROOT).map(std::path::PathBuf::from) else {
                return;
            };
            let socket = std::env::var_os(SOCKET).expect("the parent supplies a socket");
            let ctx = crate::serve::ctx(1756);
            ctx.store(SandboxHost::native(HostConfig {
                state_dir: root.join("state"),
                cache_dir: root.join("cache"),
                registry_dir: root.join("registry"),
                ..HostConfig::default()
            }));
            ctx.store(native_host_file_system().unwrap());
            crate::pool::block_on(crate::native_storage::bind_fixture(&ctx));
            let pair = NativeDeploymentStore::from_ctx(&ctx).unwrap();
            ctx.store(
                NativeWorkloads::open(pair.cache_files().root(), ArtifactLimits::default())
                    .unwrap(),
            );

            let driver = SimDriver::new(DriverId::Firecracker);
            let slave = Arc::new(ScriptedSlave::new());
            slave.with_shutdown_exit(driver.substrate());
            let manager = SandboxManager::new(
                ctx.clone(),
                vec![Arc::new(driver)],
                in_memory_connector(slave),
                Arc::new(MemoryRecordStore::default()),
                ManagerConfig::default(),
            );
            let shutdown = Arc::new(ShutdownSignal::new());
            let bound = bind_control(
                &ListenAddress::Unix {
                    path: socket.into(),
                },
                Arc::clone(&shutdown),
                &ServeConfig::default(),
            )
            .unwrap();
            let done = start_bound(
                ctx,
                Arc::new(manager),
                bound,
                None,
                crate::serve::client_limits(),
            )
            .expect("serve control");
            println!("{READY}{}", pair.managed_identity());
            std::io::stdout().flush().unwrap();
            // The parent closes this pipe to stop the child, including if the parent exits early.
            std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink()).unwrap();
            shutdown.turn_on();
            crate::pool::block_on(done).unwrap();
        }
    }
}
