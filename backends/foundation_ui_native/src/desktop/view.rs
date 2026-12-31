use std::{
    collections::{BTreeMap, BTreeSet},
    num::NonZeroU32,
    sync::Arc,
};

use super::DesktopError;
use crate::EventInput;
use foundation_ui::{
    gpui::NativeMenuCommand,
    shared::{
        slider::{SliderRange, SliderScale},
        tabs::REVEAL_TAB_FOCUS_CLASS,
        ui_base::CheckState,
    },
};
use foundation_ui_runtime::action::ActionRef;
use foundation_ui_wire::{
    drawing::{unpack_drawing, Drawing},
    vocab,
    writer::columnar_rows,
    Alignment, Axis, EventId, LengthT, LengthUnit, LiveMountT, MobileOperation, NodeKind,
    Operation, OwnedFrame, Place, PlacementKind, PropId, PropValueT, SelectorKind, SetPropT,
    SetTextT, TargetSelector, UiOperation, UiOperationT, WebOperation, WireLimits,
};

/// The validated root of a Foundation desktop view.
#[derive(Clone)]
pub struct DesktopView(DesktopNode);

pub(crate) struct DesktopUpdate {
    operations: Vec<DesktopOperation>,
    max_depth: usize,
}

enum DesktopOperation {
    Place(Box<Placement>),
    SetText(Box<SetTextT>),
    SetProp(Box<SetPropT>),
}

struct Placement {
    kind: PlacementKind,
    target: Selector,
    child: Option<Selector>,
    content: Option<DesktopNode>,
}

enum Selector {
    Receiving,
    Named(String),
    Typed { kind: NodeKind, name: String },
    Node(u32),
}

/// The flow of text and inline controls.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DesktopDirection {
    /// Start at the left edge.
    #[default]
    LeftToRight,
    /// Start at the right edge.
    RightToLeft,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum VirtualJump {
    Legacy(usize),
    Row(usize, u64),
    Center(usize, u64),
    Bottom(u64),
}

#[derive(Clone, Copy)]
pub(super) struct VirtualViewport {
    pub height: f32,
    pub total: usize,
    pub start: usize,
    pub end: usize,
    pub limit: usize,
    pub jump: Option<VirtualJump>,
}

/// A renderable node from a verified Foundation desktop view.
#[derive(Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The wire model has independent visibility and control state flags"
)]
pub struct DesktopNode {
    instance: Arc<()>,
    id: u32,
    name: Option<String>,
    label: Option<String>,
    language: Option<String>,
    direction: Option<DesktopDirection>,
    text: Option<String>,
    image_source: Option<String>,
    drawing: Option<Arc<Drawing>>,
    kind: NodeKind,
    axis: Axis,
    alignment: Option<Alignment>,
    spacing: Option<LengthT>,
    padding: Option<LengthT>,
    width: Option<LengthT>,
    height: Option<LengthT>,
    classes: Option<String>,
    hidden: bool,
    tap: Option<String>,
    change: Option<String>,
    viewport_action: Option<String>,
    submit: Option<String>,
    placeholder: Option<String>,
    parent: u32,
    enabled: bool,
    checked: bool,
    indeterminate: bool,
    slider_min: Option<u32>,
    slider_max: Option<u32>,
    slider_step: Option<NonZeroU32>,
    slider_scale: SliderScale,
    expanded: Option<bool>,
    tab_selected: Option<bool>,
    value: Option<String>,
    state: Vec<u8>,
    live: Option<LiveMountT>,
    children: Vec<DesktopNode>,
}

struct StagedNode {
    node: DesktopNode,
    children: Vec<u32>,
}

pub(super) fn set_live_region_accessibility(node: &mut accesskit::Node, priority: accesskit::Live) {
    node.set_role(if priority == accesskit::Live::Assertive {
        accesskit::Role::Alert
    } else {
        accesskit::Role::Status
    });
    node.set_live(priority);
    node.set_live_atomic();
}

fn focus_reveal_chain<'a>(
    node: &'a DesktopNode,
    focused_id: u32,
    chain: &mut Vec<(&'a DesktopNode, usize)>,
) -> bool {
    if node.id() == focused_id {
        return true;
    }
    let tracks_reveal = node.tracks_focus_reveal();
    for (index, child) in node
        .children()
        .iter()
        .filter(|child| !child.is_hidden())
        .enumerate()
    {
        if focus_reveal_chain(child, focused_id, chain) {
            if tracks_reveal {
                chain.push((node, index));
            }
            return true;
        }
    }
    false
}

impl DesktopView {
    /// Return visible popups attached to the named desktop control with this handle.
    #[must_use]
    pub fn anchored_popups(&self, anchor: u32) -> Vec<&DesktopNode> {
        let Some(anchor) = visible_node(self.root(), anchor).and_then(DesktopNode::name) else {
            return Vec::new();
        };
        self.popup_index()
            .get(anchor)
            .into_iter()
            .flatten()
            .filter_map(|id| visible_node(self.root(), *id))
            .collect()
    }

    pub(super) fn popup_index(&self) -> BTreeMap<String, Vec<u32>> {
        fn collect(node: &DesktopNode, index: &mut BTreeMap<String, Vec<u32>>) {
            if node.is_hidden() {
                return;
            }
            if let Some(anchor) = node.popup_anchor() {
                index.entry(anchor.to_owned()).or_default().push(node.id());
            }
            for child in node.children() {
                collect(child, index);
            }
        }
        let mut index = BTreeMap::new();
        collect(self.root(), &mut index);
        index
    }

    /// Decode one full-view message into renderable desktop nodes.
    ///
    /// # Errors
    ///
    /// Rejects unsupported operations or invalid tree topology.
    pub fn from_frame(frame: &OwnedFrame, limits: &WireLimits) -> Result<Self, DesktopError> {
        let update = DesktopUpdate::from_frame(frame, limits)?;
        if update.operations.len() != 1 {
            return Err(malformed("Expected one complete desktop view"));
        }
        let Some(DesktopOperation::Place(placement)) = update.operations.into_iter().next() else {
            return Err(malformed("Expected a full-view placement"));
        };
        if placement.kind != PlacementKind::FullView {
            return Err(malformed("Expected a full-view placement"));
        }
        placement
            .content
            .map(Self)
            .ok_or_else(|| malformed("Missing desktop view tree"))
    }

    /// Apply a frame to the current desktop view.
    ///
    /// # Errors
    ///
    /// Rejects unsupported operations and invalid layouts without changing the view.
    pub fn apply_frame(
        &mut self,
        frame: &OwnedFrame,
        limits: &WireLimits,
    ) -> Result<(), DesktopError> {
        self.apply(DesktopUpdate::from_frame(frame, limits)?, None)
    }

    /// Find all enclosing marked scroll regions and visible rows that contain a focused node,
    /// ordered from innermost to outermost.
    #[must_use]
    pub fn focus_reveal_chain(&self, focused_id: u32) -> Vec<(&DesktopNode, usize)> {
        if self.0.is_hidden() {
            return Vec::new();
        }
        let mut chain = Vec::new();
        focus_reveal_chain(&self.0, focused_id, &mut chain);
        chain
    }

