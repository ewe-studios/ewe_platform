//! The control API of the page and the live test.
//!
//! Every route is under `/api/`. The API runs in the Worker, and it calls the
//! sandbox Durable Objects (DOs) and the model paths. It streams a command, a
//! file read and an agent turn, so no body is read whole.

use futures::StreamExt;
use serde::Deserialize;
use serde_json::json;
use worker::{Env, Request, Response};

use foundation_ai::agentic::TextDelivery;

use crate::agent::{self, ModelPath};
use crate::config::DemoConfig;
use crate::{do_agent, sandbox, worker_local};

/// One control API request.
pub async fn handle(
    mut request: Request,
    env: Env,
    config: &DemoConfig,
) -> worker::Result<Response> {
    let method = request.method();
    let path = request.path();
    let Some(route) = path.strip_prefix("/api/") else {
        return not_found();
    };
    let segments: Vec<&str> = route.split('/').filter(|part| !part.is_empty()).collect();
    match (method, segments.as_slice()) {
        (worker::Method::Get, ["probe"]) => probe(),
        (worker::Method::Post, ["chat"]) => central_chat(&mut request, &env, config).await,
        (worker::Method::Get, ["sandboxes"]) => list(&env, config).await,
        (worker::Method::Post, ["sandboxes"]) => create(&mut request, &env, config).await,
        (worker::Method::Delete, ["sandboxes"]) => stop_all(&env, config).await,
        (worker::Method::Delete, ["sandboxes", id]) => stop(&env, config, id).await,
        (worker::Method::Post, ["sandboxes", id, "exec"]) => {
            exec(&mut request, &env, config, id).await
        }
        (worker::Method::Post, ["sandboxes", id, "file"]) => {
            write_file(&mut request, &env, config, id).await
        }
        (worker::Method::Get, ["sandboxes", id, "file"]) => {
            read_file(&request, &env, config, id).await
        }
        (worker::Method::Post, ["sandboxes", id, "chat"]) => {
            chat(&mut request, &env, config, id).await
        }
        // The Worker-local deployment option: no Durable Object, no container.
        (worker::Method::Post, ["worker-local", "roundtrip"]) => {
            worker_local_roundtrip(&env, config).await
        }
        (worker::Method::Post, ["worker-local", "sandboxes"]) => {
            worker_local_create(&env, config).await
        }
        (worker::Method::Get, ["worker-local", "sandboxes"]) => {
            worker_local_list(&env, config).await
        }
        (worker::Method::Get, ["worker-local", "sandboxes", id]) => {
            worker_local_get(&env, config, id).await
        }
        (worker::Method::Post, ["worker-local", "sandboxes", id, "exec"]) => {
            worker_local_exec(&mut request, &env, config, id).await
        }
        // The agent runtime runs in its own Durable Object.
        (worker::Method::Post, ["do-agent", "capabilities"]) => {
            do_agent_capabilities(&mut request, &env, config).await
        }
        (worker::Method::Post, ["do-agent", "create"]) => {
            do_agent_create(&mut request, &env, config).await
        }
        (worker::Method::Post, ["do-agent", "chat"]) => {
            do_agent_chat(&mut request, &env, config).await
        }
        _ => not_found(),
    }
}

/// `GET /api/probe`: the control probe of the local `wrangler dev` check.
fn probe() -> worker::Result<Response> {
    Response::from_json(&json!({
        "ok": true,
        "demo": "cf-sandbox-demo",
        "version": foundation_sandbox::VERSION,
        "driver": "cloudflare-container",
        "model_paths": ["workers-ai", "openrouter", "local-gguf"],
    }))
}

/// Every sandbox of this demo, from the shared index.
///
/// The Worker-local create writes its entry to the same index, so a later
/// request in another isolate still sees the row. There is no Durable Object
/// for that sandbox.
///
/// # Errors
/// The text of a failed call.
async fn all_sandboxes(env: &Env, config: &DemoConfig) -> Result<Vec<sandbox::Sandbox>, String> {
    sandbox::list(env, config).await
}

/// The deployment option of one sandbox in the shared index.
async fn deployment_of(
    env: &Env,
    config: &DemoConfig,
    id: &foundation_sandbox::shared::ids::SandboxId,
) -> Option<sandbox::Deployment> {
    all_sandboxes(env, config)
        .await
        .ok()?
        .into_iter()
        .find(|sandbox| &sandbox.id == id)
        .map(|sandbox| sandbox.deployment)
}

