//! Multiplexed HTTP/3 over QUIC connection pool (`H3Pool`).
//!
//! Reuses live QUIC/`H3Connection` sessions keyed by `(scheme, authority)` up to
//! [`PoolConfig::max_concurrent_streams`] per connection and evicts idle
//! connections using the injected `Ctx` clock.

use std::collections::{HashMap, VecDeque};
use std::io;
use std::net::{SocketAddr, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use bytes::Bytes;
use foundation_compact::Instant;
use foundation_context::Ctx;
use foundation_core::valtron::{
    self, Pipe, PipeReceiver, PipeSender, Stream as VStream, TaskIterator, TaskStatus, TryRecvError,
};
use foundation_netio::http3::connection::{error_code, H3Connection, H3Request};
use foundation_netio::quic::{ClientConfig, QuicDriver, QuinnBidiStream, QuinnConnection};
use foundation_netio::shared::http::{
    Proto, RequestDescriptor, SimpleHeader, SimpleHeaders, Status,
};

use crate::shared::transport::{
    body_stream_from_pipe, HeadStream, Transport, TransportCapabilities, TransportError,
    TransportStream,
};

use super::pool_config::PoolConfig;

type PoolKey = (String, String);
type HeadItem = Result<(Status, SimpleHeaders), TransportError>;

fn result_head_stream_from_pipe(rx: PipeReceiver<HeadItem>) -> HeadStream {
    Box::pin(futures::stream::unfold(rx, |rx| async move {
        rx.receive().await.map(|item| (item, rx))
    }))
}

struct H3StreamCommand {
    method: String,
    scheme: String,
    authority: String,
    path: String,
    headers: SimpleHeaders,
    send_rx: PipeReceiver<Bytes>,
    head_tx: PipeSender<HeadItem>,
    body_tx: PipeSender<Bytes>,
    trailer_tx: PipeSender<SimpleHeaders>,
}

struct ActiveH3Stream {
    req: H3Request<QuinnBidiStream>,
    headers_sent: bool,
    pending_headers: Bytes,
    pending_write: Bytes,
    send_rx: PipeReceiver<Bytes>,
    head_tx: PipeSender<HeadItem>,
    body_tx: PipeSender<Bytes>,
    trailer_tx: PipeSender<SimpleHeaders>,
    request_ended: bool,
    head_delivered: bool,
    pending_body: VecDeque<Bytes>,
    response_ended: bool,
}

impl ActiveH3Stream {
    fn close_all(&mut self) {
        let _ = self.head_tx.close();
        let _ = self.body_tx.close();
        let _ = self.trailer_tx.close();
    }

    fn flush_pending_body(&mut self) {
        while let Some(front) = self.pending_body.front() {
            match self.body_tx.try_send(front.clone()) {
                Ok(()) => {
                    self.pending_body.pop_front();
                }
                Err(_) => break,
            }
        }
    }
}

struct H3PooledConn {
    cmd_tx: PipeSender<H3StreamCommand>,
    active_streams: Arc<AtomicUsize>,
    last_used: Arc<Mutex<Instant>>,
    alive: Arc<AtomicBool>,
}

impl H3PooledConn {
    /// Atomically reserve one stream slot if below `max_streams`.
    fn try_reserve_stream(&self, max_streams: usize) -> bool {
        let mut current = self.active_streams.load(Ordering::Acquire);
        loop {
            if current >= max_streams {
                return false;
            }
            match self.active_streams.compare_exchange_weak(
                current,
                current + 1,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => return true,
                Err(observed) => current = observed,
            }
        }
    }
}

#[derive(Default)]
struct H3PoolState {
    conns: HashMap<PoolKey, Vec<Arc<H3PooledConn>>>,
    pending_dials: HashMap<PoolKey, usize>,
}

struct PendingH3DialGuard {
    state: Arc<Mutex<H3PoolState>>,
    key: PoolKey,
    committed: bool,
}

impl Drop for PendingH3DialGuard {
    fn drop(&mut self) {
        if !self.committed {
            let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(count) = guard.pending_dials.get_mut(&self.key) {
                *count = count.saturating_sub(1);
                if *count == 0 {
                    guard.pending_dials.remove(&self.key);
                }
            }
        }
    }
}

/// Multiplexed HTTP/3 client transport backed by a QUIC connection pool.
#[derive(Clone)]
pub struct H3Pool {
    client_config: ClientConfig,
    pool_config: PoolConfig,
    server_name: Option<String>,
    ctx: Ctx,
    state: Arc<Mutex<H3PoolState>>,
}

impl H3Pool {
    /// Build a new multiplexed HTTP/3 pool.
    #[must_use]
    pub fn new(client_config: ClientConfig, pool_config: PoolConfig, ctx: Ctx) -> Self {
        Self {
            client_config,
            pool_config,
            server_name: None,
            ctx,
            state: Arc::new(Mutex::new(H3PoolState::default())),
        }
    }

    /// Validate the server certificate against `name` rather than the URI host.
    #[must_use]
    pub fn with_server_name(mut self, name: impl Into<String>) -> Self {
        self.server_name = Some(name.into());
        self
    }

    /// Return the pool configuration.
    #[must_use]
    pub fn config(&self) -> &PoolConfig {
        &self.pool_config
    }

    /// Number of currently live pooled QUIC/H3 connections.
    #[must_use]
    pub fn active_connections(&self) -> usize {
        let guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        guard
            .conns
            .values()
            .flat_map(|list| list.iter())
            .filter(|c| c.alive.load(Ordering::Acquire))
            .count()
    }

    /// Evict idle connections whose idle time exceeds [`PoolConfig::idle_timeout`]
    /// according to `ctx.clock().now()`.
    pub fn evict_idle(&self) -> usize {
        let now = self.ctx.clock().now();
        let mut evicted = 0;
        let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        for list in guard.conns.values_mut() {
            list.retain(|conn| {
                if !conn.alive.load(Ordering::Acquire) {
                    evicted += 1;
                    return false;
                }
                if conn.active_streams.load(Ordering::Acquire) == 0 {
                    let last = *conn
                        .last_used
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner);
                    if now.saturating_duration_since(last) >= self.pool_config.idle_timeout {
                        conn.alive.store(false, Ordering::Release);
                        let _ = conn.cmd_tx.close();
                        evicted += 1;
                        return false;
                    }
                }
                true
            });
        }
        guard.conns.retain(|_, list| !list.is_empty());
        evicted
    }

    fn spawn_connection(
        &self,
        addr: SocketAddr,
        server_name: &str,
        initial_streams: usize,
    ) -> Result<Arc<H3PooledConn>, TransportError> {
        let (driver, quic_conn) =
            QuicDriver::connect(addr, self.client_config.clone(), server_name, &self.ctx)
                .map_err(|e| TransportError::Connect(Arc::new(e)))?;

        let (cmd_tx, cmd_rx) =
            Pipe::<H3StreamCommand>::with_depth(self.pool_config.max_concurrent_streams.max(8));
        let active_streams = Arc::new(AtomicUsize::new(initial_streams));
        let last_used = Arc::new(Mutex::new(self.ctx.clock().now()));
        let alive = Arc::new(AtomicBool::new(true));

        let pump = H3PoolPump {
            driver,
            conn: H3Connection::new(quic_conn),
            setup_done: false,
            cmd_rx,
            pending_cmds: VecDeque::new(),
            streams: Vec::new(),
            active_streams: Arc::clone(&active_streams),
            last_used: Arc::clone(&last_used),
            alive: Arc::clone(&alive),
            poll_delay: self.pool_config.poll_delay,
            ctx: self.ctx.clone(),
        };

        valtron::send(pump)
            .map_err(|e| TransportError::Connect(Arc::new(io::Error::other(e.to_string()))))?;

        Ok(Arc::new(H3PooledConn {
            cmd_tx,
            active_streams,
            last_used,
            alive,
        }))
    }

    /// Try to reserve a stream slot on an existing connection or dial a new one.
    ///
    /// Releases the pool mutex before Domain Name System (DNS) resolution and
    /// QUIC connect. Returns `Ok(None)` when the host reached
    /// `max_connections_per_host` and every connection is at
    /// `max_concurrent_streams`.
    fn try_acquire_or_dial(
        &self,
        key: &PoolKey,
        host: &str,
        port: u16,
    ) -> Result<Option<Arc<H3PooledConn>>, TransportError> {
        let should_dial = {
            let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let pending = guard.pending_dials.get(key).copied().unwrap_or(0);
            let list = guard.conns.entry(key.clone()).or_default();
            list.retain(|c| c.alive.load(Ordering::Acquire));

            for conn in list.iter() {
                if conn.try_reserve_stream(self.pool_config.max_concurrent_streams) {
                    return Ok(Some(Arc::clone(conn)));
                }
            }

            if list.len() + pending < self.pool_config.max_connections_per_host {
                *guard.pending_dials.entry(key.clone()).or_insert(0) += 1;
                true
            } else {
                false
            }
        };

        if !should_dial {
            return Ok(None);
        }

        let mut dial_guard = PendingH3DialGuard {
            state: Arc::clone(&self.state),
            key: key.clone(),
            committed: false,
        };

        let addr: SocketAddr = (host, port)
            .to_socket_addrs()
            .map_err(|e| TransportError::Connect(Arc::new(e)))?
            .next()
            .ok_or_else(|| {
                TransportError::Connect(Arc::new(io::Error::new(
                    io::ErrorKind::AddrNotAvailable,
                    format!("no address for {host}:{port}"),
                )))
            })?;
        let server_name = self.server_name.clone().unwrap_or_else(|| host.to_string());
        let new_conn = self.spawn_connection(addr, &server_name, 1)?;

        let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(count) = guard.pending_dials.get_mut(key) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                guard.pending_dials.remove(key);
            }
        }
        dial_guard.committed = true;
        guard
            .conns
            .entry(key.clone())
            .or_default()
            .push(Arc::clone(&new_conn));
        drop(guard);

        Ok(Some(new_conn))
    }

    async fn acquire_connection_async(
        &self,
        key: PoolKey,
        host: String,
        port: u16,
    ) -> Result<Arc<H3PooledConn>, TransportError> {
        let start = self.ctx.clock().now();
        loop {
            if let Some(conn) = self.try_acquire_or_dial(&key, &host, port)? {
                return Ok(conn);
            }
            let elapsed = self.ctx.clock().now().saturating_duration_since(start);
            if elapsed >= self.pool_config.acquire_timeout {
                return Err(TransportError::Timeout);
            }
            let remaining = self.pool_config.acquire_timeout.saturating_sub(elapsed);
            let delay = remaining.min(self.pool_config.poll_delay);
            if !delay.is_zero() {
                valtron::sleep_async(delay, &self.ctx).await;
            }
        }
    }
}

