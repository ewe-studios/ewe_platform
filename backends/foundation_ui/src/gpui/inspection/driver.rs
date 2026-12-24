//! GPUI desktop inspection adapter for [`crate::inspection::InspectionBackend`].
//!
//! This module converts native desktop accessibility observations into shared
//! [`ControlTree`] and [`Snapshot`] records without activating the foreground window.

use core::future::Future;
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Mutex,
};

use foundation_inspect::shared::Snapshot;
use foundation_inspect::window::{
    Bounds, CoordinateSpace, Fact, ReportedElement, Unavailable, WindowFacts, WindowReport,
    WindowSource,
};

use crate::inspection::driver::{
    ActionInput, ActionReceipt, Capabilities, ControlAction, ControlHandle, ControlNode,
    ControlRole, ControlState, ControlTree, DriverError, DriverLimits, EvidenceFamily,
    ObservationRequest, Scope, SessionId, TargetedAction, ViewRevision, PROTOCOL_VERSION,
};
use crate::inspection::InspectionBackend;

use super::{
    CheckboxState, CurrentApplicationInspector, DesktopError, ElementBounds, ElementCollection,
    ElementObservation, ElementRole, WindowInspector, WindowObservation, WindowRequest, WindowStep,
};

const ALL_ELEMENT_ROLES: [ElementRole; 6] = [
    ElementRole::Text,
    ElementRole::Image,
    ElementRole::TextField,
    ElementRole::Button,
    ElementRole::Checkbox,
    ElementRole::RadioButton,
];

/// Return the default window coordinate space for the current desktop host.
#[must_use]
pub const fn default_coordinate_space() -> CoordinateSpace {
    #[cfg(target_os = "macos")]
    {
        CoordinateSpace::WindowPoints
    }
    #[cfg(not(target_os = "macos"))]
    {
        CoordinateSpace::WindowPixels
    }
}

/// Return default collections that gather every visible named GPUI element role.
#[must_use]
pub fn default_element_collections() -> Vec<ElementCollection> {
    ALL_ELEMENT_ROLES
        .into_iter()
        .map(|role| ElementCollection {
            id_prefix: String::new(),
            role,
        })
        .collect()
}

/// Configuration for one [`GpuiInspectionBackend`] session.
#[derive(Clone, Debug)]
pub struct GpuiInspectionConfig {
    /// Session identifier assigned by the caller.
    pub session_id: SessionId,
    /// Named window exposed through the inspection protocol.
    pub window_name: String,
    /// Optional native window identifier to pin observations to one window.
    pub window_id: Option<u64>,
    /// Scale factor reported alongside window coordinates.
    pub scale_factor: f64,
    /// Operational limits for the inspection driver session.
    pub driver_limits: DriverLimits,
    /// Whether this session permits foreground window activation.
    pub supports_foreground_activation: bool,
    /// Element collections requested during control discovery and observation.
    pub collections: Vec<ElementCollection>,
}

impl GpuiInspectionConfig {
    /// Create a desktop inspection configuration with preserved foreground focus.
    #[must_use]
    pub fn new(session_id: SessionId, window_name: impl Into<String>) -> Self {
        Self {
            session_id,
            window_name: window_name.into(),
            window_id: None,
            scale_factor: 1.0,
            driver_limits: DriverLimits::default(),
            supports_foreground_activation: false,
            collections: default_element_collections(),
        }
    }

    /// Pin observations to a specific native window identifier.
    #[must_use]
    pub const fn with_window_id(mut self, window_id: u64) -> Self {
        self.window_id = Some(window_id);
        self
    }

    /// Set the coordinate scale factor reported in discovery results.
    #[must_use]
    pub const fn with_scale_factor(mut self, scale_factor: f64) -> Self {
        self.scale_factor = scale_factor;
        self
    }

    /// Override the inspection driver limits.
    #[must_use]
    pub const fn with_driver_limits(mut self, driver_limits: DriverLimits) -> Self {
        self.driver_limits = driver_limits;
        self
    }

    /// Set whether this session allows foreground window activation.
    #[must_use]
    pub const fn with_foreground_activation(mut self, allowed: bool) -> Self {
        self.supports_foreground_activation = allowed;
        self
    }

    /// Override the element collections requested during discovery.
    #[must_use]
    pub fn with_collections(mut self, collections: Vec<ElementCollection>) -> Self {
        self.collections = collections;
        self
    }
}