/// `GET /api/sandboxes`: the count and one tab per sandbox.
async fn list(env: &Env, config: &DemoConfig) -> worker::Result<Response> {
    let sandboxes = match all_sandboxes(env, config).await {
        Ok(sandboxes) => sandboxes,
        Err(error) => return error_response(502, &error),
    };
    let tabs: Vec<serde_json::Value> = sandboxes
        .iter()
        .enumerate()
        .map(|(index, sandbox)| {
            let path = sandbox.model_path;
            json!({
                "index": index + 1,
                "name": tab_name(index),
                "id": sandbox.id.as_str(),
                // The sandbox Durable Object is named by its identifier.
                "do_name": sandbox.id.as_str(),
                "do_binding": sandbox::SANDBOX_BINDING,
                "state": sandbox.state,
                "created_unix_ms": sandbox.created_unix_ms,
                "deployment": sandbox.deployment.as_str(),
                "deployment_label": sandbox.deployment.label(),
                "model_path": path.as_str(),
                "text_delivery": sandbox.text_delivery.as_str(),
                "model_label": path.label(),
                "model": path.model_name(config),
                "model_service": path.service(),
                "model_address": path.address(config),
                "model_protocol": path.protocol(config),
            })
        })
        .collect();
    Response::from_json(&json!({
        "count": tabs.len(),
        "max": config.max_sandboxes,
        "sandboxes": tabs,
    }))
}

/// The body of `POST /api/sandboxes`.
#[derive(Deserialize)]
struct CreateBody {
    /// How many sandboxes to add. Default 1.
    #[serde(default)]
    count: Option<usize>,
    /// The model path of each new sandbox: `workers-ai` or `openrouter`.
    /// Default `workers-ai`.
    #[serde(default)]
    model_path: Option<String>,
    /// The deployment option: `container`, `do` or `worker-local`.
    /// Default `container`.
    #[serde(default)]
    deployment: Option<String>,
}

/// `POST /api/sandboxes`: creates sandboxes and streams one JSON line per
/// step. It streams from the first byte, because a container start can take
/// longer than a Worker may wait before its response head.
async fn create(request: &mut Request, env: &Env, config: &DemoConfig) -> worker::Result<Response> {
    let body: CreateBody = match json_body(request, config.control_body_max_bytes).await {
        Ok(body) => body,
        Err(message) => return error_response(400, &message),
    };
    let count = body.count.unwrap_or(1);
    let model_path = match body.model_path.as_deref() {
        None => ModelPath::WorkersAi,
        Some(label) => match ModelPath::from_label(label) {
            Some(path) => path,
            None => {
                return error_response(
                    400,
                    "model_path must be `workers-ai`, `openrouter`, or `local-gguf`",
                )
            }
        },
    };
    let deployment = match body.deployment.as_deref() {
        None | Some("container") => sandbox::Deployment::Container,
        Some("do") => sandbox::Deployment::Do,
        Some("worker-local") => sandbox::Deployment::WorkerLocal,
        Some(_) => {
            return error_response(
                400,
                "deployment must be `container`, `do` or `worker-local`",
            )
        }
    };
    if model_path == ModelPath::LocalGguf && deployment != sandbox::Deployment::Container {
        return error_response(400, "the local model requires a sandbox container");
    }
    if count == 0 || count > config.max_sandboxes {
        return error_response(
            400,
            &format!(
                "count must be between 1 and the configured maximum of {}",
                config.max_sandboxes
            ),
        );
    }
    let current = match all_sandboxes(env, config).await {
        Ok(current) => current.len(),
        Err(error) => return error_response(502, &error),
    };
    if current + count > config.max_sandboxes {
        return error_response(
            409,
            &format!(
                "{current} sandboxes run; the maximum is {}",
                config.max_sandboxes
            ),
        );
    }
    if deployment == sandbox::Deployment::WorkerLocal {
        let mut events = Vec::new();
        events.push(line(json!({ "event": "starting", "count": count })));
        let mut ids = Vec::new();
        for _ in 0..count {
            match worker_local::create(env, config).await {
                Ok(info) => {
                    ids.push(info.id.clone());
                    events.push(line(json!({
                        "event": "created",
                        "id": info.id,
                        "count": ids.len(),
                    })));
                }
                Err(message) => {
                    events.push(line(json!({ "event": "error", "message": message })));
                    break;
                }
            }
        }
        events.push(line(
            json!({ "event": "done", "count": ids.len(), "ids": ids }),
        ));
        let stream = futures::stream::iter(events);
        return streamed(stream, "application/x-ndjson");
    }
    let state = CreateState {
        env: env.clone(),
        config: config.clone(),
        remaining: count,
        model_path,
        deployment,
        ids: Vec::new(),
        first: true,
        done: false,
    };
    let stream = futures::stream::unfold(state, |mut state| async move {
        if state.done {
            return None;
        }
        if state.first {
            state.first = false;
            return Some((
                line(json!({ "event": "starting", "count": state.remaining })),
                state,
            ));
        }
        if state.remaining > 0 {
            return match sandbox::create(
                &state.env,
                &state.config,
                state.model_path,
                state.deployment,
            )
            .await
            {
                Ok(id) => {
                    state.remaining -= 1;
                    state.ids.push(id.to_string());
                    let body = json!({
                        "event": "created",
                        "id": id.as_str(),
                        "count": state.ids.len(),
                    });
                    Some((line(body), state))
                }
                Err(message) => {
                    state.done = true;
                    Some((line(json!({ "event": "error", "message": message })), state))
                }
            };
        }
        state.done = true;
        Some((
            line(json!({
                "event": "done",
                "count": state.ids.len(),
                "ids": state.ids.clone(),
            })),
            state,
        ))
    });
    streamed(stream, "application/x-ndjson")
}

