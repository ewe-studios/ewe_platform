//! The Cloudflare Worker of the foundation sandbox platform (spec 77 feature 08).
//!
//! The entry checks the bearer token, reads the request body under the message
//! cap, routes the request, and forwards it to the Durable Object (DO) of the
//! sandbox. It returns the DO response unchanged, so an `Exec` frame reaches
//! the caller before the command ends.
//!
//! The crate holds no sandbox logic: the state checks, the retries and the
//! container calls are in `foundation_sandbox`.

#[cfg(feature = "entry")]
mod access;
#[cfg(feature = "agent")]
mod agent_do;
mod classes;
mod index_do;
mod sandbox_do;

use std::sync::OnceLock;

#[cfg(feature = "agent")]
use foundation_ai_agentrpc::core::paths::is_agent_path;
#[cfg(feature = "agent")]
use foundation_ai_agentrpc::host::worker::do_client::FORWARDED_PRINCIPAL_HEADER;
use foundation_context::env::{Timer, TimerFuture};
use foundation_context::Ctx;
use foundation_core::valtron::{initialize_pool, PoolGuard};
use foundation_sandbox::cloudflare::read_bounded_body;
use foundation_sandbox::host_client::HostIdentity;
use foundation_sandbox::shared::cloudflare::routing::{
    forwards_request_abort, is_workload_stage_path,
};
use foundation_sandbox::shared::cloudflare::workload::{WorkloadOwner, WORKLOAD_OWNER_HEADER};
use foundation_sandbox::shared::cloudflare::{route, RouteTarget};
use foundation_sandbox::shared::control::authorize;
use foundation_sandbox::shared::driver::{Capabilities, HostCheck, HostReport};
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::ids::{DriverId, SandboxId};
use foundation_sandbox::shared::limits::SandboxLimits;
use foundation_sandbox::shared::personal_host::PersonalHostKey;
use foundation_sandbox::shared::rpc::messages::ProbeResponse;
use foundation_sandbox::shared::spec::{GuestArch, RootMode};
use foundation_sandbox::shared::worker_workload::WorkerPublicationDestination;
use foundation_sandbox::shared::workload_capabilities::{
    ProgramWorkloadCapability, WorkerWorkloadFormat, WorkloadCapabilities,
};
use foundation_sandbox::shared::Secret;
use worker::wasm_bindgen::{JsCast, JsValue};
use worker::Env;
use worker::{Request, Response};

#[cfg(feature = "agent")]
pub use agent_do::AgentDo;
pub use foundation_sandbox::cloudflare::{
    WorkerSandboxIndex, INDEX_BINDING, INDEX_PREFIX, LIST_PATH, SANDBOX_BINDING, SANDBOX_ID_HEADER,
};
pub use index_do::SandboxIndexDo;
pub use sandbox_do::{AlternateSandboxDo, SandboxDo};

/// The binding of the agent instance Durable Object.
pub const AGENT_BINDING: &str = "AGENT_RUNTIME";
pub use foundation_sandbox::cloudflare::SANDBOX_TOKEN_SECRET;

static CTX: OnceLock<Ctx> = OnceLock::new();
static POOL: OnceLock<PoolGuard> = OnceLock::new();

/// The `Ctx` of this isolate.
///
/// The entry builds the effect bundle. The control plane waits on its timer for
/// a boot deadline, a stop grace and a stream limit, so a Worker with no timer
/// cannot create or stop a sandbox. Without these waits a create fails with
/// `HostNotConfigured`.
///
/// # Panics
/// When the timer or the entropy source of the bundle does not build. A Worker
/// cannot work without the bundle, so the entry stops on the first request.
pub(crate) fn ctx() -> Ctx {
    CTX.get_or_init(|| {
        POOL.get_or_init(|| initialize_pool(42, None));
        let ctx = Ctx::host();
        let env = foundation_core::env::wasm(&ctx)
            .expect("the effect environment of the Worker builds")
            .with_timer(std::sync::Arc::new(JsTimer) as std::sync::Arc<dyn Timer>);
        ctx.store(env);
        ctx
    })
    .clone()
}