    /// Find the marked scroll region and visible row that contain a focused node.
    #[must_use]
    pub fn focus_reveal_target(&self, focused_id: u32) -> Option<(&DesktopNode, usize)> {
        self.focus_reveal_chain(focused_id).into_iter().next()
    }

    /// Resolve a system menu action through its matching enabled command in the current frame.
    #[must_use]
    pub fn native_menu_action(&self, command: &NativeMenuCommand) -> Option<(&str, EventInput)> {
        let path = find_path(&self.0, &Selector::Named(command.target().to_owned()))?;
        let target = path
            .iter()
            .fold(&self.0, |node, &index| &node.children[index]);
        let (reference, input) = target.tap_action()?;
        (reference == command.reference() && input.value == command.value())
            .then_some((reference, input))
    }

    /// Project the mounted `AppMenuBar`, if present, into GPUI system menus.
    #[must_use]
    pub fn app_menu_bar_menus(&self) -> Option<Vec<gpui::Menu>> {
        let bar = find_by_class(&self.0, "app-menu-bar")?;
        let mut menus = Vec::new();
        collect_app_bar_menus(bar, &mut menus);
        Some(menus)
    }

    /// Project a visible `native-dropdown` popup into a native menu request.
    ///
    /// Returns `None` when the enclosing control does not carry `native-dropdown`,
    /// when the popup contains a search text field, or when no menu items exist.
    #[must_use]
    pub fn native_dropdown_request(
        &self,
        popup_id: u32,
    ) -> Option<super::native_picker::NativeMenuRequest> {
        let path = find_path(&self.0, &Selector::Node(popup_id))?;
        let mut current = &self.0;
        let mut has_native_dropdown =
            has_token(current, super::native_picker::NATIVE_DROPDOWN_CLASS);
        for &index in &path {
            if current.is_hidden() {
                return None;
            }
            current = &current.children[index];
            if has_token(current, super::native_picker::NATIVE_DROPDOWN_CLASS) {
                has_native_dropdown = true;
            }
        }
        let popup = current;
        if popup.is_hidden() || !has_native_dropdown {
            return None;
        }
        if has_token(popup, "menu-branch") || has_token(popup, "app-menu-subpopup") {
            return None;
        }
        let anchor = popup.popup_anchor()?.to_owned();
        if contains_text_field(popup) {
            return None;
        }

        let mut items = Vec::new();
        if has_token(popup, "menu-entries") || contains_menu_item(popup) {
            collect_dropdown_menu_entries(popup, &mut items);
        } else {
            collect_dropdown_option_items(popup, &mut items);
        }
        if items.is_empty() {
            return None;
        }

        let dismiss_action = find_cancel_action(popup).or_else(|| {
            find_path(&self.0, &Selector::Named(anchor.clone())).and_then(|anchor_path| {
                let node = anchor_path
                    .iter()
                    .fold(&self.0, |n, &index| &n.children[index]);
                node.tap_action().map(|(action, _)| action.to_owned())
            })
        });

        Some(super::native_picker::NativeMenuRequest {
            anchor,
            origin: (0.0, 0.0),
            items,
            dismiss_action,
        })
    }

    /// Resolve a keyboard shortcut token (such as `"primary-o"`) from the mounted `AppMenuBar`.
    #[must_use]
    pub(super) fn app_menu_shortcut_action(&self, stroke: &str) -> Option<(&str, EventInput)> {
        let bar = find_by_class(&self.0, "app-menu-bar")?;
        let class = format!("menu-shortcut-{stroke}");
        find_enabled_shortcut(bar, &class)
    }

    pub(crate) fn region_instance(&self, name: &str) -> Option<Arc<()>> {
        let path = find_path(&self.0, &Selector::Named(name.to_owned()))?;
        let node = path
            .iter()
            .fold(&self.0, |node, &index| &node.children[index]);
        (node.kind() == NodeKind::STACK).then(|| Arc::clone(&node.instance))
    }

    pub(crate) fn stream_mounts(&self) -> BTreeMap<u32, (Arc<()>, LiveMountT)> {
        let mut mounts = BTreeMap::new();
        let mut nodes = vec![&self.0];
        while let Some(node) = nodes.pop() {
            if let Some(mount) = &node.live {
                mounts.insert(node.id, (Arc::clone(&node.instance), mount.clone()));
            }
            nodes.extend(&node.children);
        }
        mounts
    }

    pub(crate) fn apply(
        &mut self,
        update: DesktopUpdate,
        receiving_mount: Option<u32>,
    ) -> Result<(), DesktopError> {
        if update.operations.is_empty() {
            return Ok(());
        }
        let mut next = self.clone();
        for operation in update.operations {
            match operation {
                DesktopOperation::Place(placement) => next.place(*placement, receiving_mount)?,
                DesktopOperation::SetText(row) => {
                    if let Some(node) = next.mounted_node(row.node_id) {
                        node.text = row.text;
                    }
                }
                DesktopOperation::SetProp(row) => {
                    if let Some(node) = next.mounted_node(row.node_id) {
                        set_property(node, row.prop, row.value)?;
                    }
                }
            }
        }
        let mut names = BTreeSet::new();
        validate_names(&next.0, &mut names, update.max_depth)?;
        self.0 = next.0;
        Ok(())
    }

    fn mounted_node(&mut self, id: u32) -> Option<&mut DesktopNode> {
        // Live and action frames share the owning view's node identifiers.
        let path = find_path(&self.0, &Selector::Node(id))?;
        Some(at_path(&mut self.0, &path))
    }

    fn place(
        &mut self,
        placement: Placement,
        receiving_mount: Option<u32>,
    ) -> Result<(), DesktopError> {
        if placement.kind == PlacementKind::FullView {
            let mut content = placement
                .content
                .ok_or_else(|| malformed("Missing desktop view tree"))?;
            if let Some(id) = receiving_mount {
                let path = find_path(&self.0, &Selector::Node(id))
                    .ok_or_else(|| malformed("Missing desktop receiving mount"))?;
                let mount = at_path(&mut self.0, &path);
                content.parent = mount.id;
                mount.children = vec![content];
            } else {
                self.0 = content;
            }
            return Ok(());
        }
        let target = match (&placement.target, receiving_mount) {
            (Selector::Receiving, Some(id)) => Selector::Node(id),
            _ => placement.target,
        };
        let mut path = find_path(&self.0, &target)
            .ok_or_else(|| malformed("Missing desktop placement target"))?;
        if placement.kind == PlacementKind::Remove {
            let index = path
                .pop()
                .ok_or_else(|| malformed("Cannot remove the desktop root"))?;
            at_path(&mut self.0, &path).children.remove(index);
            return Ok(());
        }
        let mut content = placement
            .content
            .ok_or_else(|| malformed("Missing desktop placement tree"))?;
        let target = at_path(&mut self.0, &path);
        if placement.kind == PlacementKind::Swap {
            // A named control keeps its node identity and focus when only its properties change.
            if target.is_text_field()
                && target.kind == content.kind
                && target.name.as_deref().is_some()
                && target.name == content.name
            {
                target.classes = content.classes;
                target.placeholder = content.placeholder;
                target.label = content.label;
                target.language = content.language;
                target.direction = content.direction;
                target.enabled = content.enabled;
                target.hidden = content.hidden;
                target.width = content.width;
                target.height = content.height;
                if content.value.is_some() {
                    target.value = content.value;
                }
                return Ok(());
            }
            content.parent = target.parent;
            *target = content;
            return Ok(());
        }
        if !is_container(target.kind) {
            return Err(malformed("Only a container accepts placed child controls"));
        }
        let child = placement
            .child
            .as_ref()
            .map(|selector| {
                target
                    .children
                    .iter()
                    .position(|child| matches_selector(child, selector))
                    .ok_or_else(|| malformed("Missing desktop placement child"))
            })
            .transpose()?;
        let index = match placement.kind {
            PlacementKind::Before => child.unwrap_or(0),
            PlacementKind::After => child.map_or(target.children.len(), |index| index + 1),
            _ => target.children.len(),
        };
        content.parent = target.id;
        target.children.insert(index, content);
        Ok(())
    }
}