/// The state of one create stream.
struct CreateState {
    env: Env,
    config: DemoConfig,
    remaining: usize,
    model_path: ModelPath,
    deployment: sandbox::Deployment,
    ids: Vec<String>,
    first: bool,
    done: bool,
}

/// One JSON line as a stream item.
fn line(value: serde_json::Value) -> Result<Vec<u8>, worker::Error> {
    let mut text =
        serde_json::to_vec(&value).map_err(|error| worker::Error::RustError(error.to_string()))?;
    text.push(b'\n');
    Ok(text)
}

/// `DELETE /api/sandboxes`: stops every sandbox.
async fn stop_all(env: &Env, config: &DemoConfig) -> worker::Result<Response> {
    let sandboxes = match all_sandboxes(env, config).await {
        Ok(sandboxes) => sandboxes,
        Err(error) => return error_response(502, &error),
    };
    let mut stopped = 0_usize;
    let mut failures = Vec::new();
    for sandbox in &sandboxes {
        let result = match sandbox.deployment {
            sandbox::Deployment::WorkerLocal => worker_local::stop(env, config, &sandbox.id).await,
            sandbox::Deployment::Do | sandbox::Deployment::Container => {
                sandbox::stop(env, &sandbox.id, config).await
            }
        };
        match result {
            Ok(()) => stopped += 1,
            Err(error) => failures.push(json!({ "id": sandbox.id.as_str(), "error": error })),
        }
    }
    let status = if failures.is_empty() { 200 } else { 500 };
    json_status(status, json!({ "stopped": stopped, "failed": failures }))
}

/// `DELETE /api/sandboxes/<id>`: stops one sandbox.
async fn stop(env: &Env, config: &DemoConfig, id: &str) -> worker::Result<Response> {
    let Ok(id) = id.parse::<foundation_sandbox::shared::ids::SandboxId>() else {
        return error_response(400, "the sandbox identifier is not valid");
    };
    if matches!(
        deployment_of(env, config, &id).await,
        Some(sandbox::Deployment::WorkerLocal)
    ) {
        return match worker_local::stop(env, config, &id).await {
            Ok(()) => Response::from_json(&json!({ "stopped": id.as_str() })),
            Err(error) => error_response(502, &error),
        };
    }
    match sandbox::stop(env, &id, config).await {
        Ok(()) => Response::from_json(&json!({ "stopped": id.as_str() })),
        Err(error) => error_response(502, &error),
    }
}

/// Checks whether the selected sandbox exposes public maintenance routes.
async fn maintenance_error(
    env: &Env,
    config: &DemoConfig,
    id: &foundation_sandbox::shared::ids::SandboxId,
) -> worker::Result<Option<Response>> {
    let sandboxes = match all_sandboxes(env, config).await {
        Ok(sandboxes) => sandboxes,
        Err(error) => return error_response(502, &error).map(Some),
    };
    let Some(sandbox) = sandboxes.iter().find(|sandbox| &sandbox.id == id) else {
        return error_response(404, "the sandbox is not in the index").map(Some);
    };
    if sandbox.model_path == ModelPath::LocalGguf {
        return error_response(403, "the local model sandbox serves chat only").map(Some);
    }
    if sandbox.deployment == sandbox::Deployment::WorkerLocal {
        return error_response(503, "this sandbox has no container").map(Some);
    }
    Ok(None)
}

/// The body of `POST /api/sandboxes/<id>/exec`.
#[derive(Deserialize)]
struct ExecBody {
    /// A command line. It is split on space, and no shell runs it.
    #[serde(default)]
    command: Option<String>,
    /// The argument vector, when the caller sends one.
    #[serde(default)]
    argv: Option<Vec<String>>,
}

