//! Admit complete image builds and retain their results for the owner.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use foundation_context::Ctx;
use foundation_core::valtron::{from_future, send};
use foundation_nativeapis::native::vfs::{native_fs::NativeStagingDirectory, NativeFs};
use futures::channel::oneshot;
use futures::future::{select, Either, FutureExt, Shared};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use crate::native::artifacts::tarball;
use crate::native::images::import::ImageImporter;
use crate::native::images::ImageStore;
use crate::native::storage::NativeDeploymentStore;
use crate::native::workload_receive::{stage_image_context, DecodedUpload, WorkloadCaller};
use crate::project_deploy::RegistryFiles;
use crate::shared::control::{wait_until, SandboxProvider};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::guest_deploy::{WorkloadBegin, WorkloadKind};
use crate::shared::host::SandboxHost;
use crate::shared::ids::SandboxId;
use crate::shared::limits::SandboxLimits;
use crate::shared::rpc::image_build::{ImageBuildBegin, ImageBuildEvent, ImageBuildOperation};
use crate::shared::sandboxfile::Sandboxfile;
use crate::shared::spec::GuestArch;

use super::executor::{BuildEvent, BuildStream, ImageBuilder};
use super::BuildOptions;

const RECORDS: &str = "/image-build-operations";

/// Limits for the sandbox control service's accepted builds.
#[derive(Clone, Debug)]
pub struct ImageBuildServiceLimits {
    /// Maximum time for an accepted build. The default matches one local build step.
    pub execution: Duration,
    /// Time to keep a completed result. The default matches background commands.
    pub retention: Duration,
    /// Maximum builds that the service executes at once.
    pub concurrent: usize,
}

/// Docker access supplied by the host entry point.
pub struct ImageBuildDocker(pub Arc<dyn crate::native::docker::api::DockerApi>);

impl ImageBuildServiceLimits {
    /// Set the accepted execution budget.
    #[must_use]
    pub fn with_execution(mut self, value: Duration) -> Self {
        self.execution = value;
        self
    }
    /// Set the result retention period.
    #[must_use]
    pub fn with_retention(mut self, value: Duration) -> Self {
        self.retention = value;
        self
    }
    /// Set the maximum number of concurrent builds.
    #[must_use]
    pub fn with_concurrent(mut self, value: usize) -> Self {
        self.concurrent = value;
        self
    }
}

impl Default for ImageBuildServiceLimits {
    fn default() -> Self {
        let rpc = SandboxLimits::default();
        Self {
            execution: BuildOptions::default().limits.step_timeout,
            retention: rpc.background_result_retention,
            concurrent: rpc.max_workload_receipts,
        }
    }
}

pub(crate) type Completion = Shared<oneshot::Receiver<ImageBuildEvent>>;

struct Running {
    cancel: Option<oneshot::Sender<()>>,
    done: Completion,
}

#[derive(Serialize, Deserialize)]
struct Record {
    owner: WorkloadCaller,
    fingerprint: String,
    result: ImageBuildEvent,
    completed_at_ms: Option<u64>,
}

#[derive(Default)]
pub(crate) struct AcceptedImageBuilds {
    active: Mutex<BTreeMap<String, Running>>,
}

struct PreparedBuild {
    recipe: Sandboxfile,
    directory: PathBuf,
    _stage: NativeStagingDirectory,
}

fn invalid(reason: &str) -> SandboxError {
    SandboxError::InvalidSpec {
        field: "image build".into(),
        reason: reason.into(),
    }
}

fn io(op: &str, error: impl std::fmt::Display) -> SandboxError {
    SandboxError::Io {
        op: op.into(),
        message: error.to_string(),
    }
}

fn record_name(id: &str) -> SandboxResult<String> {
    if !ImageBuildOperation::valid_receipt(id) {
        return Err(invalid(
            "use 32 lowercase hexadecimal characters for the operation identifier",
        )
        .into());
    }
    Ok(format!("{id}.toml"))
}

fn wall_millis(ctx: &Ctx) -> u64 {
    let elapsed = ctx
        .clock()
        .wall_now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
}

fn service_limits(ctx: &Ctx) -> Arc<ImageBuildServiceLimits> {
    ctx.get::<ImageBuildServiceLimits>().unwrap_or_default()
}

