//! Web inspection adapter that connects `foundation_browser` to [`crate::inspection::InspectionBackend`].
//!
//! This module translates Chrome `DevTools` Protocol (CDP) accessibility trees into
//! [`ControlTree`] values and drives a browser [`Page`] without changing desktop focus.

use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};
use std::collections::{HashMap, HashSet};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};

use foundation_browser::{
    AccessibilityLimits, AccessibilityNode, AccessibilityState, AccessibilityTree, Browser,
    BrowserDriver, BrowserError, BrowserScriptError, LaunchConfig, Page, Rect, ScreenshotCapture,
    ScreenshotLimits, ScreenshotMode, SnapshotDom, SnapshotDomLimits, SnapshotElement,
};
use foundation_inspect::shared::{
    composite_color_over, family_names_heavy_face, is_cjk_text, is_word_space_free_script,
    parse_css_color, primary_font_from_stack, relative_luminance, resolve_serif, BodyCopy,
    BorderAccentBox, BoxRect, CasingSample, ClipContourSample, ColorTokenSample,
    DesignSystemObservation, DesignSystemRecord, DisplayHeadlineRecord, FinePrintTier,
    FontSizeTokenSample, FontStackObservation, FontStackSummary, FontTokenSample,
    GeometryObservation, GradientTextDecl, HardOffsetShadowSample, Heading, HitOcclusionProbe,
    ImageSourceCandidate, JustificationSample, LeadingExemption, LeadingSample, MicroTextSample,
    MotionObservation, MotionSample, NestedCardCandidate, OccluderKind, OcclusionShape,
    PageScriptErrorEvent, PageViewportOverflow, PaintObservation, ProseEdgeSpan, RadiusTokenSample,
    RepeatingGradientSample, RevealVisibilityTally, RgbaColor, RoleSizeSample, RootCreamSample,
    Snapshot, SpacingSampleSet, TextContrastSample, TrackingSample, TypographyObservation,
    UiTextRole, SNAPSHOT_VERSION,
};
use foundation_inspect::window::{Bounds, CoordinateSpace, Fact, Unavailable, WindowSource};
use serde_json::{json, Value};

use crate::inspection::driver::{
    ActionInput, ActionReceipt, Capabilities, ControlAction, ControlHandle, ControlNode,
    ControlRole, ControlState, ControlTree, DriverError, DriverLimits, EvidenceFamily,
    ObservationRequest, Scope, SessionId, TargetedAction, ViewRevision, PROTOCOL_VERSION,
};
use crate::inspection::InspectionBackend;

/// Configuration for one [`WebInspectionBackend`] session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebInspectionConfig {
    /// Session identifier assigned by the caller.
    pub session_id: SessionId,
    /// Named window exposed through the inspection protocol.
    pub window_name: String,
    /// Limits for Chrome `DevTools` Protocol (CDP) accessibility discovery.
    pub accessibility_limits: AccessibilityLimits,
    /// Operational limits for the inspection driver session.
    pub driver_limits: DriverLimits,
    /// Whether this session permits foreground window activation.
    pub supports_foreground_activation: bool,
    /// Maximum number of live hit-test probes run per observation for text occlusion.
    ///
    /// Default: `32` (matches bounded per-pass hit-test probing in browser audits).
    pub max_occlusion_probes: usize,
}

impl WebInspectionConfig {
    /// Create a web inspection configuration with default limits and preserved focus.
    #[must_use]
    pub fn new(session_id: SessionId, window_name: impl Into<String>) -> Self {
        Self {
            session_id,
            window_name: window_name.into(),
            accessibility_limits: AccessibilityLimits::default(),
            driver_limits: DriverLimits::default(),
            supports_foreground_activation: false,
            max_occlusion_probes: 32,
        }
    }