/// `POST /api/sandboxes/<id>/exec`: runs one command and streams its output.
async fn exec(
    request: &mut Request,
    env: &Env,
    config: &DemoConfig,
    id: &str,
) -> worker::Result<Response> {
    let id = match parse_id(id) {
        Ok(id) => id,
        Err(response) => return response,
    };
    if let Some(response) = maintenance_error(env, config, &id).await? {
        return Ok(response);
    }
    let body: ExecBody = match json_body(request, config.command_max_bytes * 4).await {
        Ok(body) => body,
        Err(message) => return error_response(400, &message),
    };
    let argv = match body.argv {
        Some(argv) => argv,
        None => match body.command {
            Some(command) => split_command(&command),
            None => return error_response(400, "send `command` or `argv`"),
        },
    };
    if argv.is_empty() {
        return error_response(400, "the command is empty");
    }
    if argv.len() > config.command_max_argv {
        return error_response(
            400,
            &format!(
                "the command has {} arguments; the maximum is {}",
                argv.len(),
                config.command_max_argv
            ),
        );
    }
    let bytes: usize = argv.iter().map(String::len).sum();
    if bytes > config.command_max_bytes {
        return error_response(
            400,
            &format!(
                "the command has {bytes} bytes; the maximum is {}",
                config.command_max_bytes
            ),
        );
    }
    match sandbox::exec(env, &id, argv, config).await {
        Ok(response) => with_id(response, &id),
        Err(error) => error_response(502, &error),
    }
}

/// The body of `POST /api/sandboxes/<id>/file`.
#[derive(Deserialize)]
struct FileBody {
    /// The path in the guest.
    path: String,
    /// The file content, as text.
    content: String,
}

/// `POST /api/sandboxes/<id>/file`: writes one small file.
async fn write_file(
    request: &mut Request,
    env: &Env,
    config: &DemoConfig,
    id: &str,
) -> worker::Result<Response> {
    let id = match parse_id(id) {
        Ok(id) => id,
        Err(response) => return response,
    };
    if let Some(response) = maintenance_error(env, config, &id).await? {
        return Ok(response);
    }
    let body: FileBody = match json_body(request, config.file_max_bytes * 2).await {
        Ok(body) => body,
        Err(message) => return error_response(400, &message),
    };
    if let Err(message) = check_path(&body.path) {
        return error_response(400, &message);
    }
    let data = body.content.into_bytes();
    if data.len() > config.file_max_bytes {
        return error_response(
            400,
            &format!(
                "the file is {} bytes; the maximum is {}",
                data.len(),
                config.file_max_bytes
            ),
        );
    }
    match sandbox::write_file(env, &id, &body.path, data, config).await {
        Ok(size) => Response::from_json(&json!({ "written": size, "path": body.path })),
        Err(error) => error_response(502, &error),
    }
}

/// `GET /api/sandboxes/<id>/file?path=...`: reads one file and streams it.
async fn read_file(
    request: &Request,
    env: &Env,
    config: &DemoConfig,
    id: &str,
) -> worker::Result<Response> {
    let id = match parse_id(id) {
        Ok(id) => id,
        Err(response) => return response,
    };
    if let Some(response) = maintenance_error(env, config, &id).await? {
        return Ok(response);
    }
    let path = match request.url() {
        Ok(url) => url
            .query_pairs()
            .find(|(name, _)| name.as_ref() == "path")
            .map(|(_, value)| value.into_owned()),
        Err(_) => None,
    };
    let Some(path) = path else {
        return error_response(400, "send the `path` query parameter");
    };
    if let Err(message) = check_path(&path) {
        return error_response(400, &message);
    }
    match sandbox::read_file(env, &id, &path, config).await {
        Ok(response) => with_id(response, &id),
        Err(error) => error_response(502, &error),
    }
}

/// The body of `POST /api/sandboxes/<id>/chat` and `POST /api/chat`.
#[derive(Deserialize)]
struct ChatBody {
    /// The prompt of one turn.
    prompt: String,
}

/// `POST /api/sandboxes/<id>/chat`: one agent turn on the model path of the
/// sandbox's tab. The answer streams.
async fn chat(
    request: &mut Request,
    env: &Env,
    config: &DemoConfig,
    id: &str,
) -> worker::Result<Response> {
    let id = match parse_id(id) {
        Ok(id) => id,
        Err(response) => return response,
    };
    let body: ChatBody = match json_body(request, config.prompt_max_bytes * 2).await {
        Ok(body) => body,
        Err(message) => return error_response(400, &message),
    };
    let sandboxes = match all_sandboxes(env, config).await {
        Ok(sandboxes) => sandboxes,
        Err(error) => return error_response(502, &error),
    };
    let Some(index) = sandboxes.iter().position(|sandbox| sandbox.id == id) else {
        return error_response(404, "the sandbox is not in the index");
    };
    let path = sandboxes[index].model_path;
    let deployment = sandboxes[index].deployment;
    let prompt = match checked_prompt(config, &body.prompt) {
        Ok(prompt) => prompt,
        Err(message) => return error_response(400, &message),
    };
    run_chat(env, config, path, deployment, &id, &tab_name(index), prompt).await
}