fn registry(ctx: &Ctx) -> SandboxResult<RegistryFiles<NativeFs>> {
    let pair = NativeDeploymentStore::from_ctx(ctx)?;
    Ok(RegistryFiles::new(ctx, pair.state_files().clone()))
}

async fn read(records: &RegistryFiles<NativeFs>, name: &str) -> SandboxResult<Option<Record>> {
    records
        .read_private_file(format!("{RECORDS}/{name}"))
        .await
        .map_err(|error| io("read image build operation", error).into())
}

async fn write(
    records: &RegistryFiles<NativeFs>,
    name: &str,
    record: &Record,
) -> SandboxResult<()> {
    records
        .write_private_file(RECORDS, name, record)
        .await
        .map_err(|error| io("save image build operation", error).into())
}

fn authorize(record: &Record, owner: &WorkloadCaller) -> SandboxResult<()> {
    if &record.owner != owner {
        return Err(SandboxError::Unauthorized.into());
    }
    Ok(())
}

fn match_input(record: &Record, owner: &WorkloadCaller, fingerprint: &str) -> SandboxResult<()> {
    authorize(record, owner)?;
    if record.fingerprint != fingerprint {
        return Err(invalid("the operation identifier already has different input").into());
    }
    Ok(())
}

pub(crate) fn input_fingerprint(begin: &WorkloadBegin) -> SandboxResult<String> {
    let identity =
        serde_json::to_vec(begin).map_err(|error| io("identify image build input", error))?;
    Ok(format!("{:x}", Sha256::digest(identity)))
}

fn authorize_status(
    record: &Record,
    owner: &WorkloadCaller,
    expected: Option<&str>,
) -> SandboxResult<()> {
    match expected {
        Some(fingerprint) => match_input(record, owner, fingerprint),
        None => authorize(record, owner),
    }
}

async fn prepare(
    ctx: &Ctx,
    begin: &WorkloadBegin,
    body: DecodedUpload<'_>,
    rpc: &SandboxLimits,
) -> SandboxResult<PreparedBuild> {
    if begin.requirements.kind
        != (WorkloadKind::Program {
            arch: GuestArch::host(),
        })
    {
        return Err(invalid("send a program archive for the host architecture").into());
    }
    let pair = NativeDeploymentStore::from_ctx(ctx)?;
    let cache = Arc::new(pair.cache_files().clone());
    let host = SandboxHost::from_ctx(ctx)?;
    let build = BuildOptions::default().limits;
    let mut artifacts = host.config.artifact_limits.clone();
    artifacts.max_unpacked_bytes = artifacts.max_unpacked_bytes.min(build.max_context_bytes);
    artifacts.max_entries = artifacts.max_entries.min(build.max_context_entries);
    let verified =
        stage_image_context(ctx, Arc::clone(&cache), begin, body, rpc, &artifacts).await?;
    let archive = PathBuf::from(verified.archive().trim_start_matches('/'));
    let name = PathBuf::from(format!("image-build-{}", SandboxId::generate(ctx)));
    let stage = cache
        .create_staging_directory_async(name.clone(), 0o700)
        .await
        .map_err(|error| io("create image build context", error))?;
    let scoped = cache.with_staging_lifetime(&stage);
    let context = name.join("context");
    tarball::unpack(&scoped, &archive, &context, &artifacts).await?;
    let recipe = scoped
        .read_file_prefix_async(
            context.join("Sandboxfile"),
            build.max_file_bytes.saturating_add(1),
        )
        .await
        .map_err(|error| io("read image build recipe", error))?;
    if recipe.len() as u64 > build.max_file_bytes {
        return Err(invalid("the Sandboxfile exceeds the build limit").into());
    }
    let recipe =
        std::str::from_utf8(&recipe).map_err(|_| invalid("the Sandboxfile must be UTF-8"))?;
    Ok(PreparedBuild {
        recipe: Sandboxfile::parse_with_limits(recipe, &build)?,
        directory: cache.root().join(context),
        _stage: stage,
    })
}