    /// Override the accessibility discovery limits.
    #[must_use]
    pub const fn with_accessibility_limits(
        mut self,
        accessibility_limits: AccessibilityLimits,
    ) -> Self {
        self.accessibility_limits = accessibility_limits;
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

    /// Override the maximum number of live text-occlusion hit-test probes per observation.
    #[must_use]
    pub const fn with_max_occlusion_probes(mut self, max_occlusion_probes: usize) -> Self {
        self.max_occlusion_probes = max_occlusion_probes;
        self
    }
}

/// Map a browser Accessible Rich Internet Applications (ARIA) role name to [`ControlRole`].
#[must_use]
pub fn map_aria_role(role: &str) -> ControlRole {
    let trimmed = role.trim();
    if trimmed.is_empty() {
        return ControlRole::Unknown;
    }
    match trimmed.to_ascii_lowercase().as_str() {
        "rootwebarea" | "webarea" | "window" | "document" => ControlRole::Window,
        "region" | "main" | "navigation" | "banner" | "contentinfo" | "complementary" | "form"
        | "search" | "article" | "landmark" => ControlRole::Region,
        "group" | "generic" | "genericcontainer" | "section" | "none" | "presentation"
        | "paragraph" | "blockquote" | "figure" => ControlRole::Group,
        "heading" => ControlRole::Heading,
        "statictext" | "inlinetextbox" | "labeltext" | "text" | "status" | "alert" | "log"
        | "note" => ControlRole::Text,
        "button" | "popupbutton" | "togglebutton" => ControlRole::Button,
        "link" => ControlRole::Link,
        "textbox" | "searchbox" | "combobox" | "spinbutton" | "textfield" | "password"
        | "passwordtext" => ControlRole::TextInput,
        "checkbox" => ControlRole::Checkbox,
        "radio" => ControlRole::Radio,
        "switch" => ControlRole::Switch,
        "list" | "listbox" | "tree" | "directory" | "descriptionlist" => ControlRole::List,
        "listitem" | "option" | "treeitem" => ControlRole::ListItem,
        "menu" | "menubar" => ControlRole::Menu,
        "menuitem" | "menuitemcheckbox" | "menuitemradio" => ControlRole::MenuItem,
        "tab" => ControlRole::Tab,
        "tablist" => ControlRole::TabList,
        "dialog" | "alertdialog" => ControlRole::Dialog,
        "image" | "img" | "graphics-document" | "graphics-symbol" | "svgroot" => ControlRole::Image,
        "scrollbar" | "scrollarea" => ControlRole::ScrollArea,
        "toolbar" => ControlRole::Toolbar,
        "table" | "grid" | "treegrid" => ControlRole::Table,
        "row" => ControlRole::Row,
        "cell" | "gridcell" | "columnheader" | "rowheader" => ControlRole::Cell,
        "slider" => ControlRole::Slider,
        "progressbar" | "meter" => ControlRole::Progress,
        "unknown" => ControlRole::Unknown,
        _ => ControlRole::Custom(trimmed.to_owned()),
    }
}

/// Map browser [`AccessibilityState`] flags into [`ControlState`].
#[must_use]
pub const fn map_accessibility_state(state: AccessibilityState) -> ControlState {
    ControlState {
        enabled: Some(state.enabled && !state.disabled),
        selected: state.selected,
        checked: state.checked,
        expanded: state.expanded,
        focused: Some(state.focused),
    }
}

/// Derive supported control actions from a mapped [`ControlRole`] and focusability flag.
#[must_use]
pub fn supported_actions_for_role(role: &ControlRole, focusable: bool) -> Vec<ControlAction> {
    match role {
        ControlRole::Button | ControlRole::Link | ControlRole::MenuItem | ControlRole::Tab => vec![
            ControlAction::Click,
            ControlAction::Hover,
            ControlAction::Focus,
            ControlAction::PressKey,
            ControlAction::Activate,
        ],
        ControlRole::Checkbox | ControlRole::Radio | ControlRole::Switch => vec![
            ControlAction::Click,
            ControlAction::Hover,
            ControlAction::Focus,
            ControlAction::PressKey,
            ControlAction::Toggle,
            ControlAction::Activate,
        ],
        ControlRole::TextInput => vec![
            ControlAction::Click,
            ControlAction::Hover,
            ControlAction::Focus,
            ControlAction::TypeText,
            ControlAction::PressKey,
        ],
        ControlRole::Slider => vec![
            ControlAction::Click,
            ControlAction::Hover,
            ControlAction::Focus,
            ControlAction::PressKey,
        ],
        ControlRole::ScrollArea => {
            if focusable {
                vec![
                    ControlAction::Scroll,
                    ControlAction::Hover,
                    ControlAction::Focus,
                ]
            } else {
                vec![ControlAction::Scroll, ControlAction::Hover]
            }
        }
        ControlRole::ListItem if focusable => vec![
            ControlAction::Click,
            ControlAction::Hover,
            ControlAction::Focus,
            ControlAction::PressKey,
            ControlAction::Activate,
        ],
        _ if focusable => vec![
            ControlAction::Click,
            ControlAction::Hover,
            ControlAction::Focus,
            ControlAction::PressKey,
        ],
        _ => Vec::new(),
    }
}

/// Convert one [`AccessibilityNode`] into a [`ControlNode`].
#[must_use]
pub fn convert_accessibility_node(
    node: &AccessibilityNode,
    session_id: &SessionId,
    window_name: &str,
    view_revision: ViewRevision,
    parent_visible: bool,
) -> ControlNode {
    let role = map_aria_role(&node.role);
    let declared_role = node.declared_role.as_deref().map(map_aria_role);
    let accessible_name = if node.accessible_name.trim().is_empty() {
        None
    } else {
        Some(node.accessible_name.clone())
    };
    let parent = if parent_visible {
        node.parent_id.as_ref().map(|parent_id| {
            ControlHandle::new(
                session_id.clone(),
                window_name,
                view_revision,
                parent_id.clone(),
            )
        })
    } else {
        None
    };
    let accessibility_bounds =
        node.bounds
            .map_or(Fact::Unknown(Unavailable::BoundsNotReported), |rect| {
                Fact::Measured(Bounds {
                    x: rect.x,
                    y: rect.y,
                    width: rect.width,
                    height: rect.height,
                })
            });

    ControlNode {
        handle: ControlHandle::new(
            session_id.clone(),
            window_name,
            view_revision,
            node.node_id.clone(),
        ),
        parent,
        author_name: node.author_id.clone(),
        accessible_name,
        supported_actions: supported_actions_for_role(&role, node.focusable),
        role,
        declared_role,
        state: map_accessibility_state(node.state),
        accessibility_bounds,
        hit_bounds: Fact::Unknown(Unavailable::HitBoundsNotReported),
        redacted_value: node.redacted_value,
    }
}

/// Convert an [`AccessibilityTree`] into a [`ControlTree`] filtered by `scope`.
///
/// This function preserves Cascading Style Sheets (CSS) pixel coordinates, computes
/// filtered focus order and active descendant handles, and refreshes semantic mismatches.
#[must_use]
pub fn convert_accessibility_tree(
    tree: &AccessibilityTree,
    session_id: SessionId,
    window_name: impl Into<String>,
    view_revision: ViewRevision,
    scale_factor: f64,
    scope: &Scope,
) -> ControlTree {
    let window_name = window_name.into();
    let parent_map: HashMap<&str, Option<&str>> = tree
        .nodes
        .iter()
        .map(|node| (node.node_id.as_str(), node.parent_id.as_deref()))
        .collect();
    let root_filter = scope
        .root_handle
        .as_ref()
        .map(|handle| handle.control_id.as_str());

    let mut kept_ids: HashSet<&str> = HashSet::with_capacity(tree.nodes.len());
    let mut filtered_source: Vec<&AccessibilityNode> = Vec::with_capacity(tree.nodes.len());

    for node in &tree.nodes {
        if !scope.include_hidden && node.state.hidden {
            continue;
        }
        let Some(depth) = relative_depth(
            node.node_id.as_str(),
            root_filter,
            &parent_map,
            tree.nodes.len(),
        ) else {
            continue;
        };
        if let Some(max_depth) = scope.max_depth {
            if depth > max_depth {
                continue;
            }
        }
        kept_ids.insert(node.node_id.as_str());
        filtered_source.push(node);
    }

    let nodes: Vec<ControlNode> = filtered_source
        .into_iter()
        .map(|node| {
            let parent_visible = node
                .parent_id
                .as_deref()
                .is_some_and(|parent_id| kept_ids.contains(parent_id));
            convert_accessibility_node(
                node,
                &session_id,
                &window_name,
                view_revision,
                parent_visible,
            )
        })
        .collect();

    let focus_order: Vec<ControlHandle> = tree
        .focus_order
        .iter()
        .filter(|node_id| kept_ids.contains(node_id.as_str()))
        .map(|node_id| {
            ControlHandle::new(
                session_id.clone(),
                window_name.clone(),
                view_revision,
                node_id.clone(),
            )
        })
        .collect();

    let active_descendant = tree
        .active_descendant
        .as_ref()
        .filter(|node_id| kept_ids.contains(node_id.as_str()))
        .map(|node_id| {
            ControlHandle::new(
                session_id.clone(),
                window_name.clone(),
                view_revision,
                node_id.clone(),
            )
        });

    let mut control_tree = ControlTree {
        session_id,
        window_name,
        view_revision,
        coordinates: CoordinateSpace::CssPixels,
        scale_factor,
        nodes,
        focus_order,
        active_descendant,
        semantic_mismatches: Vec::new(),
    };
    control_tree.refresh_semantic_mismatches();
    control_tree
}

fn relative_depth(
    node_id: &str,
    root_filter: Option<&str>,
    parent_map: &HashMap<&str, Option<&str>>,
    max_steps: usize,
) -> Option<u32> {
    let mut current = node_id;
    let mut depth: u32 = 0;

    for _ in 0..=max_steps {
        if let Some(target_root) = root_filter {
            if current == target_root {
                return Some(depth);
            }
        }
        match parent_map.get(current).copied().flatten() {
            Some(parent_id) if parent_map.contains_key(parent_id) => {
                current = parent_id;
                depth = depth.saturating_add(1);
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
    None
}

/// Web [`InspectionBackend`] backed by a dedicated `foundation_browser` [`Page`] worker thread.
///
/// The worker thread owns the browser driver and page so the backend implements
/// `Send + Sync` without blocking asynchronous callers or changing desktop focus.
pub struct WebInspectionBackend {
    config: WebInspectionConfig,
    sender: Mutex<Option<mpsc::Sender<WebCommand>>>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl WebInspectionBackend {
    /// Launch a browser session and attach one [`Page`] for inspection.
    ///
    /// # Errors
    /// Returns [`DriverError::Transport`] when browser startup, page creation,
    /// or initial navigation fails.
    pub fn launch(
        config: WebInspectionConfig,
        launch_config: LaunchConfig,
        initial_url: Option<String>,
    ) -> Result<Self, DriverError> {
        let (cmd_tx, cmd_rx) = mpsc::channel::<WebCommand>();
        let (ready_tx, ready_rx) = mpsc::channel::<Result<(), DriverError>>();
        let worker_config = config.clone();

        let handle = thread::Builder::new()
            .name("web-inspection-backend".to_owned())
            .spawn(move || {
                run_browser_worker(
                    &worker_config,
                    launch_config,
                    initial_url,
                    &ready_tx,
                    &cmd_rx,
                );
            })
            .map_err(|error| DriverError::Transport(error.to_string()))?;

        match ready_rx.recv() {
            Ok(Ok(())) => Ok(Self {
                config,
                sender: Mutex::new(Some(cmd_tx)),
                worker: Mutex::new(Some(handle)),
            }),
            Ok(Err(error)) => {
                let _ = handle.join();
                Err(error)
            }
            Err(_) => {
                let _ = handle.join();
                Err(DriverError::Disconnected)
            }
        }
    }

    /// Borrow the immutable configuration for this web inspection backend.
    #[must_use]
    pub const fn config(&self) -> &WebInspectionConfig {
        &self.config
    }

    /// Navigate the underlying page to `url`.
    ///
    /// # Errors
    /// Returns [`DriverError::Disconnected`] after shutdown or a mapped browser error.
    pub async fn goto(&self, url: impl Into<String>) -> Result<(), DriverError> {
        let (reply_tx, reply_rx) = oneshot();
        self.send_command(WebCommand::Goto {
            url: url.into(),
            reply: reply_tx,
        })?;
        reply_rx.await.unwrap_or(Err(DriverError::Disconnected))
    }

    /// Evaluate a read-only JavaScript expression on the underlying page.
    ///
    /// # Errors
    /// Returns [`DriverError::Disconnected`] after shutdown or a mapped browser error.
    pub async fn eval(&self, expression: impl Into<String>) -> Result<Value, DriverError> {
        let (reply_tx, reply_rx) = oneshot();
        self.send_command(WebCommand::Eval {
            expression: expression.into(),
            reply: reply_tx,
        })?;
        reply_rx.await.unwrap_or(Err(DriverError::Disconnected))
    }

    /// Capture a Portable Network Graphics (PNG) screenshot of the underlying page.
    ///
    /// # Errors
    /// Returns [`DriverError::Disconnected`] after shutdown or a mapped browser error.
    pub async fn capture_screenshot(
        &self,
        mode: ScreenshotMode,
        limits: ScreenshotLimits,
    ) -> Result<ScreenshotCapture, DriverError> {
        let (reply_tx, reply_rx) = oneshot();
        self.send_command(WebCommand::CaptureScreenshot {
            mode,
            limits,
            reply: reply_tx,
        })?;
        reply_rx.await.unwrap_or(Err(DriverError::Disconnected))
    }

    fn send_command(&self, command: WebCommand) -> Result<(), DriverError> {
        let guard = self
            .sender
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let Some(sender) = guard.as_ref() else {
            return Err(DriverError::Disconnected);
        };
        sender.send(command).map_err(|_| DriverError::Disconnected)
    }

    fn shutdown_worker(&self) {
        let sender = {
            let mut guard = self
                .sender
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            guard.take()
        };
        if let Some(sender) = sender {
            let (reply_tx, _reply_rx) = oneshot();
            let _ = sender.send(WebCommand::Disconnect { reply: reply_tx });
        }
        let handle = {
            let mut guard = self
                .worker
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            guard.take()
        };
        if let Some(handle) = handle {
            let _ = handle.join();
        }
    }
}

impl Drop for WebInspectionBackend {
    fn drop(&mut self) {
        self.shutdown_worker();
    }
}

impl InspectionBackend for WebInspectionBackend {
    fn capabilities(&self) -> impl Future<Output = Result<Capabilities, DriverError>> + Send {
        let supports_foreground_activation = self.config.supports_foreground_activation;
        core::future::ready(Ok(Capabilities {
            protocol_version: PROTOCOL_VERSION,
            source: WindowSource::Web,
            supported_actions: vec![
                ControlAction::Click,
                ControlAction::Hover,
                ControlAction::Focus,
                ControlAction::TypeText,
                ControlAction::PressKey,
                ControlAction::Scroll,
                ControlAction::Toggle,
                ControlAction::Activate,
            ],
            supported_observations: vec![
                EvidenceFamily::TextAndOrder,
                EvidenceFamily::Typography,
                EvidenceFamily::Geometry,
                EvidenceFamily::Paint,
                EvidenceFamily::MotionAndEvents,
                EvidenceFamily::DesignTokens,
            ],
            supports_foreground_activation,
            supports_hit_bounds: false,
            supports_focus_order: true,
            platform_notes: vec![
                "Backed by foundation_browser Page over Chrome DevTools Protocol.".to_owned(),
            ],
        }))
    }

    async fn discover(&self, scope: Scope) -> Result<ControlTree, DriverError> {
        if scope.window_name != self.config.window_name {
            return Err(DriverError::TargetNotFound);
        }
        let (reply_tx, reply_rx) = oneshot();
        self.send_command(WebCommand::Discover {
            scope,
            reply: reply_tx,
        })?;
        reply_rx.await.unwrap_or(Err(DriverError::Disconnected))
    }

    async fn perform(
        &self,
        resolved_target: &ControlNode,
        action: &TargetedAction,
    ) -> Result<ActionReceipt, DriverError> {
        let (reply_tx, reply_rx) = oneshot();
        self.send_command(WebCommand::Perform {
            target: Box::new(resolved_target.clone()),
            action: Box::new(action.clone()),
            reply: reply_tx,
        })?;
        reply_rx.await.unwrap_or(Err(DriverError::Disconnected))
    }

    async fn observe(&self, request: ObservationRequest) -> Result<Snapshot, DriverError> {
        if request.window_name != self.config.window_name {
            return Err(DriverError::TargetNotFound);
        }
        let (reply_tx, reply_rx) = oneshot();
        self.send_command(WebCommand::Observe {
            request,
            reply: reply_tx,
        })?;
        reply_rx.await.unwrap_or(Err(DriverError::Disconnected))
    }

    async fn on_disconnect(&self) {
        let sender = {
            let mut guard = self
                .sender
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            guard.take()
        };
        if let Some(sender) = sender {
            let (reply_tx, reply_rx) = oneshot();
            if sender
                .send(WebCommand::Disconnect { reply: reply_tx })
                .is_ok()
            {
                let _ = reply_rx.await;
            }
        }
        let handle = {
            let mut guard = self
                .worker
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            guard.take()
        };
        if let Some(handle) = handle {
            let _ = handle.join();
        }
    }
}

enum WebCommand {
    Goto {
        url: String,
        reply: OneshotSender<Result<(), DriverError>>,
    },
    Eval {
        expression: String,
        reply: OneshotSender<Result<Value, DriverError>>,
    },
    CaptureScreenshot {
        mode: ScreenshotMode,
        limits: ScreenshotLimits,
        reply: OneshotSender<Result<ScreenshotCapture, DriverError>>,
    },
    Discover {
        scope: Scope,
        reply: OneshotSender<Result<ControlTree, DriverError>>,
    },
    Perform {
        target: Box<ControlNode>,
        action: Box<TargetedAction>,
        reply: OneshotSender<Result<ActionReceipt, DriverError>>,
    },
    Observe {
        request: ObservationRequest,
        reply: OneshotSender<Result<Snapshot, DriverError>>,
    },
    Disconnect {
        reply: OneshotSender<()>,
    },
}

fn run_browser_worker(
    config: &WebInspectionConfig,
    launch_config: LaunchConfig,
    initial_url: Option<String>,
    ready_tx: &mpsc::Sender<Result<(), DriverError>>,
    cmd_rx: &mpsc::Receiver<WebCommand>,
) {
    let browser_kind = launch_config.browser;
    let driver = match BrowserDriver::launch(launch_config) {
        Ok(driver) => driver,
        Err(error) => {
            let _ = ready_tx.send(Err(map_browser_error(error)));
            return;
        }
    };

    let page = match driver.new_page() {
        Ok(page) => page,
        Err(error) => {
            let _ = ready_tx.send(Err(map_browser_error(error)));
            return;
        }
    };

    if let Some(url) = initial_url {
        if let Err(error) = page.goto(&url) {
            let _ = ready_tx.send(Err(map_browser_error(error)));
            return;
        }
    }

    if ready_tx.send(Ok(())).is_err() {
        drop(page);
        close_driver(driver, browser_kind);
        return;
    }

    let mut revision = ViewRevision::new(1);

    while let Ok(command) = cmd_rx.recv() {
        match command {
            WebCommand::Goto { url, reply } => {
                let result = page.goto(&url).map_err(map_browser_error);
                if result.is_ok() {
                    revision = revision.next();
                }
                reply.send(result);
            }
            WebCommand::Eval { expression, reply } => {
                reply.send(page.eval(&expression).map_err(map_browser_error));
            }
            WebCommand::CaptureScreenshot {
                mode,
                limits,
                reply,
            } => {
                reply.send(
                    page.capture_screenshot_mode(&mode, &limits)
                        .map_err(map_browser_error),
                );
            }
            WebCommand::Discover { scope, reply } => {
                reply.send(handle_discover(&page, config, revision, &scope));
            }
            WebCommand::Perform {
                target,
                action,
                reply,
            } => {
                let result = handle_perform(&page, &target, &action, revision);
                if let Ok(receipt) = &result {
                    revision = receipt.view_revision;
                }
                reply.send(result);
            }
            WebCommand::Observe { request, reply } => {
                reply.send(handle_observe(&page, config, &request));
            }
            WebCommand::Disconnect { reply } => {
                drop(page);
                close_driver(driver, browser_kind);
                reply.send(());
                return;
            }
        }
    }

    drop(page);
    close_driver(driver, browser_kind);
}

fn close_driver(driver: BrowserDriver<'static>, browser: Browser) {
    if browser == Browser::Chromium {
        let _ = driver.close();
    } else {
        drop(driver);
    }
}

fn handle_discover(
    page: &Page<'_>,
    config: &WebInspectionConfig,
    revision: ViewRevision,
    scope: &Scope,
) -> Result<ControlTree, DriverError> {
    let max_nodes = config
        .accessibility_limits
        .max_nodes
        .min(config.driver_limits.max_control_nodes);
    let max_depth = match scope.max_depth {
        Some(depth) => config
            .accessibility_limits
            .max_depth
            .min(usize::try_from(depth).unwrap_or(usize::MAX)),
        None => config.accessibility_limits.max_depth,
    };
    let limits = AccessibilityLimits::new()
        .with_max_nodes(max_nodes)
        .with_max_depth(max_depth);

    let ax_tree = page
        .observe_accessibility(&limits)
        .map_err(map_browser_error)?;
    let scale_factor = page
        .eval("Number(window.devicePixelRatio) || 1")
        .map_err(map_browser_error)?
        .as_f64()
        .filter(|value| value.is_finite() && *value > 0.0)
        .unwrap_or(1.0);

    Ok(convert_accessibility_tree(
        &ax_tree,
        config.session_id.clone(),
        config.window_name.clone(),
        revision,
        scale_factor,
        scope,
    ))
}

fn handle_perform(
    page: &Page<'_>,
    target: &ControlNode,
    action: &TargetedAction,
    current_revision: ViewRevision,
) -> Result<ActionReceipt, DriverError> {
    let selector = selector_for_target(target)?;
    let locator = page.locator(&selector);

    let delivered_event_count = match &action.action {
        ActionInput::Click | ActionInput::Toggle | ActionInput::Activate => {
            locator.scroll_into_view().map_err(map_browser_error)?;
            locator.click().map_err(map_browser_error)?;
            1
        }
        ActionInput::Hover => {
            locator.scroll_into_view().map_err(map_browser_error)?;
            locator.hover().map_err(map_browser_error)?;
            1
        }
        ActionInput::Focus => {
            focus_selector(page, &selector)?;
            1
        }
        ActionInput::TypeText { text } => {
            locator.scroll_into_view().map_err(map_browser_error)?;
            locator.fill(text).map_err(map_browser_error)?;
            u32::try_from(text.chars().count()).unwrap_or(u32::MAX)
        }
        ActionInput::PressKey { key, modifiers } => {
            if !modifiers.is_empty() {
                return Err(DriverError::UnsupportedCapability);
            }
            locator.press(key).map_err(map_browser_error)?;
            1
        }
        ActionInput::Scroll { delta_x, delta_y } => {
            scroll_selector(page, &selector, *delta_x, *delta_y)?;
            1
        }
        ActionInput::DoubleClick | ActionInput::SecondaryClick | ActionInput::Drag { .. } => {
            return Err(DriverError::UnsupportedCapability);
        }
    };

    let next_revision = current_revision.next();
    Ok(ActionReceipt {
        requested_action: action.action.kind(),
        resolved_target: target.handle.clone(),
        delivered_event_count,
        observed_change: Some(format!(
            "dispatched {:?} to {selector}",
            action.action.kind()
        )),
        view_revision: next_revision,
        foreground_preserved: true,
    })
}

fn selector_for_target(target: &ControlNode) -> Result<String, DriverError> {
    let Some(author_name) = target.author_name.as_deref() else {
        return Err(DriverError::TargetNotFound);
    };
    let quoted = serde_json::to_string(author_name)
        .map_err(|error| DriverError::Transport(error.to_string()))?;
    Ok(format!("[id={quoted}]"))
}

fn focus_selector(page: &Page<'_>, selector: &str) -> Result<(), DriverError> {
    let sel = json!(selector);
    let found = page
        .eval(&format!(
            "(() => {{ const el = document.querySelector({sel}); if (!el) return false; el.focus(); return true; }})()"
        ))
        .map_err(map_browser_error)?;
    if found.as_bool() == Some(true) {
        Ok(())
    } else {
        Err(DriverError::TargetNotFound)
    }
}

fn scroll_selector(
    page: &Page<'_>,
    selector: &str,
    delta_x: f64,
    delta_y: f64,
) -> Result<(), DriverError> {
    if !delta_x.is_finite() || !delta_y.is_finite() {
        return Err(DriverError::Transport(
            "scroll deltas must be finite numbers".to_owned(),
        ));
    }
    let sel = json!(selector);
    let found = page
        .eval(&format!(
            "(() => {{ const el = document.querySelector({sel}); if (!el) return false; el.scrollBy({delta_x}, {delta_y}); return true; }})()"
        ))
        .map_err(map_browser_error)?;
    if found.as_bool() == Some(true) {
        Ok(())
    } else {
        Err(DriverError::TargetNotFound)
    }
}

/// Attach a parsed `DESIGN.md` [`DesignSystemRecord`] to a [`Snapshot`].
///
/// Creates an empty [`DesignSystemObservation`] when the snapshot has none.
pub fn attach_design_record(snapshot: &mut Snapshot, record: DesignSystemRecord) {
    let observation = snapshot
        .design_system
        .get_or_insert_with(|| Box::new(DesignSystemObservation::default()));
    observation.record = Some(record);
}

/// Attach captured live browser script errors to a [`Snapshot`].
///
/// Creates an empty [`MotionObservation`] when the snapshot has none.
pub fn attach_script_errors(snapshot: &mut Snapshot, errors: &[BrowserScriptError]) {
    let observation = snapshot
        .motion
        .get_or_insert_with(|| Box::new(MotionObservation::default()));
    let events = errors
        .iter()
        .map(|error| {
            let source = error
                .source_url
                .as_ref()
                .map(|url| match (error.line, error.column) {
                    (Some(line), Some(column)) => format!("at {url}:{line}:{column}"),
                    (Some(line), None) => format!("at {url}:{line}"),
                    _ => format!("at {url}"),
                });
            PageScriptErrorEvent {
                message: error.message.clone(),
                source,
            }
        })
        .collect();
    observation.script_errors = Some(events);
}

/// Convert a captured [`SnapshotDom`] into a shared [`Snapshot`] for rule evaluation.
///
/// This function extracts visible headings, body copy, typography, geometry, paint,
/// motion, and design-token observations. When `dom.truncated` is true, it records
/// the truncation reason in `notes` and in each observation section so rules return
/// `Unknown` instead of a false pass.
#[must_use]
pub fn snapshot_from_dom(dom: &SnapshotDom, target: &str) -> Snapshot {
    let by_id: HashMap<u32, &SnapshotElement> = dom
        .elements
        .iter()
        .map(|element| (element.id, element))
        .collect();

    let truncation_reason = dom.truncated.then(|| {
        dom.truncation_reason.clone().unwrap_or_else(|| {
            "SnapshotDom capture stopped early due to configured limits.".to_owned()
        })
    });

    let mut notes = Vec::new();
    if let Some(reason) = &truncation_reason {
        notes.push(format!("SnapshotDom truncated: {reason}"));
    }

    let document = (!dom.hostname.is_empty()).then(|| dom.hostname.clone());
    let headings = if dom.truncated {
        None
    } else {
        Some(extract_headings(dom, &by_id))
    };
    let body_copy = Some(extract_body_copy(dom, &by_id, truncation_reason.clone()));
    let typography = Some(Box::new(extract_typography(
        dom,
        &by_id,
        truncation_reason.clone(),
    )));
    let geometry = Some(Box::new(extract_geometry(
        dom,
        &by_id,
        truncation_reason.clone(),
    )));
    let paint = Some(Box::new(extract_paint(
        dom,
        &by_id,
        truncation_reason.clone(),
    )));
    let motion = Some(Box::new(extract_motion(
        dom,
        &by_id,
        truncation_reason.clone(),
    )));
    let design_system = Some(Box::new(extract_design_system(
        dom,
        &by_id,
        truncation_reason,
    )));

    Snapshot {
        version: SNAPSHOT_VERSION,
        surface: "browser".to_owned(),
        target: target.to_owned(),
        document,
        headings,
        body_copy,
        typography,
        geometry,
        paint,
        motion,
        design_system,
        notes,
        ..Snapshot::default()
    }
}

fn extract_headings(dom: &SnapshotDom, by_id: &HashMap<u32, &SnapshotElement>) -> Vec<Heading> {
    let mut headings = Vec::new();
    for element in &dom.elements {
        let Some(level) = heading_level(&element.tag) else {
            continue;
        };
        if !is_element_visible(element, by_id) || is_in_mockup(element, by_id) {
            continue;
        }
        let text = collect_visible_text(element, by_id);
        let identity = attr_value(element, "id")
            .filter(|value| !value.trim().is_empty())
            .map_or_else(
                || format!("{}-{}", element.tag.to_ascii_lowercase(), element.id),
                ToOwned::to_owned,
            );
        headings.push(Heading {
            identity,
            level,
            text,
            footer: nearest_footer_id(element, by_id),
            source_offset: None,
            line: None,
        });
    }
    headings
}

fn extract_body_copy(
    dom: &SnapshotDom,
    by_id: &HashMap<u32, &SnapshotElement>,
    truncated_reason: Option<String>,
) -> BodyCopy {
    let text = if let Some(inner_text) = &dom.body_inner_text {
        inner_text.clone()
    } else if let Some(body_id) = dom.body_id {
        by_id
            .get(&body_id)
            .map_or_default(|body| collect_visible_text(body, by_id))
    } else {
        let mut parts = Vec::new();
        for element in &dom.elements {
            if element.parent_id.is_none()
                && !is_non_text_tag(&element.tag)
                && is_element_visible(element, by_id)
            {
                let segment = collect_visible_text(element, by_id);
                if !segment.is_empty() {
                    parts.push(segment);
                }
            }
        }
        parts.join(" ")
    };

    let mut separator_count: u32 = 0;
    for element in &dom.elements {
        if !element.tag.eq_ignore_ascii_case("li")
            || !is_element_visible(element, by_id)
            || is_in_mockup(element, by_id)
        {
            continue;
        }
        let item_text = collect_visible_text(element, by_id);
        if has_list_separator(&item_text) {
            separator_count = separator_count.saturating_add(1);
        }
    }

    BodyCopy {
        text,
        separator_count,
        separator_limits: Vec::new(),
        truncated_reason,
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "single-pass typography extraction populates all SnapshotDom-derived typography fields"
)]
fn extract_typography(
    dom: &SnapshotDom,
    by_id: &HashMap<u32, &SnapshotElement>,
    truncated_reason: Option<String>,
) -> TypographyObservation {
    let mut font_counts: HashMap<String, (String, u32, u32)> = HashMap::new();
    let mut total_text_elements: u32 = 0;
    let mut total_boxed_chars: u32 = 0;
    let mut role_sizes = Vec::new();
    let mut display_headlines = Vec::new();
    let mut micro_text = Vec::new();
    let mut tracking = Vec::new();
    let mut leading = Vec::new();
    let mut casing = Vec::new();
    let mut justified = Vec::new();

    for element in &dom.elements {
        if is_non_text_tag(&element.tag)
            || !is_element_visible(element, by_id)
            || is_in_mockup(element, by_id)
        {
            continue;
        }

        let tag = element.tag.to_ascii_lowercase();
        let own_text = collapse_whitespace(&element.own_text);
        let own_utf16 = utf16_len(&own_text);
        let total_text = collect_visible_text(element, by_id);
        let total_utf16 = utf16_len(&total_text);
        let selector = element_selector(element);

        let font_family = style_value(element, "fontFamily", "font-family");
        let font_size_px = style_value(element, "fontSize", "font-size").and_then(parse_px);
        let font_weight = style_value(element, "fontWeight", "font-weight").and_then(parse_weight);
        let font_style = style_value(element, "fontStyle", "font-style").unwrap_or("normal");
        let line_height_raw = style_value(element, "lineHeight", "line-height");
        let letter_spacing_raw = style_value(element, "letterSpacing", "letter-spacing");
        let text_transform = style_value(element, "textTransform", "text-transform");
        let text_align = style_value(element, "textAlign", "text-align");

        if total_utf16 > 0 {
            if let Some(size_px) = font_size_px {
                if let Some(role) = hierarchy_role(&tag) {
                    role_sizes.push(RoleSizeSample {
                        role: role.to_owned(),
                        font_size_px: size_px,
                        font_weight,
                    });
                }

                if matches!(tag.as_str(), "h1" | "h2") {
                    let (primary_family, stack_has_generic_serif) =
                        font_family.map_or((None, false), resolve_serif);
                    let below_fold = element
                        .rect
                        .map(|rect| dom.inner_height > 0.0 && rect.y >= dom.inner_height);
                    let viewport_height_ratio = element
                        .rect
                        .filter(|_| dom.inner_height > 0.0)
                        .map(|rect| rect.height / dom.inner_height);
                    let viewport_area_ratio = element
                        .rect
                        .filter(|_| dom.inner_width > 0.0 && dom.inner_height > 0.0)
                        .map(|rect| {
                            (rect.width * rect.height) / (dom.inner_width * dom.inner_height)
                        });
                    display_headlines.push(DisplayHeadlineRecord {
                        tag_name: tag.clone(),
                        selector: Some(selector.clone()),
                        font_style: font_style.to_owned(),
                        font_family: font_family.map(ToOwned::to_owned),
                        primary_family,
                        stack_has_generic_serif,
                        font_size_px: size_px,
                        text: total_text.clone(),
                        text_utf16_len: Some(total_utf16),
                        below_fold,
                        viewport_height_ratio,
                        viewport_area_ratio,
                        line: None,
                    });
                }
            }
        }

        if own_utf16 == 0 {
            continue;
        }

        total_text_elements = total_text_elements.saturating_add(1);
        total_boxed_chars = total_boxed_chars.saturating_add(own_utf16);

        if let Some(family) = font_family {
            if let Some(primary) = primary_font_from_stack(family) {
                let entry = font_counts
                    .entry(primary)
                    .or_insert_with(|| (family.to_owned(), 0, 0));
                entry.1 = entry.1.saturating_add(1);
                entry.2 = entry.2.saturating_add(own_utf16);
            }
        }

        let in_footer = nearest_footer_id(element, by_id).is_some();
        let smallprint_tier = if tag == "small" || in_footer {
            FinePrintTier::Advisory
        } else {
            FinePrintTier::None
        };
        let is_svg_text = element.namespace == "http://www.w3.org/2000/svg"
            || matches!(tag.as_str(), "text" | "tspan" | "textpath");

        micro_text.push(MicroTextSample {
            tag_name: tag.clone(),
            selector: Some(selector.clone()),
            text: Some(own_text.clone()),
            own_text_utf16_len: own_utf16,
            total_text_utf16_len: total_utf16,
            drawn_font_size_px: font_size_px,
            is_svg_text,
            role_kind: classify_ui_text_role(&tag, own_utf16, in_footer),
            smallprint_tier,
            is_micro_or_mock: false,
            is_exempt_context: false,
            line: None,
        });

        if let Some(transform) = text_transform {
            casing.push(CasingSample {
                selector: Some(selector.clone()),
                is_heading: heading_level(&tag).is_some(),
                text_transform: transform.to_owned(),
                own_text_utf16_len: own_utf16,
                line: None,
            });
        }

        if let Some(size_px) = font_size_px {
            if let Some(spacing_raw) = letter_spacing_raw {
                let (letter_spacing_px, unresolved) = parse_letter_spacing(spacing_raw);
                tracking.push(TrackingSample {
                    selector: Some(selector.clone()),
                    text: Some(own_text.clone()),
                    font_size_px: size_px,
                    letter_spacing_px,
                    letter_spacing_unresolved: unresolved,
                    has_direct_text_gt_10: own_utf16 > 10,
                    total_text_utf16_len: total_utf16,
                    is_mostly_cjk: is_cjk_text(&own_text),
                    is_caps_or_control_label: is_control_tag(&tag)
                        || text_transform
                            .is_some_and(|value| value.eq_ignore_ascii_case("uppercase")),
                    line: None,
                });
            }

            if let Some(lh_raw) = line_height_raw {
                let line_pitch_px = parse_line_height(lh_raw, size_px);
                let wraps_multiline = element
                    .rect
                    .zip(line_pitch_px)
                    .map(|(rect, pitch)| pitch > 0.0 && rect.height > pitch * 1.5);
                leading.push(LeadingSample {
                    selector: Some(selector.clone()),
                    is_heading: heading_level(&tag).is_some(),
                    has_direct_text: own_utf16 > 10,
                    font_size_px: size_px,
                    line_pitch_px,
                    total_text_utf16_len: total_utf16,
                    wraps_multiline,
                    exemption: LeadingExemption::None,
                    is_fine_print: smallprint_tier != FinePrintTier::None,
                    line: None,
                });
            }

            if let Some(align) = text_align {
                let effective_hyphens = style_value(element, "hyphens", "hyphens")
                    .or_else(|| style_value(element, "webkitHyphens", "-webkit-hyphens"))
                    .unwrap_or("manual");
                let measure_px = element
                    .rect
                    .map(|rect| rect.width)
                    .filter(|width| width.is_finite() && *width > 0.0);
                let renders_two_lines = element.rect.map(|rect| rect.height >= size_px * 2.0);
                justified.push(JustificationSample {
                    selector: Some(selector),
                    text: Some(own_text.clone()),
                    has_direct_text: own_utf16 > 10,
                    text_align: align.to_owned(),
                    effective_hyphens: effective_hyphens.to_owned(),
                    measure_px,
                    font_size_px: size_px,
                    renders_two_lines,
                    own_text_utf16_len: Some(own_utf16),
                    word_space_free_script: is_word_space_free_script(&own_text),
                    line: None,
                });
            }
        }
    }

    let mut faces: Vec<FontStackObservation> = font_counts
        .into_values()
        .map(|(font_family, element_count, char_count)| {
            let boxed_char_share = (total_boxed_chars > 0)
                .then(|| f64::from(char_count) / f64::from(total_boxed_chars));
            FontStackObservation {
                font_family,
                element_count,
                boxed_char_share,
                ..FontStackObservation::default()
            }
        })
        .collect();
    faces.sort_by(|left, right| {
        right
            .element_count
            .cmp(&left.element_count)
            .then_with(|| left.font_family.cmp(&right.font_family))
    });

    let font_stacks = FontStackSummary {
        faces,
        total_text_elements,
        page_is_mostly_cjk: dom
            .body_inner_text
            .as_deref()
            .filter(|text| !text.trim().is_empty())
            .map(is_cjk_text),
        ..FontStackSummary::default()
    };

    TypographyObservation {
        hostname: (!dom.hostname.is_empty()).then(|| dom.hostname.clone()),
        font_stacks: Some(font_stacks),
        role_sizes: Some(role_sizes),
        display_headlines: Some(display_headlines),
        micro_text: Some(micro_text),
        tracking: Some(tracking),
        leading: Some(leading),
        casing: Some(casing),
        justified: Some(justified),
        truncated_reason,
        ..TypographyObservation::default()
    }
}

fn extract_geometry(
    dom: &SnapshotDom,
    by_id: &HashMap<u32, &SnapshotElement>,
    truncated_reason: Option<String>,
) -> GeometryObservation {
    let viewport_width_px =
        (dom.inner_width.is_finite() && dom.inner_width > 0.0).then_some(dom.inner_width);
    let viewport_height_px =
        (dom.inner_height.is_finite() && dom.inner_height > 0.0).then_some(dom.inner_height);
    let scroll_y_px = dom.scroll_y.is_finite().then_some(dom.scroll_y);

    let mut prose_edges = Vec::new();
    let mut spacing_values = Vec::new();

    for element in &dom.elements {
        if is_non_text_tag(&element.tag)
            || !is_element_visible(element, by_id)
            || is_in_mockup(element, by_id)
        {
            continue;
        }

        let tag = element.tag.to_ascii_lowercase();
        if matches!(
            tag.as_str(),
            "p" | "li" | "dd" | "blockquote" | "figcaption"
        ) {
            if let Some(rect) = element.rect {
                if rect.width.is_finite()
                    && rect.width > 0.0
                    && rect.height.is_finite()
                    && rect.height > 0.0
                {
                    let text = collect_visible_text(element, by_id);
                    let text_len = utf16_len(&text);
                    if text_len > 0 {
                        let span = element.direct_text_rect.unwrap_or(rect);
                        let truncates_own_line =
                            style_value(element, "textOverflow", "text-overflow")
                                .is_some_and(|value| value.eq_ignore_ascii_case("ellipsis"))
                                || style_value(element, "webkitLineClamp", "-webkit-line-clamp")
                                    .is_some_and(|value| value != "none" && value != "0");
                        prose_edges.push(ProseEdgeSpan {
                            tag_name: tag,
                            selector: Some(element_selector(element)),
                            text,
                            text_utf16_len: Some(text_len),
                            box_width_px: rect.width,
                            span_left_px: span.x,
                            span_right_px: span.x + span.width,
                            own_clip_bounds_px: None,
                            truncates_own_line,
                            exempted: false,
                        });
                    }
                }
            }
        }

        for (camel, kebab) in [
            ("paddingTop", "padding-top"),
            ("paddingRight", "padding-right"),
            ("paddingBottom", "padding-bottom"),
            ("paddingLeft", "padding-left"),
            ("marginTop", "margin-top"),
            ("marginRight", "margin-right"),
            ("marginBottom", "margin-bottom"),
            ("marginLeft", "margin-left"),
        ] {
            if let Some(px) = style_value(element, camel, kebab).and_then(parse_px) {
                if px > 0.0 {
                    spacing_values.push(px);
                }
            }
        }
    }

    let nested_cards = extract_nested_cards(dom, by_id);
    let page_overflow = detect_page_overflow(dom, by_id);
    let spacing_samples = (!spacing_values.is_empty()).then(|| SpacingSampleSet {
        target_path: dom.hostname.clone(),
        samples_px: spacing_values,
        snippet: None,
    });

    GeometryObservation {
        viewport_width_px,
        viewport_height_px,
        scroll_y_px,
        nested_cards: Some(nested_cards),
        prose_edges: Some(prose_edges),
        page_overflow,
        spacing_samples,
        truncated_reason,
        ..GeometryObservation::default()
    }
}

fn extract_nested_cards(
    dom: &SnapshotDom,
    by_id: &HashMap<u32, &SnapshotElement>,
) -> Vec<NestedCardCandidate> {
    let mut entries: Vec<(u32, NestedCardCandidate)> = Vec::new();

    for element in &dom.elements {
        if let Some(candidate) = build_nested_card_candidate(element, dom, by_id) {
            entries.push((element.id, candidate));
        }
    }

    // Mark outer nested cards that wrap another candidate so only innermost cards flag.
    let candidate_ids: Vec<u32> = entries.iter().map(|(id, _)| *id).collect();
    for (id, candidate) in &mut entries {
        let wraps_inner = candidate_ids
            .iter()
            .any(|&other_id| other_id != *id && is_ancestor_id(*id, other_id, by_id));
        if wraps_inner {
            candidate.holds_flagged_inner_card = true;
        }
    }

    entries
        .into_iter()
        .map(|(_, candidate)| candidate)
        .collect()
}

fn build_nested_card_candidate(
    element: &SnapshotElement,
    dom: &SnapshotDom,
    by_id: &HashMap<u32, &SnapshotElement>,
) -> Option<NestedCardCandidate> {
    if is_non_text_tag(&element.tag)
        || !is_element_visible(element, by_id)
        || is_in_mockup(element, by_id)
    {
        return None;
    }
    let tag = element.tag.to_ascii_lowercase();
    if matches!(tag.as_str(), "html" | "body" | "main") {
        return None;
    }

    let ancestor = nearest_card_like_ancestor(element, by_id)?;
    let (border_widths_px, border_colors) = read_border_sides(element);
    let corner_radii_px =
        style_value(element, "borderRadius", "border-radius").and_then(parse_corner_radii);
    let has_rounded_style =
        corner_radii_px.is_some_and(|radii| radii.iter().any(|&radius| radius > 0.0));
    let shadow_count =
        style_value(element, "boxShadow", "box-shadow").map_or(0, count_box_shadow_layers);
    let has_four_sided_border = border_widths_px.iter().all(|&width| width >= 0.5);
    let own_bg = style_value(element, "backgroundColor", "background-color")
        .and_then(parse_css_color)
        .filter(|color| color.alpha_or_one() > 0.0);
    let has_background_image = style_value(element, "backgroundImage", "background-image")
        .is_some_and(|raw| !is_none_keyword(raw));

    let has_visible_border = border_widths_px.iter().any(|&width| width >= 0.5);
    if shadow_count == 0 && (!has_rounded_style || !has_visible_border) {
        return None;
    }

    let parent_bg = element
        .parent_id
        .and_then(|parent_id| by_id.get(&parent_id).copied())
        .map_or_else(
            || RgbaColor::rgb(255.0, 255.0, 255.0),
            |parent| resolve_effective_background(parent, by_id),
        );
    let fill_channel_delta = own_bg.map(|bg| {
        let composited = composite_color_over(bg, parent_bg);
        max_rgb_delta(composited, parent_bg)
    });
    let border_channel_delta = border_colors
        .iter()
        .zip(border_widths_px.iter())
        .filter(|(_, &width)| width >= 0.5)
        .filter_map(|(color, _)| *color)
        .map(|color| max_rgb_delta(composite_color_over(color, parent_bg), parent_bg))
        .reduce(f64::max);

    let position = style_value(element, "position", "position").unwrap_or("static");
    let display = style_value(element, "display", "display").unwrap_or("block");
    let text_utf16_len = utf16_len(&collect_visible_text(element, by_id));
    let bounds_px = element.rect.map(|rect| BoxRect {
        x: rect.x,
        y: rect.y,
        width: rect.width,
        height: rect.height,
    });

    Some(NestedCardCandidate {
        tag_name: tag,
        selector: Some(element_selector(element)),
        outer_panel_id: Some(element_selector(ancestor)),
        bounds_px,
        corner_radii_px,
        border_widths_px,
        shadow_count,
        text_utf16_len,
        has_four_sided_border,
        has_rounded_style,
        has_background_fill: own_bg.is_some(),
        has_background_image,
        surface_rgba: Some(rgba_to_u8(parent_bg)),
        text_sanity_ok: true,
        fill_channel_delta,
        border_channel_delta,
        has_card_like_ancestor: true,
        ancestor_is_page_frame: is_page_frame_ancestor(ancestor, dom),
        ancestor_is_dialog_card: is_dialog_or_popover(ancestor),
        is_positioned: position.eq_ignore_ascii_case("absolute")
            || position.eq_ignore_ascii_case("fixed"),
        is_popover_or_overlay: is_dialog_or_popover(element),
        is_excluded_box_kind: display.eq_ignore_ascii_case("inline")
            || display.eq_ignore_ascii_case("contents"),
        painted_at_capture: true,
        ..NestedCardCandidate::default()
    })
}

fn nearest_card_like_ancestor<'a>(
    element: &SnapshotElement,
    by_id: &HashMap<u32, &'a SnapshotElement>,
) -> Option<&'a SnapshotElement> {
    let mut current = element
        .parent_id
        .and_then(|parent_id| by_id.get(&parent_id).copied());
    let mut steps = 0usize;
    let max_steps = by_id.len().saturating_add(1);

    while let Some(node) = current {
        if steps > max_steps {
            return None;
        }
        steps += 1;
        let tag = node.tag.to_ascii_lowercase();
        if matches!(tag.as_str(), "html" | "body") {
            return None;
        }
        if is_card_like_container(node) {
            return Some(node);
        }
        current = node
            .parent_id
            .and_then(|parent_id| by_id.get(&parent_id).copied());
    }
    None
}

fn is_card_like_container(element: &SnapshotElement) -> bool {
    let Some(rect) = element.rect else {
        return false;
    };
    if !rect.width.is_finite()
        || !rect.height.is_finite()
        || rect.width < 50.0
        || rect.height < 30.0
    {
        return false;
    }
    let (border_widths_px, _) = read_border_sides(element);
    let edge_count = border_widths_px.iter().filter(|&&w| w >= 0.5).count();
    let shadow_count =
        style_value(element, "boxShadow", "box-shadow").map_or(0, count_box_shadow_layers);
    let is_rounded = style_value(element, "borderRadius", "border-radius")
        .and_then(parse_corner_radii)
        .is_some_and(|radii| radii.iter().any(|&radius| radius > 0.0));
    let has_bg = style_value(element, "backgroundColor", "background-color")
        .and_then(parse_css_color)
        .is_some_and(|color| color.alpha_or_one() > 0.0)
        || style_value(element, "backgroundImage", "background-image")
            .is_some_and(|raw| !is_none_keyword(raw));

    shadow_count > 0 || edge_count >= 3 || (is_rounded && has_bg)
}

fn is_dialog_or_popover(element: &SnapshotElement) -> bool {
    element.tag.eq_ignore_ascii_case("dialog")
        || attr_value(element, "popover").is_some()
        || attr_value(element, "role").is_some_and(|role| {
            matches!(
                role.to_ascii_lowercase().as_str(),
                "dialog" | "alertdialog" | "menu" | "listbox" | "tooltip"
            )
        })
}

fn is_page_frame_ancestor(ancestor: &SnapshotElement, dom: &SnapshotDom) -> bool {
    if ancestor.tag.eq_ignore_ascii_case("main")
        || ancestor.tag.eq_ignore_ascii_case("body")
        || ancestor.tag.eq_ignore_ascii_case("html")
    {
        return true;
    }
    let Some(rect) = ancestor.rect else {
        return false;
    };
    dom.inner_width > 0.0
        && dom.inner_height > 0.0
        && rect.width >= dom.inner_width * 0.95
        && rect.height >= dom.inner_height * 0.95
}

fn read_border_sides(element: &SnapshotElement) -> ([f64; 4], [Option<RgbaColor>; 4]) {
    let sides = [
        (
            "borderTopWidth",
            "border-top-width",
            "borderTopStyle",
            "border-top-style",
            "borderTopColor",
            "border-top-color",
        ),
        (
            "borderRightWidth",
            "border-right-width",
            "borderRightStyle",
            "border-right-style",
            "borderRightColor",
            "border-right-color",
        ),
        (
            "borderBottomWidth",
            "border-bottom-width",
            "borderBottomStyle",
            "border-bottom-style",
            "borderBottomColor",
            "border-bottom-color",
        ),
        (
            "borderLeftWidth",
            "border-left-width",
            "borderLeftStyle",
            "border-left-style",
            "borderLeftColor",
            "border-left-color",
        ),
    ];
    let mut widths_px = [0.0; 4];
    let mut colors = [None; 4];

    for (idx, (w_camel, w_kebab, s_camel, s_kebab, c_camel, c_kebab)) in sides.iter().enumerate() {
        let style = style_value(element, s_camel, s_kebab).unwrap_or("solid");
        if style.eq_ignore_ascii_case("none") || style.eq_ignore_ascii_case("hidden") {
            continue;
        }
        let width = style_value(element, w_camel, w_kebab)
            .and_then(parse_px)
            .unwrap_or(0.0);
        if width > 0.0 {
            widths_px[idx] = width;
            colors[idx] = style_value(element, c_camel, c_kebab).and_then(parse_css_color);
        }
    }
    (widths_px, colors)
}

fn parse_corner_radii(raw: &str) -> Option<[f64; 4]> {
    let horizontal = raw.split('/').next()?.trim();
    let values: Vec<f64> = horizontal.split_whitespace().filter_map(parse_px).collect();
    match values.as_slice() {
        [all] => Some([*all; 4]),
        [tb, lr] => Some([*tb, *lr, *tb, *lr]),
        [top, lr, bottom] => Some([*top, *lr, *bottom, *lr]),
        [tl, tr, br, bl, ..] => Some([*tl, *tr, *br, *bl]),
        [] => None,
    }
}

fn count_box_shadow_layers(raw: &str) -> u32 {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") {
        return 0;
    }
    let mut count: u32 = 0;
    let mut depth: u32 = 0;
    let mut start = 0usize;
    for (idx, ch) in trimmed.char_indices() {
        match ch {
            '(' => depth = depth.saturating_add(1),
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                if !is_none_keyword(&trimmed[start..idx]) {
                    count = count.saturating_add(1);
                }
                start = idx + 1;
            }
            _ => {}
        }
    }
    if !is_none_keyword(&trimmed[start..]) {
        count = count.saturating_add(1);
    }
    count
}

fn rgba_to_u8(color: RgbaColor) -> [u8; 4] {
    let to_byte = |value: f64| -> u8 {
        if !value.is_finite() {
            return 0;
        }
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "clamped to 0.0..=255.0 before integer conversion"
        )]
        {
            value.round().clamp(0.0, 255.0) as u8
        }
    };
    [
        to_byte(color.r),
        to_byte(color.g),
        to_byte(color.b),
        to_byte(color.alpha_or_one() * 255.0),
    ]
}

