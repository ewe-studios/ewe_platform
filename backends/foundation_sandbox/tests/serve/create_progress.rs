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
            let timer = ctx.timer();
            let clock = ctx.clock();
            for part in 0..8 {
                if part == 0 || !matches!(self.work, Work::Silent) {
                    progress
                        .send(CreateProgress::Artifact {
                            artifact: CreateArtifact::Kernel,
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
            Ok(spec().rootfs)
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
    let server_limits = limits.clone();
    let server_ctx = ctx.clone();
    let server =
        std::thread::spawn(move || serve_bound(server_ctx, control, &bound, None, &server_limits));
    let client = SandboxRpcClient::connect(ctx, ConnectAddr::Unix(socket.0.clone()), limits)
        .expect("connect");
    let mut request = spec().with_name("create-progress-proof".parse().expect("name"));
    request.rootfs = RootFs::HostDefault;
    let first_during_preparation = Arc::new(AtomicBool::new(false));
    let progress_seen = Arc::clone(&first_during_preparation);
    let result = crate::pool::block_on(client.create_with_progress(request).finish(move |event| {
        if matches!(event, CreateProgress::Artifact { done: 1, .. })
            && !finished.load(Ordering::SeqCst)
        {
            progress_seen.store(true, Ordering::SeqCst);
        }
    }));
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