impl DesktopUpdate {
    pub(crate) fn from_frame(
        frame: &OwnedFrame,
        limits: &WireLimits,
    ) -> Result<Self, DesktopError> {
        let frame = frame.view();
        let body = frame
            .kind_as_frame_message()
            .ok_or_else(|| malformed("Expected a message frame"))?;
        let messages = body
            .messages()
            .ok_or_else(|| malformed("Missing view messages"))?;
        let mut operations = Vec::new();
        for message in messages {
            if message.control().is_some() || message.data().is_some() {
                return Err(DesktopError::Unsupported {
                    operation: "Desktop view cannot display control or data messages",
                });
            }
            let operation = message
                .operation()
                .ok_or_else(|| malformed("Missing view operation"))?;
            check_platform(operation)?;
            if let Some(place) = operation.ui_as_place() {
                operations.push(DesktopOperation::Place(Box::new(decode_placement(
                    place, limits,
                )?)));
            } else if operation.ui_type() != UiOperation::NONE {
                operations.push(decode_mutation(operation.unpack().ui)?);
            } else if operation.columnar().is_none() {
                return Err(malformed("Missing desktop view operation"));
            }
            if let Some(batch) = operation.columnar() {
                for row in columnar_rows(batch).map_err(|error| malformed(error.to_string()))? {
                    operations.push(decode_mutation(row)?);
                }
            }
        }
        Ok(Self {
            operations,
            max_depth: limits.depth(),
        })
    }

    pub(crate) fn has_full_view(&self) -> bool {
        self.operations.iter().any(|operation| {
            matches!(operation, DesktopOperation::Place(place) if place.kind == PlacementKind::FullView)
        })
    }
}

fn decode_mutation(row: UiOperationT) -> Result<DesktopOperation, DesktopError> {
    match row {
        UiOperationT::SetText(value) if value.node_id != 0 => Ok(DesktopOperation::SetText(value)),
        UiOperationT::SetProp(value) if value.node_id != 0 => Ok(DesktopOperation::SetProp(value)),
        UiOperationT::SetText(_) | UiOperationT::SetProp(_) => Err(malformed(
            "A desktop update requires a nonzero node identifier",
        )),
        _ => Err(DesktopError::Unsupported {
            operation: "Expected a desktop placement, text update or property update",
        }),
    }
}

fn decode_placement(place: Place<'_>, limits: &WireLimits) -> Result<Placement, DesktopError> {
    let kind = place.kind();
    if !matches!(
        kind,
        PlacementKind::FullView
            | PlacementKind::Append
            | PlacementKind::Before
            | PlacementKind::After
            | PlacementKind::Swap
            | PlacementKind::Remove
    ) {
        return Err(malformed("Unknown desktop placement"));
    }
    let target = if kind == PlacementKind::FullView {
        if place.target().is_some() {
            return Err(malformed("A full view uses the receiving window or region"));
        }
        Selector::Receiving
    } else {
        decode_selector(
            place
                .target()
                .ok_or_else(|| malformed("Missing desktop placement target"))?,
        )?
    };
    let child = place.child().map(decode_selector).transpose()?;
    if child.is_some() && !matches!(kind, PlacementKind::Before | PlacementKind::After) {
        return Err(malformed("Only Before and After use a placement child"));
    }
    let content = if kind == PlacementKind::Remove {
        if place.root_node() != 0 || place.operations().is_some_and(|ops| !ops.is_empty()) {
            return Err(malformed("Remove cannot include desktop content"));
        }
        None
    } else {
        Some(decode_tree(place, limits)?)
    };
    Ok(Placement {
        kind,
        target,
        child,
        content,
    })
}

fn decode_selector(target: TargetSelector<'_>) -> Result<Selector, DesktopError> {
    match target.kind() {
        SelectorKind::Receiving => Ok(Selector::Receiving),
        SelectorKind::NodeId if target.node_id() != 0 => Ok(Selector::Node(target.node_id())),
        SelectorKind::Id | SelectorKind::View => target
            .text()
            .filter(|name| vocab::valid_name(name))
            .map(|name| Selector::Named(name.to_owned()))
            .ok_or_else(|| malformed("Invalid desktop placement name")),
        SelectorKind::TypedId => target
            .text()
            .and_then(|value| value.split_once('#'))
            .filter(|(_, name)| vocab::valid_name(name))
            .and_then(|(tag, name)| {
                vocab::portable_kind(tag).map(|kind| Selector::Typed {
                    kind,
                    name: name.to_owned(),
                })
            })
            .ok_or_else(|| malformed("Invalid desktop typed placement target")),
        _ => Err(DesktopError::Unsupported {
            operation: "Desktop placement requires a receiving, named or wire target",
        }),
    }
}

fn decode_tree(place: Place<'_>, limits: &WireLimits) -> Result<DesktopNode, DesktopError> {
    let mut nodes = BTreeMap::new();
    let operations = place
        .operations()
        .ok_or_else(|| malformed("Missing full-view operations"))?;
    for operation in operations {
        check_platform(operation)?;
        if operation.ui_type() != UiOperation::NONE {
            apply(&mut nodes, operation.unpack().ui)?;
        }
        if let Some(batch) = operation.columnar() {
            for row in columnar_rows(batch).map_err(|error| malformed(error.to_string()))? {
                apply(&mut nodes, row)?;
            }
        } else if operation.ui_type() == UiOperation::NONE {
            return Err(malformed("Empty full-view operation"));
        }
    }

    let root = build(&mut nodes, place.root_node(), 0, limits.depth())?;
    if !nodes.is_empty() {
        return Err(malformed("The full view contains detached nodes"));
    }
    let mut names = BTreeSet::new();
    validate_names(&root, &mut names, limits.depth())?;
    Ok(root)
}

fn matches_selector(node: &DesktopNode, selector: &Selector) -> bool {
    match selector {
        Selector::Receiving => true,
        Selector::Named(name) => node.name() == Some(name),
        Selector::Typed { kind, name } => node.kind() == *kind && node.name() == Some(name),
        Selector::Node(id) => node.id == *id,
    }
}

fn visible_node(node: &DesktopNode, id: u32) -> Option<&DesktopNode> {
    if node.is_hidden() {
        return None;
    }
    if node.id() == id {
        return Some(node);
    }
    node.children()
        .iter()
        .find_map(|child| visible_node(child, id))
}

