//! Control recovery on one stub without changing a client's network address.

use super::{BacklogConfig, Ctx, LiveChannel, PublishedUpdate, SimpleIncomingRequest, StubError};
use foundation_ui_http::ViewRequest;
use foundation_ui_wire::Platform;
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, MutexGuard},
};

mod feed;
pub(super) use feed::LiveRoute;

/// Select the platform from the request's negotiated hello. Requests without a hello use Web.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RecoveryClient {
    All,
    Web,
    Ios,
    Android,
    Other,
}

impl RecoveryClient {
    fn identify(ctx: &Ctx, request: &SimpleIncomingRequest) -> Self {
        // Use the normal hello decoder. Keep the original request body for the route.
        let metadata = SimpleIncomingRequest::builder()
            .with_url(request.request_url.clone())
            .with_uri(request.request_uri.clone())
            .with_headers(request.headers.clone())
            .with_preserved_headers()
            .build();
        let Some(view) = metadata
            .ok()
            .and_then(|entry| ViewRequest::new(ctx, entry).ok())
        else {
            return Self::Other;
        };
        match view.render_context().platform() {
            Platform::Web => Self::Web,
            Platform::Ios => Self::Ios,
            Platform::Android => Self::Android,
            _ => Self::Other,
        }
    }
}

/// Current connections and held requests, plus cumulative request counts.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecoveryStatus {
    pub active_feeds: usize,
    pub waiting: usize,
    pub held_snapshots: usize,
    pub held_actions: usize,
    /// Requests for registered views, excluding assets and actions.
    pub loads: usize,
    /// Explicit POST resume requests and GET requests with a cursor, including zero.
    pub resumes: usize,
}

#[derive(Default)]
struct Gate {
    held: bool,
    requests: Vec<async_channel::Sender<Decision>>,
}

#[derive(Clone, Copy)]
pub(super) enum Decision {
    Release,
    Reject,
    Close,
}

impl Gate {
    fn wait(&mut self) -> Option<async_channel::Receiver<Decision>> {
        if !self.held {
            return None;
        }
        self.requests.retain(|entry| !entry.is_closed());
        let (tx, rx) = async_channel::bounded(1);
        self.requests.push(tx);
        Some(rx)
    }

    fn finish(&mut self, decision: Decision) {
        self.held = false;
        for request in self.requests.drain(..) {
            // A cancelled request drops its receiver. Each remaining request receives one decision.
            if let Err(async_channel::TrySendError::Full(_)) = request.try_send(decision) {
                unreachable!("each request receives only one decision");
            }
        }
    }

    fn count(&self) -> usize {
        self.requests
            .iter()
            .filter(|entry| !entry.is_closed())
            .count()
    }
}

#[derive(Default)]
struct Peer {
    channel: Option<LiveChannel>,
    reconnects: Gate,
    snapshots: Gate,
    actions: Gate,
    loads: usize,
    resumes: usize,
}

struct State {
    peers: BTreeMap<RecoveryClient, Peer>,
    publications: Vec<PublishedUpdate>,
    stream: Option<u64>,
    backlog: BacklogConfig,
    closed: bool,
}

/// A handle to one stub. Clones address the same platform and share its counters.
#[derive(Clone)]
pub struct RecoveryControl {
    target: RecoveryClient,
    shared: Arc<Mutex<State>>,
}

