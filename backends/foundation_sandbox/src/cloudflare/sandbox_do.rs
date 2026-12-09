//! The Durable Object of one container sandbox.

use std::str::FromStr;
use std::sync::Arc;

use foundation_connectrpc::CancelSignal;
use foundation_context::env::EntropySourceExt;
use foundation_context::Ctx;
use futures::lock::Mutex;
use futures::StreamExt as _;
use worker::wasm_bindgen::{closure::Closure, JsCast as _};
use worker::web_sys::AbortSignal;

use crate::shared::cloudflare::{
    is_create_path, CloudflareConfig, CloudflareHost, DoControlPlane, GuestServiceLaunch,
    SandboxIndex, SendStream,
};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::ids::SandboxId;
use crate::shared::limits::SandboxLimits;
use crate::shared::Secret;

use super::http::{simple_request, worker_response};
use super::index_do::WorkerSandboxIndex;
use super::{
    connect_error_response, read_bounded_body, worker_error_from_sandbox, SANDBOX_ID_HEADER,
};

/// Keeps the request listener alive while the response stream can run.
struct RequestAbort {
    signal: AbortSignal,
    callback: Closure<dyn FnMut()>,
}

impl RequestAbort {
    fn new(signal: AbortSignal, cancel: &CancelSignal) -> worker::Result<Self> {
        let callback = Closure::wrap(Box::new({
            let cancel = CancelSignal::clone(cancel);
            move || cancel.cancel()
        }) as Box<dyn FnMut()>);
        signal.add_event_listener_with_callback("abort", callback.as_ref().unchecked_ref())?;
        if signal.aborted() {
            cancel.cancel();
        }
        Ok(Self { signal, callback })
    }
}

impl Drop for RequestAbort {
    fn drop(&mut self) {
        if self
            .signal
            .remove_event_listener_with_callback("abort", self.callback.as_ref().unchecked_ref())
            .is_err()
        {
            tracing::warn!("cannot remove the Create abort listener");
        }
    }
}

/// The control plane behavior that a sandbox Durable Object exports.
pub struct SandboxObject {
    env: worker::Env,
    control: Mutex<Option<Arc<DoControlPlane>>>,
    state: worker::State,
    ctx: Ctx,
    limits: SandboxLimits,
}

impl SandboxObject {
    /// Use the state, environment, context, and limits of the exporting Worker.
    #[must_use]
    pub fn new(state: worker::State, env: worker::Env, ctx: Ctx, limits: SandboxLimits) -> Self {
        Self {
            state,
            env,
            ctx,
            limits,
            control: Mutex::new(None),
        }
    }

    /// Read the Durable Object state for a project-owned handler.
    #[must_use]
    pub fn state(&self) -> &worker::State {
        &self.state
    }

    /// Handle a request to the sandbox control plane.
    ///
    /// # Errors
    /// Returns an error when the Worker cannot read or write the request.
    pub async fn fetch(&self, mut request: worker::Request) -> worker::Result<worker::Response> {
        let header = request.headers().get(SANDBOX_ID_HEADER)?;
        let id = match header.as_deref().map(SandboxId::from_str) {
            Some(Ok(id)) => id,
            Some(Err(error)) => return self.error_response(&request, &[], error),
            None => {
                return self.error_response(
                    &request,
                    &[],
                    SandboxError::InvalidSpec {
                        field: "sandbox_id".to_string(),
                        reason: format!("the {SANDBOX_ID_HEADER} header is absent"),
                    },
                )
            }
        };
        let limit = self.limits.max_message_bytes;
        let body = match read_bounded_body(&mut request, limit).await {
            Ok(body) => body,
            Err(error) => {
                return self.error_response(&request, &[], error.current_context().clone())
            }
        };
        let parts = simple_request(&request, &body)?;
        let control = match self.control(Some(id.clone())).await {
            Ok(Some(control)) => control,
            Ok(None) => {
                return self.error_response(
                    &request,
                    &body,
                    SandboxError::NotFound {
                        what: "sandbox".to_string(),
                    },
                );
            }
            Err(error) => {
                return self.error_response(&request, &body, error.current_context().clone());
            }
        };
        let parts = if is_create_path(&request.path()) {
            let cancel = CancelSignal::default();
            let abort = RequestAbort::new(request.inner().signal(), &cancel)?;
            if let Err(error) = control.arm_create_expiry(cancel.clone()).await {
                return self.error_response(&request, &body, error.current_context().clone());
            }
            let mut response = control.handle_with_cancel(parts, cancel).await;
            response.body = Box::pin(SendStream::new(response.body.map(move |item| {
                let _listener = &abort;
                item
            })));
            response
        } else {
            control.handle(parts).await
        };
        // The Durable Object console line makes the next failing run show that
        // the request reached this object and which status it answered.
        worker::console_log!("sandbox {} {} -> {}", id, request.path(), parts.status);
        worker_response(parts)
    }

