//! Shared inspection handler, bounded in-process channel, and private session transport.

pub mod android;
pub mod behavior;
pub mod channel;
pub mod driver;
pub mod ios;
pub mod transport;
#[cfg(feature = "web-inspection")]
pub mod web;

use core::future::Future;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use foundation_inspect::shared::Snapshot;
use foundation_inspect::window::{
    Bounds, CoordinateSpace, Fact, ReportedElement, Unavailable, WindowFacts, WindowReport,
    WindowSource,
};
use serde::{Deserialize, Serialize};

pub use android::{AndroidInspectionBackend, AndroidInspectionConfig};
pub use behavior::*;
pub use channel::{in_process_session, InProcessSession, InProcessSessionRunner};
pub use driver::*;
pub use ios::{IosInspectionBackend, IosInspectionConfig};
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

/// One mobile control reported by an iOS or Android device host bridge.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct MobileControlNodeReport {
    /// Stable node identifier within the reported mobile tree.
    pub id: String,
    /// Parent control identifier when this node is not a root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    /// Author-assigned identifier (`accessibilityIdentifier` on iOS or `testTag` on Android).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_name: Option<String>,
    /// Computed accessible label reported by the platform accessibility tree.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accessible_name: Option<String>,
    /// Platform or canonical role string for this control.
    pub role: String,
    /// Role declared in the application view source when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared_role: Option<ControlRole>,
    /// Interactive states reported by the mobile host.
    #[serde(default)]
    pub state: ControlState,
    /// Whether the control is hidden from the visible hierarchy.
    #[serde(default)]
    pub hidden: bool,
    /// Whether this control holds sensitive user input whose value must remain redacted.
    #[serde(default)]
    pub sensitive: bool,
    /// Accessibility bounds in the host window coordinate space.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounds: Option<Bounds>,
    /// Separate hit-test bounds when the host reports them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hit_bounds: Option<Bounds>,
    /// Actions explicitly reported by the mobile host for this control.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supported_actions: Vec<ControlAction>,
}

/// Complete mobile control hierarchy returned by a [`MobileDeviceBridge`].
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct MobileControlReport {
    /// Native window, scene, or activity identifier.
    pub window: String,
    /// Coordinate scale factor reported by the device display.
    pub scale_factor: f64,
    /// Discovered descendant controls in tree order.
    pub nodes: Vec<MobileControlNodeReport>,
    /// Optional keyboard or accessibility focus order as node identifiers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub focus_order: Vec<String>,
    /// Optional active descendant control identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_descendant: Option<String>,
}

/// Measured outcome returned by a [`MobileDeviceBridge`] after executing one action.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct MobileActionReceipt {
    /// Number of host input events delivered for the action.
    pub delivered_event_count: u32,
    /// Observable state change recorded after input delivery, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observed_change: Option<String>,
    /// Whether the host kept the foreground application state unchanged.
    pub foreground_preserved: bool,
}

/// Transport-neutral bridge to a live or simulated iOS or Android device host.
pub trait MobileDeviceBridge: Send + Sync {
    /// Fetch the current control hierarchy for `window_name`.
    fn fetch_control_report(
        &self,
        window_name: &str,
        include_hidden: bool,
    ) -> impl Future<Output = Result<MobileControlReport, DriverError>> + Send;

    /// Execute one validated action against a resolved mobile control.
    fn perform_action(
        &self,
        window_name: &str,
        target_id: &str,
        action: &ActionInput,
        preserve_foreground: bool,
    ) -> impl Future<Output = Result<MobileActionReceipt, DriverError>> + Send;

    /// Release bridge handles, subscriptions, and temporary test input state on disconnect.
    fn disconnect(&self) -> impl Future<Output = ()> + Send {
        core::future::ready(())
    }
}

pub(crate) fn mobile_supported_actions() -> Vec<ControlAction> {
    vec![
        ControlAction::Click,
        ControlAction::TypeText,
        ControlAction::Scroll,
        ControlAction::Toggle,
        ControlAction::Activate,
    ]
}