fn find_path(root: &DesktopNode, selector: &Selector) -> Option<Vec<usize>> {
    fn visit(root: &DesktopNode, selector: &Selector, path: &mut Vec<usize>) -> bool {
        if matches_selector(root, selector) {
            return true;
        }
        for (index, child) in root.children.iter().enumerate() {
            path.push(index);
            if visit(child, selector, path) {
                return true;
            }
            path.pop();
        }
        false
    }
    let mut path = Vec::new();
    visit(root, selector, &mut path).then_some(path)
}

fn at_path<'a>(root: &'a mut DesktopNode, path: &[usize]) -> &'a mut DesktopNode {
    path.iter()
        .fold(root, |node, &index| &mut node.children[index])
}

fn malformed(detail: impl Into<String>) -> DesktopError {
    DesktopError::Frame {
        detail: detail.into(),
    }
}

fn check_platform(operation: Operation<'_>) -> Result<(), DesktopError> {
    if operation.mobile_type() != MobileOperation::NONE {
        return Err(DesktopError::Unsupported {
            operation: "Mobile operation",
        });
    }
    // The shared lowering adds web-only bookkeeping to some portable nodes.
    // Native frames discard that metadata before reaching this host.
    if operation.web_type() != WebOperation::NONE {
        return Err(DesktopError::Unsupported {
            operation: "Web operation",
        });
    }
    if operation.ui_type().variant_name().is_none() {
        return Err(malformed("Unknown view operation"));
    }
    Ok(())
}

fn register_node(
    nodes: &mut BTreeMap<u32, StagedNode>,
    id: u32,
    kind: NodeKind,
    live: Option<LiveMountT>,
) -> Result<(), DesktopError> {
    if id == 0 || nodes.contains_key(&id) {
        return Err(malformed("Duplicate or empty node identifier"));
    }
    nodes.insert(
        id,
        StagedNode {
            node: DesktopNode {
                instance: Arc::new(()),
                id,
                name: None,
                label: None,
                language: None,
                direction: None,
                text: None,
                image_source: None,
                drawing: None,
                kind,
                axis: Axis::Vertical,
                alignment: None,
                spacing: None,
                padding: None,
                width: None,
                height: None,
                classes: None,
                hidden: false,
                tap: None,
                change: None,
                viewport_action: None,
                submit: None,
                placeholder: None,
                parent: 0,
                enabled: true,
                checked: false,
                indeterminate: false,
                slider_min: None,
                slider_max: None,
                slider_step: None,
                slider_scale: SliderScale::default(),
                expanded: None,
                tab_selected: None,
                value: None,
                state: Vec::new(),
                live,
                children: Vec::new(),
            },
            children: Vec::new(),
        },
    );
    Ok(())
}

#[expect(
    clippy::too_many_lines,
    reason = "Validate and apply each wire operation to the same staged node map"
)]
fn apply(
    nodes: &mut BTreeMap<u32, StagedNode>,
    operation: UiOperationT,
) -> Result<(), DesktopError> {
    match operation {
        UiOperationT::CreateNode(node) => {
            if !matches!(
                node.kind,
                NodeKind::STACK
                    | NodeKind::TEXT
                    | NodeKind::IMAGE
                    | NodeKind::DRAWING_SURFACE
                    | NodeKind::SCROLL
                    | NodeKind::NAVIGATION_TITLE
                    | NodeKind::SHEET_TITLE
                    | NodeKind::BUTTON
                    | NodeKind::TOGGLE
                    | NodeKind::CHECKBOX
                    | NodeKind::RADIO
                    | NodeKind::TOGGLE_BUTTON
                    | NodeKind::TEXTAREA
                    | NodeKind::TOOLBAR
                    | NodeKind::SLIDER
                    | NodeKind::SELECT
                    | NodeKind::COMBOBOX
                    | NodeKind::COMMAND
                    | NodeKind::RANGE_SLIDER
                    | NodeKind::TEXT_INPUT
                    | NodeKind::SEARCH_INPUT
                    | NodeKind::SUBMIT_BUTTON
                    | NodeKind::CANCEL_BUTTON
                    | NodeKind::SEGMENTED_CONTROL
                    | NodeKind::LIST
                    | NodeKind::OVERLAY
                    | NodeKind::MODAL
            ) {
                return Err(DesktopError::Unsupported {
                    operation: node.kind.variant_name().unwrap_or("Unknown node kind"),
                });
            }
            register_node(nodes, node.node_id, node.kind, None)?;
        }
        UiOperationT::LiveMount(mount) => {
            register_node(nodes, mount.node_id, NodeKind::STACK, Some(*mount))?;
        }
        UiOperationT::SetText(row) => {
            let node = &mut find(nodes, row.node_id)?.node;
            node.text = row.text;
        }
        UiOperationT::SetProp(row) => {
            set_property(&mut find(nodes, row.node_id)?.node, row.prop, row.value)?;
        }
        UiOperationT::AttachState(row) => {
            find(nodes, row.root_node)?.node.state = row
                .state
                .ok_or_else(|| malformed("Missing action state bytes"))?;
        }
        UiOperationT::BindAction(row) => {
            let node = &mut find(nodes, row.node_id)?.node;
            let reference = row.action.ok_or_else(|| malformed("Missing action"))?;
            ActionRef::parse(&reference).map_err(|_| malformed("Invalid action reference"))?;
            match (node.kind, row.event) {
                (
                    NodeKind::BUTTON
                    | NodeKind::STACK
                    | NodeKind::SUBMIT_BUTTON
                    | NodeKind::CANCEL_BUTTON
                    | NodeKind::RADIO,
                    EventId::TAP,
                ) => {
                    node.tap = Some(reference);
                }
                (
                    NodeKind::STACK
                    | NodeKind::DRAWING_SURFACE
                    | NodeKind::TEXT_INPUT
                    | NodeKind::SEARCH_INPUT
                    | NodeKind::TOGGLE
                    | NodeKind::CHECKBOX
                    | NodeKind::TOGGLE_BUTTON
                    | NodeKind::TEXTAREA
                    | NodeKind::SLIDER,
                    EventId::CHANGE,
                ) => {
                    node.change = Some(reference);
                }
                (NodeKind::SCROLL, EventId::SCROLL_VIEWPORT) => {
                    node.viewport_action = Some(reference);
                }
                (
                    NodeKind::TEXT_INPUT | NodeKind::SEARCH_INPUT | NodeKind::TEXTAREA,
                    EventId::SUBMIT,
                ) => node.submit = Some(reference),
                _ => {
                    return Err(DesktopError::Unsupported {
                        operation: "Invalid action binding for this desktop control",
                    });
                }
            }
        }
        UiOperationT::AppendChild(row) => {
            let kind = find(nodes, row.child_id)?.node.kind;
            let parent = find(nodes, row.parent_id)?;
            if parent.node.kind == NodeKind::RADIO {
                if !matches!(kind, NodeKind::TEXT | NodeKind::IMAGE) || !parent.children.is_empty()
                {
                    return Err(malformed(
                        "A radio accepts only one text description or one icon",
                    ));
                }
            } else if parent.node.kind == NodeKind::TOGGLE_BUTTON {
                if !matches!(kind, NodeKind::IMAGE | NodeKind::DRAWING_SURFACE) {
                    return Err(malformed(
                        "A toggle button accepts only image or drawing surface icons",
                    ));
                }
            } else if !is_container(parent.node.kind) {
                return Err(malformed("Only a container can contain child controls"));
            }
            parent.children.push(row.child_id);
        }
        _ => {
            return Err(DesktopError::Unsupported {
                operation: "Unsupported desktop node construction",
            });
        }
    }
    Ok(())
}

