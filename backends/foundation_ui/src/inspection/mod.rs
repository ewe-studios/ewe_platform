//! Shared inspection handler, bounded in-process channel, and private session transport.

pub mod channel;
pub mod driver;
pub mod transport;
#[cfg(feature = "web-inspection")]
pub mod web;

use core::future::Future;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use foundation_inspect::shared::Snapshot;

pub use channel::{in_process_session, InProcessSession, InProcessSessionRunner};
pub use driver::*;
#[cfg(unix)]
pub use transport::{external_unix_session, serve_unix_session};
pub use transport::{
    serve_ndjson_session, DriverRequest, DriverResponse, ExternalTransportSession,
};

/// Host adapter boundary for web, desktop, and mobile inspection implementations.
pub trait InspectionBackend: Send + Sync {
    /// Report the protocol version, supported actions, and observation families for this host.
    fn capabilities(&self) -> impl Future<Output = Result<Capabilities, DriverError>> + Send;

    /// Discover controls, states, bounds, and focus order for the requested scope.
    fn discover(
        &self,
        scope: Scope,
    ) -> impl Future<Output = Result<ControlTree, DriverError>> + Send;

    /// Execute one validated action against a resolved visible and enabled control.
    fn perform(
        &self,
        resolved_target: &ControlNode,
        action: &TargetedAction,
    ) -> impl Future<Output = Result<ActionReceipt, DriverError>> + Send;

    /// Collect versioned observations for rule evaluation.
    fn observe(
        &self,
        request: ObservationRequest,
    ) -> impl Future<Output = Result<Snapshot, DriverError>> + Send;

    /// Release session handles, subscriptions, and temporary test input state on disconnect.
    fn on_disconnect(&self) -> impl Future<Output = ()> + Send;
}

/// Shared request handler that enforces session isolation, handle freshness, and limits.
pub struct SharedInspectionHandler<B> {
    session_id: SessionId,
    limits: DriverLimits,
    backend: B,
    disconnected: AtomicBool,
    active_observations: AtomicUsize,
}

impl<B> SharedInspectionHandler<B> {
    /// Create a shared handler bound to one session identifier and limit configuration.
    #[must_use]
    pub const fn new(session_id: SessionId, limits: DriverLimits, backend: B) -> Self {
        Self {
            session_id,
            limits,
            backend,
            disconnected: AtomicBool::new(false),
            active_observations: AtomicUsize::new(0),
        }
    }

    /// Return the session identifier owned by this handler.
    #[must_use]
    pub const fn session_id(&self) -> &SessionId {
        &self.session_id
    }

    /// Return the configured operational limits for this handler.
    #[must_use]
    pub const fn limits(&self) -> DriverLimits {
        self.limits
    }

    /// Return true after the session disconnects or closes.
    #[must_use]
    pub fn is_disconnected(&self) -> bool {
        self.disconnected.load(Ordering::Acquire)
    }

    /// Borrow the underlying host adapter.
    #[must_use]
    pub const fn backend(&self) -> &B {
        &self.backend
    }
}

impl<B: InspectionBackend> SharedInspectionHandler<B> {
    /// Report host capabilities for this active session.
    ///
    /// # Errors
    /// Returns [`DriverError::Disconnected`] after the session closes or disconnects.
    /// Propagates host capability errors from the backend.
    pub async fn capabilities(&self) -> Result<Capabilities, DriverError> {
        self.ensure_connected()?;
        self.backend.capabilities().await
    }

    /// Discover controls within `scope` and validate session identity, handle freshness, and node limits.
    ///
    /// # Errors
    /// Returns [`DriverError::Disconnected`] after the session closes.
    /// Returns [`DriverError::SessionMismatch`] when a root handle or tree belongs to another session.
    /// Returns [`DriverError::StaleHandle`] when a root handle does not match the current window or revision.
    /// Returns [`DriverError::LimitExceeded`] when the control count exceeds `max_control_nodes`.
    pub async fn discover(&self, scope: Scope) -> Result<ControlTree, DriverError> {
        self.ensure_connected()?;
        if let Some(root_handle) = &scope.root_handle {
            if root_handle.session_id != self.session_id {
                return Err(DriverError::SessionMismatch);
            }
            if root_handle.window_name != scope.window_name {
                return Err(DriverError::StaleHandle);
            }
        }

        let root_handle = scope.root_handle.clone();
        let mut tree = self.backend.discover(scope).await?;
        self.validate_tree(&tree)?;
        if let Some(handle) = root_handle {
            handle.validate(&tree.session_id, &tree.window_name, tree.view_revision)?;
        }
        tree.refresh_semantic_mismatches();
        Ok(tree)
    }

