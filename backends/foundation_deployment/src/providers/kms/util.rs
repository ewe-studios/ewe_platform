//! Shared helpers for the KMS test-resource deployments.
//!
//! WHY: Both providers wait for a service, read small JSON answers and make a
//! free local port. These steps are the same, so they live once here.
//!
//! WHAT: A free-port helper, a bounded HTTP wait, a TCP wait, and small body
//! readers that never load a whole error body.
//!
//! HOW: The waits read the clock and the timer from the `Ctx` of the caller.
//! The process calls (`docker`, `curl`, `kill`) are blocking boundaries of a
//! deployment, never core logic.

use std::net::{SocketAddr, TcpListener, TcpStream};
use std::time::Duration;

use foundation_context::Ctx;
use foundation_netio::shared::client::body_reader::{
    collect_bytes_bounded, collect_string_async, AsyncSendSafeBody,
};
use foundation_netio::{DynNetClient, PreparedRequestBuilder};

use crate::error::DeploymentError;

/// The most bytes of an error answer that a deployment reads (64 KiB).
///
/// It matches `foundation_auth`'s `DEFAULT_MAX_ERROR_BODY` and the order of
/// nginx's default proxy buffer size.
pub const DEFAULT_MAX_ERROR_BODY: usize = 64 * 1024;

/// A free loopback port, taken from the operating system.
///
/// # Errors
/// [`DeploymentError::IoError`] when the operating system gives no port.
pub fn free_port() -> Result<u16, DeploymentError> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    Ok(listener.local_addr()?.port())
}

/// The lowercase hexadecimal text of `bytes`.
#[must_use]
pub fn hex_lower(bytes: &[u8]) -> String {
    use std::fmt::Write as _;

    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
}

/// Read a small success answer as lossy UTF-8 text.
///
/// # Errors
/// [`DeploymentError::Generic`] when the body stream fails.
pub async fn read_text(body: AsyncSendSafeBody) -> Result<String, DeploymentError> {
    collect_string_async(body)
        .await
        .map_err(|e| DeploymentError::Generic(format!("the answer body: {e}")))
}

/// Read at most [`DEFAULT_MAX_ERROR_BODY`] bytes of an error answer.
pub async fn read_error(body: AsyncSendSafeBody) -> String {
    let bytes = collect_bytes_bounded(body, DEFAULT_MAX_ERROR_BODY).await;
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Wait until `url` answers a 2xx status.
///
/// # Errors
/// [`DeploymentError::Generic`] when the deadline passes first.
pub async fn wait_for_http(
    http: &DynNetClient,
    url: &str,
    timeout: Duration,
    poll: Duration,
    ctx: &Ctx,
) -> Result<(), DeploymentError> {
    let deadline = ctx
        .clock()
        .now()
        .checked_add(timeout)
        .ok_or_else(|| DeploymentError::Generic("the readiness deadline is too far".to_string()))?;
    loop {
        if let Ok(request) = PreparedRequestBuilder::get(url) {
            if let Ok(mut response) = http.send_async(request.build()).await {
                let status: usize = response.get_status().into();
                // Drain a bounded amount so the connection is reusable.
                let _ = collect_bytes_bounded(response.take_async_body(), 1024).await;
                if (200..=299).contains(&status) {
                    return Ok(());
                }
            }
        }
        if ctx.clock().now() >= deadline {
            return Err(DeploymentError::Generic(format!(
                "the service at {url} did not answer in {}s",
                timeout.as_secs()
            )));
        }
        foundation_context::timer::sleep_for(poll, ctx).await;
    }
}

/// Wait until the loopback port `port` accepts a TCP connection.
///
/// # Errors
/// [`DeploymentError::Generic`] when the deadline passes first.
pub async fn wait_for_port(
    port: u16,
    timeout: Duration,
    poll: Duration,
    ctx: &Ctx,
) -> Result<(), DeploymentError> {
    let deadline = ctx
        .clock()
        .now()
        .checked_add(timeout)
        .ok_or_else(|| DeploymentError::Generic("the readiness deadline is too far".to_string()))?;
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    loop {
        if TcpStream::connect_timeout(&address, Duration::from_millis(250)).is_ok() {
            return Ok(());
        }
        if ctx.clock().now() >= deadline {
            return Err(DeploymentError::Generic(format!(
                "the service did not open port {port} in {}s",
                timeout.as_secs()
            )));
        }
        foundation_context::timer::sleep_for(poll, ctx).await;
    }
}

/// Run a blocking process call and return its output.
///
/// This is a deployment boundary: `docker`, `curl`, `kill` and the cloud
/// command-line interfaces run here, never in core logic.
///
/// # Errors
/// [`DeploymentError::ProcessFailed`] when the process cannot start.
pub fn run_process(
    program: &str,
    args: &[String],
) -> Result<std::process::Output, DeploymentError> {
    std::process::Command::new(program)
        .args(args)
        .output()
        .map_err(|e| DeploymentError::ProcessFailed {
            command: format!("{program} {}", args.join(" ")),
            exit_code: None,
            stdout: String::new(),
            stderr: e.to_string(),
        })
}
