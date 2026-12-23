//! Shared contract for inspecting and operating one running application.

use core::fmt;
use core::future::Future;

use foundation_inspect::shared::Snapshot;
use foundation_inspect::window::{Bounds, CaptureScope, CoordinateSpace, Fact, WindowSource};
use serde::{Deserialize, Serialize};

/// The inspection driver protocol version understood by this crate.
pub const PROTOCOL_VERSION: u32 = 1;

/// The command-line flag that enables the inspection driver at launch.
pub const INSPECTION_DRIVER_FLAG: &str = "--inspection-driver";

/// Build and launch switches for the inspection driver.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct DriverActivation {
    /// Whether the build includes the `inspection-driver` feature.
    pub build_enabled: bool,
    /// Whether the caller passed the explicit launch switch.
    pub launch_enabled: bool,
}

impl DriverActivation {
    /// Create an activation state from explicit build and launch switches.
    #[must_use]
    pub const fn new(build_enabled: bool, launch_enabled: bool) -> Self {
        Self {
            build_enabled,
            launch_enabled,
        }
    }

    /// Create an activation state from the build switch and command-line arguments.
    #[must_use]
    pub fn from_args<I, S>(build_enabled: bool, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        Self {
            build_enabled,
            launch_enabled: has_inspection_driver_flag(args),
        }
    }

    /// Resolve whether the driver starts, stays inactive, or reports an unavailable feature.
    ///
    /// # Errors
    /// Returns [`DriverError::FeatureUnavailable`] when launch requests the driver without the build feature.
    pub const fn resolve(self) -> Result<ActivationOutcome, DriverError> {
        resolve_activation(self.build_enabled, self.launch_enabled)
    }
}

/// The result of resolving build and launch switches for the inspection driver.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ActivationOutcome {
    /// Normal startup without driver listeners, channels, or test capture.
    Disabled,
    /// Start one inspection session and report capabilities before any input.
    Active,
}

/// Resolve the four-row build and launch activation matrix.
///
/// # Errors
/// Returns [`DriverError::FeatureUnavailable`] when `build_enabled` is false and `launch_enabled` is true.
pub const fn resolve_activation(
    build_enabled: bool,
    launch_enabled: bool,
) -> Result<ActivationOutcome, DriverError> {
    match (build_enabled, launch_enabled) {
        (false, true) => Err(DriverError::FeatureUnavailable),
        (true, true) => Ok(ActivationOutcome::Active),
        (false | true, false) => Ok(ActivationOutcome::Disabled),
    }
}

/// Return true when the command-line arguments include `--inspection-driver` before `--`.
#[must_use]
pub fn has_inspection_driver_flag<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    for arg in args {
        let value = arg.as_ref();
        if value == "--" {
            return false;
        }
        if value == INSPECTION_DRIVER_FLAG {
            return true;
        }
    }
    false
}

/// Configurable operational limits for one inspection driver session.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default)]
pub struct DriverLimits {
    /// Maximum number of queued driver requests.
    ///
    /// Defaults to 64, matching bounded in-process RPC channel queues.
    pub max_queue_depth: usize,
    /// Maximum number of controls returned in one discovery pass.
    ///
    /// Defaults to 4,096 to bound dense desktop and web accessibility trees.
    pub max_control_nodes: usize,
    /// Maximum serialized snapshot size in bytes.
    ///
    /// Defaults to 4 MiB (4,194,304 bytes), matching standard gRPC message limits.
    pub max_snapshot_bytes: usize,
    /// Maximum request execution time in milliseconds.
    ///
    /// Defaults to 10,000 ms (10 seconds), matching standard control request deadlines.
    pub request_timeout_ms: u64,
    /// Maximum number of concurrent observation passes.
    ///
    /// Defaults to 4 to keep capture memory bounded.
    pub max_concurrent_observations: usize,
}

impl Default for DriverLimits {
    fn default() -> Self {
        Self {
            max_queue_depth: 64,
            max_control_nodes: 4_096,
            max_snapshot_bytes: 4 * 1024 * 1024,
            request_timeout_ms: 10_000,
            max_concurrent_observations: 4,
        }
    }
}

impl DriverLimits {
    /// Set the maximum queued request count.
    #[must_use]
    pub const fn with_max_queue_depth(mut self, max_queue_depth: usize) -> Self {
        self.max_queue_depth = max_queue_depth;
        self
    }

