//! Stream replies from the control plane's own published loopback listener.

use std::collections::BTreeMap;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpListener};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use foundation_connectrpc::{H2Transport, Transport};
use foundation_core::url::Uri;

use foundation_core::valtron::{StreamIteratorExt, execute};
use foundation_netio::shared::client::request_task::HttpExchange;
use foundation_netio::shared::http::{
    Proto, RequestDescriptor, SimpleHeader, SimpleHeaders, SimpleMethod, SimpleUrl, Status,
};
use foundation_netio::{HttpClientBuilder, PreparedRequestBuilder};
use futures::{Stream, StreamExt, stream};

use crate::shared::container::{PortRequest, PortResponse};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::spec::{NetworkMode, PublishedTcpPort, SandboxSpec};

use super::{invalid, io};

/// Pending sockets handed to the Firecracker network runtime once.
#[derive(Default)]
pub(crate) struct PortReservations(Mutex<BTreeMap<SocketAddrV4, Arc<TcpListener>>>);

impl PortReservations {
    /// Let the driver take the already-bound socket for its published port.
    #[cfg(all(target_os = "linux", feature = "firecracker"))]
    pub(crate) fn claim(&self, address: SocketAddrV4) -> SandboxResult<Option<TcpListener>> {
        self.0
            .lock()
            .map_err(|error| io("claim a workload service port", &error))?
            .remove(&address)
            .map(|listener| listener.try_clone())
            .transpose()
            .map_err(|error| io("take a workload service listener", &error))
    }
}

pub(super) struct PublishedListener {
    pub(super) address: SocketAddrV4,
    pub(super) listener: Option<Arc<TcpListener>>,
    reservations: Option<Arc<PortReservations>>,
}
impl PublishedListener {
    pub(super) fn docker(address: SocketAddrV4) -> Self {
        Self {
            address,
            listener: None,
            reservations: None,
        }
    }
}

impl Drop for PublishedListener {
    fn drop(&mut self) {
        let Some(reservations) = &self.reservations else {
            return;
        };
        if let Ok(mut pending) = reservations.0.lock() {
            pending.remove(&self.address);
        }
    }
}

/// Bind a socket for the driver's existing Firecracker loopback relay.
pub(super) fn publish(
    reservations: &Arc<PortReservations>,
    spec: &mut SandboxSpec,
    guest_port: u16,
) -> SandboxResult<PublishedListener> {
    if spec.driver != Some(crate::shared::ids::DriverId::Firecracker) {
        return Err(invalid("this driver cannot publish a native workload service").into());
    }
    let listener = TcpListener::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0))
        .map_err(|error| io("reserve a loopback service port", &error))?;
    let SocketAddr::V4(address) = listener
        .local_addr()
        .map_err(|error| io("read the loopback service port", &error))?
    else {
        return Err(invalid("the allocated service address is not IPv4 loopback").into());
    };
    let listener = Arc::new(listener);
    reservations
        .0
        .lock()
        .map_err(|error| io("reserve a workload service listener", &error))?
        .insert(address, Arc::clone(&listener));
    spec.network = NetworkMode::Host;
    spec.published_tcp.push(PublishedTcpPort {
        host: address,
        guest_port,
    });
    Ok(PublishedListener {
        address,
        listener: Some(listener),
        reservations: Some(Arc::clone(reservations)),
    })
}

