//! Notify connected desktop windows when the service changes.

use std::{
    num::NonZeroU64,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::Duration,
};

use foundation_context::env::{EntropySourceExt, Env};
use foundation_ui_http::{
    http::{
        self,
        native::upgrade::{SseStream, UpgradeError},
    },
    ViewError,
};

/// One shared reload signal for the windows attached to an Explorer service.
/// The local service announces itself once per second by default.
#[derive(Clone, Debug)]
pub struct LiveCatalog {
    revision: Arc<AtomicU64>,
    heartbeat: Duration,
}

impl Default for LiveCatalog {
    fn default() -> Self {
        Self {
            revision: Arc::default(),
            heartbeat: Duration::from_secs(1),
        }
    }
}

impl LiveCatalog {
    /// Set the interval between service announcements in milliseconds.
    #[must_use]
    pub fn heartbeat_ms(mut self, interval: NonZeroU64) -> Self {
        self.heartbeat = Duration::from_millis(interval.get());
        self
    }

    /// Ask each connected window to start a new session on the Components page.
    pub fn reload_catalog(&self) {
        self.revision.fetch_add(1, Ordering::Relaxed);
    }
}

#[derive(Clone)]
pub(super) struct Announcements {
    live: LiveCatalog,
    instance: String,
}

impl Announcements {
    pub(super) fn new(ctx: &http::Ctx) -> Result<Self, super::ServerError> {
        let effects = ctx
            .get::<Env>()
            .ok_or(ViewError::MissingService("host environment"))?;
        let id = u128::from_be_bytes(effects.entropy().fill_new()?);
        Ok(Self {
            live: ctx.get_cloned().unwrap_or_default(),
            instance: format!("{id:032x}"),
        })
    }

    async fn publish(
        self,
        ctx: http::Ctx,
        conn: http::SharedByteBufferStream<http::RawStream>,
    ) -> Result<(), UpgradeError> {
        let mut last = self.live.revision.load(Ordering::Relaxed);
        let mut stream = SseStream::new(&conn, &ctx).await?;
        loop {
            stream.message(self.instance.as_str()).await?;
            foundation_core::valtron::timer::sleep_for(self.live.heartbeat, &ctx).await;
            let next = self.live.revision.load(Ordering::Relaxed);
            if next != last {
                stream.message("reload-catalog").await?;
                last = next;
            }
        }
    }
}

impl http::Serve for Announcements {
    fn serve(
        &self,
        ctx: http::Ctx,
        _: http::SimpleIncomingRequest,
        conn: http::SharedByteBufferStream<http::RawStream>,
    ) -> http::ConnectionResult {
        let events = self.clone();
        http::ConnectionResult::Async(Box::pin(async move {
            let error = events.publish(ctx, conn).await.err().map(|error| {
                http::shared::serve::ServeError::InternalError {
                    status: 500,
                    reason: error.to_string(),
                }
                .into()
            });
            http::ServeOutcome::Close(error)
        }))
    }
}