    /// Set the maximum number of control nodes per discovery pass.
    #[must_use]
    pub const fn with_max_control_nodes(mut self, max_control_nodes: usize) -> Self {
        self.max_control_nodes = max_control_nodes;
        self
    }

    /// Set the maximum serialized snapshot size in bytes.
    #[must_use]
    pub const fn with_max_snapshot_bytes(mut self, max_snapshot_bytes: usize) -> Self {
        self.max_snapshot_bytes = max_snapshot_bytes;
        self
    }

    /// Set the request timeout in milliseconds.
    #[must_use]
    pub const fn with_request_timeout_ms(mut self, request_timeout_ms: u64) -> Self {
        self.request_timeout_ms = request_timeout_ms;
        self
    }

    /// Set the maximum number of concurrent observations.
    #[must_use]
    pub const fn with_max_concurrent_observations(
        mut self,
        max_concurrent_observations: usize,
    ) -> Self {
        self.max_concurrent_observations = max_concurrent_observations;
        self
    }

    /// Verify that a control node count fits within `max_control_nodes`.
    ///
    /// # Errors
    /// Returns [`DriverError::LimitExceeded`] when `node_count` exceeds `max_control_nodes`.
    pub const fn check_control_nodes(&self, node_count: usize) -> Result<(), DriverError> {
        if node_count > self.max_control_nodes {
            return Err(DriverError::LimitExceeded);
        }
        Ok(())
    }

    /// Verify that a snapshot payload size fits within `max_snapshot_bytes`.
    ///
    /// # Errors
    /// Returns [`DriverError::LimitExceeded`] when `byte_len` exceeds `max_snapshot_bytes`.
    pub const fn check_snapshot_bytes(&self, byte_len: usize) -> Result<(), DriverError> {
        if byte_len > self.max_snapshot_bytes {
            return Err(DriverError::LimitExceeded);
        }
        Ok(())
    }
}

/// Unique identity of one inspection driver session.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct SessionId(String);

impl SessionId {
    /// Create a session identifier from a host-supplied string.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// Borrow the underlying session identifier string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Monotonic revision counter for one window view state.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize,
)]
#[serde(transparent)]
pub struct ViewRevision(u64);

impl ViewRevision {
    /// Create a view revision from its numeric value.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Return the numeric revision value.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }

    /// Return the next revision value without overflowing.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

impl fmt::Display for ViewRevision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Scoped handle for one control in one session, window, and view revision.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct ControlHandle {
    /// Session that issued this handle.
    pub session_id: SessionId,
    /// Named window that owns this control.
    pub window_name: String,
    /// View revision in which this handle was discovered.
    pub view_revision: ViewRevision,
    /// Stable control identifier within that view revision.
    pub control_id: String,
}

impl ControlHandle {
    /// Create a scoped control handle.
    #[must_use]
    pub fn new(
        session_id: SessionId,
        window_name: impl Into<String>,
        view_revision: ViewRevision,
        control_id: impl Into<String>,
    ) -> Self {
        Self {
            session_id,
            window_name: window_name.into(),
            view_revision,
            control_id: control_id.into(),
        }
    }

    /// Verify that this handle belongs to the expected session, window, and view revision.
    ///
    /// # Errors
    /// Returns [`DriverError::SessionMismatch`] when the session differs.
    /// Returns [`DriverError::StaleHandle`] when the window name or view revision differs.
    pub fn validate(
        &self,
        expected_session: &SessionId,
        expected_window: &str,
        current_revision: ViewRevision,
    ) -> Result<(), DriverError> {
        if &self.session_id != expected_session {
            return Err(DriverError::SessionMismatch);
        }
        if self.window_name != expected_window || self.view_revision != current_revision {
            return Err(DriverError::StaleHandle);
        }
        Ok(())
    }
}

/// Evidence family collected on demand for rule evaluation.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum EvidenceFamily {
    /// Ordered text, heading levels, container identity, and list counts.
    TextAndOrder,
    /// Loaded font faces, sizes, weights, line boxes, and wrapping.
    Typography,
    /// Bounds, viewport, clipping, overlap, hit order, and scroll position.
    Geometry,
    /// Borders, layer order, resolved colors, opacity, and selected pixels.
    Paint,
    /// Timed samples, state transitions, image sources, and runtime errors.
    MotionAndEvents,
    /// Declared values and computed facts compared with design tokens.
    DesignTokens,
}

