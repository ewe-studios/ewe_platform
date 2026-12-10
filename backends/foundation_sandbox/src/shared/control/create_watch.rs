//! Measure Create stream silence and advancing work separately.

use std::time::Duration;

use foundation_compact::Instant;
use foundation_connectrpc::ServerStream;
use foundation_context::Ctx;
use futures::future::{select, Either};

use crate::shared::driver::{CreateArtifactStage, CreatePhase, CreateProgress};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::limits::SandboxLimits;
use crate::shared::rpc::messages::CreateEvent;

pub(super) struct CreateWatch {
    last_event: Instant,
    last_change: Instant,
    last: Option<CreateProgress>,
}

impl CreateWatch {
    pub(super) fn new(now: Instant) -> Self {
        Self {
            last_event: now,
            last_change: now,
            last: None,
        }
    }

    pub(super) async fn receive(
        &mut self,
        ctx: &Ctx,
        limits: &SandboxLimits,
        name: &str,
        stream: &mut ServerStream<CreateEvent>,
    ) -> SandboxResult<Option<CreateEvent>> {
        let clock = ctx.clock();
        let timer = ctx
            .try_timer()
            .map_err(|_| SandboxError::HostNotConfigured)?;
        loop {
            let phase = self
                .last
                .and_then(CreateProgress::advancement)
                .map(|(phase, _)| phase);
            let idle_timeout = match phase {
                Some(CreatePhase::Artifact {
                    stage: CreateArtifactStage::Downloading,
                    ..
                }) => limits.create_idle_timeout,
                _ => limits
                    .create_opaque_timeout_ms
                    .map_or(limits.create_idle_timeout, Duration::from_millis),
            };
            let idle = self.last_change + idle_timeout;
            let silence = self.last_event + limits.create_silence_timeout;
            let deadline = idle.min(silence);
            let wait = timer.sleep_until(ctx.clone(), deadline);
            let event = match select(wait, Box::pin(stream.receive())).await {
                Either::Left(_) => {
                    return Err(self.error(name, clock.now(), silence < idle).into());
                }
                Either::Right((result, _)) => {
                    result.map_err(|error| SandboxError::from_connect(error.current_context()))?
                }
            };
            let now = clock.now();
            if now >= deadline {
                return Err(self.error(name, now, silence < idle).into());
            }
            self.last_event = now;
            let Some(CreateEvent::Progress(progress)) = event else {
                return Ok(event);
            };
            if progress.advancement().is_some_and(|next| {
                self.last
                    .and_then(CreateProgress::advancement)
                    .is_none_or(|last| next > last)
            }) {
                self.last_change = now;
                self.last = Some(progress);
                return Ok(Some(CreateEvent::Progress(progress)));
            }
        }
    }

    fn error(&self, name: &str, now: Instant, silence: bool) -> SandboxError {
        let (stage, done) = self.last.and_then(CreateProgress::advancement).map_or_else(
            || ("accepted".to_string(), 0),
            |(phase, done)| (format!("{phase:?}"), done),
        );
        let elapsed = now.duration_since(self.last_change);
        SandboxError::CreateStalled {
            name: name.to_string(),
            stage,
            done,
            elapsed_ms: millis(elapsed),
            silence,
        }
    }
}

fn millis(value: Duration) -> u64 {
    u64::try_from(value.as_millis()).unwrap_or(u64::MAX)
}
