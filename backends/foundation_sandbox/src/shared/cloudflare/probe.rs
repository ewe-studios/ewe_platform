//! The direct host caller of the slave `Info` and `Prepare` calls.
//!
//! A Cloudflare container fetch is a JavaScript promise. The general slave
//! client drives that promise through valtron, and the promise wake does not
//! reach the valtron queue (issues #1283 and #1301). This caller instead sends
//! the two small unary calls with a direct container or service-binding fetch
//! on the host coroutine, where the promise wake reaches the caller.
//!
//! The calls use the Connect JSON protocol and the generated message types, so
//! the slave sees the same request as a client call.

use std::sync::Arc;
use std::time::Duration;

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use futures::future::{select, Either};
use futures::StreamExt;

use crate::shared::cloudflare::{ContainerApi, PortError, PortRequest, ServiceBinding};
use crate::shared::container::PortResponse;
use crate::shared::control::probe::{ProbeCall, SlaveCaller};
use crate::shared::driver::SlaveEndpoint;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::rpc::messages::{InfoRequest, PrepareRequest, PrepareResponse, SlaveInfo};
use crate::shared::{BoxByteStream, BoxFuture};

/// The path of the slave `Info` call.
const INFO_PATH: &str = "/ewe.sandbox.slave.v1.SlaveService/Info";
/// The path of the slave `Prepare` call.
const PREPARE_PATH: &str = "/ewe.sandbox.slave.v1.SlaveService/Prepare";

/// Runs the slave calls with a direct fetch on the host coroutine.
pub struct DirectSlaveCaller {
    container: Arc<dyn ContainerApi>,
    service: Option<Arc<dyn ServiceBinding>>,
    max_answer_bytes: usize,
    ctx: Ctx,
}

impl DirectSlaveCaller {
    /// A caller over one container and its optional service binding.
    #[must_use]
    pub fn new(
        container: Arc<dyn ContainerApi>,
        service: Option<Arc<dyn ServiceBinding>>,
        max_answer_bytes: usize,
        ctx: Ctx,
    ) -> Self {
        Self {
            container,
            service,
            max_answer_bytes,
            ctx,
        }
    }
}

impl SlaveCaller for DirectSlaveCaller {
    fn info(&self, call: ProbeCall) -> BoxFuture<'static, SandboxResult<SlaveInfo>> {
        let body = match serde_json::to_vec(&InfoRequest {}) {
            Ok(body) => body,
            Err(error) => {
                return Box::pin(async move {
                    Err(SandboxError::Io {
                        op: "probe info".to_string(),
                        message: format!("the Info request is not JSON: {error}"),
                    }
                    .into())
                })
            }
        };
        let caller = Self {
            container: Arc::clone(&self.container),
            service: self.service.clone(),
            max_answer_bytes: self.max_answer_bytes,
            ctx: self.ctx.clone(),
        };
        Box::pin(async move {
            let answered = caller.unary(call, INFO_PATH, body).await?;
            serde_json::from_slice(&answered).map_err(|error| {
                SandboxError::Io {
                    op: "probe info".to_string(),
                    message: format!("the Info answer is not JSON: {error}"),
                }
                .into()
            })
        })
    }

    fn prepare(
        &self,
        call: ProbeCall,
        request: PrepareRequest,
    ) -> BoxFuture<'static, SandboxResult<PrepareResponse>> {
        let body = match serde_json::to_vec(&request) {
            Ok(body) => body,
            Err(error) => {
                return Box::pin(async move {
                    Err(SandboxError::Io {
                        op: "probe prepare".to_string(),
                        message: format!("the Prepare request is not JSON: {error}"),
                    }
                    .into())
                })
            }
        };
        let caller = Self {
            container: Arc::clone(&self.container),
            service: self.service.clone(),
            max_answer_bytes: self.max_answer_bytes,
            ctx: self.ctx.clone(),
        };
        Box::pin(async move {
            let answered = caller.unary(call, PREPARE_PATH, body).await?;
            serde_json::from_slice(&answered).map_err(|error| {
                SandboxError::Io {
                    op: "probe prepare".to_string(),
                    message: format!("the Prepare answer is not JSON: {error}"),
                }
                .into()
            })
        })
    }
}

