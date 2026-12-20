//! Command entry points for the existing control service's accepted image builds.

use clap::Args;

use super::sandbox::ConnectArgs;

#[derive(Debug, Args)]
pub struct SubmitArgs {
    /// Address and credentials for the sandbox control service.
    #[command(flatten)]
    connect: ConnectArgs,
    /// The project directory containing Sandboxfile.
    context: std::path::PathBuf,
    /// The operation identifier to reuse if retrying.
    #[arg(long)]
    operation: Option<String>,
    /// The request deadline in seconds.
    #[arg(long)]
    timeout: Option<u64>,
}

#[derive(Debug, Args)]
pub struct OperationArgs {
    /// Address and credentials for the sandbox control service.
    #[command(flatten)]
    connect: ConnectArgs,
    /// The identifier printed by image build-remote.
    operation: String,
}

#[cfg(unix)]
mod supported {
    use std::sync::{Arc, Mutex};

    use foundation_context::Ctx;
    use foundation_nativeapis::native::vfs::NativeFs;
    use futures::StreamExt as _;

    use crate::native::workload::{prepare_upload, DeployFiles, DeployInput, PreparedUpload};
    use crate::shared::control::SandboxRpcClient;
    use crate::shared::error::SandboxError;
    use crate::shared::guest_deploy::{WorkloadKind, WorkloadRequirements, WorkloadUpload};
    use crate::shared::ids::UploadId;
    use crate::shared::limits::SandboxLimits;
    use crate::shared::rpc::image_build::{
        ImageBuildBegin, ImageBuildEvent, ImageBuildOperation, ImageBuildUpload,
    };
    use crate::shared::spec::FirecrackerLaunch;

    use super::super::sandbox::{failure, image_ref_text, open_direct_client, usage};
    use super::{OperationArgs, SubmitArgs};
    use crate::shared::rpc::messages::ProbeResponse;
    use crate::shared::task_history::TaskOperation;
    #[cfg(feature = "deploy-cloudflare-cli")]
    use crate::shared::task_history::{TaskEvidence, TaskReason, TaskState, TaskStep};

    pub(crate) async fn submit(ctx: &Ctx, args: SubmitArgs, limits: &SandboxLimits) -> i32 {
        let id = args
            .operation
            .unwrap_or_else(|| format!("{}{}", UploadId::generate(ctx), UploadId::generate(ctx)));
        let operation = ImageBuildOperation { id };
        let (scoped, client, probe) = match open_image_operation(
            ctx,
            &args.connect,
            limits,
            TaskOperation::Build,
            &operation,
        )
        .await
        {
            Ok(value) => value,
            Err(code) => return code,
        };
        let ctx = &scoped;
        let Some(arch) = probe.guest_arch else {
            return usage("the host did not report a guest architecture");
        };
        let Some(files) = ctx.get::<NativeFs>() else {
            return failure(&SandboxError::HostNotConfigured.into());
        };
        let source = match files.scope_directory_async(args.context).await {
            Ok(source) => source,
            Err(error) => return usage(&error.to_string()),
        };
        let stage_path =
            std::env::temp_dir().join(format!("ewe-image-context-{}", UploadId::generate(ctx)));
        let stage = match files
            .create_staging_directory_async(stage_path.clone(), 0o700)
            .await
        {
            Ok(stage) => stage,
            Err(error) => return usage(&error.to_string()),
        };
        let staging = match files.scope_directory_async(stage_path).await {
            Ok(staging) => staging.with_staging_lifetime(&stage),
            Err(error) => return usage(&error.to_string()),
        };
        let name = match "image-build".parse::<crate::shared::ids::SlaveName>() {
            Ok(name) => name,
            Err(error) => return usage(&error.to_string()),
        };
        let requirements = WorkloadRequirements {
            name,
            kind: WorkloadKind::Program { arch },
            firecracker_launch: FirecrackerLaunch::HostDefault,
            expected_id: None,
            runtime: None,
            preset: None,
        };
        let prepared = match prepare_upload(
            ctx,
            DeployFiles {
                source: Arc::new(source),
                staging: Arc::new(staging),
            },
            DeployInput::ProjectOrArchive(".".into()),
            requirements,
            limits.clone(),
        )
        .await
        {
            Ok(prepared) => prepared,
            Err(error) => return usage(&error.to_string()),
        };
        send_context(ctx, client, prepared, operation, args.timeout).await
    }