fn max_rgb_delta(first: RgbaColor, second: RgbaColor) -> f64 {
    (first.r - second.r)
        .abs()
        .max((first.g - second.g).abs())
        .max((first.b - second.b).abs())
}

fn is_ancestor_id(
    ancestor_id: u32,
    descendant_id: u32,
    by_id: &HashMap<u32, &SnapshotElement>,
) -> bool {
    let mut current = by_id
        .get(&descendant_id)
        .and_then(|element| element.parent_id);
    let mut steps = 0usize;
    let max_steps = by_id.len().saturating_add(1);
    while let Some(parent_id) = current {
        if steps > max_steps {
            return false;
        }
        steps += 1;
        if parent_id == ancestor_id {
            return true;
        }
        current = by_id.get(&parent_id).and_then(|element| element.parent_id);
    }
    false
}

fn detect_page_overflow(
    dom: &SnapshotDom,
    by_id: &HashMap<u32, &SnapshotElement>,
) -> Option<PageViewportOverflow> {
    if !dom.inner_width.is_finite() || dom.inner_width <= 0.0 {
        return None;
    }
    let root = dom
        .document_element_id
        .and_then(|id| by_id.get(&id).copied())
        .or_else(|| dom.body_id.and_then(|id| by_id.get(&id).copied()))?;
    let scroll_width = root.metrics.scroll_width;
    if !scroll_width.is_finite() || scroll_width <= dom.inner_width + 1.0 {
        return None;
    }
    let overflow_x = style_value(root, "overflowX", "overflow-x")
        .or_else(|| style_value(root, "overflow", "overflow"))
        .unwrap_or("visible");
    let is_cut_off = matches!(overflow_x.to_ascii_lowercase().as_str(), "hidden" | "clip");
    Some(PageViewportOverflow {
        element_name: element_selector(root),
        overflow_px: scroll_width - dom.inner_width,
        is_cut_off,
    })
}