/// Map a GPUI accessibility [`ElementRole`] to a shared [`ControlRole`].
#[must_use]
pub const fn map_element_role(role: Option<ElementRole>) -> ControlRole {
    match role {
        Some(ElementRole::Text) => ControlRole::Text,
        Some(ElementRole::Image) => ControlRole::Image,
        Some(ElementRole::TextField) => ControlRole::TextInput,
        Some(ElementRole::Button) => ControlRole::Button,
        Some(ElementRole::Checkbox) => ControlRole::Checkbox,
        Some(ElementRole::RadioButton) => ControlRole::Radio,
        None => ControlRole::Unknown,
    }
}

/// Map optional GPUI [`ElementBounds`] into a measured or unavailable [`Fact`].
#[must_use]
pub const fn map_element_bounds(bounds: Option<ElementBounds>) -> Fact<Bounds> {
    match bounds {
        Some(bounds) => Fact::Measured(Bounds {
            x: bounds.x,
            y: bounds.y,
            width: bounds.width,
            height: bounds.height,
        }),
        None => Fact::Unknown(Unavailable::BoundsNotReported),
    }
}

/// Map GPUI element observation flags into a shared [`ControlState`].
#[must_use]
pub const fn map_element_state(element: &ElementObservation) -> ControlState {
    let toggle_value = match element.state {
        Some(CheckboxState::Checked) => Some(true),
        Some(CheckboxState::Unchecked) => Some(false),
        Some(CheckboxState::Indeterminate) | None => None,
    };
    let (selected, checked) = match element.role {
        Some(ElementRole::RadioButton) => (toggle_value, toggle_value),
        _ => (None, toggle_value),
    };
    ControlState {
        enabled: element.enabled,
        selected,
        checked,
        expanded: None,
        focused: None,
    }
}

/// Derive supported control actions for a mapped GPUI [`ControlRole`].
#[must_use]
pub fn supported_actions_for_element_role(role: &ControlRole) -> Vec<ControlAction> {
    match role {
        ControlRole::Button => vec![
            ControlAction::Click,
            ControlAction::Activate,
            ControlAction::Scroll,
        ],
        ControlRole::Checkbox | ControlRole::Radio => vec![
            ControlAction::Click,
            ControlAction::Toggle,
            ControlAction::Activate,
            ControlAction::Scroll,
        ],
        ControlRole::TextInput => vec![
            ControlAction::Click,
            ControlAction::TypeText,
            ControlAction::Scroll,
        ],
        ControlRole::ScrollArea => vec![ControlAction::Scroll],
        _ => Vec::new(),
    }
}

/// Convert one GPUI [`ElementObservation`] into a shared [`ControlNode`].
#[must_use]
pub fn convert_element_observation(
    element_id: &str,
    element: &ElementObservation,
    session_id: &SessionId,
    window_name: &str,
    view_revision: ViewRevision,
) -> ControlNode {
    let role = map_element_role(element.role);
    let accessible_name = if element.text.trim().is_empty() {
        None
    } else {
        Some(element.text.clone())
    };
    ControlNode {
        handle: ControlHandle::new(
            session_id.clone(),
            window_name,
            view_revision,
            element_id.to_owned(),
        ),
        parent: None,
        author_name: Some(element_id.to_owned()),
        accessible_name,
        supported_actions: supported_actions_for_element_role(&role),
        role,
        declared_role: None,
        state: map_element_state(element),
        accessibility_bounds: map_element_bounds(element.bounds),
        hit_bounds: Fact::Unknown(Unavailable::HitBoundsNotReported),
        redacted_value: false,
    }
}

/// Convert a [`WindowObservation`] into a shared [`ControlTree`] using the host coordinate space.
#[must_use]
pub fn convert_window_observation(
    observation: &WindowObservation,
    session_id: SessionId,
    window_name: impl Into<String>,
    view_revision: ViewRevision,
    scale_factor: f64,
    scope: &Scope,
) -> ControlTree {
    convert_window_observation_with_space(
        observation,
        session_id,
        window_name,
        view_revision,
        default_coordinate_space(),
        scale_factor,
        scope,
    )
}

/// Convert a [`WindowObservation`] into a shared [`ControlTree`] with an explicit coordinate space.
#[must_use]
pub fn convert_window_observation_with_space(
    observation: &WindowObservation,
    session_id: SessionId,
    window_name: impl Into<String>,
    view_revision: ViewRevision,
    coordinates: CoordinateSpace,
    scale_factor: f64,
    scope: &Scope,
) -> ControlTree {
    let window_name = window_name.into();
    let root_filter = scope
        .root_handle
        .as_ref()
        .map(|handle| handle.control_id.as_str());

    let nodes = observation
        .elements
        .iter()
        .filter(|(id, _)| root_filter.is_none_or(|root_id| id.as_str() == root_id))
        .map(|(id, element)| {
            convert_element_observation(id, element, &session_id, &window_name, view_revision)
        })
        .collect();

    let mut tree = ControlTree {
        session_id,
        window_name,
        view_revision,
        coordinates,
        scale_factor,
        nodes,
        focus_order: Vec::new(),
        active_descendant: None,
        semantic_mismatches: Vec::new(),
    };
    tree.refresh_semantic_mismatches();
    tree
}