impl Transport for H3Pool {
    fn capabilities(&self) -> TransportCapabilities {
        TransportCapabilities {
            request_streaming: true,
            full_duplex: true,
            h2_trailers: true,
            http_versions: &[Proto::HTTP30],
            multiplexed: true,
        }
    }

    fn open(&self, request: RequestDescriptor) -> Result<TransportStream, TransportError> {
        let _ = self.evict_idle();

        let scheme = request.request_uri.scheme().to_string();
        let host = request
            .request_uri
            .host_str()
            .unwrap_or_else(|| "localhost".to_string());
        let port = request.request_uri.port_or_default();
        let authority = format!("{host}:{port}");
        let key = (scheme.clone(), authority.clone());

        let (send_tx, send_rx) = Pipe::<Bytes>::new();
        let (head_tx, head_rx) = Pipe::<HeadItem>::with_depth(1);
        let (body_tx, body_rx) = Pipe::<Bytes>::with_depth(64);
        let (trailer_tx, trailer_rx) = Pipe::<SimpleHeaders>::with_depth(1);

        let cmd = H3StreamCommand {
            method: request.method.to_string(),
            scheme,
            authority,
            path: request.request_uri.path_and_query().to_string(),
            headers: request.headers,
            send_rx,
            head_tx,
            body_tx,
            trailer_tx,
        };

        if let Some(conn) = self.try_acquire_or_dial(&key, &host, port)? {
            *conn
                .last_used
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = self.ctx.clock().now();

            if conn.cmd_tx.try_send(cmd).is_err() {
                conn.active_streams.fetch_sub(1, Ordering::AcqRel);
                return Err(TransportError::Connect(Arc::new(io::Error::other(
                    "h3 pool command queue full or closed",
                ))));
            }
        } else {
            let pool = self.clone();
            let err_head_tx = cmd.head_tx.clone();
            let err_body_tx = cmd.body_tx.clone();
            let err_trailer_tx = cmd.trailer_tx.clone();
            valtron::send(valtron::from_future(async move {
                match pool.acquire_connection_async(key, host, port).await {
                    Ok(conn) => {
                        *conn
                            .last_used
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner) = pool.ctx.clock().now();
                        if conn.cmd_tx.send(cmd).await.is_err() {
                            conn.active_streams.fetch_sub(1, Ordering::AcqRel);
                            let _ = err_head_tx.try_send(Err(TransportError::Connect(Arc::new(
                                io::Error::other("h3 pool command queue closed"),
                            ))));
                            let _ = err_head_tx.close();
                            let _ = err_body_tx.close();
                            let _ = err_trailer_tx.close();
                        }
                    }
                    Err(err) => {
                        let _ = cmd.head_tx.try_send(Err(err));
                        let _ = cmd.head_tx.close();
                        let _ = cmd.body_tx.close();
                        let _ = cmd.trailer_tx.close();
                    }
                }
            }))
            .map_err(|e| TransportError::Connect(Arc::new(io::Error::other(e.to_string()))))?;
        }