fn is_container(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::STACK
            | NodeKind::SCROLL
            | NodeKind::OVERLAY
            | NodeKind::MODAL
            | NodeKind::SEGMENTED_CONTROL
            | NodeKind::LIST
            | NodeKind::TOOLBAR
            | NodeKind::SELECT
            | NodeKind::COMBOBOX
            | NodeKind::COMMAND
            | NodeKind::RANGE_SLIDER
    )
}

#[expect(
    clippy::too_many_lines,
    reason = "The match validates each wire property and assigns its corresponding node field"
)]
fn set_property(
    node: &mut DesktopNode,
    property: PropId,
    value: PropValueT,
) -> Result<(), DesktopError> {
    match (property, value) {
        (PropId::ID, PropValueT::Text(value)) => {
            let name = value
                .v
                .filter(|name| vocab::valid_name(name))
                .ok_or_else(|| malformed("Invalid named element identifier"))?;
            node.name = Some(name);
        }
        (PropId::A11Y_LABEL, PropValueT::Text(value)) => node.label = value.v,
        (PropId::LANG, PropValueT::Text(value)) => node.language = value.v,
        (PropId::DIR, PropValueT::Text(value)) => {
            node.direction = Some(match value.v.as_deref() {
                Some("ltr") => DesktopDirection::LeftToRight,
                Some("rtl") => DesktopDirection::RightToLeft,
                _ => return Err(malformed("Invalid desktop reading direction")),
            });
        }
        (PropId::SOURCE, PropValueT::Text(value)) if node.kind == NodeKind::IMAGE => {
            node.image_source = value.v;
        }
        (PropId::DRAWING, PropValueT::Drawing(value)) if node.kind == NodeKind::DRAWING_SURFACE => {
            node.drawing = Some(Arc::new(
                unpack_drawing(&value).ok_or_else(|| malformed("Invalid drawing geometry"))?,
            ));
        }
        (PropId::AXIS, PropValueT::Axis(value))
            if matches!(value.v, Axis::Vertical | Axis::Horizontal) =>
        {
            node.axis = value.v;
        }
        (PropId::ALIGN, PropValueT::Alignment(value)) => node.alignment = Some(value.v),
        (PropId::SPACING | PropId::PADDING, PropValueT::Length(value)) => {
            let length = value
                .v
                .filter(|length| {
                    length.value.is_finite()
                        && length.value >= 0.0
                        && matches!(length.unit, LengthUnit::Point | LengthUnit::Percent)
                })
                .ok_or_else(|| malformed("Invalid layout spacing or padding"))?;
            if property == PropId::SPACING {
                node.spacing = Some(length);
            } else {
                node.padding = Some(length);
            }
        }
        (PropId::WIDTH | PropId::HEIGHT, PropValueT::Length(value)) => {
            let length = value
                .v
                .filter(|length| {
                    length.value.is_finite()
                        && length.value >= 0.0
                        && matches!(
                            length.unit,
                            LengthUnit::Point | LengthUnit::Percent | LengthUnit::Auto
                        )
                })
                .ok_or_else(|| malformed("Invalid layout length"))?;
            if property == PropId::WIDTH {
                node.width = Some(length);
            } else {
                node.height = Some(length);
            }
        }
        (PropId::UTILITY_CLASSES, PropValueT::Text(value)) => node.classes = value.v,
        (PropId::HIDDEN, PropValueT::Bool(value)) => node.hidden = value.v,
        (PropId::ENABLED, PropValueT::Bool(value)) => node.enabled = value.v,
        (PropId::CHECKED, PropValueT::Bool(value))
            if matches!(
                node.kind,
                NodeKind::TOGGLE | NodeKind::CHECKBOX | NodeKind::RADIO | NodeKind::TOGGLE_BUTTON
            ) =>
        {
            node.checked = value.v;
        }
        (PropId::INDETERMINATE, PropValueT::Bool(value)) if node.kind == NodeKind::CHECKBOX => {
            node.indeterminate = value.v;
        }
        (PropId::CHECKED, PropValueT::Bool(value)) if node.kind == NodeKind::BUTTON => {
            node.tab_selected = Some(value.v);
        }
        (PropId::RANGE_MIN | PropId::RANGE_MAX | PropId::RANGE_STEP, PropValueT::Text(value))
            if matches!(node.kind, NodeKind::SLIDER | NodeKind::RANGE_SLIDER) =>
        {
            let number = value
                .v
                .as_deref()
                .and_then(|text| text.parse::<u32>().ok())
                .ok_or_else(|| malformed("Invalid slider bound or step"))?;
            match property {
                PropId::RANGE_MIN => node.slider_min = Some(number),
                PropId::RANGE_MAX => node.slider_max = Some(number),
                _ => {
                    node.slider_step = Some(
                        NonZeroU32::new(number)
                            .ok_or_else(|| malformed("Slider step must be positive"))?,
                    );
                }
            }
        }
        (PropId::SLIDER_SCALE, PropValueT::Text(value))
            if matches!(node.kind, NodeKind::SLIDER | NodeKind::RANGE_SLIDER) =>
        {
            node.slider_scale = value
                .v
                .as_deref()
                .and_then(SliderScale::from_name)
                .ok_or_else(|| malformed("Unknown slider scale"))?;
        }
        (PropId::EXPANDED, PropValueT::Bool(value))
            if matches!(
                node.kind,
                NodeKind::BUTTON | NodeKind::SELECT | NodeKind::COMBOBOX | NodeKind::COMMAND
            ) =>
        {
            node.expanded = Some(value.v);
        }
        (PropId::VALUE, PropValueT::Text(value))
            if matches!(
                node.kind,
                NodeKind::BUTTON
                    | NodeKind::STACK
                    | NodeKind::DRAWING_SURFACE
                    | NodeKind::TEXT_INPUT
                    | NodeKind::SEARCH_INPUT
                    | NodeKind::TEXTAREA
                    | NodeKind::CANCEL_BUTTON
                    | NodeKind::RADIO
                    | NodeKind::SLIDER
                    | NodeKind::SELECT
                    | NodeKind::COMBOBOX
                    | NodeKind::COMMAND
            ) =>
        {
            node.value = value.v;
        }
        (PropId::PLACEHOLDER, PropValueT::Text(value)) if node.is_text_field() => {
            node.placeholder = value.v;
        }
        (prop, _) => {
            return Err(DesktopError::Unsupported {
                operation: prop.variant_name().unwrap_or("Unknown node property"),
            });
        }
    }
    Ok(())
}

fn find(nodes: &mut BTreeMap<u32, StagedNode>, id: u32) -> Result<&mut StagedNode, DesktopError> {
    nodes
        .get_mut(&id)
        .ok_or_else(|| malformed(format!("Unknown view node {id}")))
}

fn build(
    nodes: &mut BTreeMap<u32, StagedNode>,
    id: u32,
    parent: u32,
    depth: usize,
) -> Result<DesktopNode, DesktopError> {
    if depth == 0 {
        return Err(malformed("Desktop view exceeds the wire depth limit"));
    }
    let StagedNode { mut node, children } = nodes
        .remove(&id)
        .ok_or_else(|| malformed("Missing or multiply attached view node"))?;
    node.parent = parent;
    for child in children {
        node.children.push(build(nodes, child, id, depth - 1)?);
    }
    Ok(node)
}