    /// Handle the control plane alarm.
    ///
    /// # Errors
    /// Returns an error when the object cannot open the control plane.
    pub async fn alarm(&self) -> worker::Result<worker::Response> {
        let Some(control) = self
            .control(None)
            .await
            .map_err(worker_error_from_sandbox)?
        else {
            return worker::Response::empty();
        };
        control.on_alarm().await;
        worker::Response::empty()
    }

    fn error_response(
        &self,
        request: &worker::Request,
        body: &[u8],
        error: SandboxError,
    ) -> worker::Result<worker::Response> {
        connect_error_response(request, body, error, self.limits.max_error_message)
    }

    /// The one control plane of this object, built on the first request.
    ///
    /// `id` is `Some` on a request and `None` on an alarm. On an alarm with no
    /// stored identifier there is nothing to do, so the result is `None`.
    async fn control(&self, id: Option<SandboxId>) -> SandboxResult<Option<Arc<DoControlPlane>>> {
        let mut cell = self.control.lock().await;
        if let Some(control) = cell.as_ref() {
            return Ok(Some(Arc::clone(control)));
        }
        let index: Arc<dyn SandboxIndex> = Arc::new(WorkerSandboxIndex::new(self.env.clone()));
        let name = id
            .as_ref()
            .map_or_else(|| "sandbox".to_string(), ToString::to_string);
        let mut config = CloudflareConfig::new()
            .with_name(name)
            .with_idle_timeout(idle_timeout(&self.env));
        if let Ok(value) = self.env.var("SANDBOX_STREAM_MAX_DURATION_SECONDS") {
            // The Worker timer accepts a signed 32-bit millisecond delay.
            let max_seconds = u64::from(i32::MAX.unsigned_abs()) / 1000;
            let seconds = value
                .to_string()
                .trim()
                .parse::<u64>()
                .ok()
                .filter(|seconds| (1..=max_seconds).contains(seconds))
                .ok_or_else(|| SandboxError::InvalidSpec {
                    field: "SANDBOX_STREAM_MAX_DURATION_SECONDS".to_string(),
                    reason: format!("must be between 1 and {max_seconds}"),
                })?;
            config = config.with_stream_max_duration(std::time::Duration::from_secs(seconds));
        }
        config.guest_service = self.guest_service().await?;
        let host = CloudflareHost::from_state(&self.state, index, config)?;
        let opened = DoControlPlane::open(self.ctx.clone(), host, id, self.limits.clone()).await?;
        let Some(control) = opened else {
            return Ok(None);
        };
        let control = Arc::new(control);
        *cell = Some(Arc::clone(&control));
        Ok(Some(control))
    }

    async fn guest_service(&self) -> SandboxResult<Option<GuestServiceLaunch>> {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let Ok(path) = self.env.var("SANDBOX_GUEST_SERVICE_MANIFEST") else {
            return Ok(None);
        };
        let required = |name| {
            self.env
                .var(name)
                .map(|value| value.to_string())
                .map_err(|error| SandboxError::Io {
                    op: name.into(),
                    message: error.to_string(),
                })
        };
        let label = required("SANDBOX_GUEST_SERVICE_LABEL")?;
        let value = required("SANDBOX_GUEST_SERVICE_VALUE")?;
        let manifest = path.to_string();
        let storage = self.state.storage();
        let storage_error = |error: worker::Error| SandboxError::Io {
            op: "store the guest service credential".into(),
            message: error.to_string(),
        };
        let key = "guest_service_credential";
        let token = if let Some(token) = storage.get::<String>(key).await.map_err(storage_error)? {
            token
        } else {
            let env = self
                .ctx
                .require_env()
                .map_err(|_| SandboxError::HostNotConfigured)?;
            let bytes = env
                .entropy()
                .fill_new::<32>()
                .map_err(|error| SandboxError::Io {
                    op: "generate the guest service credential".into(),
                    message: error.to_string(),
                })?;
            let mut token = String::with_capacity(bytes.len() * 2);
            for byte in bytes {
                token.push(char::from(HEX[usize::from(byte >> 4)]));
                token.push(char::from(HEX[usize::from(byte & 0x0f)]));
            }
            storage.put(key, &token).await.map_err(storage_error)?;
            token
        };
        Ok(Some(GuestServiceLaunch {
            label,
            value,
            manifest,
            credential: Secret::new(token),
        }))
    }
}

/// The idle timeout of one sandbox, from `SANDBOX_IDLE_TIMEOUT_SECONDS`.
///
/// Default 600 s: the default `sleepAfter` of `@cloudflare/containers`. The
/// demo sets a shorter value, so the clean stop wins the race with the
/// container sleep (#1321). A value below 10 s is ignored.
fn idle_timeout(env: &worker::Env) -> std::time::Duration {
    let default = std::time::Duration::from_secs(600);
    let Ok(value) = env.var("SANDBOX_IDLE_TIMEOUT_SECONDS") else {
        return default;
    };
    match value.to_string().trim().parse::<u64>() {
        Ok(seconds) if seconds >= 10 => std::time::Duration::from_secs(seconds),
        _ => default,
    }
}