        Ok(TransportStream {
            send_body: Arc::new(send_tx),
            head: result_head_stream_from_pipe(head_rx),
            recv_body: body_stream_from_pipe(body_rx),
            trailers: trailer_rx,
        })
    }
}

struct H3PoolPump {
    driver: QuicDriver,
    conn: H3Connection<QuinnConnection>,
    setup_done: bool,
    cmd_rx: PipeReceiver<H3StreamCommand>,
    pending_cmds: VecDeque<H3StreamCommand>,
    streams: Vec<ActiveH3Stream>,
    active_streams: Arc<AtomicUsize>,
    last_used: Arc<Mutex<Instant>>,
    alive: Arc<AtomicBool>,
    poll_delay: Duration,
    ctx: Ctx,
}

impl H3PoolPump {
    fn build_request_fields(cmd: &H3StreamCommand) -> Vec<(Bytes, Bytes)> {
        let mut fields = vec![
            (
                Bytes::from_static(b":method"),
                Bytes::from(cmd.method.clone()),
            ),
            (
                Bytes::from_static(b":scheme"),
                Bytes::from(cmd.scheme.clone()),
            ),
            (
                Bytes::from_static(b":authority"),
                Bytes::from(cmd.authority.clone()),
            ),
            (Bytes::from_static(b":path"), Bytes::from(cmd.path.clone())),
        ];
        for (name, values) in &cmd.headers {
            let lowered = name.to_string().to_ascii_lowercase();
            if matches!(
                lowered.as_str(),
                "connection" | "keep-alive" | "proxy-connection" | "transfer-encoding" | "upgrade"
            ) {
                continue;
            }
            for value in values {
                fields.push((Bytes::from(lowered.clone()), Bytes::from(value.clone())));
            }
        }
        fields
    }

