//! Keep verified uploads in their supplied filesystem until activation.

use std::sync::Arc;

use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::{AsyncVfsFile, AsyncVfsFileSystem, OpenMode};
use futures::channel::oneshot;
use sha2::{Digest as _, Sha256};

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::guest_deploy::{
    GuestBundleMembers, WorkloadBegin, WorkloadKind, WorkloadMember,
};
use crate::shared::ids::SandboxId;
use crate::shared::limits::{ArtifactLimits, SandboxLimits};
use crate::shared::sandboxfile::BaseRef;
use crate::shared::{BoxByteStream, BoxFuture};

use super::{invalid, io, stage_workload, start_stage, verify, DecodedUpload, StagedWorkload};

pub(super) type WorkloadStager = dyn for<'a> Fn(
        &'a Ctx,
        &'a WorkloadBegin,
        DecodedUpload<'a>,
        &'a SandboxLimits,
        &'a ArtifactLimits,
    ) -> BoxFuture<'a, SandboxResult<VerifiedInput>>
    + Send
    + Sync;

pub(crate) struct VerifiedWorkload {
    pub(super) existing_id: Option<SandboxId>,
    pub(super) input: VerifiedInput,
}

pub(super) enum VerifiedInput {
    Guest(GuestInput),
    Program(ProgramInput),
    #[cfg(feature = "systemd-deploy")]
    Systemd(StagedWorkload<NativeFs>),
}

type GuestCopy = dyn FnOnce(
        Ctx,
        Arc<NativeFs>,
        GuestBundleMembers,
        usize,
    ) -> BoxFuture<'static, SandboxResult<StagedWorkload<NativeFs>>>
    + Send;

pub(super) enum GuestInput {
    Native(StagedWorkload<NativeFs>),
    Injected(Box<GuestCopy>),
}

impl GuestInput {
    pub(super) async fn materialize(
        self,
        ctx: &Ctx,
        target: &Arc<NativeFs>,
        begin: &WorkloadBegin,
        chunk: usize,
    ) -> SandboxResult<StagedWorkload<NativeFs>> {
        match self {
            Self::Native(stage) => Ok(stage),
            Self::Injected(copy) => {
                let members = begin
                    .manifest
                    .guest
                    .clone()
                    .ok_or_else(|| invalid("verified guest members are missing"))?;
                copy(ctx.clone(), Arc::clone(target), members, chunk).await
            }
        }
    }
}

type ProgramArchive = dyn FnOnce(usize) -> BoxFuture<'static, SandboxResult<BoxByteStream>> + Send;

pub(super) struct ProgramInput {
    pub(super) base: Option<BaseRef>,
    pub(super) directory: String,
    archive: Option<Box<ProgramArchive>>,
}

impl ProgramInput {
    pub(super) async fn open(&mut self, chunk: usize) -> SandboxResult<BoxByteStream> {
        let archive = self.archive.take().ok_or(SandboxError::StreamLost)?;
        archive(chunk).await
    }
}

impl VerifiedInput {
    pub(super) fn native(
        stage: StagedWorkload<NativeFs>,
        kind: &WorkloadKind,
    ) -> SandboxResult<Self> {
        match kind {
            WorkloadKind::Worker { .. } => Err(super::worker_publication_unsupported()),
            WorkloadKind::Guest { .. } => Ok(Self::Guest(GuestInput::Native(stage))),
            WorkloadKind::Program { .. } => Ok(Self::program(stage)),
            #[cfg(feature = "systemd-deploy")]
            WorkloadKind::Systemd(_) => Ok(Self::Systemd(stage)),
            #[cfg(not(feature = "systemd-deploy"))]
            WorkloadKind::Systemd(_) => Err(SandboxError::UnsupportedCapability {
                capability: "native systemd service deployment".to_string(),
            }
            .into()),
        }
    }

    fn program<F: AsyncVfsFileSystem + 'static>(stage: StagedWorkload<F>) -> Self {
        Self::Program(ProgramInput {
            base: stage.base.clone(),
            directory: stage.directory.clone(),
            archive: Some(Box::new(move |chunk| {
                Box::pin(super::activate::program_stream(stage, chunk))
            })),
        })
    }
}