impl RecoveryControl {
    pub(super) fn new(stream: Option<u64>, backlog: BacklogConfig) -> Self {
        let peers = [
            RecoveryClient::Web,
            RecoveryClient::Ios,
            RecoveryClient::Android,
            RecoveryClient::Other,
        ]
        .into_iter()
        .map(|target| (target, Peer::default()))
        .collect();
        Self {
            target: RecoveryClient::All,
            shared: Arc::new(Mutex::new(State {
                peers,
                stream,
                backlog,
                publications: Vec::new(),
                closed: false,
            })),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.shared
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(super) fn select(&self, target: RecoveryClient) -> Self {
        Self {
            target,
            shared: Arc::clone(&self.shared),
        }
    }

    pub(super) fn request(&self, ctx: &Ctx, request: &SimpleIncomingRequest) -> Self {
        self.select(RecoveryClient::identify(ctx, request))
    }

    fn includes(&self, client: RecoveryClient) -> bool {
        self.target == RecoveryClient::All || self.target == client
    }

    /// Read current counts for the selected platform or all platforms.
    #[must_use]
    pub fn status(&self) -> RecoveryStatus {
        let mut status = RecoveryStatus::default();
        for (&client, peer) in &self.lock().peers {
            if self.includes(client) {
                status.active_feeds += peer.channel.as_ref().map_or(0, LiveChannel::conn_count);
                status.waiting += peer.reconnects.count();
                status.held_snapshots += peer.snapshots.count();
                status.held_actions += peer.actions.count();
                status.loads += peer.loads;
                status.resumes += peer.resumes;
            }
        }
        status
    }

    fn update(&self, live: bool, apply: impl Fn(&mut Peer)) -> Result<(), StubError> {
        let mut state = self.lock();
        if state.closed {
            return Err(StubError::Closed);
        }
        if live && state.stream.is_none() {
            return Err(StubError::NoSubscription);
        }
        for (&client, peer) in &mut state.peers {
            if self.includes(client) {
                apply(peer);
            }
        }
        Ok(())
    }

    /// Disconnect selected feeds. Keep their replay history.
    ///
    /// # Errors
    /// Returns an error if the stub stopped or has no stream.
    pub fn disconnect_feeds(&self) -> Result<(), StubError> {
        self.update(true, |peer| {
            if let Some(channel) = &peer.channel {
                channel.close();
            }
        })
    }

    /// Pause new feed requests before subscription. Existing feeds continue.
    ///
    /// # Errors
    /// Returns an error if the stub stopped or has no stream.
    pub fn pause_reconnects(&self) -> Result<(), StubError> {
        self.update(true, |peer| peer.reconnects.held = true)
    }

    /// Resume waiting and future feed requests with their original cursors.
    ///
    /// # Errors
    /// Returns an error if the stub stopped or has no stream.
    pub fn resume_reconnects(&self) -> Result<(), StubError> {
        self.update(true, |peer| peer.reconnects.finish(Decision::Release))
    }

    /// Return 410 Gone for waiting feeds. Future requests use normal replay.
    ///
    /// # Errors
    /// Returns an error if the stub stopped or has no stream.
    pub fn expire_reconnects(&self) -> Result<(), StubError> {
        self.update(true, |peer| peer.reconnects.finish(Decision::Reject))
    }

    /// Keep each rendered view until release. The response retains its original bytes.
    ///
    /// # Errors
    /// Returns an error if the stub stopped.
    pub fn hold_snapshots(&self) -> Result<(), StubError> {
        self.update(false, |peer| peer.snapshots.held = true)
    }

    /// Send the captured views and allow new views to pass.
    ///
    /// # Errors
    /// Returns an error if the stub stopped.
    pub fn release_snapshots(&self) -> Result<(), StubError> {
        self.update(false, |peer| peer.snapshots.finish(Decision::Release))
    }

    /// Pause actions before their handlers run.
    ///
    /// # Errors
    /// Returns an error if the stub stopped.
    pub fn hold_actions(&self) -> Result<(), StubError> {
        self.update(false, |peer| peer.actions.held = true)
    }

    /// Run waiting actions and allow new actions to pass.
    ///
    /// # Errors
    /// Returns an error if the stub stopped.
    pub fn release_actions(&self) -> Result<(), StubError> {
        self.update(false, |peer| peer.actions.finish(Decision::Release))
    }

    /// Return 503 for held actions without running them. Future actions proceed.
    ///
    /// # Errors
    /// Returns an error if the stub stopped.
    pub fn fail_actions(&self) -> Result<(), StubError> {
        self.update(false, |peer| peer.actions.finish(Decision::Reject))
    }

    async fn wait(&self, prepare: impl FnOnce(&mut Peer) -> &mut Gate) -> Decision {
        let pending = {
            let mut state = self.lock();
            if state.closed {
                return Decision::Close;
            }
            let peer = state
                .peers
                .get_mut(&self.target)
                .expect("a request selects one platform");
            prepare(peer).wait()
        };
        match pending {
            Some(rx) => rx.recv().await.unwrap_or(Decision::Close),
            None => Decision::Release,
        }
    }

    pub(super) async fn action(&self) -> Decision {
        self.wait(|peer| &mut peer.actions).await
    }

    pub(super) async fn snapshot(&self) -> Decision {
        self.wait(|peer| {
            peer.loads += 1;
            &mut peer.snapshots
        })
        .await
    }

    pub(super) fn close(&self) {
        let mut state = self.lock();
        state.closed = true;
        for peer in state.peers.values_mut() {
            peer.actions.finish(Decision::Close);
            peer.snapshots.finish(Decision::Close);
            peer.reconnects.finish(Decision::Close);
            if let Some(channel) = peer.channel.take() {
                channel.close();
            }
        }
        state.publications.clear();
    }
}