fn extract_paint(
    dom: &SnapshotDom,
    by_id: &HashMap<u32, &SnapshotElement>,
    truncated_reason: Option<String>,
) -> PaintObservation {
    let mut text_samples = Vec::new();
    let mut gradient_texts = Vec::new();
    let mut border_boxes = Vec::new();
    let mut hard_offset_shadows = Vec::new();
    let mut clip_paths = Vec::new();
    let mut repeating_gradients = Vec::new();

    for element in &dom.elements {
        if is_non_text_tag(&element.tag)
            || !is_element_visible(element, by_id)
            || is_in_mockup(element, by_id)
        {
            continue;
        }
        let selector = element_selector(element);
        let target_id = element_target_identity(element);
        let opacity = effective_opacity(element, by_id);

        if let Some(sample) =
            build_text_contrast_sample(element, by_id, &selector, &target_id, opacity)
        {
            text_samples.push(sample);
        }
        if let Some(decl) = build_gradient_text_decl(element, &selector, &target_id) {
            gradient_texts.push(decl);
        }
        if let Some(border_box) = build_border_accent_box(element, &selector, &target_id) {
            border_boxes.push(border_box);
        }
        if let Some(shadow) = build_hard_offset_shadow(element, &selector, &target_id, opacity) {
            hard_offset_shadows.push(shadow);
        }
        if let Some(clip) = build_clip_contour(element, &selector, &target_id) {
            clip_paths.push(clip);
        }
        if let Some(repeating) = build_repeating_gradient(element, &selector, &target_id) {
            repeating_gradients.push(repeating);
        }
    }

    let root_cream = build_root_cream_sample(dom, by_id);
    let root_bg = root_cream
        .body_bg
        .filter(|color| color.alpha_or_one() > 0.0)
        .or_else(|| {
            root_cream
                .html_bg
                .filter(|color| color.alpha_or_one() > 0.0)
        })
        .unwrap_or_else(|| RgbaColor::rgb(255.0, 255.0, 255.0));

    PaintObservation {
        text_samples: Some(text_samples),
        root_cream: Some(root_cream),
        gradient_texts: Some(gradient_texts),
        border_boxes: Some(border_boxes),
        hard_offset_shadows: Some(hard_offset_shadows),
        dark_page: Some(relative_luminance(root_bg) < 0.2),
        repeating_gradients: Some(repeating_gradients),
        clip_paths: Some(clip_paths),
        truncated_reason,
        ..PaintObservation::default()
    }
}

