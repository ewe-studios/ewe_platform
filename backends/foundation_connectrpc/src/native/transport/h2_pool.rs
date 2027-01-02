//! Multiplexed HTTP/2 connection pool (`H2Pool`).
//!
//! Reuses live `H2Channel` TCP connections keyed by `(scheme, authority)` up to
//! [`PoolConfig::max_concurrent_streams`] per connection and evicts idle
//! connections using the injected `Ctx` clock.

use std::collections::{HashMap, VecDeque};
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bytes::Bytes;
use foundation_compact::Instant;
use foundation_context::Ctx;
use foundation_core::valtron::{
    self, Pipe, PipeReceiver, PipeSender, TaskIterator, TaskStatus, TryRecvError,
};
use foundation_netio::http2::channel::{H2Channel, H2StreamEvent};
use foundation_netio::http2::connection::H2Request;
use foundation_netio::shared::http::{
    Proto, RequestDescriptor, SimpleHeader, SimpleHeaders, Status,
};

use crate::shared::transport::{
    body_stream_from_pipe, head_stream_from_pipe, Transport, TransportCapabilities, TransportError,
    TransportStream,
};

use super::pool_config::PoolConfig;

const POLL_DELAY: Duration = Duration::from_millis(1);

type PoolKey = (String, String);

struct H2StreamCommand {
    method: String,
    scheme: String,
    authority: String,
    path: String,
    headers: SimpleHeaders,
    send_rx: PipeReceiver<Bytes>,
    head_tx: PipeSender<(Status, SimpleHeaders)>,
    body_tx: PipeSender<Bytes>,
    trailer_tx: PipeSender<SimpleHeaders>,
}

struct ActiveH2Stream {
    send_rx: PipeReceiver<Bytes>,
    head_tx: PipeSender<(Status, SimpleHeaders)>,
    body_tx: PipeSender<Bytes>,
    trailer_tx: PipeSender<SimpleHeaders>,
    head_sent: bool,
    request_ended: bool,
    response_ended: bool,
    pending_body: VecDeque<Bytes>,
}

impl ActiveH2Stream {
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

    fn close_all(&mut self) {
        let _ = self.head_tx.close();
        let _ = self.body_tx.close();
        let _ = self.trailer_tx.close();
    }
}

struct H2PooledConn {
    cmd_tx: PipeSender<H2StreamCommand>,
    active_streams: Arc<AtomicUsize>,
    last_used: Arc<Mutex<Instant>>,
    alive: Arc<AtomicBool>,
}

/// Multiplexed HTTP/2 client transport backed by a connection pool.
#[derive(Clone)]
pub struct H2Pool {
    config: PoolConfig,
    ctx: Ctx,
    conns: Arc<Mutex<HashMap<PoolKey, Vec<Arc<H2PooledConn>>>>>,
}