/// The timer of the Worker: one JavaScript `setTimeout`.
///
/// Why: a wait on the executor's wasm timer drives the valtron engine from
/// inside the poll. A task that waits inside another engine task then re-enters
/// it (issue #1125). A host timer wakes the task from the JavaScript event loop,
/// so the engine is never driven from inside a poll.
struct JsTimer;

impl Timer for JsTimer {
    fn sleep_until(&self, ctx: Ctx, deadline: foundation_compact::Instant) -> TimerFuture {
        let wait = deadline.saturating_duration_since(ctx.clock().now());
        Box::pin(foundation_compact::SendWrapper::new(async move {
            let global = worker::js_sys::global();
            let promise = worker::js_sys::Promise::new(&mut |resolve, _reject| {
                let Some(set_timeout) =
                    worker::js_sys::Reflect::get(&global, &JsValue::from_str("setTimeout"))
                        .ok()
                        .and_then(|value| value.dyn_into::<worker::js_sys::Function>().ok())
                else {
                    // No host timer: complete at once rather than hang.
                    let _ = resolve.call0(&JsValue::UNDEFINED);
                    return;
                };
                let millis = u32::try_from(wait.as_millis())
                    .unwrap_or(u32::MAX)
                    .min(u32::try_from(i32::MAX).unwrap_or(u32::MAX));
                let _ = set_timeout.call2(&global, &resolve, &JsValue::from_f64(f64::from(millis)));
            });
            let _ = worker::js_sys::futures::JsFuture::from(promise).await;
        }))
    }
}

/// The limits of this Worker.
pub(crate) fn limits() -> SandboxLimits {
    SandboxLimits::default()
}

#[cfg(feature = "entry")]
/// Handle requests to the standalone Worker.
///
/// # Errors
/// Returns an error if the Worker cannot write a response.
#[worker::event(fetch)]
pub async fn fetch(
    request: Request,
    env: Env,
    _context: worker::Context,
) -> worker::Result<Response> {
    match env.var("EWE_SANDBOX_ACCESS_MODE") {
        Err(_) => handle_authenticated(request, env).await,
        Ok(value) if value.to_string() == "personal" => access::handle(request, env).await,
        Ok(_) => Response::error("unsupported Worker authentication mode", 503),
    }
}

/// Handle a request with the Worker sandbox token.
///
/// # Errors
/// Returns an error if the Worker cannot write a response.
pub async fn handle_authenticated(mut request: Request, env: Env) -> worker::Result<Response> {
    console_error_panic_hook::set_once();
    let _ = ctx();

    if foundation_sandbox::cloudflare::personal_host_binding(&env).is_err() {
        return Response::error("invalid Worker identity", 503);
    }
    let token = match env.secret(SANDBOX_TOKEN_SECRET) {
        Ok(token) => Secret::new(token.to_string()),
        Err(error) => {
            return connect_error_response(
                &request,
                &[],
                SandboxError::Io {
                    op: "worker secret".to_string(),
                    message: error.to_string(),
                },
            )
        }
    };
    let header = request.headers().get("authorization")?;
    if let Err(error) = authorize(header.as_deref(), &token) {
        return connect_error_response(&request, &[], error.current_context().clone());
    }
    let exec_caller = foundation_sandbox::shared::cloudflare::routing::EXEC_CALLER_HEADER;
    if request.headers().has(WORKLOAD_OWNER_HEADER)? || request.headers().has(exec_caller)? {
        request = request.clone_mut()?;
        let headers = request.headers_mut()?;
        headers.delete(WORKLOAD_OWNER_HEADER)?;
        headers.delete(exec_caller)?;
    }
    handle_authorized(request, env, None).await
}