/// Host capabilities reported before any input or observation.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct Capabilities {
    /// Protocol version spoken by this session.
    pub protocol_version: u32,
    /// Platform source that backs this session.
    pub source: WindowSource,
    /// Actions that this host can execute on controls.
    pub supported_actions: Vec<ControlAction>,
    /// Evidence families that this host can collect on demand.
    pub supported_observations: Vec<EvidenceFamily>,
    /// Whether the host allows foreground window activation in an isolated session.
    pub supports_foreground_activation: bool,
    /// Whether the host reports hit-test bounds separately from accessibility bounds.
    pub supports_hit_bounds: bool,
    /// Whether the host reports explicit keyboard focus order.
    pub supports_focus_order: bool,
    /// Platform limits or environment notes reported by the host.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub platform_notes: Vec<String>,
}

/// Boundaries for one control discovery request.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct Scope {
    /// Named window to inspect.
    pub window_name: String,
    /// Whether to include hidden controls in the result.
    #[serde(default)]
    pub include_hidden: bool,
    /// Optional maximum depth relative to the discovery root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_depth: Option<u32>,
    /// Optional subtree root handle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root_handle: Option<ControlHandle>,
}

impl Scope {
    /// Create a discovery scope for visible controls in one named window.
    #[must_use]
    pub fn window(window_name: impl Into<String>) -> Self {
        Self {
            window_name: window_name.into(),
            include_hidden: false,
            max_depth: None,
            root_handle: None,
        }
    }
}

/// Semantic role of a discovered control.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ControlRole {
    /// Top-level window container.
    Window,
    /// Named landmark or layout region.
    Region,
    /// Logical container of related controls.
    Group,
    /// Section heading.
    Heading,
    /// Static text label or copy.
    Text,
    /// Interactive button.
    Button,
    /// Navigation link.
    Link,
    /// Editable text input.
    TextInput,
    /// Checkbox toggle.
    Checkbox,
    /// Radio option.
    Radio,
    /// Binary switch control.
    Switch,
    /// List container.
    List,
    /// Item inside a list container.
    ListItem,
    /// Menu container.
    Menu,
    /// Item inside a menu container.
    MenuItem,
    /// Tab selector.
    Tab,
    /// Container of tab selectors.
    TabList,
    /// Modal or modeless dialog.
    Dialog,
    /// Image or icon element.
    Image,
    /// Scrollable viewport container.
    ScrollArea,
    /// Toolbar container.
    Toolbar,
    /// Tabular data container.
    Table,
    /// Row inside a table.
    Row,
    /// Cell inside a table row.
    Cell,
    /// Range slider input.
    Slider,
    /// Progress indicator.
    Progress,
    /// Platform role not covered by the standard variants.
    Custom(String),
    /// Role omitted or unknown to the host adapter.
    Unknown,
}

/// Interactive states of a control when the host reports them.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct ControlState {
    /// Whether the control accepts user input.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Whether the control is selected.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected: Option<bool>,
    /// Whether a toggleable control is checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked: Option<bool>,
    /// Whether a collapsible control is expanded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expanded: Option<bool>,
    /// Whether the control holds keyboard focus.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focused: Option<bool>,
}

impl ControlState {
    /// Set the reported enabled state.
    #[must_use]
    pub const fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = Some(enabled);
        self
    }

    /// Set the reported selected state.
    #[must_use]
    pub const fn with_selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Set the reported checked state.
    #[must_use]
    pub const fn with_checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Set the reported expanded state.
    #[must_use]
    pub const fn with_expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Set the reported focused state.
    #[must_use]
    pub const fn with_focused(mut self, focused: bool) -> Self {
        self.focused = Some(focused);
        self
    }

    /// Return true when the host explicitly reports the control as disabled.
    #[must_use]
    pub const fn is_disabled(self) -> bool {
        matches!(self.enabled, Some(false))
    }
}

/// Action kind supported by a host or control.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ControlAction {
    /// Primary pointer click.
    Click,
    /// Primary pointer double click.
    DoubleClick,
    /// Secondary pointer click.
    SecondaryClick,
    /// Move the test pointer over the control.
    Hover,
    /// Move keyboard focus to the control.
    Focus,
    /// Type text into an editable control.
    TypeText,
    /// Press a named key with optional modifiers.
    PressKey,
    /// Scroll the control by a delta.
    Scroll,
    /// Drag the control by a delta.
    Drag,
    /// Toggle a binary control state.
    Toggle,
    /// Trigger the default accessibility activation action.
    Activate,
}

