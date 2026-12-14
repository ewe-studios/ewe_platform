//! Keep the state for each live server document.

use std::{
    collections::{hash_map::Entry, HashMap},
    num::NonZeroUsize,
    sync::{Arc, Mutex},
    time::Duration,
};

use foundation_context::{
    env::{EntropySourceExt, Env},
    Ctx, Instant,
};
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::action::ActionError;
use foundation_ui_wire::ErrorCode;

use super::{input_error, Document, Session};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct SessionToken {
    id: u128,
    nonce: u128,
}

impl SessionToken {
    pub(super) fn split(value: &str) -> Result<(Self, &str), ErrorTrace<ActionError>> {
        let invalid = || input_error("Open the view before using the explorer action.");
        let (key, argument) = value.split_once(':').ok_or_else(invalid)?;
        let (id, nonce) = key.split_at_checked(32).ok_or_else(invalid)?;
        if nonce.len() != 32 || !key.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(invalid());
        }
        let id = u128::from_str_radix(id, 16).map_err(|_| invalid())?;
        let nonce = u128::from_str_radix(nonce, 16).map_err(|_| invalid())?;
        Ok((Self { id, nonce }, argument))
    }

    pub(super) fn value(self, argument: &str) -> String {
        format!("{:032x}{:032x}:{argument}", self.id, self.nonce)
    }
}

/// Limits for the server's active explorer documents.
/// The default holds 256 documents. Each document expires after 30 minutes of inactivity.
#[derive(Clone, Copy, Debug)]
pub struct SessionConfig {
    capacity: NonZeroUsize,
    idle_timeout: Duration,
}

impl Default for SessionConfig {
    fn default() -> Self {
        // A local explorer can keep 256 open views with a 30-minute idle limit.
        Self {
            capacity: NonZeroUsize::new(256).expect("Session capacity is not zero"),
            idle_timeout: Duration::from_mins(30),
        }
    }
}

impl SessionConfig {
    /// Sets the number of documents the server can retain.
    #[must_use]
    pub const fn capacity(mut self, capacity: NonZeroUsize) -> Self {
        self.capacity = capacity;
        self
    }

    /// Sets how long an unused document stays active.
    #[must_use]
    pub const fn idle_timeout(mut self, timeout: Duration) -> Self {
        self.idle_timeout = timeout;
        self
    }
}

struct EntryState {
    last_used: Instant,
    state: Arc<Session>,
}

pub(super) struct Sessions {
    config: SessionConfig,
    entries: Mutex<HashMap<SessionToken, EntryState>>,
}

impl Sessions {
    pub(super) fn new(config: SessionConfig) -> Self {
        Self {
            config,
            entries: Mutex::default(),
        }
    }

    fn remove_idle(&self, entries: &mut HashMap<SessionToken, EntryState>, now: Instant) {
        entries.retain(|_, session| {
            Arc::strong_count(&session.state) > 1
                || now.saturating_duration_since(session.last_used) < self.config.idle_timeout
        });
    }

    pub(super) fn create(
        &self,
        ctx: &Ctx,
        mut state: Document,
    ) -> Result<Arc<Session>, ErrorTrace<ActionError>> {
        let env = ctx
            .get::<Env>()
            .ok_or_else(|| input_error("The explorer environment is unavailable"))?;
        let bytes = env
            .entropy()
            .fill_new()
            .map_err(|_| input_error("Cannot create an explorer view"))?;
        let token = SessionToken {
            id: env.ids().next_id().to_u128(),
            nonce: u128::from_be_bytes(bytes),
        };
        let now = ctx.clock().now();
        let mut entries = self
            .entries
            .lock()
            .map_err(|_| input_error("Cannot read explorer views"))?;
        if entries.contains_key(&token) {
            return Err(input_error("Cannot create an explorer view"));
        }
        self.remove_idle(&mut entries, now);
        if entries.len() >= self.config.capacity.get() {
            let oldest = entries
                .iter()
                .filter(|(_, session)| Arc::strong_count(&session.state) == 1)
                .min_by_key(|(_, session)| session.last_used)
                .map(|(key, _)| *key)
                .ok_or_else(|| {
                    ErrorTrace::new(ActionError::new(
                        ErrorCode::RateLimited,
                        "All explorer views are in use. Try again shortly.",
                    ))
                })?;
            entries.remove(&oldest);
        }
        let Entry::Vacant(slot) = entries.entry(token) else {
            return Err(input_error("Cannot create an explorer view"));
        };
        state.session_token = Some(token);
        let state = Arc::new(Session(Mutex::new(state)));
        slot.insert(EntryState {
            last_used: now,
            state: Arc::clone(&state),
        });
        Ok(state)
    }

    pub(super) fn get(
        &self,
        ctx: &Ctx,
        token: SessionToken,
    ) -> Result<Arc<Session>, ErrorTrace<ActionError>> {
        let now = ctx.clock().now();
        let mut entries = self
            .entries
            .lock()
            .map_err(|_| input_error("Cannot read explorer views"))?;
        self.remove_idle(&mut entries, now);
        let session = entries.get_mut(&token).ok_or_else(|| {
            ErrorTrace::new(ActionError::new(
                ErrorCode::StateExpired,
                "Open the page again to start a new explorer view.",
            ))
        })?;
        session.last_used = now;
        Ok(Arc::clone(&session.state))
    }
}