    async fn open_image_operation(
        ctx: &Ctx,
        connection: &super::ConnectArgs,
        limits: &SandboxLimits,
        task_operation: TaskOperation,
        operation: &ImageBuildOperation,
    ) -> Result<(Ctx, SandboxRpcClient, ProbeResponse), i32> {
        if !ImageBuildOperation::valid_receipt(&operation.id) {
            return Err(usage(
                "use 32 lowercase hexadecimal characters for the build receipt",
            ));
        }
        let (client, caller) = open_direct_client(ctx, connection, limits).await?;
        let probe = client.probe_info().await.map_err(|error| failure(&error))?;
        #[cfg(feature = "deploy-cloudflare-cli")]
        {
            let client = Arc::new(client);
            let scoped = super::super::task_history::start_image_operation(
                ctx,
                limits,
                client.clone(),
                caller,
                &probe,
                task_operation,
            )
            .await
            .map_err(|error| usage(&error.to_string()))?;
            crate::native::task_history::record_step(
                &scoped,
                TaskStep::Build,
                Some(TaskEvidence::ImageBuild {
                    receipt: operation.id.clone(),
                    status: None,
                    input: None,
                }),
            )
            .await
            .map_err(|error| usage(&error.to_string()))?;
            Ok((scoped.clone(), client.with_task_context(scoped), probe))
        }
        #[cfg(not(feature = "deploy-cloudflare-cli"))]
        {
            let _ = (caller, task_operation);
            Ok((ctx.clone(), client, probe))
        }
    }

    async fn send_context(
        ctx: &Ctx,
        client: SandboxRpcClient,
        prepared: PreparedUpload<NativeFs>,
        operation: ImageBuildOperation,
        timeout: Option<u64>,
    ) -> i32 {
        #[cfg(not(feature = "deploy-cloudflare-cli"))]
        let _ = ctx;
        eprintln!("ewe_sandbox: image build operation {}", operation.id);
        let frames = match prepared.frames(Arc::new(|_| {})).await {
            Ok(frames) => frames,
            Err(error) => return usage(&error.to_string()),
        };
        #[cfg(feature = "deploy-cloudflare-cli")]
        if let Err(error) = crate::native::task_history::record_step(
            ctx,
            TaskStep::Stage,
            Some(TaskEvidence::Archive {
                length: prepared.metadata().length,
                sha256: prepared.metadata().sha256.clone(),
            }),
        )
        .await
        {
            return usage(&error.to_string());
        }
        let frame_error = Arc::new(Mutex::new(None));
        let frame_issue = Arc::clone(&frame_error);
        let receipt = operation.clone();
        let frames = frames.filter_map(move |frame| {
            let outcome = match frame {
                Ok(WorkloadUpload::Begin(context)) => {
                    Some(ImageBuildUpload::Begin(ImageBuildBegin {
                        operation: receipt.clone(),
                        context,
                    }))
                }
                Ok(WorkloadUpload::Chunk(bytes)) => Some(ImageBuildUpload::Chunk(bytes)),
                Err(error) => {
                    *frame_issue
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(error);
                    None
                }
            };
            std::future::ready(outcome)
        });
        let result = client.submit_image_build(frames, timeout).await;
        if let Some(error) = frame_error
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
        {
            return usage(&error.to_string());
        }
        if let Err(error) = prepared.close().await {
            return usage(&error.to_string());
        }
        match result {
            Ok(accepted) if accepted.id == operation.id => {
                #[cfg(feature = "deploy-cloudflare-cli")]
                if let Err(error) =
                    record_image_event(ctx, &accepted, Some(&ImageBuildEvent::Running)).await
                {
                    return usage(&error.to_string());
                }
                println!("{}", accepted.id);
                0
            }
            Ok(_) => usage("the host returned a different image build receipt"),
            Err(error) => {
                #[cfg(feature = "deploy-cloudflare-cli")]
                if let Err(history) = record_image_event(ctx, &operation, None).await {
                    return usage(&history.to_string());
                }
                failure(&error)
            }
        }
    }

    #[cfg(feature = "deploy-cloudflare-cli")]
    async fn record_image_event(
        ctx: &Ctx,
        operation: &ImageBuildOperation,
        event: Option<&ImageBuildEvent>,
    ) -> Result<(), foundation_tasks::TaskError> {
        use crate::native::task_history::TaskRun;
        use crate::shared::task_history::ImageBuildStatus;
        use foundation_tasks::TaskError;

        let status = event.map(|event| match event {
            ImageBuildEvent::Running => ImageBuildStatus::Running,
            ImageBuildEvent::Ready { .. } => ImageBuildStatus::Ready,
            ImageBuildEvent::Failed { .. } => ImageBuildStatus::Failed,
            ImageBuildEvent::Cancelled => ImageBuildStatus::Canceled,
            ImageBuildEvent::TimedOut => ImageBuildStatus::TimedOut,
            ImageBuildEvent::Expired => ImageBuildStatus::Expired,
        });
        let (state, reason) = match status {
            Some(ImageBuildStatus::Running) => (TaskState::Waiting, None),
            Some(ImageBuildStatus::Ready) => (TaskState::Completed, None),
            Some(ImageBuildStatus::Canceled) => (TaskState::Canceled, Some(TaskReason::Canceled)),
            Some(_) => (TaskState::Failed, Some(TaskReason::RequestFailed)),
            None => (TaskState::Blocked, Some(TaskReason::ProviderOutcomeUnknown)),
        };
        let Some(task) = ctx.get::<TaskRun>() else {
            return Ok(());
        };
        task.event(
            ctx,
            TaskStep::Build,
            state,
            Some(TaskEvidence::ImageBuild {
                receipt: operation.id.clone(),
                status,
                input: None,
            }),
            reason,
        )
        .await
        .map_err(TaskError::operation)?;
        task.sync().await.map_err(TaskError::operation)?;
        Ok(())
    }