impl DirectSlaveCaller {
    /// Sends one unary call and gives its message bytes.
    async fn unary(
        &self,
        call: ProbeCall,
        path: &'static str,
        body: Vec<u8>,
    ) -> SandboxResult<Vec<u8>> {
        let request = PortRequest {
            method: "POST".to_string(),
            path: path.to_string(),
            headers: vec![("content-type".to_string(), "application/json".to_string())],
            body,
        };
        let container = Arc::clone(&self.container);
        let service = self.service.clone();
        let endpoint = call.endpoint.clone();
        let max = self.max_answer_bytes;
        let work = async move {
            let response = match endpoint {
                SlaveEndpoint::CloudflarePort { port } => container
                    .fetch(port, request)
                    .await
                    .map_err(|e| port_error(&e))?,
                SlaveEndpoint::CloudflareDo { binding, name } => {
                    let Some(service) = service else {
                        return Err(ErrorTrace::new(SandboxError::InvalidSpec {
                            field: "endpoint".to_string(),
                            reason: "this host has no service binding for a Durable Object slave"
                                .to_string(),
                        }));
                    };
                    service
                        .fetch(&binding, &name, request)
                        .await
                        .map_err(|e| port_error(&e))?
                }
                other => {
                    return Err(ErrorTrace::new(SandboxError::InvalidSpec {
                        field: "endpoint".to_string(),
                        reason: format!("the host probe does not reach {other:?}"),
                    }));
                }
            };
            let PortResponse {
                status,
                headers: _headers,
                body,
            } = response;
            let answered = read_body(body, max).await?;
            if status != 200 {
                return Err(connect_error(status, &answered));
            }
            Ok(answered)
        };
        with_timeout(&self.ctx, call.timeout, work).await
    }
}

/// Runs one call under the deadline of the injected timer.
///
/// A context with no timer runs the call with no deadline. The caller cannot
/// measure a deadline without a timer.
async fn with_timeout<F>(ctx: &Ctx, timeout: Duration, work: F) -> SandboxResult<Vec<u8>>
where
    F: std::future::Future<Output = SandboxResult<Vec<u8>>>,
{
    let deadline = ctx.clock().now() + timeout;
    let timer = crate::shared::control::wait_until(deadline, ctx);
    match select(Box::pin(work), Box::pin(timer)).await {
        Either::Left((result, _timer)) => result,
        Either::Right((Ok(()), _work)) => Err(SandboxError::Rpc {
            code: "deadline_exceeded".to_string(),
            message: "the slave did not answer before its call deadline".to_string(),
        }
        .into()),
        Either::Right((Err(_no_timer), work)) => work.await,
    }
}

/// Reads one small response body under a byte cap.
async fn read_body(mut body: BoxByteStream, max: usize) -> SandboxResult<Vec<u8>> {
    let mut out = Vec::new();
    while let Some(chunk) = body.next().await {
        let chunk = chunk?;
        if out.len().saturating_add(chunk.len()) > max {
            return Err(SandboxError::Io {
                op: "probe body".to_string(),
                message: format!("the slave answer is larger than {max} bytes"),
            }
            .into());
        }
        out.extend_from_slice(&chunk);
    }
    Ok(out)
}

/// One failed fetch as a retryable slave error.
///
/// The readiness wait retries an `unavailable` error, so a container that is
/// not listening yet is tried again.
fn port_error(error: &PortError) -> ErrorTrace<SandboxError> {
    SandboxError::Rpc {
        code: "unavailable".to_string(),
        message: error.to_string(),
    }
    .into()
}

/// One Connect error response as a sandbox error.
fn connect_error(status: u16, body: &[u8]) -> ErrorTrace<SandboxError> {
    #[derive(serde::Deserialize)]
    struct WireError {
        #[serde(default)]
        code: String,
        #[serde(default)]
        message: String,
    }
    let (code, message) = match serde_json::from_slice::<WireError>(body) {
        Ok(error) if !error.code.is_empty() => (error.code, error.message),
        _ => (
            "unavailable".to_string(),
            String::from_utf8_lossy(body).to_string(),
        ),
    };
    SandboxError::Rpc {
        code,
        message: format!("the slave answered status {status}: {message}"),
    }
    .into()
}