impl AcceptedImageBuilds {
    pub(crate) async fn accept(
        self: &Arc<Self>,
        ctx: Ctx,
        control: Arc<dyn SandboxProvider>,
        owner: WorkloadCaller,
        request: ImageBuildBegin,
        body: DecodedUpload<'_>,
        rpc: &SandboxLimits,
    ) -> SandboxResult<ImageBuildOperation> {
        let ImageBuildBegin {
            operation,
            context: begin,
        } = request;
        let name = record_name(&operation.id)?;
        let fingerprint = input_fingerprint(&begin)?;
        let records = registry(&ctx)?;
        if let Some(existing) = read(&records, &name).await? {
            match_input(&existing, &owner, &fingerprint)?;
        }
        let input = prepare(&ctx, &begin, body, rpc).await?;
        let host = SandboxHost::from_ctx(&ctx)?;
        let store = ImageStore::open(ctx.clone()).await?;
        let docker = ctx.get::<ImageBuildDocker>().map(|api| Arc::clone(&api.0));
        let importer = ImageImporter::new(
            ctx.clone(),
            host.clone(),
            store.clone(),
            Arc::clone(&control),
            docker,
        );
        let builder = ImageBuilder::new(ctx.clone(), host, store, importer, control);
        let record = Record {
            owner,
            fingerprint,
            result: ImageBuildEvent::Running,
            completed_at_ms: None,
        };
        let operations = Arc::clone(self);
        let (accepted, reply) = oneshot::channel();
        send(from_future(async move {
            let started = operations.admit(&ctx, &records, &name, &record).await;
            let cancelled = match started {
                Ok(value) => {
                    let _ = accepted.send(Ok(()));
                    value
                }
                Err(error) => {
                    let _ = accepted.send(Err(error));
                    return;
                }
            };
            let Some((cancelled, finished)) = cancelled else {
                return;
            };
            let result = run(
                &ctx,
                builder,
                input,
                cancelled,
                service_limits(&ctx).execution,
            )
            .await;
            let mut record = Record {
                completed_at_ms: Some(wall_millis(&ctx)),
                result,
                ..record
            };
            if let Err(error) = write(&records, &name, &record).await {
                tracing::error!(%error, "could not save image build result");
                record.result = ImageBuildEvent::Failed {
                    message: "image build result storage failed".into(),
                };
            }
            let _ = finished.send(record.result);
            operations.remove(&name);
        }))
        .map_err(|error| io("schedule image build", error))?;
        reply
            .await
            .map_err(|error| io("observe image build admission", error))??;
        Ok(operation)
    }

    async fn admit(
        &self,
        ctx: &Ctx,
        records: &RegistryFiles<NativeFs>,
        name: &str,
        record: &Record,
    ) -> SandboxResult<Option<(oneshot::Receiver<()>, oneshot::Sender<ImageBuildEvent>)>> {
        let _guard = records
            .lock(RECORDS, "admission.lock")
            .await
            .map_err(|error| io("lock image build admission", error))?;
        if let Some(existing) = read(records, name).await? {
            match_input(&existing, &record.owner, &record.fingerprint)?;
            return Ok(None);
        }
        let (cancel, cancelled) = oneshot::channel();
        let (finished, done) = oneshot::channel();
        {
            let mut active = self
                .active
                .lock()
                .map_err(|error| io("reserve image build", error))?;
            if active.len() >= service_limits(ctx).concurrent {
                return Err(invalid("the service has no free image build slot").into());
            }
            active.insert(
                name.into(),
                Running {
                    cancel: Some(cancel),
                    done: done.shared(),
                },
            );
        }
        if let Err(error) = write(records, name, record).await {
            self.remove(name);
            return Err(error);
        }
        Ok(Some((cancelled, finished)))
    }

    fn remove(&self, name: &str) {
        if let Ok(mut active) = self.active.lock() {
            active.remove(name);
        }
    }