fn build_text_contrast_sample(
    element: &SnapshotElement,
    by_id: &HashMap<u32, &SnapshotElement>,
    selector: &str,
    target_id: &str,
    opacity: f64,
) -> Option<TextContrastSample> {
    let own_text = collapse_whitespace(&element.own_text);
    if utf16_len(&own_text) == 0 {
        return None;
    }
    let text_color = style_value(element, "color", "color").and_then(parse_css_color)?;
    let effective_bg = resolve_effective_background(element, by_id);
    let combined_alpha = (text_color.alpha_or_one() * opacity).clamp(0.0, 1.0);
    let visible_text = Some(if combined_alpha < 0.999 {
        composite_color_over(
            RgbaColor::rgba(text_color.r, text_color.g, text_color.b, combined_alpha),
            effective_bg,
        )
    } else {
        text_color
    });
    let font_family = style_value(element, "fontFamily", "font-family").map(ToOwned::to_owned);
    let heavy_face_name = font_family.as_deref().is_some_and(family_names_heavy_face);
    let font_size_px = style_value(element, "fontSize", "font-size").and_then(parse_px);
    let font_weight = style_value(element, "fontWeight", "font-weight")
        .and_then(parse_weight)
        .unwrap_or(400.0);
    let bg_image = style_value(element, "backgroundImage", "background-image").unwrap_or("");
    let bg_clip = background_clip_value(element).unwrap_or("");
    let has_url_layer = bg_image.to_ascii_lowercase().contains("url(");
    let clips_gradient_to_text =
        bg_clip.eq_ignore_ascii_case("text") && bg_image.to_ascii_lowercase().contains("gradient(");

    Some(TextContrastSample {
        selector: Some(selector.to_owned()),
        target_identity: Some(target_id.to_owned()),
        text_color: Some(text_color),
        visible_text,
        effective_bg: Some(effective_bg),
        class_list: attr_value(element, "class").map(ToOwned::to_owned),
        font_size_px,
        font_weight,
        font_family,
        heavy_face_name,
        clips_gradient_to_text,
        has_url_layer,
        ..TextContrastSample::default()
    })
}

fn build_gradient_text_decl(
    element: &SnapshotElement,
    selector: &str,
    target_id: &str,
) -> Option<GradientTextDecl> {
    let bg_clip = background_clip_value(element);
    let bg_image = style_value(element, "backgroundImage", "background-image");
    let class_list = attr_value(element, "class");
    let has_text_clip = bg_clip.is_some_and(|value| value.to_ascii_lowercase().contains("text"));
    let has_tw_clip = class_list.is_some_and(|classes| {
        classes
            .split_ascii_whitespace()
            .any(|token| token.ends_with("bg-clip-text"))
    });
    if !has_text_clip && !has_tw_clip {
        return None;
    }
    Some(GradientTextDecl {
        selector: Some(selector.to_owned()),
        target_identity: Some(target_id.to_owned()),
        background_clip: bg_clip.map(ToOwned::to_owned),
        background_image: bg_image.map(ToOwned::to_owned),
        class_list: class_list.map(ToOwned::to_owned),
        ..GradientTextDecl::default()
    })
}

fn build_border_accent_box(
    element: &SnapshotElement,
    selector: &str,
    target_id: &str,
) -> Option<BorderAccentBox> {
    let sides = [
        (
            "borderTopWidth",
            "border-top-width",
            "borderTopStyle",
            "border-top-style",
            "borderTopColor",
            "border-top-color",
        ),
        (
            "borderRightWidth",
            "border-right-width",
            "borderRightStyle",
            "border-right-style",
            "borderRightColor",
            "border-right-color",
        ),
        (
            "borderBottomWidth",
            "border-bottom-width",
            "borderBottomStyle",
            "border-bottom-style",
            "borderBottomColor",
            "border-bottom-color",
        ),
        (
            "borderLeftWidth",
            "border-left-width",
            "borderLeftStyle",
            "border-left-style",
            "borderLeftColor",
            "border-left-color",
        ),
    ];
    let mut widths_px = [0.0; 4];
    let mut colors = [None; 4];
    let mut any_border = false;

    for (idx, (w_camel, w_kebab, s_camel, s_kebab, c_camel, c_kebab)) in sides.iter().enumerate() {
        let style = style_value(element, s_camel, s_kebab).unwrap_or("solid");
        if style.eq_ignore_ascii_case("none") || style.eq_ignore_ascii_case("hidden") {
            continue;
        }
        let width = style_value(element, w_camel, w_kebab)
            .and_then(parse_px)
            .unwrap_or(0.0);
        if width > 0.0 {
            any_border = true;
            widths_px[idx] = width;
            colors[idx] = style_value(element, c_camel, c_kebab).and_then(parse_css_color);
        }
    }
    if !any_border {
        return None;
    }

    let leading_radius_px = style_value(element, "borderRadius", "border-radius")
        .and_then(parse_leading_px)
        .unwrap_or(0.0);
    let box_size_px = element
        .rect
        .filter(|rect| rect.width.is_finite() && rect.height.is_finite())
        .map(|rect| [rect.width, rect.height]);

    Some(BorderAccentBox {
        tag_name: element.tag.to_ascii_lowercase(),
        selector: Some(selector.to_owned()),
        target_identity: Some(target_id.to_owned()),
        widths_px,
        colors,
        leading_radius_px,
        box_size_px,
        ..BorderAccentBox::default()
    })
}