async fn handle_authorized(
    mut request: Request,
    env: Env,
    owner: Option<&WorkloadOwner>,
) -> worker::Result<Response> {
    #[cfg(feature = "agent")]
    if is_agent_path(&request.path()) {
        let principal = env.var("AGENT_RPC_LOCAL_PRINCIPAL")?.to_string();
        let mut request = request.clone_mut()?;
        let headers = request.headers_mut()?;
        let private_headers: Vec<_> = headers
            .entries()
            .map(|(name, _)| name)
            .filter(|name| name.starts_with("ewe-forwarded-"))
            .collect();
        for name in private_headers {
            headers.delete(&name)?;
        }
        headers.set(FORWARDED_PRINCIPAL_HEADER, &principal)?;
        let stub = env.durable_object(AGENT_BINDING)?.get_by_name(&principal)?;
        return stub.fetch_with_request(request).await;
    }

    if owner.is_none()
        && env.var("EWE_SANDBOX_ACCESS_MODE").is_ok()
        && (is_workload_stage_path(&request.path())
            || request.path().ends_with("/WorkloadPreflight"))
    {
        return connect_error_response(&request, &[], SandboxError::Unauthorized);
    }
    if let Some(owner) = owner {
        request
            .headers_mut()?
            .set(WORKLOAD_OWNER_HEADER, &serde_json::to_string(owner)?)?;
    }

    if is_workload_stage_path(&request.path()) {
        let id = SandboxId::generate(&ctx());
        let stub = foundation_sandbox::cloudflare::sandbox_object_stub(
            &env,
            SANDBOX_BINDING,
            id.as_str(),
        )?;
        let mut request = request.clone_mut()?;
        request.headers_mut()?.set(SANDBOX_ID_HEADER, id.as_str())?;
        return stub.fetch_with_request(request).await;
    }

    let create_scope = if foundation_sandbox::shared::cloudflare::is_create_path(&request.path()) {
        match creation_scope(&env, &mut request, owner) {
            Ok(scope) => scope,
            Err(error) => {
                return connect_error_response(&request, &[], error.current_context().clone())
            }
        }
    } else {
        None
    };
    let limit = limits().max_message_bytes;
    let body = match read_bounded_body(&mut request, limit).await {
        Ok(body) => body,
        Err(error) => {
            return connect_error_response(&request, &[], error.current_context().clone())
        }
    };

    // Step 3: route.
    let target = match route(&request.path(), &body) {
        Ok(target) => target,
        Err(error) => {
            return connect_error_response(&request, &body, error.current_context().clone())
        }
    };

    // Step 4: the target.
    match target {
        RouteTarget::Probe => probe_response(&env),
        RouteTarget::List
        | RouteTarget::WorkloadPreflight
        | RouteTarget::WorkerCleanup
        | RouteTarget::TaskHistory => {
            forward(&env, INDEX_BINDING, "index", &request, &body, None).await
        }
        RouteTarget::NewSandbox => {
            let binding = match classes::select(&env, &body) {
                Ok(binding) => binding,
                Err(error) => {
                    return connect_error_response(&request, &body, error.current_context().clone())
                }
            };
            let keyed = create_scope.is_some();
            let id = create_scope
                .map_or_else(|| SandboxId::generate(&ctx()), |scope| scope.id().clone());
            if keyed {
                if let Err(error) = classes::reserve_keyed(&env, &id, binding).await {
                    return connect_error_response(
                        &request,
                        &body,
                        error.current_context().clone(),
                    );
                }
            } else if binding == classes::ALTERNATE_BINDING {
                if let Err(error) = classes::reserve(&env, &id).await {
                    return connect_error_response(
                        &request,
                        &body,
                        error.current_context().clone(),
                    );
                }
            }
            forward(&env, binding, id.as_str(), &request, &body, Some(&id)).await
        }
        RouteTarget::WorkloadStatus(id) => {
            forward(
                &env,
                SANDBOX_BINDING,
                id.as_str(),
                &request,
                &body,
                Some(&id),
            )
            .await
        }
        RouteTarget::WorkloadActivate(id)
        | RouteTarget::Sandbox(id)
        | RouteTarget::Container(id) => {
            // Step 5: forward and return the response as it is. A container
            // call reaches the same Durable Object as a scoped sandbox call.
            let binding = match classes::binding(&env, &id).await {
                Ok(binding) => binding,
                Err(error) => {
                    return connect_error_response(&request, &body, error.current_context().clone())
                }
            };
            let response = forward(&env, binding, id.as_str(), &request, &body, Some(&id)).await?;
            if response.status_code() == 404 {
                // A scoped call to a sandbox whose DO has no record removes the
                // stale index entry (invariant I6).
                remove_index_entry(&env, &id).await;
            }
            // The response body stays in the Durable Object that made it. A
            // re-wrap here moves the body drain out of that object's request
            // context, and the local runtime then refuses its container and
            // storage input/output as cross-Durable-Object I/O (issue #1515).
            // The Durable Object itself removes its index entry on a stream
            // error, so no entry-side wrap is needed.
            Ok(response)
        }
    }
}