pub(crate) fn validate_mobile_action_input(action: &ActionInput) -> Result<(), DriverError> {
    match action {
        ActionInput::Click
        | ActionInput::TypeText { .. }
        | ActionInput::Toggle
        | ActionInput::Activate => Ok(()),
        ActionInput::Scroll { delta_x, delta_y } => {
            if !delta_x.is_finite() || !delta_y.is_finite() {
                return Err(DriverError::Transport(
                    "scroll deltas must be finite numbers".to_owned(),
                ));
            }
            Ok(())
        }
        ActionInput::DoubleClick
        | ActionInput::SecondaryClick
        | ActionInput::Hover
        | ActionInput::Focus
        | ActionInput::PressKey { .. }
        | ActionInput::Drag { .. } => Err(DriverError::UnsupportedCapability),
    }
}

pub(crate) fn default_actions_for_mobile_role(role: &ControlRole) -> Vec<ControlAction> {
    match role {
        ControlRole::Button | ControlRole::Link | ControlRole::MenuItem | ControlRole::Tab => {
            vec![ControlAction::Click, ControlAction::Activate]
        }
        ControlRole::Checkbox | ControlRole::Radio | ControlRole::Switch => vec![
            ControlAction::Click,
            ControlAction::Toggle,
            ControlAction::Activate,
        ],
        ControlRole::TextInput => vec![ControlAction::Click, ControlAction::TypeText],
        ControlRole::ScrollArea | ControlRole::List => vec![ControlAction::Scroll],
        _ => Vec::new(),
    }
}

pub(crate) struct MobileTreeContext {
    pub(crate) session_id: SessionId,
    pub(crate) window_name: String,
    pub(crate) view_revision: ViewRevision,
    pub(crate) coordinates: CoordinateSpace,
    pub(crate) default_scale_factor: f64,
}

pub(crate) fn convert_mobile_report_to_tree<F>(
    report: &MobileControlReport,
    context: MobileTreeContext,
    scope: &Scope,
    map_role: F,
) -> ControlTree
where
    F: Fn(&str) -> (ControlRole, bool),
{
    let scale_factor = if report.scale_factor.is_finite() && report.scale_factor > 0.0 {
        report.scale_factor
    } else {
        context.default_scale_factor
    };

    let parent_map: BTreeMap<&str, Option<&str>> = report
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node.parent_id.as_deref()))
        .collect();
    let root_filter = scope
        .root_handle
        .as_ref()
        .map(|handle| handle.control_id.as_str());

    let mut included_ids = BTreeSet::new();
    let mut nodes = Vec::new();
    for node in &report.nodes {
        if node.hidden && !scope.include_hidden {
            continue;
        }
        let Some(depth) = node_depth(&node.id, &parent_map, root_filter) else {
            continue;
        };
        if scope.max_depth.is_some_and(|max_depth| depth > max_depth) {
            continue;
        }
        included_ids.insert(node.id.as_str());
        nodes.push(convert_mobile_node(node, &context, &parent_map, &map_role));
    }

    let focus_order = report
        .focus_order
        .iter()
        .filter(|id| included_ids.contains(id.as_str()))
        .map(|id| {
            ControlHandle::new(
                context.session_id.clone(),
                context.window_name.clone(),
                context.view_revision,
                id.clone(),
            )
        })
        .collect();

    let active_descendant = report
        .active_descendant
        .as_deref()
        .filter(|id| included_ids.contains(id))
        .map(|id| {
            ControlHandle::new(
                context.session_id.clone(),
                context.window_name.clone(),
                context.view_revision,
                id.to_owned(),
            )
        });

    let mut tree = ControlTree {
        session_id: context.session_id,
        window_name: context.window_name,
        view_revision: context.view_revision,
        coordinates: context.coordinates,
        scale_factor,
        nodes,
        focus_order,
        active_descendant,
        semantic_mismatches: Vec::new(),
    };
    tree.refresh_semantic_mismatches();
    tree
}