    fn shutdown_all(&mut self) {
        self.alive.store(false, Ordering::Release);
        for mut st in self.streams.drain(..) {
            st.close_all();
            self.active_streams.fetch_sub(1, Ordering::AcqRel);
        }
        while let Some(cmd) = self.pending_cmds.pop_front() {
            let _ = cmd.head_tx.close();
            let _ = cmd.body_tx.close();
            let _ = cmd.trailer_tx.close();
            self.active_streams.fetch_sub(1, Ordering::AcqRel);
        }
    }
}

impl TaskIterator for H3PoolPump {
    type Ready = ();
    type Pending = ();

    fn next_status(&mut self, ctx: Ctx) -> Option<TaskStatus<(), ()>> {
        // Step the QUIC datagram driver first.
        if self.driver.next_status(ctx).is_none() {
            self.shutdown_all();
            return None;
        }

        loop {
            match self.cmd_rx.try_recv() {
                Ok(cmd) => self.pending_cmds.push_back(cmd),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Closed) => {
                    if self.streams.is_empty() && self.pending_cmds.is_empty() {
                        self.shutdown_all();
                        return None;
                    }
                    break;
                }
            }
        }

        if !self.alive.load(Ordering::Acquire)
            && self.streams.is_empty()
            && self.pending_cmds.is_empty()
        {
            self.shutdown_all();
            return None;
        }

        if !self.setup_done {
            match self.conn.poll_setup() {
                VStream::Next(Ok(())) => {
                    self.setup_done = true;
                }
                VStream::Next(Err(_)) => {
                    self.shutdown_all();
                    return None;
                }
                _ => return Some(TaskStatus::Delayed(self.poll_delay)),
            }
        }

