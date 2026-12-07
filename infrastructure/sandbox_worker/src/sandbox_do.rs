//! The Durable Object of one container sandbox.

use std::str::FromStr;
use std::sync::Arc;

use foundation_sandbox::shared::cloudflare::{
    CloudflareConfig, CloudflareHost, DoControlPlane, SandboxIndex,
};
use foundation_sandbox::shared::error::{SandboxError, SandboxResult};
use foundation_sandbox::shared::ids::SandboxId;
use futures::lock::Mutex;

use crate::index_do::WorkerSandboxIndex;
use crate::{
    connect_error_response, ctx, limits, read_bounded_body, simple_request,
    worker_error_from_sandbox, worker_response, SANDBOX_ID_HEADER,
};

/// The Durable Object of one sandbox.
#[worker::durable_object]
pub struct SandboxDo {
    env: worker::Env,
    control: Mutex<Option<Arc<DoControlPlane>>>,
    state: worker::State,
}

impl worker::DurableObject for SandboxDo {
    fn new(state: worker::State, env: worker::Env) -> Self {
        Self {
            state,
            env,
            control: Mutex::new(None),
        }
    }

    async fn fetch(&self, mut request: worker::Request) -> worker::Result<worker::Response> {
        if request.path() == crate::agent_state::LEGACY_AGENT_STATE_PATH {
            return crate::agent_state::export(&self.state, &request);
        }
        let header = request.headers().get(SANDBOX_ID_HEADER)?;
        let id = match header.as_deref().map(SandboxId::from_str) {
            Some(Ok(id)) => id,
            Some(Err(error)) => return connect_error_response(&request, &[], error),
            None => {
                return connect_error_response(
                    &request,
                    &[],
                    SandboxError::InvalidSpec {
                        field: "sandbox_id".to_string(),
                        reason: format!("the {SANDBOX_ID_HEADER} header is absent"),
                    },
                )
            }
        };
        let limit = limits().max_message_bytes;
        let body = match read_bounded_body(&mut request, limit).await {
            Ok(body) => body,
            Err(error) => {
                return connect_error_response(&request, &[], error.current_context().clone())
            }
        };
        let parts = simple_request(&request, &body)?;
        let control = match self.control(Some(id.clone())).await {
            Ok(Some(control)) => control,
            Ok(None) => {
                return connect_error_response(
                    &request,
                    &body,
                    SandboxError::NotFound {
                        what: "sandbox".to_string(),
                    },
                );
            }
            Err(error) => {
                return connect_error_response(&request, &body, error.current_context().clone());
            }
        };
        let parts = control.handle(parts).await;
        // The Durable Object console line makes the next failing run show that
        // the request reached this object and which status it answered.
        worker::console_log!("sandbox {} {} -> {}", id, request.path(), parts.status);
        worker_response(parts)
    }

    async fn alarm(&self) -> worker::Result<worker::Response> {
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
}

impl SandboxDo {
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
        let host = CloudflareHost::from_state(&self.state, index, config)?;
        let opened = DoControlPlane::open(ctx(), host, id, limits()).await?;
        let Some(control) = opened else {
            return Ok(None);
        };
        let control = Arc::new(control);
        *cell = Some(Arc::clone(&control));
        Ok(Some(control))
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
