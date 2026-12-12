//! Convert requests and responses between a Worker and the sandbox control plane.

use foundation_connectrpc::ErrorWriter;
use foundation_errstacks::ErrorTrace;
use foundation_netio::shared::http::{
    SendSafeBody, SimpleHeader, SimpleHeaders, SimpleIncomingRequest, SimpleMethod,
    SimpleOutgoingResponse,
};
use futures::StreamExt;
use worker::{Request, Response};

use crate::shared::cloudflare::HttpResponseParts;
use crate::shared::error::{SandboxError, SandboxResult};

/// One worker error as a `worker` error.
pub fn worker_error_from_sandbox(error: impl std::fmt::Display) -> worker::Error {
    worker::Error::RustError(error.to_string())
}

/// Reads the request body, at most `max` bytes.
///
/// A request with no body has an empty body. A GET, a HEAD, or a request with
/// no content is valid, so it is not an error.
///
/// # Errors
/// [`SandboxError::InvalidSpec`] when the body is larger than `max`, and
/// [`SandboxError::Io`] when the stream fails.
pub async fn read_bounded_body(request: &mut Request, max: usize) -> SandboxResult<Vec<u8>> {
    // The worker runtime reports no stream for a request that has no body.
    if request.inner().body().is_none() {
        return Ok(Vec::new());
    }
    let mut stream = request.stream().map_err(|error| SandboxError::Io {
        op: "request body".to_string(),
        message: error.to_string(),
    })?;
    let mut body = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|error| SandboxError::Io {
            op: "request body".to_string(),
            message: error.to_string(),
        })?;
        if body.len().saturating_add(chunk.len()) > max {
            return Err(SandboxError::InvalidSpec {
                field: "body".to_string(),
                reason: format!("the body is larger than {max} bytes"),
            }
            .into());
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

/// The request as the shared HTTP type.
pub(super) fn simple_request(
    request: &Request,
    body: &[u8],
) -> worker::Result<SimpleIncomingRequest> {
    let mut headers = SimpleHeaders::new();
    for (name, value) in request.headers().entries() {
        headers
            .entry(SimpleHeader::from(name))
            .or_default()
            .push(value);
    }
    // The router looks up `request_url.url` as a path, not as an absolute URL.
    // An absolute URL here makes every call miss the route table and answer an
    // empty 404 (issue #988).
    SimpleIncomingRequest::builder()
        .with_plain_url(request.path())
        .with_method(SimpleMethod::from(request.method().to_string().as_str()))
        .with_headers(headers)
        .with_body_bytes(body.to_vec())
        .build()
        .map_err(worker_error_from_sandbox)
}

/// The shared response as a Worker response whose body streams.
pub(super) fn worker_response(parts: HttpResponseParts) -> worker::Result<Response> {
    let body = parts
        .body
        .map(|item| item.map_err(|error| worker::Error::RustError(error.to_string())));
    let headers = worker::Headers::new();
    for (name, value) in &parts.headers {
        headers.append(name, value)?;
    }
    let response = Response::from_stream(body)?;
    // Connect already applies the encoding in the response headers.
    Ok(response
        .with_status(parts.status)
        .with_headers(headers)
        .with_encode_body(worker::EncodeBody::Manual))
}

/// The shared error as a Connect error response.
///
/// # Errors
/// Returns an error when the Worker cannot convert the request or response.
pub fn connect_error_response(
    request: &Request,
    body: &[u8],
    error: impl std::borrow::Borrow<SandboxError>,
    max_error_message: usize,
) -> worker::Result<Response> {
    let parts = simple_request(request, body)?;
    let mut response = SimpleOutgoingResponse::empty();
    ErrorWriter::new()
        .write(
            &mut response,
            &parts,
            &ErrorTrace::new(error.borrow().to_connect(max_error_message)),
        )
        .map_err(worker_error_from_sandbox)?;
    outgoing_to_worker(response)
}
/// One whole shared response as a Worker response.
fn outgoing_to_worker(response: SimpleOutgoingResponse) -> worker::Result<Response> {
    let status = u16::try_from(response.status.clone().into_usize()).unwrap_or(500);
    let body = match response.body {
        Some(SendSafeBody::Bytes(bytes)) => bytes,
        Some(SendSafeBody::Text(text)) => text.into_bytes(),
        _ => Vec::new(),
    };
    let headers = worker::Headers::new();
    for (name, values) in response.headers {
        for value in values {
            headers.append(&name.to_string(), &value)?;
        }
    }
    let response = Response::from_bytes(body)?;
    Ok(response.with_status(status).with_headers(headers))
}