    /// Validate and execute one targeted control action.
    ///
    /// # Errors
    /// Returns [`DriverError::Disconnected`] after the session closes.
    /// Returns [`DriverError::SessionMismatch`] for a handle from another session.
    /// Returns [`DriverError::ForegroundActivationDenied`] when foreground activation is requested but forbidden.
    /// Returns [`DriverError::UnsupportedCapability`] when the host or control does not support the action.
    /// Returns [`DriverError::StaleHandle`], [`DriverError::TargetNotFound`], [`DriverError::AmbiguousTarget`],
    /// [`DriverError::TargetHidden`], or [`DriverError::TargetDisabled`] when target resolution fails.
    pub async fn perform(&self, action: TargetedAction) -> Result<ActionReceipt, DriverError> {
        self.ensure_connected()?;

        let window_name = match &action.target {
            ActionTarget::Handle { handle } => {
                if handle.session_id != self.session_id {
                    return Err(DriverError::SessionMismatch);
                }
                handle.window_name.clone()
            }
            ActionTarget::Named { window_name, .. } => window_name.clone(),
        };

        let capabilities = self.backend.capabilities().await?;
        if !action.preserve_foreground && !capabilities.supports_foreground_activation {
            return Err(DriverError::ForegroundActivationDenied);
        }
        let action_kind = action.action.kind();
        if !capabilities.supported_actions.contains(&action_kind) {
            return Err(DriverError::UnsupportedCapability);
        }

        let visible_tree = self
            .backend
            .discover(Scope::window(window_name.clone()))
            .await?;
        self.validate_tree(&visible_tree)?;

        let resolved = match visible_tree.resolve_target(&action.target) {
            Ok(node) => node,
            Err(DriverError::TargetNotFound) => {
                let mut all_scope = Scope::window(window_name);
                all_scope.include_hidden = true;
                let all_tree = self.backend.discover(all_scope).await?;
                self.validate_tree(&all_tree)?;
                return match all_tree.resolve_target(&action.target) {
                    Ok(_) => Err(DriverError::TargetHidden),
                    Err(error) => Err(error),
                };
            }
            Err(error) => return Err(error),
        };

        if resolved.state.is_disabled() {
            return Err(DriverError::TargetDisabled);
        }
        if !resolved.supported_actions.is_empty()
            && !resolved.supported_actions.contains(&action_kind)
        {
            return Err(DriverError::UnsupportedCapability);
        }

        self.backend.perform(resolved, &action).await
    }

    /// Collect versioned observations while enforcing capabilities, concurrency limits, and snapshot byte limits.
    ///
    /// # Errors
    /// Returns [`DriverError::Disconnected`] after the session closes.
    /// Returns [`DriverError::UnsupportedCapability`] when a requested evidence family is unsupported.
    /// Returns [`DriverError::LimitExceeded`] when concurrent observations or snapshot bytes exceed limits.
    pub async fn observe(&self, mut request: ObservationRequest) -> Result<Snapshot, DriverError> {
        self.ensure_connected()?;

        let capabilities = self.backend.capabilities().await?;
        for family in &request.evidence_families {
            if !capabilities.supported_observations.contains(family) {
                return Err(DriverError::UnsupportedCapability);
            }
        }

        let effective_limits = intersect_limits(self.limits, request.limits);
        let _guard = self.acquire_observation_slot(effective_limits.max_concurrent_observations)?;

        request.limits = effective_limits;
        let snapshot = self.backend.observe(request).await?;
        let encoded_len = serde_json::to_vec(&snapshot)
            .map_err(|error| DriverError::Transport(error.to_string()))?
            .len();
        effective_limits.check_snapshot_bytes(encoded_len)?;
        Ok(snapshot)
    }

    /// Mark the session disconnected and run backend cleanup once.
    pub async fn disconnect(&self) {
        if !self.disconnected.swap(true, Ordering::AcqRel) {
            self.backend.on_disconnect().await;
        }
    }

    fn ensure_connected(&self) -> Result<(), DriverError> {
        if self.is_disconnected() {
            return Err(DriverError::Disconnected);
        }
        Ok(())
    }

    fn validate_tree(&self, tree: &ControlTree) -> Result<(), DriverError> {
        if tree.session_id != self.session_id {
            return Err(DriverError::SessionMismatch);
        }
        self.limits.check_control_nodes(tree.nodes.len())
    }

    fn acquire_observation_slot(
        &self,
        max_concurrent: usize,
    ) -> Result<ObservationGuard<'_>, DriverError> {
        if max_concurrent == 0 {
            return Err(DriverError::LimitExceeded);
        }
        loop {
            let current = self.active_observations.load(Ordering::Acquire);
            if current >= max_concurrent {
                return Err(DriverError::LimitExceeded);
            }
            if self
                .active_observations
                .compare_exchange(current, current + 1, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
            {
                return Ok(ObservationGuard {
                    counter: &self.active_observations,
                });
            }
        }
    }
}

struct ObservationGuard<'a> {
    counter: &'a AtomicUsize,
}

impl Drop for ObservationGuard<'_> {
    fn drop(&mut self) {
        self.counter.fetch_sub(1, Ordering::AcqRel);
    }
}

const fn intersect_limits(handler: DriverLimits, request: DriverLimits) -> DriverLimits {
    DriverLimits {
        max_queue_depth: min_usize(handler.max_queue_depth, request.max_queue_depth),
        max_control_nodes: min_usize(handler.max_control_nodes, request.max_control_nodes),
        max_snapshot_bytes: min_usize(handler.max_snapshot_bytes, request.max_snapshot_bytes),
        request_timeout_ms: min_u64(handler.request_timeout_ms, request.request_timeout_ms),
        max_concurrent_observations: min_usize(
            handler.max_concurrent_observations,
            request.max_concurrent_observations,
        ),
    }
}

const fn min_usize(left: usize, right: usize) -> usize {
    if left < right {
        left
    } else {
        right
    }
}

const fn min_u64(left: u64, right: u64) -> u64 {
    if left < right {
        left
    } else {
        right
    }
}