pub(super) async fn fetch(
    address: SocketAddrV4,
    request: PortRequest,
    message_limit: usize,
    ingress: Option<&crate::shared::Secret>,
    h2_timeout: Option<Duration>,
) -> SandboxResult<PortResponse> {
    if !request.path.starts_with('/')
        || request.path.starts_with("//")
        || request
            .path
            .bytes()
            .any(|byte| byte.is_ascii_control() || matches!(byte, b'#' | b'\\'))
        || request.body.len() > message_limit
    {
        return Err(invalid("the workload service request is invalid").into());
    }
    let url = format!("http://{address}{}", request.path);
    let method = match request.method.as_str() {
        "GET" => SimpleMethod::GET,
        "HEAD" => SimpleMethod::HEAD,
        "POST" => SimpleMethod::POST,
        "PUT" => SimpleMethod::PUT,
        "DELETE" => SimpleMethod::DELETE,
        "PATCH" => SimpleMethod::PATCH,
        _ => return Err(invalid("the workload service HTTP method is unsupported").into()),
    };
    let mut headers = SimpleHeaders::new();
    for (name, value) in request.headers {
        let name = name.to_ascii_lowercase();
        if matches!(
            name.as_str(),
            "accept" | "content-type" | "connect-protocol-version"
        ) && value
            .bytes()
            .all(|byte| byte == b' ' || byte.is_ascii_graphic())
        {
            headers
                .entry(SimpleHeader::from(name))
                .or_default()
                .push(value);
        }
    }
    if let Some(token) = ingress {
        headers.insert(
            SimpleHeader::AUTHORIZATION,
            vec![format!("Bearer {}", token.expose())],
        );
    }
    if let Some(timeout) = h2_timeout {
        if !request.body.is_empty() {
            headers.insert(
                SimpleHeader::CONTENT_LENGTH,
                vec![request.body.len().to_string()],
            );
        }
        return fetch_h2(&url, method, headers, request.body, timeout).await;
    }
    let mut builder = PreparedRequestBuilder::new(method, &url)
        .map_err(|error| io("build a workload service request", &error))?;
    for (name, values) in headers {
        for value in values {
            builder = builder.header(name.clone(), value);
        }
    }
    // Do not reuse a socket from an earlier request to this loopback port.
    // A guest can close HTTP/1.0 responses without a Connection header.
    let client = HttpClientBuilder::new().max_redirects(0).build();
    let task = client.open_exchange(
        builder
            .header(SimpleHeader::CONNECTION, "close")
            .body_bytes(request.body)
            .build(),
    );
    let exchange =
        execute(task, None).map_err(|error| io("start a workload service request", &error))?;
    let mut events: Pin<Box<dyn Stream<Item = HttpExchange> + Send + 'static>> =
        Box::pin(exchange.into_next_stream());
    let (status, headers) = match events.next().await {
        Some(HttpExchange::Head { status, headers }) => (status, headers),
        Some(HttpExchange::Failed(error)) => {
            return Err(io("connect to the workload service", &error));
        }
        _ => return Err(SandboxError::StreamLost.into()),
    };
    let body = Box::pin(events.map(|event| match event {
        HttpExchange::BodyChunk(bytes) => Ok(bytes.to_vec()),
        HttpExchange::Failed(error) => Err(io("read a workload service response", &error)),
        HttpExchange::Head { .. } => Err(SandboxError::StreamLost.into()),
    }));
    Ok(response(status, headers, body))
}

async fn fetch_h2(
    url: &str,
    method: SimpleMethod,
    headers: SimpleHeaders,
    body: Vec<u8>,
    timeout: Duration,
) -> SandboxResult<PortResponse> {
    let request = RequestDescriptor {
        proto: Proto::HTTP20,
        request_url: SimpleUrl::url_only(url),
        request_uri: Uri::parse(url)
            .map_err(|error| io("parse the workload service route", &error))?,
        headers,
        method,
    };
    let mut exchange = H2Transport::new()
        .with_read_timeout(timeout)
        .open_with_body(request, body.into())
        .map_err(|error| io("start a workload service request", &error))?;
    let (status, headers) = exchange
        .head
        .next()
        .await
        .ok_or(SandboxError::StreamLost)?
        .map_err(|error| io("connect to the workload service", &error))?;
    let body = Box::pin(exchange.recv_body.map(|chunk| {
        chunk
            .map(|chunk| chunk.to_vec())
            .map_err(|error| io("read a workload service response", &error))
    }));
    Ok(response(status, headers, body))
}

fn response(
    status: Status,
    headers: SimpleHeaders,
    body: crate::shared::BoxByteStream,
) -> PortResponse {
    let status = u16::try_from(status.into_usize()).unwrap_or(502);
    let headers = headers
        .into_iter()
        .filter(|(name, _)| *name == SimpleHeader::CONTENT_TYPE)
        .flat_map(|(name, values)| {
            values
                .into_iter()
                .map(move |value| (name.to_string(), value))
        })
        .collect();
    let body = if (200..300).contains(&status) {
        body
    } else {
        Box::pin(stream::empty())
    };
    PortResponse {
        status,
        headers,
        body,
    }
}
