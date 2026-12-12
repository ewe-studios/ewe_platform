/// IPC bus controller — routes messages between endpoints based on label selectors.
///
/// Platform-agnostic: uses `EncodedMessage`, `IoHub`, and `Remote` which are
/// re-exported per-platform from the parent module.
use std::{
    mem,
    sync::mpsc::Sender,
    thread,
    time::{Duration, Instant},
};

use foundation_context::Ctx;

use super::{EncodedMessage, IoHub, Remote};
use crate::ipc::{
    decode, version::version, ConnectMessage, ConnectMessageAck, EndpointID, Error, Label, Message,
    SelectorMode,
};
use foundation_core::type_uuid::TypeUuid;

struct Endpoint {
    id: EndpointID,
    label: Label,
    remote: Remote,
}

impl PartialEq for Endpoint {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label && self.remote == other.remote
    }
}

pub(crate) struct BusController {
    label: Label,
    token: String,
    #[allow(dead_code)]
    endpoint_id: EndpointID,
    sender: Sender<EncodedMessage>,
    endpoints: Vec<Endpoint>,
    message_buffer: Vec<(Instant, EncodedMessage)>,
    message_buffer_swap: Vec<(Instant, EncodedMessage)>,
    io_hub: IoHub,
    last_detect_reachable: Instant,
    ctx: Ctx,
}

impl BusController {
    pub(crate) fn new(
        endpoint_id: EndpointID,
        label: Label,
        token: String,
        sender: Sender<EncodedMessage>,
        io_hub: IoHub,
        ctx: Ctx,
    ) -> Self {
        Self {
            endpoint_id,
            label,
            token,
            sender,
            endpoints: Vec::default(),
            message_buffer: Vec::default(),
            message_buffer_swap: Vec::default(),
            io_hub,
            last_detect_reachable: ctx.clock().now(),
            ctx,
        }
    }

    pub fn run(mut self) {
        thread::Builder::new()
            .name(String::from("ipmb bus controller"))
            .spawn(move || loop {
                let msg = match self.io_hub.recv(None, None, &self.ctx) {
                    Ok(msg) => msg,
                    Err(Error::VersionMismatch(_, _)) => {
                        // Can't send back version mismatch reply without a remote reference
                        continue;
                    }
                    _ => continue,
                };

                let now = self.ctx.clock().now();

                let (remain, endpoint_connected) = self.handle_message(msg);

                if let Some(remain) = remain {
                    if !remain.selector.ttl.is_zero() {
                        self.message_buffer
                            .push((now + remain.selector.ttl, remain));
                    }
                } else if endpoint_connected && !self.message_buffer.is_empty() {
                    let mut message_buffer = mem::take(&mut self.message_buffer);

                    for (expire, msg) in message_buffer.drain(..) {
                        let (remain, _) = self.handle_message(msg);
                        if let Some(remain) = remain {
                            if expire > now {
                                self.message_buffer_swap.push((expire, remain));
                            }
                        }
                    }

                    self.message_buffer = message_buffer;
                    mem::swap(&mut self.message_buffer, &mut self.message_buffer_swap);
                }

                self.detect_reachable(now);
                self.maintain(now);
            })
            .expect("failed to spawn ipmb bus controller");
    }

    // Don't read or write self.message_buffer directly
    fn handle_message(
        &mut self,
        mut encoded_msg: EncodedMessage,
    ) -> (Option<EncodedMessage>, bool) {
        let mut routed = false;
        let mut remain = None;
        let mut endpoint_connected = false;

        if encoded_msg.selector.uuid == <ConnectMessage as TypeUuid>::UUID {
            endpoint_connected = self.endpoint_connect(encoded_msg);
        } else {
            self.endpoints.retain(|Endpoint { label, remote, .. }| {
                let mut online = true;

                if routed && encoded_msg.selector.mode == SelectorMode::Unicast {
                    return online;
                }

                if encoded_msg.selector.label_op.validate(label) {
                    match encoded_msg.send(remote) {
                        Ok(()) => routed = true,
                        Err(Error::Disconnect) => online = false,
                        _ => {}
                    }
                }

                online
            });

            if (!routed || encoded_msg.selector.mode == SelectorMode::Multicast)
                && encoded_msg.selector.label_op.validate(&self.label)
            {
                if let Err(err) = self.sender.send(encoded_msg) {
                    if !routed {
                        remain = Some(err.0);
                    }
                }
            } else if !routed {
                remain = Some(encoded_msg);
            }
        }

        (remain, endpoint_connected)
    }

    fn endpoint_connect(&mut self, mut encoded_msg: EncodedMessage) -> bool {
        let remote = encoded_msg.extract_remote();
        let Some(remote) = remote else { return false };

        // Decode ConnectMessage
        let Ok(payload) = decode::<ConnectMessage>(encoded_msg.payload()) else {
            let _ = Message::new(
                encoded_msg.selector.clone(),
                ConnectMessageAck::ErrVersion(version()),
            )
            .into_encoded()
            .send(&remote);
            return false;
        };

        // Version check
        if !payload.version.compatible(version()) {
            let _ = Message::new(
                encoded_msg.selector.clone(),
                ConnectMessageAck::ErrVersion(version()),
            )
            .into_encoded()
            .send(&remote);
            return false;
        }

        // Token check
        if payload.token != self.token {
            let _ = Message::new(encoded_msg.selector.clone(), ConnectMessageAck::ErrToken)
                .into_encoded()
                .send(&remote);
            return false;
        }

        let endpoint_id = match self.ctx.require_env() {
            Ok(env) => match EndpointID::new(env.entropy().as_ref()) {
                Ok(endpoint_id) => endpoint_id,
                Err(error) => {
                    tracing::error!("endpoint id: {error}");
                    return false;
                }
            },
            Err(error) => {
                tracing::error!("endpoint id: {error}");
                return false;
            }
        };

        // Send ack
        if let Err(err) = Message::new(
            encoded_msg.selector.clone(),
            ConnectMessageAck::Ok(endpoint_id),
        )
        .into_encoded()
        .send(&remote)
        {
            tracing::error!("connect ack: {:?}", err);
            return false;
        }

        let pair = Endpoint {
            id: endpoint_id,
            label: payload.label,
            remote,
        };
        tracing::debug!(endpoint_id = ?pair.id, label = ?pair.label, "ipc endpoint registered");

        // Don't add duplicates
        if self
            .endpoints
            .iter()
            .any(|ep| ep.label == pair.label && ep.remote == pair.remote)
        {
            return false;
        }

        self.endpoints.push(pair);
        true
    }

    fn detect_reachable(&mut self, now: Instant) {
        if now - self.last_detect_reachable > Duration::from_secs(30) {
            self.endpoints.retain(|ep| !ep.remote.is_dead());
            self.last_detect_reachable = now;
        }
    }

    fn maintain(&mut self, now: Instant) {
        self.message_buffer.retain(|(expire, _)| *expire > now);
    }
}