/// Keyboard modifier held during a key press.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum KeyModifier {
    /// Shift modifier key.
    Shift,
    /// Control modifier key.
    Control,
    /// Alt or Option modifier key.
    Alt,
    /// Command, Meta, or Super modifier key.
    Meta,
}

/// Action request payload delivered to one resolved control.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum ActionInput {
    /// Primary pointer click.
    Click,
    /// Primary pointer double click.
    DoubleClick,
    /// Secondary pointer click.
    SecondaryClick,
    /// Move the test pointer over the control.
    Hover,
    /// Move keyboard focus to the control.
    Focus,
    /// Type text into an editable control.
    TypeText {
        /// Text payload to type.
        text: String,
    },
    /// Press a named key with optional modifiers.
    PressKey {
        /// Logical key name.
        key: String,
        /// Modifier keys held during the press.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        modifiers: Vec<KeyModifier>,
    },
    /// Scroll the control by horizontal and vertical deltas.
    Scroll {
        /// Horizontal scroll delta.
        delta_x: f64,
        /// Vertical scroll delta.
        delta_y: f64,
    },
    /// Drag the control by horizontal and vertical deltas.
    Drag {
        /// Horizontal drag offset.
        delta_x: f64,
        /// Vertical drag offset.
        delta_y: f64,
    },
    /// Toggle a binary control state.
    Toggle,
    /// Trigger the default accessibility activation action.
    Activate,
}

impl ActionInput {
    /// Return the action kind for this input payload.
    #[must_use]
    pub const fn kind(&self) -> ControlAction {
        match self {
            Self::Click => ControlAction::Click,
            Self::DoubleClick => ControlAction::DoubleClick,
            Self::SecondaryClick => ControlAction::SecondaryClick,
            Self::Hover => ControlAction::Hover,
            Self::Focus => ControlAction::Focus,
            Self::TypeText { .. } => ControlAction::TypeText,
            Self::PressKey { .. } => ControlAction::PressKey,
            Self::Scroll { .. } => ControlAction::Scroll,
            Self::Drag { .. } => ControlAction::Drag,
            Self::Toggle => ControlAction::Toggle,
            Self::Activate => ControlAction::Activate,
        }
    }
}

/// One discovered control with its accessibility and hit-test facts.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ControlNode {
    /// Scoped handle for this control.
    pub handle: ControlHandle,
    /// Parent control handle when this node is not a root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<ControlHandle>,
    /// Author-assigned control name when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_name: Option<String>,
    /// Computed accessible name reported by the platform tree.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accessible_name: Option<String>,
    /// Computed role reported by the platform accessibility tree.
    pub role: ControlRole,
    /// Role declared in the application view source when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared_role: Option<ControlRole>,
    /// Actions that this control supports.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supported_actions: Vec<ControlAction>,
    /// Interactive states reported by the platform.
    #[serde(default)]
    pub state: ControlState,
    /// Bounds reported by the platform accessibility tree.
    pub accessibility_bounds: Fact<Bounds>,
    /// Hit-test bounds reported by the renderer or host.
    pub hit_bounds: Fact<Bounds>,
    /// Whether a private control value was redacted before reporting.
    #[serde(default)]
    pub redacted_value: bool,
}

/// Category of disagreement between declared semantics and platform accessibility facts.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SemanticMismatchKind {
    /// The control has an author name or interactive action, but no computed accessible name.
    MissingAccessibleName,
    /// The declared role differs from the computed platform role.
    RoleMismatch,
}

/// Recorded disagreement between declared view semantics and platform accessibility facts.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct SemanticMismatch {
    /// Scoped handle of the control with the mismatch.
    pub handle: ControlHandle,
    /// Category of semantic disagreement.
    pub kind: SemanticMismatchKind,
    /// Author-assigned name when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_name: Option<String>,
    /// Computed accessible name when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accessible_name: Option<String>,
    /// Role declared by the application view when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared_role: Option<ControlRole>,
    /// Role reported by the platform accessibility tree.
    pub computed_role: ControlRole,
}