/// `POST /api/chat`: one agent turn routed by `@name`.
///
/// The body holds the name and the message, for example
/// `{"prompt": "@sandbox-2 hello"}` or `{"prompt": "@[sandbox-2] hello"}`. The
/// Worker resolves the name in the sandbox index and calls that sandbox. An
/// unknown name answers the names that exist.
async fn central_chat(
    request: &mut Request,
    env: &Env,
    config: &DemoConfig,
) -> worker::Result<Response> {
    let body: ChatBody = match json_body(request, config.prompt_max_bytes * 2).await {
        Ok(body) => body,
        Err(message) => return error_response(400, &message),
    };
    let sandboxes = match all_sandboxes(env, config).await {
        Ok(sandboxes) => sandboxes,
        Err(error) => return error_response(502, &error),
    };
    let (index, message) = match resolve_target(&sandboxes, &body.prompt) {
        Ok(target) => target,
        Err(TargetError::EmptyIndex) => {
            return error_response(409, "there are no sandboxes; create one first")
        }
        Err(TargetError::MissingHandle) => {
            return error_response(
                400,
                "start the message with @name or @[name], for example `@sandbox-1 hello`",
            )
        }
        Err(TargetError::UnknownName { handle, known }) => {
            return error_response(
                404,
                &format!(
                    "the name @{handle} is not known; known names: {}",
                    known.join(", ")
                ),
            )
        }
        Err(TargetError::EmptyMessage(name)) => {
            return error_response(400, &format!("write a message after @{name}"))
        }
    };
    let prompt = match checked_prompt(config, &message) {
        Ok(prompt) => prompt,
        Err(message) => return error_response(400, &message),
    };
    let id = sandboxes[index].id.clone();
    let path = sandboxes[index].model_path;
    let deployment = sandboxes[index].deployment;
    run_chat(env, config, path, deployment, &id, &tab_name(index), prompt).await
}

/// The name of the tab and the sandbox at `index` (zero-based).
fn tab_name(index: usize) -> String {
    format!("sandbox-{}", index + 1)
}

/// The reason that a central chat prompt has no target.
enum TargetError {
    /// The index holds no sandbox.
    EmptyIndex,
    /// The message does not start with `@name`.
    MissingHandle,
    /// The name is not in the index.
    UnknownName {
        /// The name that the user wrote.
        handle: String,
        /// The names that exist.
        known: Vec<String>,
    },
    /// The name is known, but no message follows it.
    EmptyMessage(String),
}

/// Resolves `@name message` or `@[name] message` against the sandbox index.
/// On success it returns the zero-based index and the message. The page calls
/// the sandboxes `sandbox-1`, `sandbox-2`, and so on. The identifier is also
/// accepted.
fn resolve_target(
    sandboxes: &[sandbox::Sandbox],
    prompt: &str,
) -> Result<(usize, String), TargetError> {
    if sandboxes.is_empty() {
        return Err(TargetError::EmptyIndex);
    }
    let prompt = prompt.trim();
    let Some(rest) = prompt.strip_prefix('@') else {
        return Err(TargetError::MissingHandle);
    };
    let rest = rest.trim_start();
    // Two forms: `@name message` and `@[name] message`. The bracket form keeps
    // a name that a reader would otherwise join to the message.
    let (handle, message) = if let Some(after) = rest.strip_prefix('[') {
        let Some((handle, message)) = after.split_once(']') else {
            return Err(TargetError::MissingHandle);
        };
        (handle.trim(), message.trim())
    } else {
        match rest.split_once(char::is_whitespace) {
            Some((handle, message)) => (handle.trim(), message.trim()),
            None => (rest.trim(), ""),
        }
    };
    if handle.is_empty() {
        return Err(TargetError::MissingHandle);
    }
    let target = sandboxes.iter().enumerate().find(|(index, sandbox)| {
        tab_name(*index).eq_ignore_ascii_case(handle) || sandbox.id.as_str() == handle
    });
    let Some((index, _)) = target else {
        let known = (0..sandboxes.len()).map(tab_name).collect();
        return Err(TargetError::UnknownName {
            handle: handle.to_string(),
            known,
        });
    };
    if message.is_empty() {
        return Err(TargetError::EmptyMessage(tab_name(index)));
    }
    Ok((index, message.to_string()))
}

/// Checks and trims one prompt.
fn checked_prompt(config: &DemoConfig, prompt: &str) -> Result<String, String> {
    let prompt = prompt.trim();
    if prompt.is_empty() {
        return Err("the prompt is empty".to_string());
    }
    if prompt.len() > config.prompt_max_bytes {
        return Err(format!(
            "the prompt is {} bytes; the maximum is {}",
            prompt.len(),
            config.prompt_max_bytes
        ));
    }
    Ok(prompt.to_string())
}