/// Select the owner and operation identity before routing a Create request.
fn creation_scope(
    env: &Env,
    request: &mut Request,
    access_owner: Option<&WorkloadOwner>,
) -> foundation_sandbox::shared::error::SandboxResult<
    Option<foundation_sandbox::shared::cloudflare::accepted_create::CreateScope>,
> {
    use foundation_sandbox::host_client::HOST_IDENTITY_BINDING;
    use foundation_sandbox::shared::cloudflare::accepted_create::{
        CreateScope, CREATE_CALLER_OWNED_HEADER, CREATE_RETRY_HEADER,
    };
    use foundation_sandbox::shared::ids::UploadId;

    let metadata = |error: worker::Error| SandboxError::Io {
        op: "read creation metadata".into(),
        message: error.to_string(),
    };
    let supplied = request
        .headers()
        .get(CREATE_RETRY_HEADER)
        .map_err(metadata)?;
    if let Some(caller_owned) = request
        .headers()
        .get(CREATE_CALLER_OWNED_HEADER)
        .map_err(metadata)?
    {
        if caller_owned != "1" || supplied.is_some() {
            return Err(SandboxError::InvalidSpec {
                field: CREATE_CALLER_OWNED_HEADER.into(),
                reason: "use 1 and omit the idempotency key".into(),
            }
            .into());
        }
        return Ok(None);
    }
    let token_owner;
    let owner = if let Some(owner) = access_owner {
        owner
    } else if env.var("EWE_SANDBOX_ACCESS_MODE").is_err() {
        let Ok(project) = env.var(HOST_IDENTITY_BINDING) else {
            return if supplied.is_some() {
                Err(SandboxError::HostNotConfigured.into())
            } else {
                Ok(None)
            };
        };
        let project = project.to_string().parse()?;
        let secret = Secret::new(
            env.secret(SANDBOX_TOKEN_SECRET)
                .map_err(metadata)?
                .to_string(),
        );
        token_owner = WorkloadOwner::from_bearer(project, &secret);
        &token_owner
    } else {
        return Err(SandboxError::Unauthorized.into());
    };
    let key = if let Some(key) = supplied {
        key.parse()?
    } else {
        let key = UploadId::generate(&ctx());
        *request = request.clone_mut().map_err(metadata)?;
        request
            .headers_mut()
            .map_err(metadata)?
            .set(CREATE_RETRY_HEADER, key.as_str())
            .map_err(metadata)?;
        key
    };
    CreateScope::new(owner, &key).map(Some)
}

/// Removes one index entry and logs a failure. A failure does not fail the call.
async fn remove_index_entry(env: &Env, id: &SandboxId) {
    let index = WorkerSandboxIndex::new(env.clone());
    if let Err(error) =
        foundation_sandbox::shared::cloudflare::SandboxIndex::remove(&index, id).await
    {
        worker::console_warn!("the stale index entry was not removed: {error}");
    }
}

fn connect_error_response(
    request: &Request,
    body: &[u8],
    error: SandboxError,
) -> worker::Result<Response> {
    foundation_sandbox::cloudflare::connect_error_response(
        request,
        body,
        error,
        limits().max_error_message,
    )
}

/// Read the verified personal host key.
#[cfg(feature = "entry")]
fn personal_host_key(
    env: &Env,
) -> worker::Result<foundation_sandbox::shared::personal_host::PersonalHostKey> {
    foundation_sandbox::cloudflare::personal_host_binding(env)?
        .ok_or_else(|| worker::Error::RustError("missing personal host bindings".into()))
}

