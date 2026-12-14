//! Preserve the normal stream handler and isolate disconnects by platform.

use super::super::SimpleMethod;
use super::super::{
    await_response, select, serve_selected, text_response, Connection, ConnectionResult, Ctx,
    LiveChannel, LiveError, MessageT, PipeSender, PublishedUpdate, Selection, Serve, ServeOutcome,
    SimpleIncomingRequest, Status, StreamHandler, StubError, WriterConfig,
};
use super::{Decision, RecoveryClient, RecoveryControl, State};
use foundation_ui_http::EventDelivery;
use foundation_ui_runtime::{
    action::{ActionRegistry, Origin},
    dispatch::{
        DispatcherBuilder, FeedLease, LiveSink, ReplayError, ReplayFeed, SubscriptionReplay,
    },
};
use foundation_ui_wire::writer::ClientCaps;
use std::sync::Arc;

impl State {
    // A new platform needs only retained frames. Start the channel just before those frames.
    fn channel(&mut self, target: RecoveryClient) -> Result<LiveChannel, StubError> {
        let stream = self.stream.ok_or(StubError::NoSubscription)?;
        let peer = self.peers.get_mut(&target).expect("one feed platform");
        if let Some(channel) = &peer.channel {
            return Ok(channel.clone());
        }
        let start = self
            .backlog
            .limit()
            .map_or(0, |limit| self.publications.len().saturating_sub(limit));
        let channel =
            LiveChannel::resume(stream, start as u64, self.backlog, WriterConfig::default());
        for update in &self.publications[start..] {
            channel
                .sender()
                .push_messages(update.messages.clone())
                .map_err(StubError::Live)?;
        }
        peer.channel = Some(channel.clone());
        Ok(channel)
    }
}

impl RecoveryControl {
    pub(in super::super) fn publish(&self, messages: Vec<MessageT>) -> Result<u64, StubError> {
        let mut state = self.lock();
        if state.closed {
            return Err(StubError::Closed);
        }
        // Validate the first publication even if no client has connected yet.
        if state.peers.values().all(|peer| peer.channel.is_none()) {
            state.channel(RecoveryClient::Web)?;
        }
        // A failed reservation drops all earlier reservations before any peer advances.
        let pending = state
            .peers
            .values()
            .filter_map(|peer| peer.channel.as_ref())
            .map(|channel| {
                channel
                    .sender()
                    .reserve::<LiveError>(|_| Ok(messages.clone()))
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(StubError::Live)?;
        let sequence = pending[0].position();
        for frame in pending {
            frame.publish();
        }
        state
            .publications
            .push(PublishedUpdate { sequence, messages });
        Ok(sequence)
    }

    pub(in super::super) fn publications(&self) -> Vec<PublishedUpdate> {
        self.lock().publications.clone()
    }

    fn attach(
        &self,
        ctx: Ctx,
        request: SimpleIncomingRequest,
        conn: Connection,
        opened: &PipeSender<()>,
        delivery: Option<&EventDelivery>,
    ) -> ConnectionResult {
        let mut state = self.lock();
        if state.closed {
            return ConnectionResult::Close(None);
        }
        let channel = match state.channel(self.target) {
            Ok(channel) => channel,
            Err(error) => {
                return serve_selected(
                    ctx,
                    request,
                    conn,
                    text_response(Status::InternalServerError, &error.to_string()),
                )
            }
        };
        let before = channel.conn_count();
        let result = if let Some(delivery) = delivery {
            // EventDelivery uses the channel in this request for clients without a managed hello.
            ctx.store(channel.clone());
            let feed = Arc::new(ManagedFeed {
                channel: channel.clone(),
                control: self.clone(),
                opened: opened.clone(),
            });
            ctx.store(SubscriptionReplay::new(move |_, _| vec![feed.clone()]));
            delivery.serve(ctx, request, conn)
        } else {
            StreamHandler::for_clients(&ctx)
                .with_channel(channel.clone())
                .serve(ctx, request, conn)
        };
        if channel.conn_count() > before {
            // The subscription waiter checks current counts. One wake covers concurrent arrivals.
            let _ = opened.try_send(());
        }
        result
    }
}

// A managed request attaches its listener when the response future runs.
struct ManagedFeed {
    channel: LiveChannel,
    control: RecoveryControl,
    opened: PipeSender<()>,
}

impl ReplayFeed for ManagedFeed {
    fn stream_id(&self) -> u64 {
        self.channel.stream_id()
    }

    fn listen(&self, caps: &ClientCaps, send: LiveSink) -> Result<FeedLease, ReplayError> {
        let state = self.control.lock();
        if state.closed {
            return Err(ReplayError::Unavailable("The fixture stopped".into()));
        }
        let lease = self.channel.listen(caps, send)?;
        let _ = self.opened.try_send(());
        Ok(lease)
    }

    fn replay(&self, caps: &ClientCaps, after: u64) -> Result<Vec<Arc<[u8]>>, ReplayError> {
        self.channel.replay(caps, after)
    }
}

#[derive(Clone)]
pub(in super::super) struct LiveRoute {
    recovery: RecoveryControl,
    subscribed: PipeSender<()>,
    delivery: Option<EventDelivery>,
}

impl LiveRoute {
    pub(in super::super) fn new(
        ctx: &Ctx,
        recovery: RecoveryControl,
        subscribed: PipeSender<()>,
        managed: bool,
    ) -> Self {
        let delivery = managed.then(|| {
            let dispatcher =
                DispatcherBuilder::new(Origin::Server, Arc::new(ActionRegistry::new()))
                    .writer_config(ctx.get_cloned::<WriterConfig>().unwrap_or_default())
                    .build();
            EventDelivery::new(Arc::new(dispatcher), StreamHandler::for_clients(ctx))
        });
        Self {
            recovery,
            subscribed,
            delivery,
        }
    }
}

impl Serve for LiveRoute {
    fn serve(
        &self,
        ctx: Ctx,
        request: SimpleIncomingRequest,
        conn: Connection,
    ) -> ConnectionResult {
        let controls = self.recovery.request(&ctx, &request);
        let opened = self.subscribed.clone();
        let delivery = self.delivery.clone();
        let post = request.method == SimpleMethod::POST;
        let resume = post
            || request
                .request_url
                .queries
                .as_ref()
                .is_some_and(|query| query.contains_key("resume_from"));
        ConnectionResult::Async(Box::pin(async move {
            let decision = controls
                .wait(|peer| {
                    if resume {
                        peer.resumes += 1;
                    }
                    &mut peer.reconnects
                })
                .await;
            let result = match decision {
                Decision::Close => return ServeOutcome::Close(None),
                Decision::Reject => serve_selected(
                    ctx,
                    request,
                    conn,
                    text_response(Status::Gone, "Expired resume cursor"),
                ),
                Decision::Release => {
                    select(&ctx, Selection::Subscription);
                    if post {
                        delivery
                            .expect("POST requires managed delivery")
                            .serve(ctx, request, conn)
                    } else {
                        controls.attach(ctx, request, conn, &opened, delivery.as_ref())
                    }
                }
            };
            let outcome = await_response(result).await;
            if post && matches!(decision, Decision::Reject) && matches!(outcome, ServeOutcome::Keep)
            {
                // The rejected resume frame is still in the request body.
                return ServeOutcome::Close(None);
            }
            outcome
        }))
    }
}