/// One agent turn on the stored model path of one sandbox. The answer
/// streams. The metadata headers name the path, its service, its address and
/// its protocol, so the page never guesses them.
/// The catalog name of the Workers AI binding model in the agent host.
const AGENT_BINDING_MODEL: &str = "workers-ai-binding";

async fn run_chat(
    env: &Env,
    config: &DemoConfig,
    path: ModelPath,
    deployment: sandbox::Deployment,
    id: &foundation_sandbox::shared::ids::SandboxId,
    name: &str,
    prompt: String,
) -> worker::Result<Response> {
    let model = path.model_name(config);
    let delivery = deployment.text_delivery(path);
    // The delivery is part of the instance name, so a row that changes mode
    // starts a new instance instead of keeping the old stored mode.
    let instance = format!("{}-{}", id.as_str(), delivery.as_str());
    let target = match (deployment, path) {
        (sandbox::Deployment::Do, ModelPath::LocalGguf) => {
            return error_response(400, "the local model requires a sandbox container");
        }
        (sandbox::Deployment::Do, _) => Some(do_agent::Target::Object(id.as_str())),
        (sandbox::Deployment::Container, ModelPath::LocalGguf) => {
            Some(do_agent::Target::Container(id))
        }
        _ => None,
    };
    let framing = if target.is_some() {
        "json-lines"
    } else {
        "text"
    };
    if deployment != sandbox::Deployment::WorkerLocal {
        if let Err(message) = sandbox::touch(env, id, config).await {
            let response = error_response(404, &format!("the sandbox is stopped: {message}"))?;
            return with_chat_headers(response, path, config, &model, id, name, delivery, framing);
        }
    }
    if let Some(target) = target {
        let agent_model = match path {
            ModelPath::WorkersAi => AGENT_BINDING_MODEL,
            ModelPath::OpenRouter => "openrouter",
            ModelPath::LocalGguf => crate::container_agent::MODEL_NAME,
        };
        if path == ModelPath::LocalGguf {
            if let Err(message) = crate::container_agent::wait_ready(env, config, id).await {
                let response = error_response(503, &message)?;
                return with_chat_headers(
                    response, path, config, &model, id, name, delivery, framing,
                );
            }
        }
        // The instance can already exist after a previous turn.
        let create = do_agent::create(env, config, target, &instance, agent_model, delivery).await;
        let response = match do_agent::chat(env, config, target, &instance, &prompt).await {
            Ok(response) => response,
            Err(message) => {
                let detail = match create {
                    Ok(_) => message,
                    Err(create_error) => format!("{create_error}; {message}"),
                };
                error_response(503, &detail)?
            }
        };
        return with_chat_headers(response, path, config, &model, id, name, delivery, framing);
    }
    let result = match path {
        ModelPath::WorkersAi => agent::workers_ai_turn(env, config, &prompt).await,
        ModelPath::OpenRouter => agent::openrouter_turn(env, config, &prompt).await,
        ModelPath::LocalGguf => {
            return error_response(400, "the local model requires a sandbox container")
        }
    };
    match result {
        Ok(response) => {
            with_chat_headers(response, path, config, &model, id, name, delivery, framing)
        }
        Err(message) => {
            let response = error_response(503, &message)?;
            with_chat_headers(response, path, config, &model, id, name, delivery, framing)
        }
    }
}

/// Adds the model and sandbox metadata headers to one chat response.
fn with_chat_headers(
    response: Response,
    path: ModelPath,
    config: &DemoConfig,
    model: &str,
    id: &foundation_sandbox::shared::ids::SandboxId,
    name: &str,
    delivery: TextDelivery,
    framing: &str,
) -> worker::Result<Response> {
    let headers = response.headers();
    headers.set("x-ewe-model-path", path.as_str())?;
    headers.set("x-ewe-text-delivery", delivery.as_str())?;
    headers.set("x-ewe-text-framing", framing)?;
    headers.set("x-ewe-model", model)?;
    headers.set("x-ewe-model-service", path.service())?;
    headers.set("x-ewe-model-address", &path.address(config))?;
    headers.set("x-ewe-model-protocol", path.protocol(config))?;
    headers.set("x-ewe-sandbox-id", id.as_str())?;
    headers.set("x-ewe-sandbox-name", name)?;
    Ok(response)
}

/// The note that every Worker-local answer carries.
const WORKER_LOCAL_NOTE: &str =
    "the record lives in this Worker isolate; a restart or a new isolate loses it";

/// `POST /api/worker-local/sandboxes`: creates one Worker-local sandbox.
async fn worker_local_create(env: &Env, config: &DemoConfig) -> worker::Result<Response> {
    match worker_local::create(env, config).await {
        Ok(info) => Response::from_json(&json!({
            "deployment": worker_local::DEPLOYMENT_VALUE,
            "sandbox": info,
            "note": WORKER_LOCAL_NOTE,
        })),
        Err(message) => error_response(409, &message),
    }
}