impl H2Pool {
    /// Build a new multiplexed HTTP/2 pool with `config` and clock context `ctx`.
    #[must_use]
    pub fn new(config: PoolConfig, ctx: Ctx) -> Self {
        Self {
            config,
            ctx,
            conns: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Return the pool configuration.
    #[must_use]
    pub fn config(&self) -> &PoolConfig {
        &self.config
    }

    /// Number of currently live pooled H2 connections across all targets.
    #[must_use]
    pub fn active_connections(&self) -> usize {
        let guard = self.conns.lock().expect("h2 pool lock");
        guard
            .values()
            .flat_map(|list| list.iter())
            .filter(|c| c.alive.load(Ordering::Acquire))
            .count()
    }

    /// Evict idle connections whose idle time exceeds [`PoolConfig::idle_timeout`]
    /// according to `ctx.clock().now()`. Returns the number of evicted connections.
    pub fn evict_idle(&self) -> usize {
        let now = self.ctx.clock().now();
        let mut evicted = 0;
        let mut guard = self.conns.lock().expect("h2 pool lock");
        for list in guard.values_mut() {
            list.retain(|conn| {
                if !conn.alive.load(Ordering::Acquire) {
                    evicted += 1;
                    return false;
                }
                let active = conn.active_streams.load(Ordering::Acquire);
                if active == 0 {
                    let last = *conn.last_used.lock().expect("last_used lock");
                    if now.saturating_duration_since(last) >= self.config.idle_timeout {
                        conn.alive.store(false, Ordering::Release);
                        let _ = conn.cmd_tx.close();
                        evicted += 1;
                        return false;
                    }
                }
                true
            });
        }
        guard.retain(|_, list| !list.is_empty());
        evicted
    }

    fn spawn_connection(&self, addr: SocketAddr) -> Result<Arc<H2PooledConn>, TransportError> {
        let stream = TcpStream::connect(addr)
            .map_err(|e| TransportError::Connect(Arc::new(e)))?;
        stream
            .set_nonblocking(true)
            .map_err(|e| TransportError::Connect(Arc::new(e)))?;

        let (cmd_tx, cmd_rx) =
            Pipe::<H2StreamCommand>::with_depth(self.config.max_concurrent_streams.max(8));
        let active_streams = Arc::new(AtomicUsize::new(0));
        let last_used = Arc::new(Mutex::new(self.ctx.clock().now()));
        let alive = Arc::new(AtomicBool::new(true));

        let pump = H2PoolPump {
            stream,
            channel: H2Channel::new(false),
            handshaken: false,
            pending_out: Vec::new(),
            cmd_rx,
            pending_cmds: VecDeque::new(),
            streams: HashMap::new(),
            active_streams: Arc::clone(&active_streams),
            last_used: Arc::clone(&last_used),
            alive: Arc::clone(&alive),
            ctx: self.ctx.clone(),
        };

        valtron::send(pump)
            .map_err(|e| TransportError::Connect(Arc::new(io::Error::other(e.to_string()))))?;

        Ok(Arc::new(H2PooledConn {
            cmd_tx,
            active_streams,
            last_used,
            alive,
        }))
    }
}

impl Transport for H2Pool {
    fn capabilities(&self) -> TransportCapabilities {
        TransportCapabilities {
            request_streaming: true,
            full_duplex: true,
            h2_trailers: true,
            http_versions: &[Proto::HTTP20],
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

        let conn = {
            let mut guard = self.conns.lock().expect("h2 pool lock");
            let list = guard.entry(key).or_default();
            list.retain(|c| c.alive.load(Ordering::Acquire));

            if let Some(existing) = list
                .iter()
                .find(|c| c.active_streams.load(Ordering::Acquire) < self.config.max_concurrent_streams)
                .cloned()
            {
                existing
            } else {
                if list.len() >= self.config.max_connections_per_host {
                    // Reuse the least-loaded live connection if all are at capacity.
                    if let Some(least) = list
                        .iter()
                        .min_by_key(|c| c.active_streams.load(Ordering::Acquire))
                        .cloned()
                    {
                        least
                    } else {
                        return Err(TransportError::Protocol(
                            "h2 pool has no available connection".to_string(),
                        ));
                    }
                } else {
                    let addr: SocketAddr = (host.as_str(), port)
                        .to_socket_addrs()
                        .map_err(|e| TransportError::Connect(Arc::new(e)))?
                        .next()
                        .ok_or_else(|| {
                            TransportError::Connect(Arc::new(io::Error::new(
                                io::ErrorKind::AddrNotAvailable,
                                format!("no address for {authority}"),
                            )))
                        })?;
                    let new_conn = self.spawn_connection(addr)?;
                    list.push(Arc::clone(&new_conn));
                    new_conn
                }
            }
        };

        let (send_tx, send_rx) = Pipe::<Bytes>::new();
        let (head_tx, head_rx) = Pipe::<(Status, SimpleHeaders)>::with_depth(1);
        let (body_tx, body_rx) = Pipe::<Bytes>::with_depth(64);
        let (trailer_tx, trailer_rx) = Pipe::<SimpleHeaders>::with_depth(1);

        let cmd = H2StreamCommand {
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

        conn.active_streams.fetch_add(1, Ordering::AcqRel);
        *conn.last_used.lock().expect("last_used lock") = self.ctx.clock().now();

        if conn.cmd_tx.try_send(cmd).is_err() {
            conn.active_streams.fetch_sub(1, Ordering::AcqRel);
            return Err(TransportError::Connect(Arc::new(io::Error::other(
                "h2 pool command queue full or closed",
            ))));
        }

        Ok(TransportStream {
            send_body: Arc::new(send_tx),
            head: head_stream_from_pipe(head_rx),
            recv_body: body_stream_from_pipe(body_rx),
            trailers: trailer_rx,
        })
    }
}

struct H2PoolPump {
    stream: TcpStream,
    channel: H2Channel,
    handshaken: bool,
    pending_out: Vec<u8>,
    cmd_rx: PipeReceiver<H2StreamCommand>,
    pending_cmds: VecDeque<H2StreamCommand>,
    streams: HashMap<u32, ActiveH2Stream>,
    active_streams: Arc<AtomicUsize>,
    last_used: Arc<Mutex<Instant>>,
    alive: Arc<AtomicBool>,
    ctx: Ctx,
}

impl H2PoolPump {
    fn write_out(&mut self) -> io::Result<()> {
        let drained = self.channel.drain_output();
        if !drained.is_empty() {
            self.pending_out.extend_from_slice(&drained);
        }
        while !self.pending_out.is_empty() {
            match self.stream.write(&self.pending_out) {
                Ok(0) => {
                    return Err(io::Error::new(
                        io::ErrorKind::WriteZero,
                        "h2 pool socket closed",
                    ));
                }
                Ok(n) => {
                    self.pending_out.drain(..n);
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    fn read_in(&mut self) -> io::Result<bool> {
        let mut buf = [0u8; 16 * 1024];
        let mut read_any = false;
        loop {
            match self.stream.read(&mut buf) {
                Ok(0) => {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "h2 peer closed connection",
                    ));
                }
                Ok(n) => {
                    self.channel.feed_input(&buf[..n]);
                    read_any = true;
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
            }
        }
        Ok(read_any)
    }

    fn open_pending_commands(&mut self) {
        while let Some(cmd) = self.pending_cmds.pop_front() {
            let mut h2_headers = Vec::new();
            for (k, vals) in &cmd.headers {
                let lower = k.to_string().to_ascii_lowercase();
                for v in vals {
                    h2_headers.push((
                        Bytes::copy_from_slice(lower.as_bytes()),
                        Bytes::copy_from_slice(v.as_bytes()),
                    ));
                }
            }
            let h2_req = H2Request {
                method: Bytes::copy_from_slice(cmd.method.to_uppercase().as_bytes()),
                scheme: Bytes::copy_from_slice(cmd.scheme.as_bytes()),
                authority: Bytes::copy_from_slice(cmd.authority.as_bytes()),
                path: Bytes::copy_from_slice(cmd.path.as_bytes()),
                headers: h2_headers,
                body: None,
                end_stream: false,
            };
            match self.channel.send_request(&h2_req) {
                Ok(sid) => {
                    self.streams.insert(
                        sid,
                        ActiveH2Stream {
                            send_rx: cmd.send_rx,
                            head_tx: cmd.head_tx,
                            body_tx: cmd.body_tx,
                            trailer_tx: cmd.trailer_tx,
                            head_sent: false,
                            request_ended: false,
                            response_ended: false,
                            pending_body: VecDeque::new(),
                        },
                    );
                }
                Err(_) => {
                    let _ = cmd.head_tx.try_send((Status::BadGateway, SimpleHeaders::new()));
                    let _ = cmd.head_tx.close();
                    let _ = cmd.body_tx.close();
                    let _ = cmd.trailer_tx.close();
                    self.active_streams.fetch_sub(1, Ordering::AcqRel);
                }
            }
        }
    }

    fn pump_outbound_bodies(&mut self) {
        for (&sid, st) in &mut self.streams {
            if st.request_ended {
                continue;
            }
            loop {
                match st.send_rx.try_recv() {
                    Ok(chunk) => {
                        if !chunk.is_empty() {
                            let _ = self.channel.send_data_frame(sid, &chunk, false);
                        }
                    }
                    Err(TryRecvError::Closed) => {
                        let _ = self.channel.send_data_frame(sid, &[], true);
                        st.request_ended = true;
                        break;
                    }
                    Err(TryRecvError::Empty) => break,
                }
            }
        }
    }

    fn pump_inbound_events(&mut self) -> bool {
        loop {
            match self.channel.recv_stream_event() {
                Ok(Some((sid, H2StreamEvent::Trailers { headers, .. }))) => {
                    if let Some(st) = self.streams.get_mut(&sid) {
                        if !st.head_sent {
                            let mut status = Status::OK;
                            let mut resp_headers = SimpleHeaders::new();
                            let mut has_grpc_status = false;
                            for (name, value) in &headers {
                                let n = String::from_utf8_lossy(name);
                                let v = String::from_utf8_lossy(value);
                                if n == ":status" {
                                    status = Status::from(v.trim().to_string());
                                } else {
                                    if n.eq_ignore_ascii_case("grpc-status") {
                                        has_grpc_status = true;
                                    }
                                    resp_headers
                                        .entry(SimpleHeader::from(n.to_string()))
                                        .or_default()
                                        .push(v.to_string());
                                }
                            }
                            let _ = st.head_tx.try_send((status, resp_headers.clone()));
                            let _ = st.head_tx.close();
                            st.head_sent = true;
                            if has_grpc_status {
                                let _ = st.trailer_tx.try_send(resp_headers);
                                let _ = st.trailer_tx.close();
                                st.response_ended = true;
                            }
                        } else {
                            let mut trailers = SimpleHeaders::new();
                            for (name, value) in &headers {
                                let n = String::from_utf8_lossy(name);
                                let v = String::from_utf8_lossy(value);
                                if !n.starts_with(':') {
                                    trailers
                                        .entry(SimpleHeader::from(n.to_string()))
                                        .or_default()
                                        .push(v.to_string());
                                }
                            }
                            let _ = st.trailer_tx.try_send(trailers);
                            let _ = st.trailer_tx.close();
                            st.response_ended = true;
                        }
                    }
                }
                Ok(Some((
                    sid,
                    H2StreamEvent::Data {
                        data,
                        end_stream,
                        ..
                    },
                ))) => {
                    if let Some(st) = self.streams.get_mut(&sid) {
                        if !data.is_empty() {
                            st.pending_body.push_back(data);
                        }
                        st.flush_pending_body();
                        if end_stream {
                            st.response_ended = true;
                        }
                    }
                }
                Ok(None) => return false,
                Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(_) => return false,
            }
        }
        true
    }

    fn finish_completed_streams(&mut self) {
        let mut completed = Vec::new();
        for (&sid, st) in &mut self.streams {
            st.flush_pending_body();
            if st.response_ended && st.pending_body.is_empty() {
                completed.push(sid);
            }
        }
        for sid in completed {
            if let Some(mut st) = self.streams.remove(&sid) {
                st.close_all();
                self.active_streams.fetch_sub(1, Ordering::AcqRel);
                *self.last_used.lock().expect("last_used lock") = self.ctx.clock().now();
            }
        }
    }

    fn shutdown_all(&mut self) {
        self.alive.store(false, Ordering::Release);
        for (_, mut st) in self.streams.drain() {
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

impl TaskIterator for H2PoolPump {
    type Ready = ();
    type Pending = ();

    fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<(), ()>> {
        // Accept newly submitted streams.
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

        if let Err(_) = self.read_in() {
            self.shutdown_all();
            return None;
        }

        if !self.handshaken {
            match self.channel.client_handshake_step() {
                Ok(()) => {
                    self.handshaken = true;
                }
                Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
                    if self.write_out().is_err() {
                        self.shutdown_all();
                        return None;
                    }
                    return Some(TaskStatus::Delayed(POLL_DELAY));
                }
                Err(_) => {
                    self.shutdown_all();
                    return None;
                }
            }
        }

        self.open_pending_commands();
        self.pump_outbound_bodies();

        if !self.pump_inbound_events() {
            self.shutdown_all();
            return None;
        }

        self.finish_completed_streams();

        if self.write_out().is_err() {
            self.shutdown_all();
            return None;
        }

        Some(TaskStatus::Delayed(POLL_DELAY))
    }
}