/// Convert a [`WindowObservation`] into versioned [`WindowFacts`] with explicit unavailability.
#[must_use]
pub fn convert_window_observation_to_facts(
    observation: &WindowObservation,
    target: impl Into<String>,
    coordinates: CoordinateSpace,
) -> WindowFacts {
    let requested: Vec<&str> = observation.elements.keys().map(String::as_str).collect();
    let elements = observation
        .elements
        .iter()
        .map(|(name, element)| {
            let bounds = element.bounds.map(|bounds| Bounds {
                x: bounds.x,
                y: bounds.y,
                width: bounds.width,
                height: bounds.height,
            });
            (
                name.clone(),
                ReportedElement {
                    text: element.text.clone(),
                    bounds,
                },
            )
        })
        .collect();

    WindowFacts::from_report(
        WindowSource::Gpui,
        target,
        coordinates,
        WindowReport {
            window: observation.window.to_string(),
            elements,
        },
        &requested,
        None,
    )
}

/// Convert a [`WindowObservation`] into a shared [`Snapshot`] without fabricating missing facts.
///
/// Heading levels, prose structure, and separate hit-test bounds remain explicitly unavailable
/// because GPUI window observations do not report them.
#[must_use]
pub fn convert_window_observation_to_snapshot(
    observation: &WindowObservation,
    target: impl Into<String>,
    include_accessibility_tree: bool,
) -> Snapshot {
    let facts =
        convert_window_observation_to_facts(observation, target, default_coordinate_space());
    let mut snapshot = facts.rule_snapshot();
    snapshot.notes.push(format!(
        "Unavailable({:?}): GPUI desktop observer does not report separate hit-test bounds.",
        Unavailable::HitBoundsNotReported
    ));
    let missing_bounds_count = observation
        .elements
        .values()
        .filter(|element| element.bounds.is_none())
        .count();
    if missing_bounds_count > 0 {
        snapshot.notes.push(format!(
            "Unavailable({:?}): {missing_bounds_count} element(s) omitted accessibility bounds.",
            Unavailable::BoundsNotReported
        ));
    }
    if include_accessibility_tree {
        snapshot.notes.push(format!(
            "Observed {} accessibility element(s) in window {}.",
            observation.elements.len(),
            observation.window
        ));
    }
    snapshot
}

/// Abstraction over a desktop window inspector used by [`GpuiInspectionBackend`].
pub trait GpuiWindowInspector: Send + Sync {
    /// Observe the target desktop window and run any requested input steps.
    fn observe(
        &self,
        request: WindowRequest,
    ) -> impl Future<Output = Result<WindowObservation, DesktopError>> + Send;

    /// Release any held inspector state when the inspection session disconnects.
    fn disconnect(&self) -> impl Future<Output = ()> + Send {
        core::future::ready(())
    }
}

/// Thread-safe adapter that exposes [`WindowInspector`] through [`GpuiWindowInspector`].
pub struct LiveWindowInspector {
    inspector: Mutex<Option<WindowInspector>>,
}

impl LiveWindowInspector {
    /// Wrap a running [`WindowInspector`] for use with [`GpuiInspectionBackend`].
    #[must_use]
    pub const fn new(inspector: WindowInspector) -> Self {
        Self {
            inspector: Mutex::new(Some(inspector)),
        }
    }
}

impl GpuiWindowInspector for LiveWindowInspector {
    async fn observe(&self, request: WindowRequest) -> Result<WindowObservation, DesktopError> {
        let mut inspector = {
            let mut guard = self
                .inspector
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            guard.take().ok_or(DesktopError::InvalidRequest(
                "window inspector is busy or disconnected",
            ))?
        };

        let result = inspector.observe(request).await;

        let mut guard = self
            .inspector
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *guard = Some(inspector);
        result
    }

    async fn disconnect(&self) {
        let inspector = {
            let mut guard = self
                .inspector
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            guard.take()
        };
        if let Some(inspector) = inspector {
            let _ = inspector.shutdown().await;
        }
    }
}

impl GpuiWindowInspector for CurrentApplicationInspector {
    fn observe(
        &self,
        request: WindowRequest,
    ) -> impl Future<Output = Result<WindowObservation, DesktopError>> + Send {
        Self::observe(self, request)
    }
}