fn convert_mobile_node<F>(
    node: &MobileControlNodeReport,
    context: &MobileTreeContext,
    parent_map: &BTreeMap<&str, Option<&str>>,
    map_role: &F,
) -> ControlNode
where
    F: Fn(&str) -> (ControlRole, bool),
{
    let (role, sensitive_role) = map_role(&node.role);
    let supported_actions = if node.supported_actions.is_empty() {
        default_actions_for_mobile_role(&role)
    } else {
        node.supported_actions.clone()
    };
    let parent = node
        .parent_id
        .as_deref()
        .filter(|parent_id| parent_map.contains_key(parent_id))
        .map(|parent_id| {
            ControlHandle::new(
                context.session_id.clone(),
                context.window_name.clone(),
                context.view_revision,
                parent_id.to_owned(),
            )
        });

    ControlNode {
        handle: ControlHandle::new(
            context.session_id.clone(),
            context.window_name.clone(),
            context.view_revision,
            node.id.clone(),
        ),
        parent,
        author_name: node.author_name.clone(),
        accessible_name: node.accessible_name.clone(),
        supported_actions,
        role,
        declared_role: node.declared_role.clone(),
        state: node.state,
        accessibility_bounds: node.bounds.map_or(
            Fact::Unknown(Unavailable::BoundsNotReported),
            Fact::Measured,
        ),
        hit_bounds: node.hit_bounds.map_or(
            Fact::Unknown(Unavailable::HitBoundsNotReported),
            Fact::Measured,
        ),
        redacted_value: node.sensitive || sensitive_role,
    }
}

fn node_depth(
    node_id: &str,
    parent_map: &BTreeMap<&str, Option<&str>>,
    root_filter: Option<&str>,
) -> Option<u32> {
    let mut depth: u32 = 0;
    let mut cursor = node_id;
    let mut visited = BTreeSet::new();

    loop {
        if !visited.insert(cursor) {
            return None;
        }
        if let Some(root_id) = root_filter {
            if cursor == root_id {
                return Some(depth);
            }
        }
        match parent_map.get(cursor).copied().flatten() {
            Some(parent_id) if parent_map.contains_key(parent_id) => {
                depth = depth.saturating_add(1);
                cursor = parent_id;
            }
            _ => {
                return if root_filter.is_some() {
                    None
                } else {
                    Some(depth)
                };
            }
        }
    }
}

pub(crate) fn convert_mobile_report_to_facts(
    report: &MobileControlReport,
    source: WindowSource,
    target: impl Into<String>,
    coordinates: CoordinateSpace,
) -> WindowFacts {
    let mut elements = BTreeMap::new();
    let mut requested = Vec::new();
    for node in &report.nodes {
        if node.hidden {
            continue;
        }
        let key = node.author_name.as_deref().unwrap_or(&node.id).to_owned();
        let text = node.accessible_name.clone().unwrap_or_default();
        elements.insert(
            key.clone(),
            ReportedElement {
                text,
                bounds: node.bounds,
            },
        );
        requested.push(key);
    }
    let requested_refs: Vec<&str> = requested.iter().map(String::as_str).collect();
    WindowFacts::from_report(
        source,
        target,
        coordinates,
        WindowReport {
            window: report.window.clone(),
            elements,
        },
        &requested_refs,
        None,
    )
}

pub(crate) fn convert_mobile_report_to_snapshot(
    report: &MobileControlReport,
    source: WindowSource,
    target: impl Into<String>,
    coordinates: CoordinateSpace,
    include_accessibility_tree: bool,
    platform_label: &str,
) -> Snapshot {
    let facts = convert_mobile_report_to_facts(report, source, target, coordinates);
    let mut snapshot = facts.rule_snapshot();
    snapshot.notes.push(format!(
        "Unavailable({:?}): {platform_label} observer does not report complete semantic heading levels.",
        Unavailable::HeadingLevelsNotReported
    ));

    let missing_hit_bounds = report
        .nodes
        .iter()
        .filter(|node| !node.hidden && node.hit_bounds.is_none())
        .count();
    if missing_hit_bounds > 0 || report.nodes.is_empty() {
        snapshot.notes.push(format!(
            "Unavailable({:?}): {platform_label} observer does not report separate hit-test bounds for {missing_hit_bounds} visible control(s).",
            Unavailable::HitBoundsNotReported
        ));
    }

    let missing_bounds = report
        .nodes
        .iter()
        .filter(|node| !node.hidden && node.bounds.is_none())
        .count();
    if missing_bounds > 0 {
        snapshot.notes.push(format!(
            "Unavailable({:?}): {missing_bounds} visible control(s) omitted accessibility bounds.",
            Unavailable::BoundsNotReported
        ));
    }

    if include_accessibility_tree {
        let visible_count = report.nodes.iter().filter(|node| !node.hidden).count();
        snapshot.notes.push(format!(
            "Observed {visible_count} visible accessibility control(s) in {platform_label} window {}.",
            report.window
        ));
    }
    snapshot
}
