//! Stream replies from the control plane's own published loopback listener.

use std::collections::BTreeMap;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpListener};
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use foundation_core::valtron::{execute, StreamIteratorExt};
use foundation_netio::shared::client::request_task::HttpExchange;
use foundation_netio::shared::http::{SimpleHeader, SimpleMethod};
use foundation_netio::{HttpClientBuilder, PreparedRequestBuilder};
use futures::{stream, Stream, StreamExt};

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
    pub(super) listener: Arc<TcpListener>,
    reservations: Arc<PortReservations>,
}

impl Drop for PublishedListener {
    fn drop(&mut self) {
        if let Ok(mut pending) = self.reservations.0.lock() {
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
        listener,
        reservations: Arc::clone(reservations),
    })
}

pub(super) async fn fetch(
    address: SocketAddrV4,
    request: PortRequest,
    message_limit: usize,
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
    let mut builder = PreparedRequestBuilder::new(method, &url)
        .map_err(|error| io("build a workload service request", &error))?;
    for (name, value) in request.headers {
        if matches!(
            name.to_ascii_lowercase().as_str(),
            "accept" | "content-type"
        ) && value
            .bytes()
            .all(|byte| byte == b' ' || byte.is_ascii_graphic())
        {
            builder = builder.header(name, value);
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
            return Err(io("connect to the workload service", &error))
        }
        _ => return Err(SandboxError::StreamLost.into()),
    };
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
    let body: crate::shared::BoxByteStream = if (200..300).contains(&status) {
        Box::pin(events.map(|event| match event {
            HttpExchange::BodyChunk(bytes) => Ok(bytes.to_vec()),
            HttpExchange::Failed(error) => Err(io("read a workload service response", &error)),
            HttpExchange::Head { .. } => Err(SandboxError::StreamLost.into()),
        }))
    } else {
        Box::pin(stream::empty())
    };
    Ok(PortResponse {
        status,
        headers,
        body,
    })
}