/// GPUI [`InspectionBackend`] that routes discovery, input, and observation to a [`GpuiWindowInspector`].
pub struct GpuiInspectionBackend<I> {
    config: GpuiInspectionConfig,
    inspector: I,
    revision: AtomicU64,
    disconnected: AtomicBool,
}

impl<I> GpuiInspectionBackend<I> {
    /// Create a GPUI inspection backend bound to the supplied configuration and inspector.
    #[must_use]
    pub const fn new(config: GpuiInspectionConfig, inspector: I) -> Self {
        Self {
            config,
            inspector,
            revision: AtomicU64::new(1),
            disconnected: AtomicBool::new(false),
        }
    }

    /// Borrow the immutable configuration for this GPUI backend.
    #[must_use]
    pub const fn config(&self) -> &GpuiInspectionConfig {
        &self.config
    }

    /// Borrow the underlying desktop window inspector.
    #[must_use]
    pub const fn inspector(&self) -> &I {
        &self.inspector
    }

    /// Return true after the session disconnects.
    #[must_use]
    pub fn is_disconnected(&self) -> bool {
        self.disconnected.load(Ordering::Acquire)
    }

    fn current_revision(&self) -> ViewRevision {
        ViewRevision::new(self.revision.load(Ordering::Acquire))
    }

    fn next_revision(&self) -> ViewRevision {
        let previous = self.revision.fetch_add(1, Ordering::AcqRel);
        ViewRevision::new(previous.saturating_add(1))
    }

    fn ensure_connected(&self) -> Result<(), DriverError> {
        if self.is_disconnected() {
            return Err(DriverError::Disconnected);
        }
        Ok(())
    }

    fn build_observation_request(&self, steps: Vec<WindowStep>, timeout_ms: u64) -> WindowRequest {
        WindowRequest {
            window: self.config.window_id,
            collect: self.config.collections.clone(),
            steps,
            timeout_millis: timeout_ms.max(1),
            ..WindowRequest::default()
        }
    }
}

impl GpuiInspectionBackend<LiveWindowInspector> {
    /// Create a GPUI inspection backend directly from a running [`WindowInspector`].
    #[must_use]
    pub const fn from_window_inspector(
        config: GpuiInspectionConfig,
        inspector: WindowInspector,
    ) -> Self {
        Self::new(config, LiveWindowInspector::new(inspector))
    }
}

impl<I: GpuiWindowInspector> InspectionBackend for GpuiInspectionBackend<I> {
    fn capabilities(&self) -> impl Future<Output = Result<Capabilities, DriverError>> + Send {
        let supports_foreground_activation = self.config.supports_foreground_activation;
        core::future::ready(Ok(Capabilities {
            protocol_version: PROTOCOL_VERSION,
            source: WindowSource::Gpui,
            supported_actions: vec![
                ControlAction::Click,
                ControlAction::TypeText,
                ControlAction::Scroll,
                ControlAction::Toggle,
                ControlAction::Activate,
            ],
            supported_observations: vec![EvidenceFamily::TextAndOrder, EvidenceFamily::Geometry],
            supports_foreground_activation,
            supports_hit_bounds: false,
            supports_focus_order: false,
            platform_notes: vec![
                "Backed by GPUI WindowInspector without foreground activation.".to_owned(),
            ],
        }))
    }

    async fn discover(&self, scope: Scope) -> Result<ControlTree, DriverError> {
        self.ensure_connected()?;
        if scope.window_name != self.config.window_name {
            return Err(DriverError::TargetNotFound);
        }

        let request = self
            .build_observation_request(Vec::new(), self.config.driver_limits.request_timeout_ms);
        let observation = self
            .inspector
            .observe(request)
            .await
            .map_err(map_desktop_error)?;
        Ok(convert_window_observation(
            &observation,
            self.config.session_id.clone(),
            self.config.window_name.clone(),
            self.current_revision(),
            self.config.scale_factor,
            &scope,
        ))
    }