/// Discovered controls, focus order, and semantic mismatches for one view revision.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ControlTree {
    /// Session that produced this discovery tree.
    pub session_id: SessionId,
    /// Named window that was inspected.
    pub window_name: String,
    /// View revision of this discovery pass.
    pub view_revision: ViewRevision,
    /// Coordinate space used for reported bounds.
    pub coordinates: CoordinateSpace,
    /// Scale factor applied to coordinates.
    pub scale_factor: f64,
    /// Controls discovered within the requested scope.
    pub nodes: Vec<ControlNode>,
    /// Keyboard focus order as scoped handles.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub focus_order: Vec<ControlHandle>,
    /// Active descendant handle when a composite control reports one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_descendant: Option<ControlHandle>,
    /// Disagreements between declared semantics and platform accessibility facts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub semantic_mismatches: Vec<SemanticMismatch>,
}

impl ControlTree {
    /// Compare declared semantics against platform accessibility facts for each node.
    #[must_use]
    pub fn detect_semantic_mismatches(nodes: &[ControlNode]) -> Vec<SemanticMismatch> {
        let mut mismatches = Vec::new();
        for node in nodes {
            if let Some(declared_role) = &node.declared_role {
                if declared_role != &node.role {
                    mismatches.push(SemanticMismatch {
                        handle: node.handle.clone(),
                        kind: SemanticMismatchKind::RoleMismatch,
                        author_name: node.author_name.clone(),
                        accessible_name: node.accessible_name.clone(),
                        declared_role: Some(declared_role.clone()),
                        computed_role: node.role.clone(),
                    });
                }
            }
            let expects_name = node.author_name.is_some() || !node.supported_actions.is_empty();
            let missing_name = node
                .accessible_name
                .as_deref()
                .is_none_or(|name| name.trim().is_empty());
            if expects_name && missing_name {
                mismatches.push(SemanticMismatch {
                    handle: node.handle.clone(),
                    kind: SemanticMismatchKind::MissingAccessibleName,
                    author_name: node.author_name.clone(),
                    accessible_name: node.accessible_name.clone(),
                    declared_role: node.declared_role.clone(),
                    computed_role: node.role.clone(),
                });
            }
        }
        mismatches
    }

    /// Recompute `semantic_mismatches` from the current `nodes`.
    pub fn refresh_semantic_mismatches(&mut self) {
        self.semantic_mismatches = Self::detect_semantic_mismatches(&self.nodes);
    }

    /// Resolve an action target against this control tree.
    ///
    /// # Errors
    /// Returns [`DriverError::SessionMismatch`] or [`DriverError::StaleHandle`] for invalid handles.
    /// Returns [`DriverError::TargetNotFound`] when no control matches.
    /// Returns [`DriverError::AmbiguousTarget`] when more than one control matches a named selector.
    pub fn resolve_target(&self, target: &ActionTarget) -> Result<&ControlNode, DriverError> {
        match target {
            ActionTarget::Handle { handle } => {
                handle.validate(&self.session_id, &self.window_name, self.view_revision)?;
                self.nodes
                    .iter()
                    .find(|node| &node.handle == handle)
                    .ok_or(DriverError::TargetNotFound)
            }
            ActionTarget::Named {
                window_name,
                author_name,
            } => {
                if window_name != &self.window_name {
                    return Err(DriverError::TargetNotFound);
                }
                let mut matches = self
                    .nodes
                    .iter()
                    .filter(|node| node.author_name.as_deref() == Some(author_name.as_str()));
                let first = matches.next().ok_or(DriverError::TargetNotFound)?;
                if matches.next().is_some() {
                    return Err(DriverError::AmbiguousTarget);
                }
                Ok(first)
            }
        }
    }
}

/// Selector that identifies the target control for an action.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum ActionTarget {
    /// Select a control by its scoped discovery handle.
    Handle {
        /// Scoped handle returned by discovery.
        handle: ControlHandle,
    },
    /// Select a control by its named window and author-assigned name.
    Named {
        /// Named window that contains the control.
        window_name: String,
        /// Author-assigned control name.
        author_name: String,
    },
}

/// Targeted control action with foreground preservation settings.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct TargetedAction {
    /// Control target for the action.
    pub target: ActionTarget,
    /// Action and input payload to deliver.
    pub action: ActionInput,
    /// Whether the host must keep the foreground window unchanged.
    pub preserve_foreground: bool,
}