    pub(crate) async fn status(
        &self,
        ctx: &Ctx,
        owner: &WorkloadCaller,
        operation: &ImageBuildOperation,
        expected: Option<&str>,
        cancel: bool,
    ) -> SandboxResult<(ImageBuildEvent, Option<Completion>)> {
        let name = record_name(&operation.id)?;
        let records = registry(ctx)?;
        let record = read(&records, &name)
            .await?
            .ok_or_else(|| SandboxError::NotFound {
                what: "image build operation".into(),
            })?;
        authorize_status(&record, owner, expected)?;
        if let Some(result) = completed(ctx, &record) {
            if result == ImageBuildEvent::Expired && record.result != ImageBuildEvent::Expired {
                let expired = Record {
                    result: ImageBuildEvent::Expired,
                    ..record
                };
                write(&records, &name, &expired).await?;
            }
            return Ok((result, None));
        }
        {
            let mut active = self
                .active
                .lock()
                .map_err(|error| io("observe image build", error))?;
            if let Some(running) = active.get_mut(&name) {
                if cancel {
                    if let Some(cancel) = running.cancel.take() {
                        let _ = cancel.send(());
                    }
                }
                return Ok((ImageBuildEvent::Running, Some(running.done.clone())));
            }
        }
        // Completion can race the first read of the operation.
        let record = read(&records, &name)
            .await?
            .ok_or_else(|| invalid("missing accepted build"))?;
        authorize_status(&record, owner, expected)?;
        let result = completed(ctx, &record).unwrap_or_else(|| ImageBuildEvent::Failed {
            message: "the host interrupted the accepted build".into(),
        });
        Ok((result, None))
    }
}

fn completed(ctx: &Ctx, record: &Record) -> Option<ImageBuildEvent> {
    record.completed_at_ms.map(|at| {
        if u128::from(wall_millis(ctx).saturating_sub(at))
            >= service_limits(ctx).retention.as_millis()
        {
            ImageBuildEvent::Expired
        } else {
            record.result.clone()
        }
    })
}

async fn next_result(stream: &mut BuildStream) -> SandboxResult<crate::shared::spec::ImageRef> {
    while let Some(event) = stream.next().await {
        if let BuildEvent::Done(result) = event {
            return *result;
        }
    }
    Err(SandboxError::StreamLost.into())
}

fn failed(error: &foundation_errstacks::ErrorTrace<SandboxError>) -> ImageBuildEvent {
    ImageBuildEvent::Failed {
        message: error.current_context().variant_name().into(),
    }
}

async fn shutdown(ctx: &Ctx) {
    let Some(signal) = ctx.get::<foundation_http::ShutdownSignal>() else {
        std::future::pending::<()>().await;
        return;
    };
    futures::future::poll_fn(|cx| {
        use foundation_core::valtron::ReadinessWaker;
        if signal.probe() {
            return std::task::Poll::Ready(());
        }
        let _ = signal.register_readiness(&ReadinessWaker::from_waker(cx.waker().clone()));
        if signal.probe() {
            std::task::Poll::Ready(())
        } else {
            std::task::Poll::Pending
        }
    })
    .await;
}

async fn run(
    ctx: &Ctx,
    builder: ImageBuilder,
    input: PreparedBuild,
    cancelled: oneshot::Receiver<()>,
    execution: Duration,
) -> ImageBuildEvent {
    let PreparedBuild {
        recipe,
        directory,
        _stage,
    } = input;
    let execution_stop = async {
        match select(
            cancelled,
            Box::pin(wait_until(ctx.clock().now() + execution, ctx)),
        )
        .await
        {
            Either::Left(_) => ImageBuildEvent::Cancelled,
            Either::Right((Ok(()), _)) => ImageBuildEvent::TimedOut,
            Either::Right((Err(error), _)) => failed(&error),
        }
    };
    let stop = async {
        match select(Box::pin(execution_stop), Box::pin(shutdown(ctx))).await {
            Either::Left((reason, _)) => reason,
            Either::Right(_) => ImageBuildEvent::Cancelled,
        }
    };
    let mut stream = builder.build_with_progress(recipe, directory, BuildOptions::default());
    let stop = match select(Box::pin(next_result(&mut stream)), Box::pin(stop)).await {
        Either::Left((Ok(image), _)) => return ImageBuildEvent::Ready { image },
        Either::Left((Err(error), _)) => return failed(&error),
        Either::Right((stop, pending)) => {
            drop(pending);
            stop
        }
    };
    stream.request_cancel();
    if let Ok(image) = next_result(&mut stream).await {
        return ImageBuildEvent::Ready { image };
    }
    stop
}