fn build_hard_offset_shadow(
    element: &SnapshotElement,
    selector: &str,
    target_id: &str,
    opacity: f64,
) -> Option<HardOffsetShadowSample> {
    let raw = style_value(element, "boxShadow", "box-shadow")?;
    if raw.trim().eq_ignore_ascii_case("none") {
        return None;
    }
    let ignored = attr_value(element, "data-impeccable-ignore")
        .is_some_and(|value| value.contains("hard-offset-shadow"));
    Some(HardOffsetShadowSample {
        selector: Some(selector.to_owned()),
        target_identity: Some(target_id.to_owned()),
        box_shadow: raw.to_owned(),
        current_color: style_value(element, "color", "color").and_then(parse_css_color),
        opacity,
        hidden_or_invisible: false,
        ignored,
        ..HardOffsetShadowSample::default()
    })
}

fn build_clip_contour(
    element: &SnapshotElement,
    selector: &str,
    target_id: &str,
) -> Option<ClipContourSample> {
    let raw = style_value(element, "clipPath", "clip-path")
        .or_else(|| style_value(element, "webkitClipPath", "-webkit-clip-path"))?;
    if raw.trim().eq_ignore_ascii_case("none") {
        return None;
    }
    Some(ClipContourSample {
        selector: Some(selector.to_owned()),
        target_identity: Some(target_id.to_owned()),
        clip_path: raw.to_owned(),
        ..ClipContourSample::default()
    })
}

fn build_repeating_gradient(
    element: &SnapshotElement,
    selector: &str,
    target_id: &str,
) -> Option<RepeatingGradientSample> {
    let raw = style_value(element, "backgroundImage", "background-image")?;
    if !raw.to_ascii_lowercase().contains("repeating-") {
        return None;
    }
    Some(RepeatingGradientSample {
        selector: Some(selector.to_owned()),
        target_identity: Some(target_id.to_owned()),
        gradient: raw.to_owned(),
        browser_stands: true,
        ..RepeatingGradientSample::default()
    })
}

fn build_root_cream_sample(
    dom: &SnapshotDom,
    by_id: &HashMap<u32, &SnapshotElement>,
) -> RootCreamSample {
    let body = dom.body_id.and_then(|id| by_id.get(&id).copied());
    let html = dom
        .document_element_id
        .and_then(|id| by_id.get(&id).copied());
    RootCreamSample {
        body_bg: body.and_then(|el| {
            style_value(el, "backgroundColor", "background-color").and_then(parse_css_color)
        }),
        html_bg: html.and_then(|el| {
            style_value(el, "backgroundColor", "background-color").and_then(parse_css_color)
        }),
        body_class: body.and_then(|el| attr_value(el, "class").map(ToOwned::to_owned)),
        html_class: html.and_then(|el| attr_value(el, "class").map(ToOwned::to_owned)),
        ..RootCreamSample::default()
    }
}

fn extract_motion(
    dom: &SnapshotDom,
    by_id: &HashMap<u32, &SnapshotElement>,
    truncated_reason: Option<String>,
) -> MotionObservation {
    let mut motion_samples = Vec::new();
    let mut image_candidates = Vec::new();
    let mut visibility_tally = RevealVisibilityTally::default();

    for element in &dom.elements {
        if is_non_text_tag(&element.tag) || is_in_mockup(element, by_id) {
            continue;
        }
        accumulate_visibility_tally(element, by_id, &mut visibility_tally);

        if element.tag.eq_ignore_ascii_case("img") && !is_display_none_or_hidden(element, by_id) {
            image_candidates.push(build_image_candidate(element));
        }

        if !is_element_visible(element, by_id) {
            continue;
        }
        if let Some(sample) = build_motion_sample(element, dom, by_id) {
            motion_samples.push(sample);
        }
    }

    MotionObservation {
        motion_samples: Some(motion_samples),
        image_candidates: Some(image_candidates),
        visibility_tally: Some(visibility_tally),
        truncated_reason,
        ..MotionObservation::default()
    }
}

fn build_motion_sample(
    element: &SnapshotElement,
    dom: &SnapshotDom,
    by_id: &HashMap<u32, &SnapshotElement>,
) -> Option<MotionSample> {
    let anim_name = style_value(element, "animationName", "animation-name");
    let anim_duration = style_value(element, "animationDuration", "animation-duration");
    let anim_timing = style_value(
        element,
        "animationTimingFunction",
        "animation-timing-function",
    );
    let anim_iter = style_value(
        element,
        "animationIterationCount",
        "animation-iteration-count",
    );
    let trans_duration = style_value(element, "transitionDuration", "transition-duration");
    let trans_timing = style_value(
        element,
        "transitionTimingFunction",
        "transition-timing-function",
    );
    let class_list = attr_value(element, "class").unwrap_or("");

    let has_anim_name =
        anim_name.is_some_and(|raw| raw.split(',').any(|part| !is_none_keyword(part)));
    let has_anim_duration = anim_duration.is_some_and(has_nonzero_css_duration);
    let has_trans_duration = trans_duration.is_some_and(has_nonzero_css_duration);
    let has_anim_bezier = anim_timing.is_some_and(has_custom_timing_fn);
    let has_trans_bezier = trans_timing.is_some_and(has_custom_timing_fn);
    let has_animate_class = class_list
        .split_ascii_whitespace()
        .any(|token| token.contains("animate-"));

    if !has_anim_name
        && !has_anim_duration
        && !has_anim_bezier
        && !has_trans_bezier
        && !has_animate_class
    {
        return None;
    }

    let animation_names = anim_name
        .filter(|_| has_anim_name)
        .map_or_default(|raw| vec![raw.to_owned()]);
    let mut timing_functions = Vec::new();
    if let Some(raw) = anim_timing.filter(|_| has_anim_name || has_anim_duration || has_anim_bezier)
    {
        timing_functions.push(raw.to_owned());
    }
    if let Some(raw) = trans_timing.filter(|_| has_trans_duration || has_trans_bezier) {
        timing_functions.push(raw.to_owned());
    }
    let iteration_counts = anim_iter
        .filter(|_| has_anim_name || has_anim_duration)
        .map_or_default(|raw| vec![raw.to_owned()]);

    let painted_box = element
        .rect
        .is_none_or(|rect| rect.width > 0.0 && rect.height > 0.0);
    let page_top_px = element.rect.map(|rect| rect.y + dom.scroll_y);

    Some(MotionSample {
        selector: Some(element_selector(element)),
        tag_name: Some(element.tag.to_ascii_lowercase()),
        class_list: class_list.to_owned(),
        animation_names,
        timing_functions,
        iteration_counts,
        width_px: element.rect.map(|rect| rect.width),
        height_px: element.rect.map(|rect| rect.height),
        border_radius_raw: style_value(element, "borderRadius", "border-radius")
            .map(ToOwned::to_owned),
        page_top_px,
        in_landmark: is_in_nav_or_header(element, by_id),
        painted_box,
        ..MotionSample::default()
    })
}

fn build_image_candidate(element: &SnapshotElement) -> ImageSourceCandidate {
    let runtime_broken = element
        .media
        .as_ref()
        .is_some_and(|media| media.complete == Some(false) || media.natural_width == 0);
    let attributes = if runtime_broken {
        element
            .attributes
            .iter()
            .filter(|(name, _)| {
                !name.eq_ignore_ascii_case("src") && !name.eq_ignore_ascii_case("srcset")
            })
            .cloned()
            .collect()
    } else {
        element.attributes.clone()
    };

    ImageSourceCandidate {
        selector: Some(element_selector(element)),
        file_extension: ".html".to_owned(),
        attributes,
        ..ImageSourceCandidate::default()
    }
}

fn accumulate_visibility_tally(
    element: &SnapshotElement,
    by_id: &HashMap<u32, &SnapshotElement>,
    tally: &mut RevealVisibilityTally,
) {
    if is_display_none_or_hidden(element, by_id) {
        return;
    }
    let own_text = collapse_whitespace(&element.own_text);
    let own_utf16 = utf16_len(&own_text);
    if own_utf16 == 0 {
        return;
    }
    tally.total_chars = tally.total_chars.saturating_add(own_utf16);
    let opacity_hidden = effective_opacity(element, by_id) <= 0.01;
    let visibility_hidden = has_hidden_visibility_ancestor(element, by_id);
    if opacity_hidden || visibility_hidden {
        tally.hidden_chars = tally.hidden_chars.saturating_add(own_utf16);
        if tally.hidden_samples.len() < 3 {
            tally.hidden_samples.push(own_text);
        }
    }
}

fn extract_design_system(
    dom: &SnapshotDom,
    by_id: &HashMap<u32, &SnapshotElement>,
    truncated_reason: Option<String>,
) -> DesignSystemObservation {
    let mut font_samples = Vec::new();
    let mut font_size_samples = Vec::new();
    let mut color_samples = Vec::new();
    let mut radius_samples = Vec::new();

    for element in &dom.elements {
        if is_non_text_tag(&element.tag)
            || !is_element_visible(element, by_id)
            || is_in_mockup(element, by_id)
        {
            continue;
        }
        let selector = element_selector(element);
        let has_own_text = utf16_len(&collapse_whitespace(&element.own_text)) > 0;

        if has_own_text {
            if let Some(family) = style_value(element, "fontFamily", "font-family") {
                font_samples.push(FontTokenSample {
                    font_family: family.to_owned(),
                    context: "font-family".to_owned(),
                    selector: Some(selector.clone()),
                    ..FontTokenSample::default()
                });
            }
            if let Some(size) = style_value(element, "fontSize", "font-size") {
                font_size_samples.push(FontSizeTokenSample {
                    font_size: size.to_owned(),
                    context: "font-size".to_owned(),
                    ..FontSizeTokenSample::default()
                });
            }
            if let Some(color) = style_value(element, "color", "color") {
                color_samples.push(ColorTokenSample {
                    color: color.to_owned(),
                    is_shadow: false,
                    context: "color".to_owned(),
                    selector: Some(selector.clone()),
                    ..ColorTokenSample::default()
                });
            }
        }

        if let Some(bg) = style_value(element, "backgroundColor", "background-color") {
            if parse_css_color(bg).is_some_and(|parsed| parsed.alpha_or_one() > 0.0) {
                color_samples.push(ColorTokenSample {
                    color: bg.to_owned(),
                    is_shadow: false,
                    context: "background-color".to_owned(),
                    selector: Some(selector.clone()),
                    ..ColorTokenSample::default()
                });
            }
        }

        if let Some(radius) = style_value(element, "borderRadius", "border-radius") {
            if parse_leading_px(radius).is_some_and(|px| px > 0.0) {
                radius_samples.push(RadiusTokenSample {
                    border_radius: radius.to_owned(),
                    context: "border-radius".to_owned(),
                    selector: Some(selector),
                    ..RadiusTokenSample::default()
                });
            }
        }
    }

    DesignSystemObservation {
        record: None,
        font_samples: Some(font_samples),
        font_size_samples: Some(font_size_samples),
        color_samples: Some(color_samples),
        radius_samples: Some(radius_samples),
        truncated_reason,
    }
}

fn element_target_identity(element: &SnapshotElement) -> String {
    attr_value(element, "id")
        .filter(|value| !value.trim().is_empty())
        .map_or_else(
            || format!("{}-{}", element.tag.to_ascii_lowercase(), element.id),
            ToOwned::to_owned,
        )
}

fn background_clip_value(element: &SnapshotElement) -> Option<&str> {
    style_value(element, "backgroundClip", "background-clip")
        .or_else(|| style_value(element, "webkitBackgroundClip", "-webkit-background-clip"))
}

fn effective_opacity(element: &SnapshotElement, by_id: &HashMap<u32, &SnapshotElement>) -> f64 {
    let mut product = 1.0;
    let mut current = Some(element);
    let mut steps = 0usize;
    let max_steps = by_id.len().saturating_add(1);

    while let Some(node) = current {
        if steps > max_steps {
            break;
        }
        steps += 1;
        if let Some(raw) = style_value(node, "opacity", "opacity") {
            if let Ok(value) = raw.trim().parse::<f64>() {
                if value.is_finite() {
                    product *= value.clamp(0.0, 1.0);
                }
            }
        }
        current = node
            .parent_id
            .and_then(|parent_id| by_id.get(&parent_id).copied());
    }
    product
}

