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
    BrowserDriver, BrowserError, LaunchConfig, Page, SnapshotDom, SnapshotDomLimits,
    SnapshotElement,
};
use foundation_inspect::shared::{
    is_cjk_text, is_word_space_free_script, primary_font_from_stack, resolve_serif, BodyCopy,
    CasingSample, DisplayHeadlineRecord, FinePrintTier, FontStackObservation, FontStackSummary,
    GeometryObservation, Heading, JustificationSample, LeadingExemption, LeadingSample,
    MicroTextSample, PageViewportOverflow, ProseEdgeSpan, RoleSizeSample, Snapshot,
    SpacingSampleSet, TrackingSample, TypographyObservation, UiTextRole, SNAPSHOT_VERSION,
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

/// Convert a captured [`SnapshotDom`] into a shared [`Snapshot`] for rule evaluation.
///
/// This function extracts visible headings, body copy, typography samples, and
/// geometry observations. When `dom.truncated` is true, it records the truncation
/// reason in `notes` and in each observation section so rules return `Unknown`
/// instead of a false pass.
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
    let geometry = Some(Box::new(extract_geometry(dom, &by_id, truncation_reason)));

    Snapshot {
        version: SNAPSHOT_VERSION,
        surface: "browser".to_owned(),
        target: target.to_owned(),
        document,
        headings,
        body_copy,
        typography,
        geometry,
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
        prose_edges: Some(prose_edges),
        page_overflow,
        spacing_samples,
        truncated_reason,
        ..GeometryObservation::default()
    }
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

fn handle_observe(
    page: &Page<'_>,
    config: &WebInspectionConfig,
    request: &ObservationRequest,
) -> Result<Snapshot, DriverError> {
    let want_all = request.evidence_families.is_empty();
    let want_text = want_all
        || request
            .evidence_families
            .contains(&EvidenceFamily::TextAndOrder);
    let want_typography = want_all
        || request
            .evidence_families
            .contains(&EvidenceFamily::Typography);
    let want_geometry = want_all
        || request
            .evidence_families
            .contains(&EvidenceFamily::Geometry);

    let mut snapshot = if want_text || want_typography || want_geometry {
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
        if !want_text {
            converted.headings = None;
            converted.body_copy = None;
        }
        if !want_typography {
            converted.typography = None;
        }
        if !want_geometry {
            converted.geometry = None;
        }
        if converted.document.is_none() {
            let href = page
                .eval("document.location ? String(document.location.href || '') : ''")
                .map_err(map_browser_error)?
                .as_str()
                .filter(|value| !value.is_empty())
                .map_or_else(|| request.window_name.clone(), ToOwned::to_owned);
            converted.document = Some(href);
        }
        converted
    } else {
        let href = page
            .eval("document.location ? String(document.location.href || '') : ''")
            .map_err(map_browser_error)?
            .as_str()
            .filter(|value| !value.is_empty())
            .map_or_else(|| request.window_name.clone(), ToOwned::to_owned);
        Snapshot {
            version: SNAPSHOT_VERSION,
            surface: "browser".to_owned(),
            target: request.window_name.clone(),
            document: Some(href),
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
