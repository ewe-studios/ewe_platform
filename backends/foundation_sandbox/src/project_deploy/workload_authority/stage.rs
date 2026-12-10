//! Verify the ordered module stream and materialize it in a private directory.

use std::path::Path;
use std::time::Duration;

use foundation_connectrpc::{Code, ConnectError, ConnectResult, RpcCtx};
use foundation_deployment_cloudflare::deploy::wrangler::WranglerOutputLimits;
use foundation_deployment_cloudflare::deploy::{PreparedWorkerBundle, PreparedWorkerModule};
use foundation_nativeapis::native::vfs::{NativeFs, native_fs::NativeStagingDirectory};
use futures::{Stream, StreamExt as _};
use sha2::{Digest as _, Sha256};

use crate::shared::ids::SandboxId;
use crate::shared::limits::SandboxLimits;
use crate::shared::rpc::worker_publication::{WorkerPublicationBegin, WorkerPublicationInput};
use crate::shared::worker_workload::WorkerWorkloadModule;

pub(super) struct VerifiedModules {
    bundle: PreparedWorkerBundle,
    directory: NativeStagingDirectory,
}

impl VerifiedModules {
    pub(super) fn into_parts(self) -> (PreparedWorkerBundle, NativeStagingDirectory) {
        (self.bundle, self.directory)
    }
}

pub(super) async fn receive(
    ctx: &RpcCtx,
    files: &NativeFs,
    stage_root: &Path,
    begin: &WorkerPublicationBegin,
    input: impl Stream<Item = ConnectResult<WorkerPublicationInput>> + Send,
    limits: &SandboxLimits,
    bundle_limits: WranglerOutputLimits,
) -> ConnectResult<VerifiedModules> {
    begin
        .workload
        .validate(
            bundle_limits.max_part_bytes,
            bundle_limits.max_artifact_bytes,
            bundle_limits.max_modules,
        )
        .map_err(|_| invalid("the module declaration exceeds its limits"))?;
    let declared_length = begin
        .workload
        .modules
        .iter()
        .try_fold(0_u64, |sum, module| sum.checked_add(module.artifact.length));
    if declared_length != Some(begin.archive.length) {
        return Err(invalid("the declared archive length does not match its modules").into());
    }
    let root = stage_root.join(format!("worker-{}", SandboxId::generate(&ctx.ctx)));
    let directory = files
        .create_staging_directory_async(root.clone(), 0o700)
        .await
        .map_err(|_| storage_error())?;
    let mut input = Box::pin(input);
    let mut output = PreparedWorkerBundle {
        main_module: begin.workload.main_module.clone(),
        modules: Vec::with_capacity(begin.workload.modules.len()),
    };
    let mut reader = Reader {
        context: ctx,
        budget: limits.chunk_bytes,
        idle: limits.upload_idle_timeout,
        input: input.as_mut(),
        pending: Vec::new(),
        consumed: 0,
        digest: Sha256::new(),
    };
    for (sequence, module) in begin.workload.modules.iter().cloned().enumerate() {
        output
            .modules
            .push(stage_module(files, &directory, &root, sequence, module, &mut reader).await?);
    }
    reader.complete(&begin.archive.sha256).await?;
    Ok(VerifiedModules {
        bundle: output,
        directory,
    })
}

struct Reader<'a, S> {
    context: &'a RpcCtx,
    budget: usize,
    idle: Duration,
    input: std::pin::Pin<&'a mut S>,
    pending: Vec<u8>,
    consumed: usize,
    digest: Sha256,
}

impl<S> Reader<'_, S>
where
    S: Stream<Item = ConnectResult<WorkerPublicationInput>> + Send,
{
    async fn next_chunk(&mut self) -> ConnectResult<Option<Vec<u8>>> {
        let received = next_frame(self.context, self.input.as_mut(), self.idle).await?;
        match received {
            None => Ok(None),
            Some(WorkerPublicationInput::Chunk(chunk))
                if !chunk.is_empty() && chunk.len() <= self.budget =>
            {
                Ok(Some(chunk))
            }
            Some(_) => {
                Err(invalid("the upload frame does not contain a bounded module chunk").into())
            }
        }
    }

    async fn read(&mut self, remaining: u64) -> ConnectResult<Vec<u8>> {
        if self.consumed == self.pending.len() {
            self.pending = self
                .next_chunk()
                .await?
                .ok_or_else(|| invalid("the module stream ended before its declared length"))?;
            self.consumed = 0;
        }
        let count = usize::try_from(remaining)
            .unwrap_or(usize::MAX)
            .min(self.pending.len() - self.consumed);
        let end = self.consumed + count;
        let bytes = self.pending[self.consumed..end].to_vec();
        self.digest.update(&bytes);
        self.consumed = end;
        Ok(bytes)
    }

    async fn complete(mut self, digest: &str) -> ConnectResult<()> {
        if self.consumed != self.pending.len() || self.next_chunk().await?.is_some() {
            return Err(
                invalid("the module stream contains bytes after its declared length").into(),
            );
        }
        if format!("{:x}", self.digest.finalize()) != digest {
            return Err(
                invalid("the module stream checksum does not match its declaration").into(),
            );
        }
        Ok(())
    }
}

pub(super) async fn next_frame<S>(
    context: &RpcCtx,
    mut input: std::pin::Pin<&mut S>,
    idle: Duration,
) -> ConnectResult<Option<WorkerPublicationInput>>
where
    S: Stream<Item = ConnectResult<WorkerPublicationInput>> + Send,
{
    let end = context.clock().now() + idle;
    let next = input.next();
    let deadline = crate::shared::control::wait_until(end, &context.ctx);
    match futures::future::select(next, Box::pin(deadline)).await {
        futures::future::Either::Left((received, _)) => received.transpose(),
        futures::future::Either::Right(_) => Err(ConnectError::new(
            Code::DeadlineExceeded,
            "the prepared module stream stopped before completion",
        )
        .into()),
    }
}

async fn stage_module<S>(
    files: &NativeFs,
    directory: &NativeStagingDirectory,
    root: &Path,
    sequence: usize,
    module: WorkerWorkloadModule,
    reader: &mut Reader<'_, S>,
) -> ConnectResult<PreparedWorkerModule>
where
    S: Stream<Item = ConnectResult<WorkerPublicationInput>> + Send,
{
    let kind = super::module_kind(&module.content_type)
        .ok_or_else(|| invalid("a module format is not supported"))?;
    let local = format!("module-{sequence}");
    let file = files
        .replace_staged_file_async(directory, &local, 0o600)
        .await
        .map_err(|_| storage_error())?;
    let mut offset = 0;
    while offset < module.artifact.length {
        let bytes = reader.read(module.artifact.length - offset).await?;
        let count = bytes.len() as u64;
        file.write_all_at_async(bytes, offset)
            .await
            .map_err(|_| storage_error())?;
        offset += count;
    }
    Ok(PreparedWorkerModule {
        name: module.name,
        kind,
        path: root.join(local),
    })
}

pub(super) fn invalid(message: &str) -> ConnectError {
    ConnectError::new(Code::InvalidArgument, message)
}

fn storage_error() -> ConnectError {
    ConnectError::new(Code::Internal, "cannot store the prepared Worker modules")
}