        // Open pending commands as new H3Request streams on the shared connection.
        while let Some(cmd) = self.pending_cmds.pop_front() {
            match self.conn.poll_open_request() {
                VStream::Next(Ok(req)) => {
                    let fields = Self::build_request_fields(&cmd);
                    let pending_headers = H3Request::<QuinnBidiStream>::encode_headers(&fields);
                    self.streams.push(ActiveH3Stream {
                        req,
                        headers_sent: false,
                        pending_headers,
                        pending_write: Bytes::new(),
                        send_rx: cmd.send_rx,
                        head_tx: cmd.head_tx,
                        body_tx: cmd.body_tx,
                        trailer_tx: cmd.trailer_tx,
                        request_ended: false,
                        head_delivered: false,
                        pending_body: VecDeque::new(),
                        response_ended: false,
                    });
                }
                VStream::Next(Err(_)) => {
                    let _ = cmd.head_tx.close();
                    let _ = cmd.body_tx.close();
                    let _ = cmd.trailer_tx.close();
                    self.active_streams.fetch_sub(1, Ordering::AcqRel);
                }
                _ => {
                    self.pending_cmds.push_front(cmd);
                    break;
                }
            }
        }

        // Drive each active H3Request stream in both directions.
        let mut idx = 0;
        while idx < self.streams.len() {
            let st = &mut self.streams[idx];
            if !st.headers_sent {
                match st.req.poll_send_headers(&mut st.pending_headers) {
                    VStream::Next(Ok(())) => {
                        st.headers_sent = true;
                    }
                    VStream::Next(Err(_)) => {
                        st.response_ended = true;
                    }
                    _ => {}
                }
            }

            if st.headers_sent && !st.request_ended {
                if st.pending_write.is_empty() {
                    match st.send_rx.try_recv() {
                        Ok(chunk) if !chunk.is_empty() => {
                            st.pending_write = H3Request::<QuinnBidiStream>::encode_data(chunk);
                        }
                        Ok(_) => {}
                        Err(TryRecvError::Closed) => {
                            if let VStream::Next(Ok(())) = st.req.poll_finish() {
                                st.request_ended = true;
                            }
                        }
                        Err(TryRecvError::Empty) => {}
                    }
                }
                if !st.pending_write.is_empty() {
                    match st.req.poll_send_data(&mut st.pending_write) {
                        VStream::Next(Ok(())) => {
                            st.pending_write = Bytes::new();
                        }
                        VStream::Next(Err(_)) => {
                            st.request_ended = true;
                        }
                        _ => {}
                    }
                }
            }

            if st.headers_sent && !st.head_delivered {
                match st.req.poll_headers() {
                    VStream::Next(Ok(fields)) => {
                        let mut status = Status::OK;
                        let mut headers = SimpleHeaders::new();
                        for (k, v) in fields {
                            let name = String::from_utf8_lossy(&k);
                            let val = String::from_utf8_lossy(&v);
                            if name == ":status" {
                                status = Status::from(val.trim().to_string());
                            } else {
                                headers
                                    .entry(SimpleHeader::from(name.to_string()))
                                    .or_default()
                                    .push(val.to_string());
                            }
                        }
                        let _ = st.head_tx.try_send(Ok((status, headers)));
                        let _ = st.head_tx.close();
                        st.head_delivered = true;
                    }
                    VStream::Next(Err(_)) => {
                        st.response_ended = true;
                    }
                    _ => {}
                }
            }

            if st.head_delivered && !st.response_ended {
                match st.req.poll_body() {
                    VStream::Next(Ok(Some(chunk))) => {
                        if !chunk.is_empty() {
                            st.pending_body.push_back(chunk);
                        }
                    }
                    VStream::Next(Ok(None)) => {
                        if let Some(raw_trailers) = st.req.trailers() {
                            let mut trailers = SimpleHeaders::new();
                            for (k, v) in raw_trailers {
                                let name = String::from_utf8_lossy(k);
                                let val = String::from_utf8_lossy(v);
                                if !name.starts_with(':') {
                                    trailers
                                        .entry(SimpleHeader::from(name.to_string()))
                                        .or_default()
                                        .push(val.to_string());
                                }
                            }
                            let _ = st.trailer_tx.try_send(trailers);
                        }
                        let _ = st.trailer_tx.close();
                        st.response_ended = true;
                    }
                    VStream::Next(Err(_)) => {
                        st.req.reset(error_code::H3_REQUEST_CANCELLED);
                        st.response_ended = true;
                    }
                    _ => {}
                }
            }

            st.flush_pending_body();

            if st.response_ended && st.pending_body.is_empty() {
                let mut done = self.streams.swap_remove(idx);
                done.close_all();
                self.active_streams.fetch_sub(1, Ordering::AcqRel);
                *self
                    .last_used
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner) = self.ctx.clock().now();
            } else {
                idx += 1;
            }
        }

        Some(TaskStatus::Delayed(self.poll_delay))
    }
}
