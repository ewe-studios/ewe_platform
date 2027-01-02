//! Production example for `foundation_cloudflare_ext`:
//! - `HibernatingWsHub<S, ConnectWsAttachment>` with `set_auto_response`,
//!   `accept_with_attachment`, `attachment`, and `broadcast_tagged`
//! - `SignalrWsHub` with `SignalrAttachment` and `broadcast_signalr_group`
//! - `D1SessionMiddleware` propagating `x-d1-bookmark` through `Ctx`
//! - Real `#[cfg(target_arch = "wasm32")]` Cloudflare Worker and Durable Object wiring
//!
//! Run on native with:
//! `cargo run -p foundation_cloudflare_ext --all-features --example cloudflare_worker_hibernation_and_d1`

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use foundation_cloudflare_ext::d1_sessions::{
    ActiveD1Session, D1BatchResult, D1Binding, D1BookmarkState, D1Constraint, D1SessionConfig,
    D1SessionError, D1SessionFactory, D1SessionHandle, D1SessionMiddleware,
};
use foundation_cloudflare_ext::hibernation::{
    ConnectWsAttachment, HibernatingSocket, HibernatingState, HibernatingWsHub, HibernationConfig,
    HibernationError, ProtocolKind,
};
use foundation_cloudflare_ext::signalr::{
    broadcast_signalr_group, SignalrAttachment, SignalrWsHub,
};
use foundation_context::Ctx;
use foundation_http::shared::middleware::{HttpMiddleware, RequestAction, RequestMeta, ResponseHead};
use foundation_netio::shared::http::{
    Proto, SimpleHeader, SimpleHeaders, SimpleIncomingRequest, SimpleMethod, Status,
};
use futures_lite::future::block_on;

// ── Native local runtime adapters implementing the Cloudflare port traits ──

#[derive(Default)]
struct LocalSocketState {
    attachment: Option<Vec<u8>>,
    binary_frames: Vec<Vec<u8>>,
    text_frames: Vec<String>,
}

/// Local in-process `HibernatingSocket` adapter for native execution.
#[derive(Clone)]
struct LocalHibernatingSocket {
    peer_id: String,
    state: Arc<Mutex<LocalSocketState>>,
}

impl LocalHibernatingSocket {
    fn new(peer_id: impl Into<String>) -> Self {
        Self {
            peer_id: peer_id.into(),
            state: Arc::new(Mutex::new(LocalSocketState::default())),
        }
    }

    fn binary_frame_count(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .binary_frames
            .len()
    }

    fn text_frame_count(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .text_frames
            .len()
    }
}

impl HibernatingSocket for LocalHibernatingSocket {
    fn serialize_attachment_bytes(&self, bytes: &[u8]) -> Result<(), HibernationError> {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.attachment = Some(bytes.to_vec());
        Ok(())
    }

    fn deserialize_attachment_bytes(&self) -> Result<Option<Vec<u8>>, HibernationError> {
        let guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        Ok(guard.attachment.clone())
    }

    fn send_bytes(&self, data: &[u8]) -> Result<(), HibernationError> {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.binary_frames.push(data.to_vec());
        Ok(())
    }

    fn send_text(&self, text: &str) -> Result<(), HibernationError> {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.text_frames.push(text.to_string());
        Ok(())
    }
}

struct RegisteredSocket {
    socket: LocalHibernatingSocket,
    tags: Vec<String>,
}

#[derive(Default)]
struct LocalDoStateInner {
    sockets: Vec<RegisteredSocket>,
    auto_response: Option<(String, String)>,
}

/// Local in-process `HibernatingState` adapter mirroring Durable Object storage.
#[derive(Clone, Default)]
struct LocalHibernatingState {
    inner: Arc<Mutex<LocalDoStateInner>>,
}

impl HibernatingState for LocalHibernatingState {
    type Socket = LocalHibernatingSocket;

    fn set_auto_response(&self, request: &str, response: &str) -> Result<(), HibernationError> {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.auto_response = Some((request.to_string(), response.to_string()));
        Ok(())
    }

    fn accept_websocket_with_tags(
        &self,
        socket: &Self::Socket,
        tags: &[&str],
    ) -> Result<(), HibernationError> {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.sockets.push(RegisteredSocket {
            socket: socket.clone(),
            tags: tags.iter().map(|tag| (*tag).to_string()).collect(),
        });
        Ok(())
    }

    fn get_websockets(&self) -> Vec<Self::Socket> {
        let guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.sockets.iter().map(|e| e.socket.clone()).collect()
    }

    fn get_websockets_with_tag(&self, tag: &str) -> Vec<Self::Socket> {
        let guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard
            .sockets
            .iter()
            .filter(|e| e.tags.iter().any(|t| t == tag))
            .map(|e| e.socket.clone())
            .collect()
    }
}