    async fn perform(
        &self,
        resolved_target: &ControlNode,
        action: &TargetedAction,
    ) -> Result<ActionReceipt, DriverError> {
        self.ensure_connected()?;
        if !action.preserve_foreground && !self.config.supports_foreground_activation {
            return Err(DriverError::ForegroundActivationDenied);
        }

        let target_id = resolved_target
            .author_name
            .as_deref()
            .unwrap_or(&resolved_target.handle.control_id)
            .to_owned();
        let (steps, delivered_event_count) = build_window_steps(&target_id, &action.action)?;
        let request =
            self.build_observation_request(steps, self.config.driver_limits.request_timeout_ms);
        let observation = self
            .inspector
            .observe(request)
            .await
            .map_err(map_desktop_error)?;

        let observed_change = describe_observed_change(
            &target_id,
            action.action.kind(),
            resolved_target,
            &observation,
        );
        let view_revision = self.next_revision();

        Ok(ActionReceipt {
            requested_action: action.action.kind(),
            resolved_target: resolved_target.handle.clone(),
            delivered_event_count,
            observed_change: Some(observed_change),
            view_revision,
            foreground_preserved: action.preserve_foreground,
        })
    }

    async fn observe(&self, request: ObservationRequest) -> Result<Snapshot, DriverError> {
        self.ensure_connected()?;
        if request.window_name != self.config.window_name {
            return Err(DriverError::TargetNotFound);
        }

        let timeout_ms = request
            .limits
            .request_timeout_ms
            .min(self.config.driver_limits.request_timeout_ms);
        let window_request = self.build_observation_request(Vec::new(), timeout_ms);
        let observation = self
            .inspector
            .observe(window_request)
            .await
            .map_err(map_desktop_error)?;

        Ok(convert_window_observation_to_snapshot(
            &observation,
            request.window_name,
            request.include_accessibility_tree,
        ))
    }

    async fn on_disconnect(&self) {
        if !self.disconnected.swap(true, Ordering::AcqRel) {
            self.inspector.disconnect().await;
        }
    }
}

fn build_window_steps(
    target_id: &str,
    action: &ActionInput,
) -> Result<(Vec<WindowStep>, u32), DriverError> {
    match action {
        ActionInput::Click | ActionInput::Toggle | ActionInput::Activate => Ok((
            vec![WindowStep::Press {
                id: target_id.to_owned(),
            }],
            1,
        )),
        ActionInput::TypeText { text } => {
            let count = u32::try_from(text.chars().count()).unwrap_or(u32::MAX);
            Ok((
                vec![
                    WindowStep::Press {
                        id: target_id.to_owned(),
                    },
                    WindowStep::TypeText { text: text.clone() },
                ],
                count,
            ))
        }
        ActionInput::Scroll { delta_x, delta_y } => {
            if !delta_x.is_finite() || !delta_y.is_finite() {
                return Err(DriverError::Transport(
                    "scroll deltas must be finite numbers".to_owned(),
                ));
            }
            let notches = scroll_notches(*delta_y);
            Ok((
                vec![WindowStep::Scroll {
                    id: target_id.to_owned(),
                    notches,
                }],
                1,
            ))
        }
        ActionInput::DoubleClick
        | ActionInput::SecondaryClick
        | ActionInput::Hover
        | ActionInput::Focus
        | ActionInput::PressKey { .. }
        | ActionInput::Drag { .. } => Err(DriverError::UnsupportedCapability),
    }
}

#[allow(clippy::cast_possible_truncation)]
fn scroll_notches(delta_y: f64) -> i16 {
    if delta_y == 0.0 {
        return 0;
    }
    let rounded = delta_y
        .round()
        .clamp(f64::from(i16::MIN), f64::from(i16::MAX));
    let notches = rounded as i16;
    if notches == 0 {
        if delta_y > 0.0 {
            1
        } else {
            -1
        }
    } else {
        notches
    }
}

fn describe_observed_change(
    target_id: &str,
    action_kind: ControlAction,
    previous: &ControlNode,
    observation: &WindowObservation,
) -> String {
    if let Some(after) = observation.elements.get(target_id) {
        let previous_text = previous.accessible_name.as_deref().unwrap_or("");
        if after.text != previous_text {
            return format!(
                "dispatched {action_kind:?} to {target_id}: text changed from {previous_text:?} to {:?}",
                after.text
            );
        }
        let after_state = map_element_state(after);
        if after_state.checked != previous.state.checked {
            return format!(
                "dispatched {action_kind:?} to {target_id}: checked changed from {:?} to {:?}",
                previous.state.checked, after_state.checked
            );
        }
    }
    format!(
        "dispatched {action_kind:?} to {target_id} (observed {} element(s))",
        observation.elements.len()
    )
}

fn map_desktop_error(error: DesktopError) -> DriverError {
    match error {
        DesktopError::MissingElement(_) => DriverError::TargetNotFound,
        DesktopError::ApplicationExited(_) => DriverError::Disconnected,
        DesktopError::InvalidRequest(detail) => DriverError::Transport(detail.to_owned()),
        other => DriverError::Transport(other.to_string()),
    }
}