fn validate_names<'a>(
    node: &'a DesktopNode,
    names: &mut BTreeSet<&'a str>,
    depth: usize,
) -> Result<(), DesktopError> {
    if depth == 0 {
        return Err(malformed("Desktop view exceeds the wire depth limit"));
    }
    if let Some(name) = node.name.as_deref() {
        if !names.insert(name) {
            return Err(malformed("Duplicate named element identifier"));
        }
    }
    for child in &node.children {
        validate_names(child, names, depth - 1)?;
    }
    Ok(())
}

impl DesktopView {
    /// The root node of this view.
    #[must_use]
    pub fn root(&self) -> &DesktopNode {
        &self.0
    }
}

impl DesktopNode {
    /// Keep the last painted content while the closing disclosure leaves the live tree.
    pub(super) fn detach_actions(&mut self) {
        self.tap = None;
        self.change = None;
        self.submit = None;
        self.viewport_action = None;
        for child in &mut self.children {
            child.detach_actions();
        }
    }

    pub(super) fn drawing(&self) -> Option<&Arc<Drawing>> {
        self.drawing.as_ref()
    }

    /// The internal Foundation wire identity.
    #[must_use]
    pub fn id(&self) -> u32 {
        self.id
    }

    /// The application-defined element name, if supplied.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The author-provided accessibility label, if supplied.
    #[must_use]
    pub fn label(&self) -> Option<&str> {
        self.label.as_deref()
    }

    /// Return the language declared on this node, if it has one.
    #[must_use]
    pub fn language(&self) -> Option<&str> {
        self.language.as_deref()
    }

    /// Return the declared direction. Children without one inherit it.
    #[must_use]
    pub fn direction(&self) -> Option<DesktopDirection> {
        self.direction
    }