/// Local `D1SessionFactory` advancing a monotonic bookmark token on each batch.
struct LocalD1Database {
    sequence: Mutex<u64>,
}

impl LocalD1Database {
    fn new() -> Self {
        Self {
            sequence: Mutex::new(100),
        }
    }
}

struct LocalD1Session {
    opened_with: String,
    latest_bookmark: Mutex<Option<String>>,
    db_sequence: Arc<Mutex<u64>>,
}

impl D1SessionFactory for LocalD1Database {
    fn with_session(&self, constraint_or_bookmark: &str) -> Arc<dyn D1SessionHandle> {
        let next_seq = {
            let guard = self
                .sequence
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            *guard
        };
        Arc::new(LocalD1Session {
            opened_with: constraint_or_bookmark.to_string(),
            latest_bookmark: Mutex::new(None),
            db_sequence: Arc::new(Mutex::new(next_seq)),
        })
    }
}

#[async_trait]
impl D1SessionHandle for LocalD1Session {
    fn opened_with(&self) -> &str {
        &self.opened_with
    }

    fn get_bookmark(&self) -> Option<String> {
        self.latest_bookmark
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    async fn batch(&self, statements: &[String]) -> Result<D1BatchResult, D1SessionError> {
        if statements.is_empty() {
            return Err(D1SessionError::BatchFailed(
                "batch must include at least one SQL statement".to_string(),
            ));
        }
        let mut seq = self
            .db_sequence
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *seq += statements.len() as u64;
        let bookmark = format!("00000000-{:08x}-00004e20-primary", *seq);
        let mut slot = self
            .latest_bookmark
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *slot = Some(bookmark.clone());
        Ok(D1BatchResult {
            statements_run: statements.len(),
            bookmark: Some(bookmark),
        })
    }
}

// ── Real Cloudflare Workers wasm32 Durable Object and D1 binding wiring ──

#[cfg(target_arch = "wasm32")]
#[allow(dead_code)]
mod cloudflare_worker_wiring {
    use std::sync::Arc;

    use foundation_cloudflare_ext::d1_sessions::{D1Binding, D1SessionConfig, D1SessionMiddleware};
    use foundation_cloudflare_ext::d1_sessions_cf::CfD1Binding;
    use foundation_cloudflare_ext::hibernation::{
        ConnectWsAttachment, HibernatingWsHub, HibernationConfig, HibernationError, ProtocolKind,
    };
    use foundation_cloudflare_ext::hibernation_cf::{CfHibernatingSocket, CfHibernatingState};
    use foundation_context::Ctx;
    use foundation_db::wasm::bindgen::D1Database;
    use worker::{State, WebSocket};

    /// Wire a Cloudflare Durable Object `State` into `HibernatingWsHub`.
    pub fn accept_connect_stream(
        state: &State,
        ws: WebSocket,
        stream_id: String,
    ) -> Result<(), HibernationError> {
        let cf_state = CfHibernatingState::new(state);
        let hub: HibernatingWsHub<'_, _, ConnectWsAttachment> =
            HibernatingWsHub::with_config(&cf_state, HibernationConfig::new());
        hub.set_auto_response("ping", "pong")?;

        let attachment = ConnectWsAttachment {
            procedure: "/acme.chat.v1.Chat/Stream".to_string(),
            protocol: ProtocolKind::Connect,
            codec_name: "proto".to_string(),
            compression: None,
            headers: vec![
                ("x-tenant".to_string(), "acme".to_string()),
                ("x-stream-id".to_string(), stream_id),
            ],
        };
        let cf_socket = CfHibernatingSocket::new(ws);
        hub.accept_with_attachment(&cf_socket, &["tenant:acme"], &attachment)
    }

