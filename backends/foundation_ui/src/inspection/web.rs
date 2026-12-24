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
    BrowserDriver, BrowserError, LaunchConfig, Page,
};
use foundation_inspect::shared::{BodyCopy, Heading, Snapshot, SNAPSHOT_VERSION};
use foundation_inspect::window::{Bounds, CoordinateSpace, Fact, Unavailable, WindowSource};
use serde::Deserialize;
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
            supported_observations: vec![EvidenceFamily::TextAndOrder, EvidenceFamily::Geometry],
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

#[derive(Debug, Deserialize)]
struct DomSnapshotPayload {
    document: String,
    headings: Vec<Heading>,
    body_text: String,
    truncated_headings: bool,
}

fn handle_observe(
    page: &Page<'_>,
    config: &WebInspectionConfig,
    request: &ObservationRequest,
) -> Result<Snapshot, DriverError> {
    let max_headings = request
        .limits
        .max_control_nodes
        .min(config.driver_limits.max_control_nodes);
    let want_text = request.evidence_families.is_empty()
        || request
            .evidence_families
            .contains(&EvidenceFamily::TextAndOrder);

    let mut notes = Vec::new();
    let (document, headings, body_copy) = if want_text {
        let script = format!(
            "(() => {{\
                const maxHeadings = {max_headings};\
                const nodes = Array.from(document.querySelectorAll('h1, h2, h3, h4, h5, h6'));\
                const truncatedHeadings = nodes.length > maxHeadings;\
                const headings = nodes.slice(0, maxHeadings).map((el, index) => {{\
                    const footer = el.closest('footer');\
                    const footerId = footer ? (footer.id || 'footer') : null;\
                    return {{\
                        identity: el.id || ('heading-' + index),\
                        level: Number(el.tagName.slice(1)) || 1,\
                        text: (el.innerText || el.textContent || '').trim(),\
                        footer: footerId,\
                    }};\
                }});\
                const bodyText = document.body ? (document.body.innerText || '') : '';\
                return {{\
                    document: document.location ? String(document.location.href || '') : '',\
                    headings,\
                    body_text: bodyText,\
                    truncated_headings: truncatedHeadings,\
                }};\
            }})()"
        );
        let raw = page.eval(&script).map_err(map_browser_error)?;
        let payload: DomSnapshotPayload = serde_json::from_value(raw)
            .map_err(|error| DriverError::Transport(error.to_string()))?;
        if payload.truncated_headings {
            notes.push("Heading capture reached max_control_nodes limit.".to_owned());
        }
        let doc = if payload.document.is_empty() {
            request.window_name.clone()
        } else {
            payload.document
        };
        (
            Some(doc),
            Some(payload.headings),
            Some(BodyCopy {
                text: payload.body_text,
                separator_count: 0,
                separator_limits: Vec::new(),
                truncated_reason: None,
            }),
        )
    } else {
        let href = page
            .eval("document.location ? String(document.location.href || '') : ''")
            .map_err(map_browser_error)?
            .as_str()
            .filter(|value| !value.is_empty())
            .map_or_else(|| request.window_name.clone(), ToOwned::to_owned);
        (Some(href), None, None)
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
        notes.push(format!(
            "Observed {} accessibility nodes (truncated={}).",
            ax_tree.nodes.len(),
            ax_tree.truncated
        ));
    }

    Ok(Snapshot {
        version: SNAPSHOT_VERSION,
        surface: "browser".to_owned(),
        target: request.window_name.clone(),
        document,
        headings,
        body_copy,
        containers: None,
        typography: None,
        geometry: None,
        notes,
    })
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