pub(super) fn with_injected_staging<F: AsyncVfsFileSystem + 'static>(
    fs: Arc<F>,
) -> Arc<WorkloadStager> {
    Arc::new(move |ctx, begin, input, rpc_limits, artifact_limits| {
        let fs = Arc::clone(&fs);
        Box::pin(async move {
            let stage = stage_workload(ctx, fs, begin, input, rpc_limits, artifact_limits).await?;
            match begin.requirements.kind {
                WorkloadKind::Worker { .. } => Err(super::worker_publication_unsupported()),
                WorkloadKind::Guest { .. } => Ok(VerifiedInput::Guest(GuestInput::Injected(
                    Box::new(move |ctx, target, members, chunk| {
                        Box::pin(materialize_guest(ctx, stage, target, members, chunk))
                    }),
                ))),
                WorkloadKind::Program { .. } => Ok(VerifiedInput::program(stage)),
                WorkloadKind::Systemd(_) => Err(SandboxError::UnsupportedCapability {
                    capability: "systemd deployment requires native host storage".to_string(),
                }
                .into()),
            }
        })
    })
}

async fn materialize_guest<F: AsyncVfsFileSystem + 'static>(
    ctx: Ctx,
    staged: StagedWorkload<F>,
    target: Arc<NativeFs>,
    members: GuestBundleMembers,
    chunk: usize,
) -> SandboxResult<StagedWorkload<NativeFs>> {
    use foundation_core::valtron::{from_future, send};

    let directory = format!("/upload-{}", SandboxId::generate(&ctx));
    let (reply, result) = oneshot::channel();
    send(from_future(async move {
        let outcome = async {
            let native = start_stage(target, directory).await?;
            let (src_disk, src_kernel) = staged.guest_files();
            let (dst_disk, dst_kernel) = native.guest_files();
            for (source, destination, member) in [
                (src_disk, dst_disk, members.disk),
                (src_kernel, dst_kernel, members.kernel),
            ] {
                copy_member(
                    staged.fs.as_ref(),
                    &native.fs,
                    source,
                    destination,
                    &member,
                    chunk,
                    &reply,
                )
                .await?;
            }
            Ok(native)
        }
        .await;
        let _ = reply.send(outcome);
    }))
    .map_err(|error| io("start native guest materialization", &error))?;
    result
        .await
        .map_err(|error| io("wait for native guest materialization", &error))?
}

async fn copy_member<F: AsyncVfsFileSystem + 'static>(
    source: &F,
    target: &NativeFs,
    from: String,
    to: String,
    member: &WorkloadMember,
    chunk: usize,
    reply: &oneshot::Sender<SandboxResult<StagedWorkload<NativeFs>>>,
) -> SandboxResult<()> {
    let input = source
        .open_async(from, OpenMode::Read)
        .await
        .map_err(|error| io("open verified guest member", &error))?;
    let output = target
        .create_async(to, 0o600)
        .await
        .map_err(|error| io("create native guest member", &error))?;
    let mut digest = Sha256::new();
    let mut offset = 0;
    while offset < member.length {
        if reply.is_canceled() {
            return Err(SandboxError::StreamLost.into());
        }
        let requested = usize::try_from(member.length - offset)
            .unwrap_or(usize::MAX)
            .min(chunk);
        let bytes = input
            .read_at_async(requested, offset)
            .await
            .map_err(|error| io("read verified guest member", &error))?;
        if bytes.is_empty() || bytes.len() > requested {
            return Err(invalid("the staged guest member ended early").into());
        }
        let size = bytes.len();
        digest.update(&bytes);
        let written = output
            .write_at_async(bytes, offset)
            .await
            .map_err(|error| io("write native guest member", &error))?;
        if written != size {
            return Err(invalid("the native guest write was incomplete").into());
        }
        offset += written as u64;
    }
    verify::checksum(&member.sha256, &format!("{:x}", digest.finalize()))?;
    output
        .sync_data_async()
        .await
        .map_err(|error| io("sync native guest member", &error))
}