    fn output(event: ImageBuildEvent) -> Option<i32> {
        match event {
            ImageBuildEvent::Running => {
                eprintln!("ewe_sandbox: the image build is running");
                None
            }
            ImageBuildEvent::Ready { image } => {
                println!("{}", image_ref_text(&image));
                Some(0)
            }
            ImageBuildEvent::Failed { message } => Some(usage(&message)),
            ImageBuildEvent::Cancelled => Some(usage("the image build was cancelled")),
            ImageBuildEvent::TimedOut => {
                Some(usage("the image build reached its execution deadline"))
            }
            ImageBuildEvent::Expired => Some(usage("the image build result expired")),
        }
    }

    pub(crate) async fn result(ctx: &Ctx, args: OperationArgs, limits: &SandboxLimits) -> i32 {
        let operation = ImageBuildOperation { id: args.operation };
        let (scoped, client, _) = match open_image_operation(
            ctx,
            &args.connect,
            limits,
            TaskOperation::Fetch,
            &operation,
        )
        .await
        {
            Ok(value) => value,
            Err(code) => return code,
        };
        observe_receipt(&scoped, &client, operation, false).await
    }

    pub(crate) async fn cancel(ctx: &Ctx, args: OperationArgs, limits: &SandboxLimits) -> i32 {
        let operation = ImageBuildOperation { id: args.operation };
        let (scoped, client, _) = match open_image_operation(
            ctx,
            &args.connect,
            limits,
            TaskOperation::Cleanup,
            &operation,
        )
        .await
        {
            Ok(value) => value,
            Err(code) => return code,
        };
        observe_receipt(&scoped, &client, operation, true).await
    }

    async fn observe_receipt(
        ctx: &Ctx,
        client: &SandboxRpcClient,
        operation: ImageBuildOperation,
        cancel: bool,
    ) -> i32 {
        #[cfg(not(feature = "deploy-cloudflare-cli"))]
        let _ = ctx;
        if cancel {
            let event = match client.cancel_image_build(operation.clone()).await {
                Ok(event) => event,
                Err(error) => {
                    #[cfg(feature = "deploy-cloudflare-cli")]
                    if let Err(history) = record_image_event(ctx, &operation, None).await {
                        return usage(&history.to_string());
                    }
                    return failure(&error);
                }
            };
            #[cfg(feature = "deploy-cloudflare-cli")]
            if let Err(error) = record_image_event(ctx, &operation, Some(&event)).await {
                return usage(&error.to_string());
            }
            return if event == ImageBuildEvent::Cancelled {
                0
            } else {
                output(event).unwrap_or(0)
            };
        }
        let mut response = match client.read_image_build(operation.clone(), None).await {
            Ok(response) => response,
            Err(error) => {
                #[cfg(feature = "deploy-cloudflare-cli")]
                if let Err(history) = record_image_event(ctx, &operation, None).await {
                    return usage(&history.to_string());
                }
                return failure(&error);
            }
        };
        loop {
            match response.receive().await {
                Ok(Some(event)) => {
                    #[cfg(feature = "deploy-cloudflare-cli")]
                    if let Err(error) = record_image_event(ctx, &operation, Some(&event)).await {
                        return usage(&error.to_string());
                    }
                    if let Some(code) = output(event) {
                        return code;
                    }
                }
                Ok(None) => return failure(&SandboxError::StreamLost.into()),
                Err(error) => {
                    return failure(&SandboxError::from_connect(error.current_context()).into())
                }
            }
        }
    }

    #[cfg(feature = "deploy-cloudflare-cli")]
    pub(crate) async fn recover_receipt(
        ctx: &Ctx,
        task: &crate::native::task_history::TaskRun,
        client: &SandboxRpcClient,
        operation: ImageBuildOperation,
        action: crate::shared::task_history::TaskRecovery,
    ) -> foundation_tasks::TaskResult {
        use crate::shared::task_history::TaskRecovery;
        use foundation_tasks::TaskError;

        let scoped = ctx.fork();
        scoped.store(task.clone());
        let result =
            observe_receipt(&scoped, client, operation, action == TaskRecovery::Cancel).await;
        if result == 0 {
            Ok(())
        } else {
            Err(TaskError::operation(
                "the image build receipt does not have a successful result",
            ))
        }
    }
}

#[cfg(all(unix, feature = "deploy-cloudflare-cli"))]
pub(crate) use supported::recover_receipt;
#[cfg(unix)]
pub(crate) use supported::{cancel, result, submit};