fn named_workload_capabilities(
    env: &Env,
    host: Option<&PersonalHostKey>,
    project: Option<&HostIdentity>,
) -> worker::Result<WorkloadCapabilities> {
    if env.durable_object(SANDBOX_BINDING).is_err() || env.durable_object(INDEX_BINDING).is_err() {
        return Ok(WorkloadCapabilities::default());
    }

    let program = foundation_sandbox::cloudflare::program_runtime(env)?.map(|runtime| {
        ProgramWorkloadCapability {
            arch: GuestArch::X86_64,
            runtime,
        }
    });
    let can_publish = host.zip(project).is_some_and(|(host, project)| {
        env.var("AGENT_RPC_PUBLIC_URL").is_ok_and(|endpoint| {
            WorkerPublicationDestination::verify_plane(host, project, &endpoint.to_string()).is_ok()
        })
    });
    let workers = if can_publish {
        WorkerWorkloadFormat::ALL.to_vec()
    } else {
        Vec::new()
    };
    Ok(WorkloadCapabilities {
        program,
        workers,
        systemd: None,
    })
}

fn probe_response(env: &Env) -> worker::Result<Response> {
    let capabilities = Capabilities {
        rootfs_container_image: true,
        root_modes: vec![RootMode::Overlay],
        host_mounts: false,
        network_none: true,
        network_host: true,
        max_vcpus: 1,
        ..Capabilities::default()
    };
    let report = HostReport {
        driver: DriverId::CloudflareContainer,
        usable: true,
        checks: vec![
            HostCheck {
                name: "container_binding".to_string(),
                ok: true,
                message: "the Durable Object has a container".to_string(),
            },
            HostCheck {
                name: "worker_version".to_string(),
                ok: true,
                message: foundation_sandbox::VERSION.to_string(),
            },
        ],
        capabilities,
    };
    let host_identity = env
        .var(foundation_sandbox::host_client::HOST_IDENTITY_BINDING)
        .ok()
        .map(|value| value.to_string().parse())
        .transpose()
        .map_err(|error: SandboxError| worker::Error::RustError(error.to_string()))?;
    let personal_host = foundation_sandbox::cloudflare::personal_host_binding(env)?;
    let workload_capabilities =
        named_workload_capabilities(env, personal_host.as_ref(), host_identity.as_ref())?;
    Response::from_json(&ProbeResponse {
        reports: vec![report],
        host_identity,
        personal_host,
        guest_arch: Some(GuestArch::X86_64),
        workload_capabilities: Some(workload_capabilities),
    })
}

/// Forwards one request to a Durable Object and returns its response.
async fn forward(
    env: &Env,
    binding: &str,
    name: &str,
    request: &Request,
    body: &[u8],
    sandbox_id: Option<&SandboxId>,
) -> worker::Result<Response> {
    let stub = if matches!(binding, SANDBOX_BINDING | classes::ALTERNATE_BINDING) {
        foundation_sandbox::cloudflare::sandbox_object_stub(env, binding, name)?
    } else {
        env.durable_object(binding)?.get_by_name(name)?
    };
    let headers = request.headers().clone();
    if let Some(id) = sandbox_id {
        headers.set(SANDBOX_ID_HEADER, id.as_str())?;
    }
    let init = worker::RequestInit::new();
    let mut init = init;
    init.with_method(request.method());
    init.with_headers(headers);
    if !body.is_empty() {
        let array = worker::js_sys::Uint8Array::from(body);
        init.with_body(Some(worker::wasm_bindgen::JsValue::from(array)));
    }
    let url = format!("https://sandbox.rpc{}", request.path());
    let forwarded = if forwards_request_abort(&request.path()) {
        let init = worker::web_sys::RequestInit::from(&init);
        init.set_signal(Some(&request.inner().signal()));
        Request::from(worker::web_sys::Request::new_with_str_and_init(
            &url, &init,
        )?)
    } else {
        Request::new_with_init(&url, &init)?
    };
    stub.fetch_with_request(forwarded).await
}
