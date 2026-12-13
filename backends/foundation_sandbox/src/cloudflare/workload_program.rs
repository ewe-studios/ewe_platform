//! Install a verified program archive in a candidate Cloudflare container.

use futures::{StreamExt as _, TryStreamExt as _};
use worker::wasm_bindgen::{self, prelude::*};
use worker::web_sys::ReadableStream;

use crate::shared::cloudflare::SendStream;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::BoxByteStream;

#[wasm_bindgen]
extern "C" {
    type DecompressionStream;
    #[wasm_bindgen(constructor, catch)]
    fn new(format: &str) -> Result<DecompressionStream, JsValue>;
    #[wasm_bindgen(js_name = ReadableStream, extends = worker::js_sys::Object)]
    type RuntimeReadableStream;

    #[wasm_bindgen(method, catch, js_name = pipeThrough)]
    fn pipe_decompression(
        this: &RuntimeReadableStream,
        transform: &DecompressionStream,
    ) -> Result<ReadableStream, JsValue>;
}

fn archive_error(error: impl std::fmt::Display) -> SandboxError {
    SandboxError::Io {
        op: "decode staged workload archive".into(),
        message: error.to_string(),
    }
}

pub(super) fn gunzip(bytes: BoxByteStream) -> SandboxResult<BoxByteStream> {
    let source = worker::Response::from_stream(bytes.map_err(super::worker_error_from_sandbox))
        .map_err(archive_error)?;
    let worker::ResponseBody::Stream(input) = source.body() else {
        return Err(SandboxError::StreamLost.into());
    };
    let gzip =
        DecompressionStream::new("gzip").map_err(|error| archive_error(format!("{error:?}")))?;
    let input: &RuntimeReadableStream = wasm_bindgen::JsCast::unchecked_ref(input);
    let output = input
        .pipe_decompression(&gzip)
        .map_err(|error| archive_error(format!("{error:?}")))?;
    let mut response = worker::ResponseBuilder::new().stream(output);
    let body = response
        .stream()
        .map_err(archive_error)?
        .map_err(|error| archive_error(error).into());
    Ok(Box::pin(SendStream::new(body)))
}

pub(super) async fn install_program(
    ctx: &foundation_context::Ctx,
    sandbox: &crate::shared::control::SandboxHandle,
    begin: &crate::shared::guest_deploy::WorkloadBegin,
    bytes: BoxByteStream,
) -> SandboxResult<()> {
    use crate::shared::command::Command;
    use crate::shared::unpack::UnpackOptions;

    let directory = format!("/tmp/ewe-workload-{}", sandbox.id());
    let output = sandbox
        .run(Command::new(["mkdir", "-m", "700", &directory]))
        .await?;
    if output.status.exit_code() != Some(0) {
        return Err(archive_error("cannot make the program directory in the candidate").into());
    }
    sandbox
        .unpack(&directory, gunzip(bytes)?, UnpackOptions::default())
        .await?;
    let recipe = format!("{directory}/Sandboxfile");
    let mut stream = sandbox.read_file(&recipe).await?;
    let max = crate::shared::limits::BuildLimits::default().max_file_bytes;
    let mut input = Vec::new();
    while let Some(part) = stream.next().await {
        let part = part?;
        if (input.len() as u64).saturating_add(part.len() as u64) > max {
            return Err(archive_error("the staged Sandboxfile exceeds its size limit").into());
        }
        input.extend_from_slice(&part);
    }
    if crate::shared::guest_deploy::recipe_manifest(&input, None)? != begin.manifest {
        return Err(archive_error("the staged recipe differs from the upload manifest").into());
    }
    let runtime = crate::shared::guest_deploy::ProgramRuntimeRequirements::from_recipe(&input)?;
    if begin.requirements.runtime.as_ref() != Some(&runtime) {
        return Err(archive_error(
            "the staged recipe runtime differs from the upload requirements",
        )
        .into());
    }
    sandbox
        .calls()
        .start_workload_program(crate::shared::rpc::messages::ExecRequest {
            background: false,
            exec_id: crate::shared::ids::ExecId::generate(ctx).to_string(),
            argv: begin.manifest.startup.clone(),
            env: Vec::new(),
            cwd: Some(directory),
            stdin: false,
            timeout_ms: None,
            user: None,
        })
        .await?;
    Ok(())
}