    /// The text content for this element.
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        self.text.as_deref()
    }

    /// The resource key assigned to an image by its author.
    #[must_use]
    pub fn image_source(&self) -> Option<&str> {
        self.image_source.as_deref()
    }

    /// The Foundation node type.
    #[must_use]
    pub fn kind(&self) -> NodeKind {
        self.kind
    }

    /// The layout axis of a stack.
    #[must_use]
    pub fn axis(&self) -> Axis {
        self.axis
    }

    /// The cross-axis alignment of a stack.
    #[must_use]
    pub fn alignment(&self) -> Option<Alignment> {
        self.alignment
    }

    /// The space between the children of a stack.
    #[must_use]
    pub fn spacing(&self) -> Option<&LengthT> {
        self.spacing.as_ref()
    }

    /// Return the inset on all four sides of this node.
    #[must_use]
    pub fn padding(&self) -> Option<&LengthT> {
        self.padding.as_ref()
    }

    /// The requested element width.
    #[must_use]
    pub fn width(&self) -> Option<&LengthT> {
        self.width.as_ref()
    }

    /// The requested element height.
    #[must_use]
    pub fn height(&self) -> Option<&LengthT> {
        self.height.as_ref()
    }

    pub(super) fn popup_anchor(&self) -> Option<&str> {
        self.classes()
            .split_ascii_whitespace()
            .find_map(|class| class.strip_prefix("popup-anchor-"))
            .filter(|anchor| !anchor.is_empty() && self.name() != Some(*anchor))
    }

    /// The named theme utilities of this element.
    #[must_use]
    pub fn classes(&self) -> &str {
        self.classes.as_deref().unwrap_or_default()
    }

    /// Set the native role and announcement priority for a live status node.
    /// Return whether the node has a live region priority.
    pub fn apply_live_region_accessibility(&self, node: &mut accesskit::Node) -> bool {
        let Some(priority) = self.live_region_priority() else {
            return false;
        };
        set_live_region_accessibility(node, priority);
        true
    }

    pub(super) fn live_region_priority(&self) -> Option<accesskit::Live> {
        if self.kind != NodeKind::TEXT {
            return None;
        }
        self.classes()
            .split_whitespace()
            .rev()
            .find_map(|class| match class {
                "live-region-polite" => Some(accesskit::Live::Polite),
                "live-region-assertive" => Some(accesskit::Live::Assertive),
                _ => None,
            })
    }

    pub(super) fn preserves_viewport(&self) -> bool {
        self.kind() == NodeKind::SCROLL
            && self
                .classes()
                .split_ascii_whitespace()
                .any(|class| class == foundation_ui::shared::rows::PRESERVE_VIEWPORT_CLASS)
    }

    /// The registered viewport action for an enabled scroll region.
    #[must_use]
    pub fn viewport_action(&self) -> Option<&str> {
        self.viewport_action.as_deref().filter(|_| self.enabled)
    }

    pub(super) fn viewport_event(&self, value: String) -> EventInput {
        EventInput {
            node_id: self.id,
            event_name: "viewport".to_owned(),
            value,
            checked: false,
            parent_node: self.parent,
            state: self.state.clone(),
        }
    }

    pub(super) fn virtual_viewport(&self) -> Option<VirtualViewport> {
        use foundation_ui::shared::rows::{
            VIRTUAL_BOTTOM_CLASS, VIRTUAL_CENTER_CLASS, VIRTUAL_JUMP_CLASS, VIRTUAL_VIEWPORT_CLASS,
        };

        self.viewport_action()?;
        let classes = self.classes();
        let settings = classes
            .split_ascii_whitespace()
            .find_map(|class| class.strip_prefix(VIRTUAL_VIEWPORT_CLASS))?;
        let mut parts = settings.split('-');
        let height = parts.next()?.parse::<u32>().ok()?;
        let total = parts.next()?.parse().ok()?;
        let start = parts.next()?.parse().ok()?;
        let end = parts.next()?.parse().ok()?;
        let limit = parts.next()?.parse().ok()?;
        if parts.next().is_some() || height == 0 || limit == 0 || start > end || end > total {
            return None;
        }
        let jump = classes.split_ascii_whitespace().find_map(|class| {
            if let Some(rest) = class.strip_prefix(VIRTUAL_CENTER_CLASS) {
                let (row, generation) = rest.split_once('-')?;
                return Some(VirtualJump::Center(
                    row.parse().ok()?,
                    generation.parse().ok()?,
                ));
            }
            if let Some(rest) = class.strip_prefix(VIRTUAL_BOTTOM_CLASS) {
                return Some(VirtualJump::Bottom(rest.parse().ok()?));
            }
            if let Some(rest) = class.strip_prefix(VIRTUAL_JUMP_CLASS) {
                if let Some((row, generation)) = rest.split_once('-') {
                    return Some(VirtualJump::Row(
                        row.parse().ok()?,
                        generation.parse().ok()?,
                    ));
                }
                return Some(VirtualJump::Legacy(rest.parse().ok()?));
            }
            None
        });
        #[expect(
            clippy::cast_precision_loss,
            reason = "The integer row height is expressed in GPUI pixel coordinates"
        )]
        let height = height as f32;
        Some(VirtualViewport {
            height,
            total,
            start,
            end,
            limit,
            jump,
        })
    }

    pub(super) fn viewport_rows(&self) -> impl Iterator<Item = &Self> {
        self.children()
            .iter()
            .filter(|child| !child.is_hidden() && child.popup_anchor().is_none())
    }

    pub(super) fn tracks_focus_reveal(&self) -> bool {
        self.kind == NodeKind::SCROLL
            && self
                .classes()
                .split_whitespace()
                .any(|class| class == REVEAL_TAB_FOCUS_CLASS)
    }

    /// Whether the element is hidden.
    #[must_use]
    pub fn is_hidden(&self) -> bool {
        self.hidden
    }

    /// The registered tap action and its event input for an enabled control.
    #[must_use]
    pub fn tap_action(&self) -> Option<(&str, EventInput)> {
        let reference = self.tap.as_deref().filter(|_| {
            self.enabled
                && (self.kind != NodeKind::RADIO
                    || !self.checked
                    || super::keyboard::has_class(self, "rating-star")
                    || super::keyboard::has_class(self, "kit-alert-choice"))
        })?;
        Some((
            reference,
            EventInput {
                node_id: self.id,
                event_name: "tap".to_owned(),
                value: self.value.clone().unwrap_or_default(),
                checked: false,
                parent_node: self.parent,
                state: self.state.clone(),
            },
        ))
    }

    /// The registered change action for an enabled control.
    #[must_use]
    pub fn change_action(&self) -> Option<&str> {
        self.change.as_deref().filter(|_| self.enabled)
    }

    /// The change action and next value for an enabled switch.
    #[must_use]
    pub fn switch_action(&self) -> Option<(&str, EventInput)> {
        if self.kind != NodeKind::TOGGLE {
            return None;
        }
        self.checked_change(!self.checked)
    }

    /// The committed state of a checkbox.
    #[must_use]
    pub fn checkbox_state(&self) -> Option<CheckState> {
        if self.kind != NodeKind::CHECKBOX {
            return None;
        }
        Some(match (self.indeterminate, self.checked) {
            (true, _) => CheckState::Indeterminate,
            (false, true) => CheckState::Checked,
            (false, false) => CheckState::Unchecked,
        })
    }

    /// The change action and next value for an enabled checkbox.
    #[must_use]
    pub fn checkbox_action(&self) -> Option<(&str, EventInput)> {
        self.checked_change(self.checkbox_state()?.activate() == CheckState::Checked)
    }

    fn checked_change(&self, checked: bool) -> Option<(&str, EventInput)> {
        let reference = self.change_action()?;
        Some((
            reference,
            EventInput {
                node_id: self.id,
                event_name: "change".to_owned(),
                value: checked.to_string(),
                checked,
                parent_node: self.parent,
                state: self.state.clone(),
            },
        ))
    }

    /// The change action and requested pressed state for a toggle button.
    #[must_use]
    pub fn toggle_action(&self) -> Option<(&str, EventInput)> {
        if self.kind != NodeKind::TOGGLE_BUTTON {
            return None;
        }
        self.checked_change(!self.checked)
    }

    /// Read the bounds and step of a slider with a valid range.
    #[must_use]
    pub fn slider_range(&self) -> Option<SliderRange> {
        SliderRange::including_fixed(self.slider_min?, self.slider_max?, self.slider_step?)
    }

    /// The scale used to map the slider value to the track.
    #[must_use]
    pub fn slider_scale(&self) -> SliderScale {
        self.slider_scale
    }

    /// Read the current slider value after range and step validation.
    #[must_use]
    pub fn slider_value(&self) -> Option<u32> {
        let range = self.slider_range()?;
        self.value()?.parse().ok().map(|value| range.snap(value))
    }

    /// Request a distinct, snapped value for an enabled slider.
    #[must_use]
    pub fn slider_action(&self, requested: u32) -> Option<(&str, EventInput)> {
        let value = self.slider_range()?.snap(requested);
        if self.slider_value()? == value {
            return None;
        }
        self.change_value_action(value.to_string())
    }

    #[must_use]
    pub fn change_value_action(&self, value: String) -> Option<(&str, EventInput)> {
        Some((
            self.change_action()?,
            EventInput {
                node_id: self.id,
                event_name: "change".into(),
                value,
                checked: false,
                parent_node: self.parent,
                state: self.state.clone(),
            },
        ))
    }

    pub(super) fn is_text_field(&self) -> bool {
        matches!(
            self.kind,
            NodeKind::TEXT_INPUT | NodeKind::SEARCH_INPUT | NodeKind::TEXTAREA
        )
    }

    /// Whether Enter adds a newline instead of submitting the current draft.
    #[must_use]
    pub fn inserts_newline_on_enter(&self) -> bool {
        self.kind == NodeKind::TEXTAREA && self.enabled && self.submit_action().is_none()
    }

    pub(super) fn text_input_event(&self, event_name: &str) -> EventInput {
        EventInput {
            node_id: self.id,
            event_name: event_name.to_owned(),
            value: String::new(),
            checked: false,
            parent_node: self.parent,
            state: self.state.clone(),
        }
    }

    /// The registered submit action for an enabled text field.
    #[must_use]
    pub fn submit_action(&self) -> Option<&str> {
        self.submit.as_deref().filter(|_| self.enabled)
    }

    /// Whether a tab button represents the selected item.
    #[must_use]
    pub fn tab_selected(&self) -> Option<bool> {
        self.tab_selected
    }

    /// Whether a choice control displays its list of options.
    #[must_use]
    pub fn is_expanded(&self) -> bool {
        self.expanded.unwrap_or(false)
    }

    /// Return the expanded state if the application supplied one.
    #[must_use]
    pub const fn expanded_state(&self) -> Option<bool> {
        self.expanded
    }

    /// Return the configured code length of a masked verification field.
    #[must_use]
    pub fn otp_length(&self) -> Option<std::num::NonZeroUsize> {
        self.is_masked_input()
            .then(|| {
                self.classes()
                    .split_ascii_whitespace()
                    .find_map(|class| class.strip_prefix("otp-length-")?.parse().ok())
            })
            .flatten()
    }

    /// Accept local digit entry and return the bound submit event only on completion.
    /// Partial digits stay in the caller's local field state.
    #[must_use]
    pub fn append_otp_digits(
        &self,
        current: &str,
        input: &str,
    ) -> Option<(String, Option<(&str, EventInput)>)> {
        let width = self.otp_length()?;
        let action = self.submit_action()?;
        let code = foundation_ui::shared::ui_base::append_code_digits(current, input, width)?;
        let completion = (code.len() == width.get()).then(|| {
            let mut event = self.text_input_event("submit");
            event.value.clone_from(&code);
            (action, event)
        });
        Some((code, completion))
    }

    /// Report whether the field must hide its current text from paint and accessibility.
    #[must_use]
    pub fn is_masked_input(&self) -> bool {
        self.is_text_field()
            && self
                .classes()
                .split_ascii_whitespace()
                .any(|class| class == "masked-input")
    }

    /// Return the visible field value for the current local edit, or for its mounted state.
    /// Masked input exposes one placeholder character per entered character.
    #[must_use]
    pub fn display_value<'a>(&'a self, local: Option<&'a str>) -> std::borrow::Cow<'a, str> {
        let value = local.or_else(|| self.value()).unwrap_or_default();
        if self.is_masked_input() {
            std::borrow::Cow::Owned("•".repeat(value.chars().count()))
        } else {
            std::borrow::Cow::Borrowed(value)
        }
    }

    /// The current text value of a text field or button.
    #[must_use]
    pub fn value(&self) -> Option<&str> {
        self.value.as_deref()
    }

    /// The placeholder text of a text field.
    #[must_use]
    pub fn placeholder(&self) -> Option<&str> {
        self.placeholder.as_deref()
    }

    /// Whether this node is enabled.
    #[must_use]
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Whether the switch is on.
    #[must_use]
    pub fn is_checked(&self) -> bool {
        self.checked
    }

    /// The internal parent identifier.
    #[must_use]
    pub fn parent(&self) -> u32 {
        self.parent
    }

    /// The child nodes, in render order.
    #[must_use]
    pub fn children(&self) -> &[Self] {
        &self.children
    }
}