fn resolve_effective_background(
    element: &SnapshotElement,
    by_id: &HashMap<u32, &SnapshotElement>,
) -> RgbaColor {
    let mut layers = Vec::new();
    let mut base = RgbaColor::rgb(255.0, 255.0, 255.0);
    let mut current = Some(element);
    let mut steps = 0usize;
    let max_steps = by_id.len().saturating_add(1);

    while let Some(node) = current {
        if steps > max_steps {
            break;
        }
        steps += 1;
        if let Some(color) =
            style_value(node, "backgroundColor", "background-color").and_then(parse_css_color)
        {
            let alpha = color.alpha_or_one();
            if alpha >= 0.999 {
                base = RgbaColor::rgb(color.r, color.g, color.b);
                break;
            }
            if alpha > 0.0 {
                layers.push(color);
            }
        }
        current = node
            .parent_id
            .and_then(|parent_id| by_id.get(&parent_id).copied());
    }

    let mut resolved = base;
    for layer in layers.into_iter().rev() {
        resolved = composite_color_over(layer, resolved);
    }
    resolved
}

fn parse_leading_px(raw: &str) -> Option<f64> {
    let first = raw.split_whitespace().next()?;
    parse_px(first)
}

fn is_none_keyword(raw: &str) -> bool {
    let trimmed = raw.trim();
    trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none")
}

fn has_nonzero_css_duration(raw: &str) -> bool {
    raw.split(',').any(|part| {
        let token = part.trim().to_ascii_lowercase();
        let numeric = token
            .strip_suffix("ms")
            .or_else(|| token.strip_suffix('s'))
            .unwrap_or(&token);
        numeric
            .trim()
            .parse::<f64>()
            .is_ok_and(|value| value.is_finite() && value > 0.0)
    })
}

fn has_custom_timing_fn(raw: &str) -> bool {
    let lower = raw.to_ascii_lowercase();
    lower.contains("cubic-bezier(") || lower.contains("linear(")
}

fn is_in_nav_or_header(element: &SnapshotElement, by_id: &HashMap<u32, &SnapshotElement>) -> bool {
    let mut current = element
        .parent_id
        .and_then(|parent_id| by_id.get(&parent_id).copied());
    let mut steps = 0usize;
    let max_steps = by_id.len().saturating_add(1);

    while let Some(node) = current {
        if steps > max_steps {
            return false;
        }
        steps += 1;
        if node.tag.eq_ignore_ascii_case("header")
            || node.tag.eq_ignore_ascii_case("nav")
            || attr_value(node, "role").is_some_and(|role| {
                role.eq_ignore_ascii_case("banner") || role.eq_ignore_ascii_case("navigation")
            })
        {
            return true;
        }
        current = node
            .parent_id
            .and_then(|parent_id| by_id.get(&parent_id).copied());
    }
    false
}

fn is_display_none_or_hidden(
    element: &SnapshotElement,
    by_id: &HashMap<u32, &SnapshotElement>,
) -> bool {
    let mut current = Some(element);
    let mut steps = 0usize;
    let max_steps = by_id.len().saturating_add(1);

    while let Some(node) = current {
        if steps > max_steps {
            return true;
        }
        steps += 1;
        if node.hidden
            || attr_value(node, "aria-hidden")
                .is_some_and(|value| value.eq_ignore_ascii_case("true"))
            || style_value(node, "display", "display")
                .is_some_and(|value| value.trim().eq_ignore_ascii_case("none"))
        {
            return true;
        }
        current = node
            .parent_id
            .and_then(|parent_id| by_id.get(&parent_id).copied());
    }
    false
}

fn has_hidden_visibility_ancestor(
    element: &SnapshotElement,
    by_id: &HashMap<u32, &SnapshotElement>,
) -> bool {
    let mut current = Some(element);
    let mut steps = 0usize;
    let max_steps = by_id.len().saturating_add(1);

    while let Some(node) = current {
        if steps > max_steps {
            return false;
        }
        steps += 1;
        if style_value(node, "visibility", "visibility").is_some_and(|value| {
            let lowered = value.trim().to_ascii_lowercase();
            lowered == "hidden" || lowered == "collapse"
        }) {
            return true;
        }
        current = node
            .parent_id
            .and_then(|parent_id| by_id.get(&parent_id).copied());
    }
    false
}

fn heading_level(tag: &str) -> Option<u8> {
    match tag.to_ascii_lowercase().as_str() {
        "h1" => Some(1),
        "h2" => Some(2),
        "h3" => Some(3),
        "h4" => Some(4),
        "h5" => Some(5),
        "h6" => Some(6),
        _ => None,
    }
}

fn hierarchy_role(tag: &str) -> Option<&'static str> {
    match tag {
        "h1" => Some("h1"),
        "h2" => Some("h2"),
        "h3" => Some("h3"),
        "h4" => Some("h4"),
        "h5" => Some("h5"),
        "h6" => Some("h6"),
        "p" | "li" | "dd" | "blockquote" | "body" => Some("body"),
        _ => None,
    }
}

fn is_non_text_tag(tag: &str) -> bool {
    matches!(
        tag.to_ascii_lowercase().as_str(),
        "script" | "style" | "noscript" | "template" | "head" | "meta" | "link" | "title"
    )
}

fn is_control_tag(tag: &str) -> bool {
    matches!(
        tag,
        "a" | "button" | "label" | "input" | "select" | "textarea" | "summary" | "option"
    )
}

fn classify_ui_text_role(tag: &str, own_utf16: u32, in_footer: bool) -> UiTextRole {
    if is_control_tag(tag) {
        UiTextRole::Interactive
    } else if in_footer || matches!(tag, "nav" | "header" | "th" | "td" | "caption") {
        UiTextRole::Furniture
    } else if own_utf16 <= 20 {
        UiTextRole::ShortOwn
    } else {
        UiTextRole::Other
    }
}

fn attr_value<'a>(element: &'a SnapshotElement, name: &str) -> Option<&'a str> {
    element
        .attributes
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
}

fn style_value<'a>(element: &'a SnapshotElement, camel: &str, kebab: &str) -> Option<&'a str> {
    element
        .styles
        .get(camel)
        .or_else(|| element.styles.get(kebab))
        .map(String::as_str)
        .filter(|value| !value.trim().is_empty())
}

fn element_selector(element: &SnapshotElement) -> String {
    if let Some(id) = attr_value(element, "id").filter(|value| !value.trim().is_empty()) {
        format!("#{id}")
    } else {
        element.tag.to_ascii_lowercase()
    }
}

fn is_element_visible(element: &SnapshotElement, by_id: &HashMap<u32, &SnapshotElement>) -> bool {
    let mut current = Some(element);
    let mut steps = 0usize;
    let max_steps = by_id.len().saturating_add(1);

    while let Some(node) = current {
        if steps > max_steps {
            return false;
        }
        steps += 1;

        if node.hidden || node.visible == Some(false) {
            return false;
        }
        if attr_value(node, "aria-hidden").is_some_and(|value| value.eq_ignore_ascii_case("true")) {
            return false;
        }
        if style_value(node, "display", "display")
            .is_some_and(|value| value.trim().eq_ignore_ascii_case("none"))
        {
            return false;
        }
        if style_value(node, "visibility", "visibility").is_some_and(|value| {
            let lowered = value.trim().to_ascii_lowercase();
            lowered == "hidden" || lowered == "collapse"
        }) {
            return false;
        }
        current = node
            .parent_id
            .and_then(|parent_id| by_id.get(&parent_id).copied());
    }
    true
}

fn is_in_mockup(element: &SnapshotElement, by_id: &HashMap<u32, &SnapshotElement>) -> bool {
    let mut current = Some(element);
    let mut steps = 0usize;
    let max_steps = by_id.len().saturating_add(1);

    while let Some(node) = current {
        if steps > max_steps {
            return false;
        }
        steps += 1;

        if attr_value(node, "data-mockup").is_some() {
            return true;
        }
        if has_mockup_token(attr_value(node, "class")) || has_mockup_token(attr_value(node, "id")) {
            return true;
        }
        current = node
            .parent_id
            .and_then(|parent_id| by_id.get(&parent_id).copied());
    }
    false
}

fn has_mockup_token(value: Option<&str>) -> bool {
    let Some(raw) = value else {
        return false;
    };
    raw.split(|ch: char| !ch.is_ascii_alphanumeric())
        .any(|token| token.eq_ignore_ascii_case("mockup"))
}

fn nearest_footer_id(
    element: &SnapshotElement,
    by_id: &HashMap<u32, &SnapshotElement>,
) -> Option<String> {
    let mut current = element
        .parent_id
        .and_then(|parent_id| by_id.get(&parent_id).copied());
    let mut steps = 0usize;
    let max_steps = by_id.len().saturating_add(1);

    while let Some(node) = current {
        if steps > max_steps {
            return None;
        }
        steps += 1;

        if node.tag.eq_ignore_ascii_case("footer")
            || attr_value(node, "role").is_some_and(|role| role.eq_ignore_ascii_case("contentinfo"))
        {
            return Some(
                attr_value(node, "id")
                    .filter(|value| !value.trim().is_empty())
                    .map_or_else(|| format!("footer-{}", node.id), ToOwned::to_owned),
            );
        }
        current = node
            .parent_id
            .and_then(|parent_id| by_id.get(&parent_id).copied());
    }
    None
}

fn collect_visible_text(
    element: &SnapshotElement,
    by_id: &HashMap<u32, &SnapshotElement>,
) -> String {
    let mut parts = Vec::new();
    let mut visited = HashSet::new();
    collect_visible_text_rec(element, by_id, &mut visited, &mut parts);
    collapse_whitespace(&parts.join(" "))
}

fn collect_visible_text_rec(
    element: &SnapshotElement,
    by_id: &HashMap<u32, &SnapshotElement>,
    visited: &mut HashSet<u32>,
    parts: &mut Vec<String>,
) {
    if !visited.insert(element.id)
        || is_non_text_tag(&element.tag)
        || element.hidden
        || element.visible == Some(false)
        || style_value(element, "display", "display")
            .is_some_and(|value| value.trim().eq_ignore_ascii_case("none"))
    {
        return;
    }
    let own = element.own_text.trim();
    if !own.is_empty() {
        parts.push(own.to_owned());
    }
    for child_id in &element.child_ids {
        if let Some(child) = by_id.get(child_id) {
            collect_visible_text_rec(child, by_id, visited, parts);
        }
    }
}

fn collapse_whitespace(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn utf16_len(input: &str) -> u32 {
    u32::try_from(input.encode_utf16().count()).unwrap_or(u32::MAX)
}

fn has_list_separator(item_text: &str) -> bool {
    let trimmed = item_text.trim();
    for sep in [" — ", " -- "] {
        if let Some((left, right)) = trimmed.split_once(sep) {
            if !left.trim().is_empty() && !right.trim().is_empty() {
                return true;
            }
        }
    }
    false
}

fn parse_px(raw: &str) -> Option<f64> {
    let trimmed = raw.trim().to_ascii_lowercase();
    let numeric = trimmed.strip_suffix("px")?;
    let value = numeric.trim().parse::<f64>().ok()?;
    value.is_finite().then_some(value)
}

fn parse_weight(raw: &str) -> Option<f64> {
    let trimmed = raw.trim().to_ascii_lowercase();
    match trimmed.as_str() {
        "normal" => Some(400.0),
        "bold" => Some(700.0),
        _ => trimmed
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite() && *value > 0.0),
    }
}

fn parse_letter_spacing(raw: &str) -> (Option<f64>, bool) {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed == "normal" {
        return (None, false);
    }
    if let Some(px) = parse_px(&trimmed) {
        return (Some(px), false);
    }
    (None, true)
}

fn parse_line_height(raw: &str, font_size_px: f64) -> Option<f64> {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed == "normal" {
        return None;
    }
    if let Some(px) = parse_px(&trimmed) {
        return (px > 0.0).then_some(px);
    }
    let ratio = trimmed.parse::<f64>().ok()?;
    if ratio.is_finite() && ratio > 0.0 && font_size_px.is_finite() && font_size_px > 0.0 {
        Some(ratio * font_size_px)
    } else {
        None
    }
}

fn filter_snapshot_families(snapshot: &mut Snapshot, families: &[EvidenceFamily]) {
    if families.is_empty() {
        return;
    }
    if !families.contains(&EvidenceFamily::TextAndOrder) {
        snapshot.headings = None;
        snapshot.body_copy = None;
    }
    if !families.contains(&EvidenceFamily::Typography) {
        snapshot.typography = None;
    }
    if !families.contains(&EvidenceFamily::Geometry) {
        snapshot.geometry = None;
    }
    if !families.contains(&EvidenceFamily::Paint) {
        snapshot.paint = None;
    }
    if !families.contains(&EvidenceFamily::MotionAndEvents) {
        snapshot.motion = None;
    }
    if !families.contains(&EvidenceFamily::DesignTokens) {
        snapshot.design_system = None;
    }
}

fn read_page_href(page: &Page<'_>, fallback: &str) -> Result<String, DriverError> {
    Ok(page
        .eval("document.location ? String(document.location.href || '') : ''")
        .map_err(map_browser_error)?
        .as_str()
        .filter(|value| !value.is_empty())
        .map_or_else(|| fallback.to_owned(), ToOwned::to_owned))
}

