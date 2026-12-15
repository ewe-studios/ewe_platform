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

    use super::super::sandbox::{direct_rpc_client, failure, image_ref_text, usage};
    use super::{OperationArgs, SubmitArgs};

    pub(crate) async fn submit(ctx: &Ctx, args: SubmitArgs, limits: &SandboxLimits) -> i32 {
        let client = match direct_rpc_client(ctx, &args.connect, limits).await {
            Ok(client) => client,
            Err(code) => return code,
        };
        let arch = match client.probe_info().await {
            Ok(info) => match info.guest_arch {
                Some(arch) => arch,
                None => return usage("the host did not report a guest architecture"),
            },
            Err(error) => return failure(&error),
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
        let id = args
            .operation
            .unwrap_or_else(|| format!("{}{}", UploadId::generate(ctx), UploadId::generate(ctx)));
        let operation = ImageBuildOperation { id };
        send_context(client, prepared, operation, args.timeout).await
    }

    async fn send_context(
        client: SandboxRpcClient,
        prepared: PreparedUpload<NativeFs>,
        operation: ImageBuildOperation,
        timeout: Option<u64>,
    ) -> i32 {
        eprintln!("ewe_sandbox: image build operation {}", operation.id);
        let frames = match prepared.frames(Arc::new(|_| {})).await {
            Ok(frames) => frames,
            Err(error) => return usage(&error.to_string()),
        };
        let frame_error = Arc::new(Mutex::new(None));
        let frame_issue = Arc::clone(&frame_error);
        let frames = frames.filter_map(move |frame| {
            let outcome = match frame {
                Ok(WorkloadUpload::Begin(context)) => {
                    Some(ImageBuildUpload::Begin(ImageBuildBegin {
                        operation: operation.clone(),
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
            Ok(accepted) => {
                println!("{}", accepted.id);
                0
            }
            Err(error) => failure(&error),
        }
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
        let client = match direct_rpc_client(ctx, &args.connect, limits).await {
            Ok(client) => client,
            Err(code) => return code,
        };
        let mut response = match client
            .read_image_build(ImageBuildOperation { id: args.operation }, None)
            .await
        {
            Ok(response) => response,
            Err(error) => return failure(&error),
        };
        loop {
            match response.receive().await {
                Ok(Some(event)) => {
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

    pub(crate) async fn cancel(ctx: &Ctx, args: OperationArgs, limits: &SandboxLimits) -> i32 {
        let client = match direct_rpc_client(ctx, &args.connect, limits).await {
            Ok(client) => client,
            Err(code) => return code,
        };
        match client
            .cancel_image_build(ImageBuildOperation { id: args.operation })
            .await
        {
            Ok(ImageBuildEvent::Cancelled) => 0,
            Ok(event) => output(event).unwrap_or(0),
            Err(error) => failure(&error),
        }
    }
}

#[cfg(unix)]
pub(crate) use supported::{cancel, result, submit};