/// `POST /api/worker-local/roundtrip`: creates a Worker-local sandbox, reads it
/// back and runs one command, all in this request. A Worker may answer two
/// requests in two isolates, so one request proves the record.
async fn worker_local_roundtrip(_env: &Env, config: &DemoConfig) -> worker::Result<Response> {
    match worker_local::roundtrip(config).await {
        Ok(result) => {
            let same_id = result.created.id == result.read_back.id;
            let driver = result.read_back.driver;
            let state = result.read_back.state;
            Response::from_json(&json!({
                "deployment": worker_local::DEPLOYMENT_VALUE,
                "created": result.created,
                "read_back": result.read_back,
                "same_id": same_id,
                "driver": driver,
                "state": state,
                "command_error": result.command_error,
                "note": WORKER_LOCAL_NOTE,
            }))
        }
        Err(message) => error_response(502, &message),
    }
}

/// `GET /api/worker-local/sandboxes`: lists the Worker-local sandboxes.
async fn worker_local_list(_env: &Env, config: &DemoConfig) -> worker::Result<Response> {
    match worker_local::list(config).await {
        Ok(sandboxes) => Response::from_json(&json!({
            "deployment": worker_local::DEPLOYMENT_VALUE,
            "count": sandboxes.len(),
            "sandboxes": sandboxes,
            "note": WORKER_LOCAL_NOTE,
        })),
        Err(message) => error_response(502, &message),
    }
}

/// `GET /api/worker-local/sandboxes/<id>`: reads one Worker-local sandbox back.
async fn worker_local_get(_env: &Env, config: &DemoConfig, id: &str) -> worker::Result<Response> {
    let id = match parse_id(id) {
        Ok(id) => id,
        Err(response) => return response,
    };
    match worker_local::get(config, &id).await {
        Ok(info) => Response::from_json(&json!({
            "deployment": worker_local::DEPLOYMENT_VALUE,
            "sandbox": info,
        })),
        Err(message) => error_response(404, &message),
    }
}

/// `POST /api/worker-local/sandboxes/<id>/exec`: runs one command. The
/// Worker-local substrate has no container, so the call answers the typed
/// `NoContainer` error.
async fn worker_local_exec(
    request: &mut Request,
    _env: &Env,
    config: &DemoConfig,
    id: &str,
) -> worker::Result<Response> {
    let id = match parse_id(id) {
        Ok(id) => id,
        Err(response) => return response,
    };
    let body: ExecBody = match json_body(request, config.command_max_bytes * 4).await {
        Ok(body) => body,
        Err(message) => return error_response(400, &message),
    };
    let argv = match body.argv {
        Some(argv) => argv,
        None => match body.command {
            Some(command) => split_command(&command),
            None => return error_response(400, "send `command` or `argv`"),
        },
    };
    match worker_local::run_command(config, &id, argv).await {
        Ok(()) => Response::from_json(&json!({ "deployment": worker_local::DEPLOYMENT_VALUE })),
        Err(message) => json_status(
            409,
            json!({ "error": message, "typed_error": "NoContainer" }),
        ),
    }
}

/// The body of a `POST /api/do-agent/*` call.
#[derive(Deserialize)]
struct DoAgentBody {
    /// The agent Durable Object name. Default `agent-proof`.
    #[serde(default, rename = "do")]
    do_name: Option<String>,
    /// The instance name. Default `chat`.
    #[serde(default)]
    instance: Option<String>,
    /// The catalog model name. Default `openrouter`.
    #[serde(default)]
    model: Option<String>,
    /// The prompt of one turn.
    #[serde(default)]
    prompt: Option<String>,
}

impl DoAgentBody {
    fn do_name(&self) -> &str {
        self.do_name.as_deref().unwrap_or("agent-proof")
    }

    fn instance(&self) -> &str {
        self.instance.as_deref().unwrap_or("chat")
    }

    fn model(&self) -> &str {
        self.model.as_deref().unwrap_or("openrouter")
    }
}

/// `POST /api/do-agent/capabilities`: `GetCapabilities` on the agent runtime
/// inside its Durable Object.
async fn do_agent_capabilities(
    request: &mut Request,
    env: &Env,
    config: &DemoConfig,
) -> worker::Result<Response> {
    let body: DoAgentBody = match json_body(request, config.control_body_max_bytes).await {
        Ok(body) => body,
        Err(message) => return error_response(400, &message),
    };
    match do_agent::capabilities(env, config, do_agent::Target::Object(body.do_name())).await {
        Ok(answer) => Response::from_json(&json!({
            "deployment": "do-agent",
            "do": body.do_name(),
            "capabilities": answer,
        })),
        Err(message) => error_response(502, &message),
    }
}