fn handle_observe(
    page: &Page<'_>,
    config: &WebInspectionConfig,
    request: &ObservationRequest,
) -> Result<Snapshot, DriverError> {
    let want_dom = request.evidence_families.is_empty()
        || request.evidence_families.iter().any(|family| {
            matches!(
                family,
                EvidenceFamily::TextAndOrder
                    | EvidenceFamily::Typography
                    | EvidenceFamily::Geometry
                    | EvidenceFamily::Paint
                    | EvidenceFamily::MotionAndEvents
                    | EvidenceFamily::DesignTokens
            )
        });

    let mut snapshot = if want_dom {
        let max_elements = request
            .limits
            .max_control_nodes
            .min(config.driver_limits.max_control_nodes)
            .max(1);
        let max_bytes = request
            .limits
            .max_snapshot_bytes
            .min(config.driver_limits.max_snapshot_bytes)
            .max(1);
        let limits = SnapshotDomLimits::new()
            .with_max_elements(max_elements)
            .with_max_bytes(max_bytes);
        let dom = page
            .capture_snapshot_dom(&limits)
            .map_err(map_browser_error)?;
        let mut converted = snapshot_from_dom(&dom, &request.window_name);
        filter_snapshot_families(&mut converted, &request.evidence_families);

        let want_motion = request.evidence_families.is_empty()
            || request
                .evidence_families
                .contains(&EvidenceFamily::MotionAndEvents);
        if want_motion && !dom.truncated {
            match page.script_errors() {
                Ok(errors) => attach_script_errors(&mut converted, &errors),
                Err(BrowserError::Unsupported { .. }) => {}
                Err(error) => return Err(map_browser_error(error)),
            }
        }

        let want_geometry = request.evidence_families.is_empty()
            || request
                .evidence_families
                .contains(&EvidenceFamily::Geometry);
        if want_geometry && !dom.truncated {
            if let Some(probes) =
                collect_live_occlusion_probes(page, &dom, config.max_occlusion_probes)?
            {
                if let Some(geometry) = converted.geometry.as_deref_mut() {
                    geometry.occlusion_probes = Some(probes);
                }
            }
        }

        if converted.document.is_none() {
            converted.document = Some(read_page_href(page, &request.window_name)?);
        }
        converted
    } else {
        Snapshot {
            version: SNAPSHOT_VERSION,
            surface: "browser".to_owned(),
            target: request.window_name.clone(),
            document: Some(read_page_href(page, &request.window_name)?),
            ..Snapshot::default()
        }
    };

    if request.include_accessibility_tree {
        let limits = AccessibilityLimits::new()
            .with_max_nodes(
                config
                    .accessibility_limits
                    .max_nodes
                    .min(request.limits.max_control_nodes),
            )
            .with_max_depth(config.accessibility_limits.max_depth);
        let ax_tree = page
            .observe_accessibility(&limits)
            .map_err(map_browser_error)?;
        snapshot.notes.push(format!(
            "Observed {} accessibility nodes (truncated={}).",
            ax_tree.nodes.len(),
            ax_tree.truncated
        ));
    }

    Ok(snapshot)
}

/// Probe visible text element centers that overlap higher-stacking elements.
fn collect_live_occlusion_probes(
    page: &Page<'_>,
    dom: &SnapshotDom,
    max_probes: usize,
) -> Result<Option<Vec<HitOcclusionProbe>>, DriverError> {
    if !dom.inner_width.is_finite()
        || !dom.inner_height.is_finite()
        || dom.inner_width <= 0.0
        || dom.inner_height <= 0.0
    {
        return Ok(Some(Vec::new()));
    }

    let by_id: HashMap<u32, &SnapshotElement> = dom
        .elements
        .iter()
        .map(|element| (element.id, element))
        .collect();
    let occluders = collect_viewport_occluders(dom, &by_id);
    let mut probes = Vec::new();

    for element in &dom.elements {
        if probes.len() >= max_probes {
            break;
        }
        let Some((own_text, text_utf16_len, visible_char_count, center_x, center_y)) =
            occlusion_probe_target(element, dom, &by_id, &occluders)
        else {
            continue;
        };

        let hit = match page.probe_hit_test(center_x, center_y) {
            Ok(hit) => hit,
            Err(BrowserError::Unsupported { .. }) => return Ok(None),
            Err(error) => return Err(map_browser_error(error)),
        };

        probes.push(build_occlusion_probe(
            element,
            hit.top,
            own_text,
            text_utf16_len,
            visible_char_count,
            &by_id,
        ));
    }

    Ok(Some(probes))
}

fn collect_viewport_occluders<'a>(
    dom: &'a SnapshotDom,
    by_id: &HashMap<u32, &'a SnapshotElement>,
) -> Vec<(&'a SnapshotElement, Rect)> {
    dom.elements
        .iter()
        .filter_map(|element| {
            if is_non_text_tag(&element.tag)
                || matches!(element.tag.to_ascii_lowercase().as_str(), "html" | "body")
                || !is_element_visible(element, by_id)
                || is_in_mockup(element, by_id)
            {
                return None;
            }
            if style_value(element, "pointerEvents", "pointer-events")
                .is_some_and(|value| value.trim().eq_ignore_ascii_case("none"))
            {
                return None;
            }
            let rect = element.rect?;
            if !rect_in_viewport(rect, dom.inner_width, dom.inner_height) {
                return None;
            }
            (classify_occluder_kind(element) != OccluderKind::None).then_some((element, rect))
        })
        .collect()
}

fn occlusion_probe_target(
    element: &SnapshotElement,
    dom: &SnapshotDom,
    by_id: &HashMap<u32, &SnapshotElement>,
    occluders: &[(&SnapshotElement, Rect)],
) -> Option<(String, u32, u32, f64, f64)> {
    if is_non_text_tag(&element.tag)
        || !is_element_visible(element, by_id)
        || is_in_mockup(element, by_id)
    {
        return None;
    }

    let own_text = collapse_whitespace(&element.own_text);
    let text_utf16_len = utf16_len(&own_text);
    let visible_char_count =
        u32::try_from(own_text.chars().filter(|ch| !ch.is_whitespace()).count())
            .unwrap_or(u32::MAX);
    if text_utf16_len < 2 || visible_char_count < 2 {
        return None;
    }

    let text_rect = element.direct_text_rect.or(element.rect)?;
    if !rect_in_viewport(text_rect, dom.inner_width, dom.inner_height) {
        return None;
    }

    // Only hit-test text elements whose box overlaps another higher-stacking element.
    let has_overlapping_candidate = occluders.iter().any(|&(other, other_rect)| {
        other.id != element.id
            && !is_ancestor_id(other.id, element.id, by_id)
            && !is_ancestor_id(element.id, other.id, by_id)
            && rects_intersect(text_rect, other_rect)
            && (is_higher_stacking_element(other) || other.id > element.id)
    });
    if !has_overlapping_candidate {
        return None;
    }

    let visible_left = text_rect.x.max(0.0);
    let visible_top = text_rect.y.max(0.0);
    let visible_right = (text_rect.x + text_rect.width).min(dom.inner_width);
    let visible_bottom = (text_rect.y + text_rect.height).min(dom.inner_height);
    if visible_right <= visible_left || visible_bottom <= visible_top {
        return None;
    }

    Some((
        own_text,
        text_utf16_len,
        visible_char_count,
        f64::midpoint(visible_left, visible_right),
        f64::midpoint(visible_top, visible_bottom),
    ))
}

fn build_occlusion_probe(
    element: &SnapshotElement,
    top_hit_id: u32,
    own_text: String,
    text_utf16_len: u32,
    visible_char_count: u32,
    by_id: &HashMap<u32, &SnapshotElement>,
) -> HitOcclusionProbe {
    let occluder_el = (top_hit_id != 0
        && top_hit_id != element.id
        && !is_ancestor_id(top_hit_id, element.id, by_id)
        && !is_ancestor_id(element.id, top_hit_id, by_id))
    .then(|| by_id.get(&top_hit_id).copied())
    .flatten();

    let (occluder_kind, occluder_selector, occluded_count, is_layered) =
        if let Some(occluder) = occluder_el {
            let kind = classify_occluder_kind(occluder);
            let layered = is_layered_position(element) || is_layered_position(occluder);
            let count = u32::from(kind != OccluderKind::None);
            (kind, Some(element_selector(occluder)), count, layered)
        } else {
            (OccluderKind::None, None, 0, is_layered_position(element))
        };

    let opacity = effective_opacity(element, by_id);
    let font_size_px = style_value(element, "fontSize", "font-size")
        .and_then(parse_px)
        .unwrap_or(16.0);
    let line_height_px = style_value(element, "lineHeight", "line-height")
        .and_then(|value| parse_line_height(value, font_size_px))
        .unwrap_or(font_size_px * 1.2);

    HitOcclusionProbe {
        shape_kind: OcclusionShape::Probe,
        selector: Some(element_selector(element)),
        occluder_selector,
        snippet: Some(own_text),
        sample_total: 1,
        occluded_count,
        occluder_kind,
        text_utf16_len,
        visible_char_count,
        effective_opacity: opacity,
        max_blur_px: 0.0,
        font_size_px,
        line_height_px,
        is_painted: true,
        drawn_at_most_1px: font_size_px <= 1.0,
        is_screen_reader_only: false,
        clipped_to_sliver: false,
        is_layered,
        same_svg_ancestor: false,
        exempted_occluder: false,
        in_drawn_mockup: false,
        ..HitOcclusionProbe::default()
    }
}

fn rect_in_viewport(rect: Rect, viewport_width: f64, viewport_height: f64) -> bool {
    rect.x.is_finite()
        && rect.y.is_finite()
        && rect.width.is_finite()
        && rect.height.is_finite()
        && rect.width >= 2.0
        && rect.height >= 2.0
        && rect.x < viewport_width
        && rect.x + rect.width > 0.0
        && rect.y < viewport_height
        && rect.y + rect.height > 0.0
}

fn rects_intersect(first: Rect, second: Rect) -> bool {
    first.x < second.x + second.width
        && first.x + first.width > second.x
        && first.y < second.y + second.height
        && first.y + first.height > second.y
}

fn is_layered_position(element: &SnapshotElement) -> bool {
    style_value(element, "position", "position").is_some_and(|position| {
        position.eq_ignore_ascii_case("absolute")
            || position.eq_ignore_ascii_case("fixed")
            || position.eq_ignore_ascii_case("sticky")
    })
}

fn is_higher_stacking_element(element: &SnapshotElement) -> bool {
    if is_layered_position(element) {
        return true;
    }
    if style_value(element, "position", "position")
        .is_some_and(|position| position.eq_ignore_ascii_case("relative"))
    {
        return style_value(element, "zIndex", "z-index")
            .and_then(|value| value.trim().parse::<i32>().ok())
            .is_some_and(|z| z > 0);
    }
    false
}

fn classify_occluder_kind(element: &SnapshotElement) -> OccluderKind {
    let has_opaque_bg = style_value(element, "backgroundColor", "background-color")
        .and_then(parse_css_color)
        .is_some_and(|color| color.alpha_or_one() > 0.05);
    let has_bg_image = style_value(element, "backgroundImage", "background-image")
        .is_some_and(|raw| !is_none_keyword(raw));
    if has_opaque_bg || has_bg_image {
        return OccluderKind::Box;
    }
    let (border_widths, _) = read_border_sides(element);
    if border_widths.iter().any(|&width| width >= 0.5) {
        return OccluderKind::Border;
    }
    let tag = element.tag.to_ascii_lowercase();
    if matches!(tag.as_str(), "svg" | "img" | "canvas" | "video")
        || element.namespace == "http://www.w3.org/2000/svg"
    {
        return OccluderKind::Graphic;
    }
    if !element.own_text.trim().is_empty() {
        return OccluderKind::Text;
    }
    OccluderKind::None
}

fn map_browser_error(error: BrowserError) -> DriverError {
    match error {
        BrowserError::SelectorNotFound(_) => DriverError::TargetNotFound,
        BrowserError::Timeout { .. } => DriverError::Timeout,
        BrowserError::Unsupported { .. } => DriverError::UnsupportedCapability,
        BrowserError::ConnectionLost { .. } => DriverError::Disconnected,
        other => DriverError::Transport(other.to_string()),
    }
}

struct OneshotState<T> {
    value: Option<T>,
    closed: bool,
    waker: Option<Waker>,
}

struct OneshotSender<T> {
    state: Arc<Mutex<OneshotState<T>>>,
    sent: bool,
}

impl<T> OneshotSender<T> {
    fn send(mut self, value: T) {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.value = Some(value);
        guard.closed = true;
        self.sent = true;
        let waker = guard.waker.take();
        drop(guard);
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

impl<T> Drop for OneshotSender<T> {
    fn drop(&mut self) {
        if !self.sent {
            let mut guard = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            guard.closed = true;
            let waker = guard.waker.take();
            drop(guard);
            if let Some(waker) = waker {
                waker.wake();
            }
        }
    }
}

struct OneshotReceiver<T> {
    state: Arc<Mutex<OneshotState<T>>>,
}

impl<T> Future for OneshotReceiver<T> {
    type Output = Option<T>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(value) = guard.value.take() {
            return Poll::Ready(Some(value));
        }
        if guard.closed {
            return Poll::Ready(None);
        }
        guard.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

fn oneshot<T>() -> (OneshotSender<T>, OneshotReceiver<T>) {
    let state = Arc::new(Mutex::new(OneshotState {
        value: None,
        closed: false,
        waker: None,
    }));
    (
        OneshotSender {
            state: Arc::clone(&state),
            sent: false,
        },
        OneshotReceiver { state },
    )
}