fn has_token(node: &DesktopNode, token: &str) -> bool {
    node.classes()
        .split_ascii_whitespace()
        .any(|class| class == token)
}

fn find_by_class<'a>(node: &'a DesktopNode, class: &str) -> Option<&'a DesktopNode> {
    if has_token(node, class) {
        return Some(node);
    }
    node.children()
        .iter()
        .find_map(|child| find_by_class(child, class))
}

fn collect_app_bar_menus(node: &DesktopNode, out: &mut Vec<gpui::Menu>) {
    if has_token(node, "app-menu-group") {
        out.push(project_menu_node(node));
        return;
    }
    for child in node.children() {
        collect_app_bar_menus(child, out);
    }
}

fn project_menu_node(node: &DesktopNode) -> gpui::Menu {
    let trigger = node
        .children()
        .first()
        .filter(|child| has_token(child, "menu-trigger"));
    let title = node
        .label()
        .or_else(|| trigger.and_then(DesktopNode::text))
        .unwrap_or_default()
        .to_owned();
    let entries = node
        .children()
        .iter()
        .find(|child| has_token(child, "menu-entries"));
    let disabled = !node.is_enabled()
        || trigger.is_some_and(|button| !button.is_enabled())
        || entries.is_none_or(|container| container.children().is_empty());
    let items = entries.map_or_else(Vec::new, |container| {
        container
            .children()
            .iter()
            .filter_map(project_menu_entry)
            .collect()
    });
    gpui::Menu::new(title).disabled(disabled).items(items)
}

fn project_menu_entry(node: &DesktopNode) -> Option<gpui::MenuItem> {
    if has_token(node, "menu-separator") {
        return Some(gpui::MenuItem::separator());
    }
    if has_token(node, "menu") {
        return Some(gpui::MenuItem::submenu(project_menu_node(node)));
    }
    if has_token(node, "menu-item") {
        let label = node
            .text()
            .or_else(|| node.label())
            .unwrap_or_default()
            .to_owned();
        let name = node.name().unwrap_or_default().to_owned();
        let (reference, value) = match node.tap_action() {
            Some((action, input)) => (action.to_owned(), input.value),
            None => (String::new(), node.value().unwrap_or_default().to_owned()),
        };
        return Some(
            gpui::MenuItem::action(label, NativeMenuCommand::new(name, reference, value))
                .checked(node.tab_selected().unwrap_or(false))
                .disabled(!node.is_enabled()),
        );
    }
    None
}

fn find_enabled_shortcut<'a>(node: &'a DesktopNode, class: &str) -> Option<(&'a str, EventInput)> {
    if has_token(node, "menu-item") && has_token(node, class) {
        if let Some(action) = node.tap_action() {
            return Some(action);
        }
    }
    node.children()
        .iter()
        .find_map(|child| find_enabled_shortcut(child, class))
}

fn contains_text_field(node: &DesktopNode) -> bool {
    if node.is_hidden() {
        return false;
    }
    if node.is_text_field() {
        return true;
    }
    node.children().iter().any(contains_text_field)
}

fn contains_menu_item(node: &DesktopNode) -> bool {
    if node.is_hidden() {
        return false;
    }
    if has_token(node, "menu-item") {
        return true;
    }
    node.children().iter().any(contains_menu_item)
}

fn collect_dropdown_menu_entries(node: &DesktopNode, out: &mut Vec<gpui::MenuItem>) {
    for child in node.children() {
        if child.is_hidden() {
            continue;
        }
        if has_token(child, "menu-separator") || has_token(child, "kit-menu-rule") {
            out.push(gpui::MenuItem::separator());
            continue;
        }
        if let Some(item) = project_menu_entry(child) {
            out.push(item);
            continue;
        }
        collect_dropdown_menu_entries(child, out);
    }
}

fn collect_dropdown_option_items(node: &DesktopNode, out: &mut Vec<gpui::MenuItem>) {
    for child in node.children() {
        if child.is_hidden() || child.kind() == NodeKind::CANCEL_BUTTON {
            continue;
        }
        if has_token(child, "menu-separator") || has_token(child, "kit-menu-rule") {
            out.push(gpui::MenuItem::separator());
            continue;
        }
        if child.kind() == NodeKind::RADIO {
            let label = child
                .text()
                .or_else(|| child.label())
                .map(str::to_owned)
                .or_else(|| collect_visible_text(child))
                .unwrap_or_default();
            let name = child.name().unwrap_or_default().to_owned();
            let checked = child.is_checked() || child.tab_selected().unwrap_or(false);
            let (reference, value) = match child.tap_action() {
                Some((action, input)) => (action.to_owned(), input.value),
                None => (
                    child.tap.clone().unwrap_or_default(),
                    child.value().unwrap_or_default().to_owned(),
                ),
            };
            out.push(
                gpui::MenuItem::action(label, NativeMenuCommand::new(name, reference, value))
                    .checked(checked)
                    .disabled(!child.is_enabled()),
            );
            continue;
        }
        if child.kind() == NodeKind::BUTTON {
            if let Some((action, input)) = child.tap_action() {
                let label = child
                    .text()
                    .or_else(|| child.label())
                    .map(str::to_owned)
                    .or_else(|| collect_visible_text(child))
                    .unwrap_or_default();
                let name = child.name().unwrap_or_default().to_owned();
                let checked = child.tab_selected().unwrap_or(false) || child.is_checked();
                out.push(
                    gpui::MenuItem::action(
                        label,
                        NativeMenuCommand::new(name, action.to_owned(), input.value),
                    )
                    .checked(checked)
                    .disabled(!child.is_enabled()),
                );
                continue;
            }
        }
        collect_dropdown_option_items(child, out);
    }
}

fn collect_visible_text(node: &DesktopNode) -> Option<String> {
    if node.is_hidden() {
        return None;
    }
    if let Some(text) = node.text().filter(|text| !text.is_empty()) {
        return Some(text.to_owned());
    }
    for child in node.children() {
        if let Some(text) = collect_visible_text(child) {
            return Some(text);
        }
    }
    None
}

fn find_cancel_action(node: &DesktopNode) -> Option<String> {
    if node.is_hidden() {
        return None;
    }
    if node.kind() == NodeKind::CANCEL_BUTTON {
        return node.tap_action().map(|(action, _)| action.to_owned());
    }
    node.children().iter().find_map(find_cancel_action)
}