/// `POST /api/do-agent/create`: `CreateInstance` on the agent runtime inside
/// its Durable Object.
async fn do_agent_create(
    request: &mut Request,
    env: &Env,
    config: &DemoConfig,
) -> worker::Result<Response> {
    let body: DoAgentBody = match json_body(request, config.control_body_max_bytes).await {
        Ok(body) => body,
        Err(message) => return error_response(400, &message),
    };
    match do_agent::create(
        env,
        config,
        do_agent::Target::Object(body.do_name()),
        body.instance(),
        body.model(),
        TextDelivery::Delta,
    )
    .await
    {
        Ok(answer) => Response::from_json(&json!({
            "deployment": "do-agent",
            "do": body.do_name(),
            "instance": answer,
        })),
        Err(message) => error_response(502, &message),
    }
}

/// `POST /api/do-agent/chat`: `ChatStream` on the agent runtime inside the
/// agent Durable Object. The answer text streams.
async fn do_agent_chat(
    request: &mut Request,
    env: &Env,
    config: &DemoConfig,
) -> worker::Result<Response> {
    let body: DoAgentBody = match json_body(request, config.control_body_max_bytes).await {
        Ok(body) => body,
        Err(message) => return error_response(400, &message),
    };
    let Some(prompt) = body
        .prompt
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
    else {
        return error_response(400, "send `prompt`");
    };
    if prompt.len() > config.prompt_max_bytes {
        return error_response(400, "the prompt is too long");
    }
    match do_agent::chat(
        env,
        config,
        do_agent::Target::Object(body.do_name()),
        body.instance(),
        prompt,
    )
    .await
    {
        Ok(response) => {
            let headers = response.headers();
            headers.set("x-ewe-deployment", "do-agent")?;
            headers.set("x-ewe-agent-do", body.do_name())?;
            headers.set("x-ewe-agent-instance", body.instance())?;
            // One JSON line per turn event, so a replacing page tab sees each
            // event boundary.
            headers.set("x-ewe-text-framing", "json-lines")?;
            Ok(response)
        }
        Err(message) => error_response(502, &message),
    }
}

/// Reads one bounded JSON body.
async fn json_body<T: for<'de> Deserialize<'de>>(
    request: &mut Request,
    max: usize,
) -> Result<T, String> {
    let bytes = read_body(request, max).await?;
    serde_json::from_slice(&bytes).map_err(|error| format!("the JSON body: {error}"))
}

/// Reads one bounded body.
async fn read_body(request: &mut Request, max: usize) -> Result<Vec<u8>, String> {
    let mut stream = request
        .stream()
        .map_err(|error| format!("the request body: {error}"))?;
    let mut body = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|error| format!("the request body: {error}"))?;
        if body.len().saturating_add(chunk.len()) > max {
            return Err(format!("the body is larger than {max} bytes"));
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

/// A command line as an argument vector. It runs no shell, so a quoting
/// character is a literal part of an argument.
fn split_command(command: &str) -> Vec<String> {
    command
        .split_whitespace()
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

/// Checks a guest path of a file write or read.
fn check_path(path: &str) -> Result<(), String> {
    if path.trim().is_empty() {
        return Err("the path is empty".to_string());
    }
    if path.len() > 1_024 {
        return Err("the path is longer than 1024 bytes".to_string());
    }
    if path.contains('\0') {
        return Err("the path holds a NUL byte".to_string());
    }
    Ok(())
}

/// One sandbox identifier, or the error response.
fn parse_id(
    id: &str,
) -> Result<foundation_sandbox::shared::ids::SandboxId, worker::Result<Response>> {
    id.parse()
        .map_err(|_| error_response(400, "the sandbox identifier is not valid"))
}

/// Adds the sandbox identifier header.
fn with_id(
    response: Response,
    id: &foundation_sandbox::shared::ids::SandboxId,
) -> worker::Result<Response> {
    response.headers().set("x-ewe-sandbox-id", id.as_str())?;
    Ok(response)
}

/// One streamed response with a status of 200.
fn streamed<S>(stream: S, content_type: &str) -> worker::Result<Response>
where
    S: futures::Stream<Item = Result<Vec<u8>, worker::Error>> + 'static,
{
    let response = Response::from_stream(stream)?.with_status(200);
    let headers = worker::Headers::new();
    headers.set("content-type", content_type)?;
    Ok(response.with_headers(headers))
}

/// One JSON error response.
fn error_response(status: u16, message: &str) -> worker::Result<Response> {
    json_status(status, json!({ "error": message }))
}

/// One JSON response with a status.
fn json_status(status: u16, body: serde_json::Value) -> worker::Result<Response> {
    Response::from_json(&body).map(|response| response.with_status(status))
}

/// The 404 answer of an unknown route.
fn not_found() -> worker::Result<Response> {
    error_response(404, "not found")
}