    /// Inject a Cloudflare `D1Database` binding into `Ctx` for `D1SessionMiddleware`.
    pub fn configure_d1_middleware(ctx: &Ctx, db: Arc<D1Database>) -> D1SessionMiddleware {
        ctx.store(D1Binding::new(Arc::new(CfD1Binding::new(db))));
        D1SessionMiddleware::new(D1SessionConfig::new())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    block_on(async {
        // 1. ConnectRPC WebSocket hibernation hub.
        let connect_state = LocalHibernatingState::default();
        let connect_hub: HibernatingWsHub<'_, _, ConnectWsAttachment> =
            HibernatingWsHub::with_config(
                &connect_state,
                HibernationConfig::new().with_max_attachment_bytes(2048),
            );
        connect_hub.set_auto_response("ping", "pong")?;

        let ws_a = LocalHibernatingSocket::new("conn-a");
        let ws_b = LocalHibernatingSocket::new("conn-b");

        connect_hub.accept_with_attachment(
            &ws_a,
            &["room:ops", "tenant:acme"],
            &ConnectWsAttachment {
                procedure: "/acme.events.v1.Events/Subscribe".to_string(),
                protocol: ProtocolKind::Connect,
                codec_name: "proto".to_string(),
                compression: None,
                headers: vec![("x-tenant".to_string(), "acme".to_string())],
            },
        )?;
        connect_hub.accept_with_attachment(
            &ws_b,
            &["room:ops"],
            &ConnectWsAttachment {
                procedure: "/acme.events.v1.Events/Subscribe".to_string(),
                protocol: ProtocolKind::Connect,
                codec_name: "json".to_string(),
                compression: None,
                headers: vec![("x-tenant".to_string(), "acme".to_string())],
            },
        )?;

        let restored = connect_hub
            .attachment(&ws_a)?
            .ok_or("expected ConnectWsAttachment on ws_a")?;
        let delivered = connect_hub.broadcast_tagged("room:ops", b"\x00\x00\x00\x04ping")?;
        tracing::info!(
            peer = ws_a.peer_id.as_str(),
            codec = restored.codec_name.as_str(),
            delivered,
            "restored ConnectWsAttachment and broadcast frame"
        );
        println!(
            "ConnectRPC HibernatingWsHub: restored codec='{}' procedure='{}', broadcast to {} socket(s) (ws_a frames={})",
            restored.codec_name,
            restored.procedure,
            delivered,
            ws_a.binary_frame_count()
        );

        // 2. SignalR WebSocket hibernation hub.
        let signalr_state = LocalHibernatingState::default();
        let signalr_hub: SignalrWsHub<'_, _> = SignalrWsHub::new(&signalr_state);
        let sr_socket = LocalHibernatingSocket::new("sr-1");

        let mut sr_attachment = SignalrAttachment::pending("sr-conn-900");
        sr_attachment.complete_handshake("json", 1);
        sr_attachment.join_group("alerts");
        sr_attachment.user_id = Some("operator@acme.example".to_string());

        signalr_hub.accept_with_attachment(&sr_socket, &["alerts"], &sr_attachment)?;
        let sr_sent = broadcast_signalr_group(
            &signalr_hub,
            "alerts",
            r#"{"type":1,"target":"alert","arguments":["deploy complete"]}\u001e"#,
        )?;
        println!(
            "SignalrWsHub: delivered {} group message(s) (sr_socket text frames={})",
            sr_sent,
            sr_socket.text_frame_count()
        );

        // 3. D1SessionMiddleware with x-d1-bookmark propagation.
        let ctx = Ctx::host();
        ctx.store(D1Binding::new(Arc::new(LocalD1Database::new())));

        let middleware = D1SessionMiddleware::new(
            D1SessionConfig::new()
                .with_header_name("x-d1-bookmark")
                .with_default_constraint(D1Constraint::FirstPrimary),
        );

        let mut req_headers = SimpleHeaders::new();
        req_headers.insert(
            SimpleHeader::custom("x-d1-bookmark"),
            vec!["00000000-00000064-00004e20-primary".to_string()],
        );
        let mut incoming = SimpleIncomingRequest::builder()
            .with_proto(Proto::HTTP11)
            .with_method(SimpleMethod::POST)
            .with_parsed_url("/api/v1/orders")
            .with_headers(req_headers)
            .build()?;

        let action = middleware.on_request(&ctx, &mut incoming).await;
        assert!(matches!(action, RequestAction::Continue));

        let bookmark_state = ctx
            .get::<D1BookmarkState>()
            .ok_or("D1BookmarkState missing")?;
        let active_session = ctx
            .get::<ActiveD1Session>()
            .ok_or("ActiveD1Session missing")?;
        let batch_result = active_session
            .batch(&[
                "INSERT INTO orders (id, total_cents) VALUES ('ord-1', 4200)".to_string(),
                "INSERT INTO audit_log (event) VALUES ('order_created')".to_string(),
            ])
            .await?;

        let meta = RequestMeta::from_request(&incoming);
        let mut resp_head = ResponseHead {
            status: Status::Created,
            headers: SimpleHeaders::new(),
        };
        let _transform = middleware.on_response_head(&ctx, &meta, &mut resp_head);

        let outgoing_bookmark = resp_head
            .headers
            .get(&SimpleHeader::custom("x-d1-bookmark"))
            .and_then(|vals| vals.first())
            .cloned()
            .ok_or("x-d1-bookmark missing on response head")?;

        println!(
            "D1SessionMiddleware: opened_with='{}', statements_run={}, response x-d1-bookmark='{}'",
            bookmark_state.session_constraint(),
            batch_result.statements_run,
            outgoing_bookmark
        );

        Ok(())
    })
}