/// Measured outcome of one executed control action.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct ActionReceipt {
    /// Action kind requested by the caller.
    pub requested_action: ControlAction,
    /// Scoped handle of the resolved control that received input.
    pub resolved_target: ControlHandle,
    /// Number of host input events delivered for this action.
    pub delivered_event_count: u32,
    /// Observable state change recorded after input delivery, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observed_change: Option<String>,
    /// View revision observed after the action completed.
    pub view_revision: ViewRevision,
    /// Whether the foreground window remained unchanged during the action.
    pub foreground_preserved: bool,
}

/// Request to collect versioned observations for rule evaluation.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct ObservationRequest {
    /// Named window to observe.
    pub window_name: String,
    /// Specific rule identifiers requested by the caller.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rule_ids: Vec<String>,
    /// Evidence families to collect on demand.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence_families: Vec<EvidenceFamily>,
    /// Optional image capture scope for visual evidence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capture_scope: Option<CaptureScope>,
    /// Operational limits for this observation pass.
    #[serde(default)]
    pub limits: DriverLimits,
    /// Whether to include the accessibility tree in the observation pass.
    #[serde(default)]
    pub include_accessibility_tree: bool,
}

/// Typed error returned by the inspection driver contract.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(tag = "code", content = "detail", rename_all = "kebab-case")]
pub enum DriverError {
    /// Launch requested the driver, but this build omits `inspection-driver`.
    FeatureUnavailable,
    /// The handle belongs to another inspection session.
    SessionMismatch,
    /// The handle refers to another window or an outdated view revision.
    StaleHandle,
    /// No control matched the requested target.
    TargetNotFound,
    /// More than one control matched the requested named selector.
    AmbiguousTarget,
    /// The resolved control is disabled and cannot accept input.
    TargetDisabled,
    /// The resolved control is hidden and cannot accept input.
    TargetHidden,
    /// The host does not support the requested action or observation capability.
    UnsupportedCapability,
    /// The request required foreground activation, which this session forbids.
    ForegroundActivationDenied,
    /// The operation did not finish within the configured deadline.
    Timeout,
    /// The inspection session closed or lost its transport connection.
    Disconnected,
    /// The request or response exceeded a configured driver limit.
    LimitExceeded,
    /// Transport or framing error reported by the session channel.
    Transport(String),
}

impl fmt::Display for DriverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FeatureUnavailable => {
                f.write_str("inspection driver feature is unavailable in this build")
            }
            Self::SessionMismatch => f.write_str("control handle belongs to another session"),
            Self::StaleHandle => f.write_str("control handle refers to a stale view revision"),
            Self::TargetNotFound => f.write_str("target control was not found"),
            Self::AmbiguousTarget => f.write_str("target selector matched more than one control"),
            Self::TargetDisabled => f.write_str("target control is disabled"),
            Self::TargetHidden => f.write_str("target control is hidden"),
            Self::UnsupportedCapability => {
                f.write_str("host does not support requested capability")
            }
            Self::ForegroundActivationDenied => {
                f.write_str("foreground window activation is not permitted in this session")
            }
            Self::Timeout => f.write_str("inspection driver request timed out"),
            Self::Disconnected => f.write_str("inspection driver session disconnected"),
            Self::LimitExceeded => f.write_str("inspection driver limit exceeded"),
            Self::Transport(detail) => write!(f, "inspection driver transport error: {detail}"),
        }
    }
}

impl std::error::Error for DriverError {}

/// Asynchronous boundary for inspecting and operating one application session.
pub trait InspectionSession {
    /// Report protocol version, host capabilities, and allowed operations.
    fn capabilities(&self) -> impl Future<Output = Result<Capabilities, DriverError>> + Send;

    /// Discover controls, states, bounds, and focus order within the given scope.
    fn discover(
        &self,
        scope: Scope,
    ) -> impl Future<Output = Result<ControlTree, DriverError>> + Send;

    /// Execute a targeted action and return its measured receipt.
    fn perform(
        &self,
        action: TargetedAction,
    ) -> impl Future<Output = Result<ActionReceipt, DriverError>> + Send;

    /// Collect observations as a versioned snapshot for rule evaluation.
    fn observe(
        &self,
        request: ObservationRequest,
    ) -> impl Future<Output = Result<Snapshot, DriverError>> + Send;

    /// Close the session and release handles, subscriptions, and test resources.
    fn close(self) -> impl Future<Output = Result<(), DriverError>> + Send;
}
