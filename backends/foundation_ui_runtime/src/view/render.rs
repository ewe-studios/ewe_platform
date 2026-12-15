use foundation_ui_traits::{AttrName, Html};
use foundation_ui_wire::{
    NodeKind, PlaceT, PropId, PropValueT, SelectorKind, TargetSelectorT, UiOperationT,
};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

use super::lower::{append, attr, attribute, build, refresh_properties, Layout, Tree};
use super::{LowerError, LowerOptions, PlacementKind, TokenTable};
use crate::action::{ActionError, ActionReceiver, ActionResult, Context, Interaction};
use foundation_errstacks::ErrorTrace;

mod replace;

/// Allocates a contiguous range of identifiers in one mounted view.
pub trait NodeIdAllocator: Send + Sync {
    /// Returns the first identifier in a fresh range with the given size and minimum.
    ///
    /// # Errors
    /// Returns an error if the range cannot fit in the view.
    fn reserve(&self, minimum: u32, count: u32) -> Result<u32, LowerError>;
}

// Hosts reserve identifiers below this floor for the receiving view.
const FIRST_MOUNTED_NODE: u32 = 3;

struct Sequence {
    next: Mutex<u64>,
    last: u32,
}

impl NodeIdAllocator for Sequence {
    fn reserve(&self, minimum: u32, count: u32) -> Result<u32, LowerError> {
        let mut next = self
            .next
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let first = (*next).max(u64::from(minimum));
        let end = first + u64::from(count);
        if first > u64::from(u32::MAX) || end > u64::from(self.last) + 1 {
            return Err(LowerError::IdOverflow);
        }
        *next = end;
        u32::try_from(first).map_err(|_| LowerError::IdOverflow)
    }
}

/// The allocator shared by producers that write into one mounted view.
#[derive(Clone)]
pub struct ViewIds(Arc<dyn NodeIdAllocator>);

impl ViewIds {
    /// Reserve disjoint node identifiers for the server and host that share one view.
    #[must_use]
    pub fn for_origin(origin: crate::action::Origin) -> Self {
        let split = 1_u32 << 31;
        match origin {
            crate::action::Origin::Server => Self::range(1, split - 1),
            crate::action::Origin::Host => Self::range(split, u32::MAX),
        }
    }

    /// Starts a monotonically increasing range at `first`.
    #[must_use]
    pub fn new(first: u32) -> Self {
        Self::range(first, u32::MAX)
    }

    /// Reserves identifiers within the inclusive bounds that the host assigns to this producer.
    #[must_use]
    pub fn range(first: u32, last: u32) -> Self {
        Self(Arc::new(Sequence {
            next: Mutex::new(u64::from(first)),
            last,
        }))
    }

    /// Uses a host allocator, for example one shared by several server replicas.
    #[must_use]
    pub fn with_allocator(allocator: Arc<dyn NodeIdAllocator>) -> Self {
        Self(allocator)
    }
}

impl Default for ViewIds {
    fn default() -> Self {
        Self::new(1)
    }
}

/// A mounted node or a selector understood by a web renderer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Node(u32),
    Css(String),
    /// Select a portable element or view by its markup name.
    Named(String),
    /// Apply the placement to the view that receives the update.
    Receiving,
}

impl From<u32> for Target {
    fn from(id: u32) -> Self {
        Self::Node(id)
    }
}
impl From<String> for Target {
    fn from(selector: String) -> Self {
        if selector.split_once('#').is_some_and(|(tag, name)| {
            (tag.is_empty() || foundation_ui_wire::vocab::valid_name(tag))
                && !name.contains(|c: char| c.is_ascii_whitespace() || ".:[]>+~,\\".contains(c))
        }) {
            Self::Named(selector)
        } else {
            Self::Css(selector)
        }
    }
}
impl From<&str> for Target {
    fn from(selector: &str) -> Self {
        Self::from(selector.to_owned())
    }
}
impl From<&String> for Target {
    fn from(selector: &String) -> Self {
        Self::from(selector.clone())
    }
}

impl Target {
    fn id(&self) -> Option<u32> {
        match self {
            Self::Node(id) => Some(*id),
            Self::Css(_) | Self::Named(_) | Self::Receiving => None,
        }
    }

    fn wire(self) -> Result<Box<TargetSelectorT>, LowerError> {
        let selector = match self {
            Self::Receiving => table!(TargetSelectorT {
                kind: SelectorKind::Receiving
            }),
            Self::Named(name) => {
                let (kind, text) = foundation_ui_wire::vocab::portable_selector(&name)
                    .ok_or(LowerError::BadTarget)?;
                table!(TargetSelectorT {
                    kind: kind,
                    text: Some(text.into())
                })
            }
            Self::Node(id) => table!(TargetSelectorT {
                kind: SelectorKind::NodeId,
                node_id: id
            }),
            Self::Css(css) if !css.trim().is_empty() => table!(TargetSelectorT {
                kind: SelectorKind::Query,
                text: Some(css)
            }),
            Self::Css(_) => return Err(LowerError::BadTarget),
        };
        Ok(Box::new(selector))
    }
}

fn frame_tree(
    ctx: &Context,
    html: &Html,
    minimum: u32,
    root: Option<u32>,
) -> Result<Tree, LowerError> {
    let language = ctx.inner().get::<foundation_i18n::RenderLanguage>();
    let layout = Layout::new(html)?;
    let count = layout.span()?;
    let minimum = minimum.max(layout.minimum()?);
    let minimum = if root == Some(minimum) && super::lower::local_id(html)? != 0 {
        minimum.checked_add(1).ok_or(LowerError::IdOverflow)?
    } else {
        minimum
    };
    let ids = ctx
        .get::<ViewIds>()
        .unwrap_or_else(|| ctx.get_or_insert(ViewIds::default()));
    let base = ids.0.reserve(minimum, count)?;
    if base < minimum || base.checked_add(count - 1).is_none() {
        return Err(LowerError::IdOverflow);
    }
    let tokens = ctx.get::<TokenTable>();
    let empty = TokenTable::default();
    build(
        html,
        &LowerOptions {
            id_base: base,
            tokens: tokens.as_deref().unwrap_or(&empty),
        },
        &layout,
        root,
        language.as_deref(),
    )
}

fn queue<S: Serialize + ?Sized>(
    out: &ActionReceiver,
    mut tree: Tree,
    placement: Option<PlaceT>,
    state: Option<&S>,
) -> ActionResult {
    if state.is_none() && !tree.markers.is_empty() {
        return Err(LowerError::MissingState.into());
    }
    tree.ops.push(attribute(
        tree.root,
        &AttrName::from_static("data-ewe-root"),
        "",
    ));
    let mut targets = vec![tree.root];
    targets.extend(tree.markers);
    out.render_tree(tree.ops, placement, &targets, state)
}

/// Queues a complete view for the mount that receives this frame.
///
/// # Errors
/// Returns a lowering, allocation or state serialization error.
pub fn full_view<S: Serialize + ?Sized>(
    ctx: &Context,
    out: &ActionReceiver,
    html: &Html,
    state: Option<&S>,
) -> ActionResult {
    queue_full_view(ctx, out, html, state, false).map(|_| ())
}

/// The portable elements that belong to one mounted view.
pub struct MountedView {
    ids: Arc<ViewIds>,
    nodes: BTreeMap<String, (u32, NodeKind)>,
    parents: BTreeMap<u32, u32>,
}

impl MountedView {
    fn from_tree(tree: &Tree, ids: Arc<ViewIds>) -> Self {
        let mut kinds = BTreeMap::new();
        let mut nodes = BTreeMap::new();
        let mut parents = BTreeMap::new();
        for operation in &tree.ops {
            match &operation.ui {
                UiOperationT::CreateNode(node) => {
                    kinds.insert(node.node_id, node.kind);
                }
                UiOperationT::AppendChild(edge) => {
                    parents.insert(edge.child_id, edge.parent_id);
                }
                UiOperationT::SetProp(prop) if prop.prop == PropId::ID => {
                    if let (PropValueT::Text(text), Some(&kind)) =
                        (&prop.value, kinds.get(&prop.node_id))
                    {
                        if let Some(name) = &text.v {
                            nodes.insert(name.clone(), (prop.node_id, kind));
                        }
                    }
                }
                _ => {}
            }
        }
        Self {
            ids,
            nodes,
            parents,
        }
    }

    /// Check that an interaction came from the named element in this mount.
    #[must_use]
    pub fn owns_event<S, E>(&self, name: &str, event: &Interaction<S, E>) -> bool {
        self.nodes
            .get(name)
            .is_some_and(|(id, _)| *id == event.node_id)
    }

    /// Check that this mount contains the named portable element.
    #[must_use]
    pub fn contains(&self, name: &str) -> bool {
        self.nodes.contains_key(name)
    }

    /// Request browser focus on a control in this mounted view.
    ///
    /// The browser keeps the scroll position when it focuses the control.
    ///
    /// # Errors
    /// Return an error for a different mount or a missing name.
    pub fn focus_web_named(&self, ctx: &Context, out: &ActionReceiver, name: &str) -> ActionResult {
        self.web_named(ctx, out, name, "focus_named")
    }

    /// Save the browser scroll offset of a named element in its receiving view.
    ///
    /// # Errors
    /// Return an error for a different mount or a missing name.
    pub fn save_web_scroll_named(
        &self,
        ctx: &Context,
        out: &ActionReceiver,
        name: &str,
    ) -> ActionResult {
        self.web_named(ctx, out, name, "save_scroll_named")
    }

    /// Restore the saved browser scroll offset after a named element is replaced.
    ///
    /// # Errors
    /// Return an error for a different mount or a missing name.
    pub fn restore_web_scroll_named(
        &self,
        ctx: &Context,
        out: &ActionReceiver,
        name: &str,
    ) -> ActionResult {
        self.web_named(ctx, out, name, "restore_scroll_named")
    }

    fn web_named(
        &self,
        ctx: &Context,
        out: &ActionReceiver,
        name: &str,
        command: &str,
    ) -> ActionResult {
        use foundation_ui_wire::{OperationT, WebBehaviourT, WebOperationT};

        let ids = ctx.get::<ViewIds>().ok_or(LowerError::BadTarget)?;
        if !Arc::ptr_eq(&self.ids.0, &ids.0) {
            return Err(LowerError::BadTarget.into());
        }
        let &(node_id, _) = self.nodes.get(name).ok_or(LowerError::BadTarget)?;
        let mut behaviour = WebBehaviourT::default();
        behaviour.node_id = node_id;
        behaviour.custom = Some(command.into());
        let mut operation = OperationT::default();
        operation.web = WebOperationT::WebBehaviour(Box::new(behaviour));
        out.render_op(operation);
        Ok(())
    }

    /// Refresh the properties and direct text of existing named portable elements.
    ///
    /// Each element keeps its identifier, children and registered actions.
    /// # Errors
    /// Returns an error for another mount, duplicate names or invalid selected elements.
    pub fn refresh(
        &self,
        ctx: &Context,
        out: &ActionReceiver,
        html: &Html,
        names: &[&str],
    ) -> ActionResult {
        let ids = ctx.get::<ViewIds>().ok_or(LowerError::BadTarget)?;
        if !Arc::ptr_eq(&self.ids.0, &ids.0) {
            return Err(LowerError::BadTarget.into());
        }
        Layout::new(html)?;
        let language = ctx.get::<foundation_i18n::RenderLanguage>();
        let tokens = ctx.get::<TokenTable>().unwrap_or_default();
        let mut updates = Vec::new();
        for name in names {
            let &(id, kind) = self.nodes.get(*name).ok_or(LowerError::BadTarget)?;
            let element = named_element(html, name).ok_or(LowerError::BadTarget)?;
            updates.extend(refresh_properties(
                element,
                id,
                kind,
                &tokens,
                language.as_deref(),
            )?);
        }
        for operation in updates {
            out.render_op(operation);
        }
        Ok(())
    }
}

fn named_element<'a>(html: &'a Html, name: &str) -> Option<&'a Html> {
    if attr(html, "id") == Some(name) {
        return Some(html);
    }
    html.children
        .iter()
        .find_map(|child| named_element(child, name))
}

/// Queue a complete view and keep its named portable elements for later updates.
///
/// Keep the returned handle only while this view is active. An index capture has no mounted elements.
/// # Errors
/// Returns a lowering, allocation or state serialization error.
pub fn full_view_with_mount<S: Serialize + ?Sized>(
    ctx: &Context,
    out: &ActionReceiver,
    html: &Html,
    state: Option<&S>,
) -> Result<Option<MountedView>, ErrorTrace<ActionError>> {
    queue_full_view(ctx, out, html, state, true)
}

fn queue_full_view<S: Serialize + ?Sized>(
    ctx: &Context,
    out: &ActionReceiver,
    html: &Html,
    state: Option<&S>,
    track_mount: bool,
) -> Result<Option<MountedView>, ErrorTrace<ActionError>> {
    if out.capture_index(html, state.is_some())? {
        return Ok(None);
    }
    let tree = frame_tree(ctx, html, FIRST_MOUNTED_NODE, None)?;
    let mount = if track_mount {
        let ids = ctx.get::<ViewIds>().ok_or(LowerError::BadTarget)?;
        Some(MountedView::from_tree(&tree, ids))
    } else {
        None
    };
    let placement = table!(PlaceT {
        kind: PlacementKind::FullView,
        root_node: tree.root
    });
    queue(out, tree, Some(placement), state)?;
    Ok(mount)
}

/// Builds an independent tree below a mounted parent.
///
/// # Errors
/// Returns a lowering or state serialization error before queuing any output.
pub fn mount<S: Serialize + ?Sized>(
    html: &Html,
    options: &LowerOptions<'_>,
    parent: u32,
    out: &ActionReceiver,
    state: Option<&S>,
) -> ActionResult {
    let mut tree = build(html, options, &Layout::new(html)?, None, None)?;
    tree.ops.push(append(parent, tree.root));
    queue(out, tree, None, state)
}

/// Renders an initial component or replaces the call's trusted component root.
///
/// # Errors
/// Returns a lowering, identifier allocation or state serialization error.
pub fn render<S: Serialize + ?Sized>(
    ctx: &Context,
    out: &ActionReceiver,
    mut html: Html,
    state: Option<&S>,
) -> Result<Html, foundation_errstacks::ErrorTrace<crate::action::ActionError>> {
    let root = ctx.state_root();
    if ctx.is_action() && root.is_none() {
        return Err(LowerError::NoComponentRoot.into());
    }
    let tree = frame_tree(ctx, &html, root.unwrap_or(1), root)?;
    html.runtime_id = Some(tree.root);
    let placement = if let Some(root) = root {
        Some(table!(PlaceT {
            kind: PlacementKind::Swap,
            target: Some(Target::Node(root).wire()?),
            root_node: root
        }))
    } else {
        None
    };
    queue(out, tree, placement, state)?;
    Ok(html)
}

/// Queues one complete placement. The renderer resolves the target before it applies the nested operations.
///
/// # Errors
/// Returns an error for invalid targets, missing content, invalid templates or unserializable state.
pub fn place<S: Serialize + ?Sized>(
    ctx: &Context,
    out: &ActionReceiver,
    kind: PlacementKind,
    target: Target,
    child: Option<Target>,
    html: Option<Html>,
    state: Option<&S>,
) -> ActionResult {
    let minimum = target
        .id()
        .into_iter()
        .chain(child.as_ref().and_then(Target::id))
        .max()
        .unwrap_or(0);
    if child.is_some() && !matches!(kind, PlacementKind::Before | PlacementKind::After) {
        return Err(LowerError::BadTarget.into());
    }
    let mut placement = table!(PlaceT {
        kind: kind,
        target: Some(target.wire()?),
        child: child.map(Target::wire).transpose()?
    });
    if kind == PlacementKind::Remove {
        if html.is_some() || state.is_some() {
            return Err(LowerError::BadTarget.into());
        }
        return out.render_tree(Vec::new(), Some(placement), &[], None::<&()>);
    }
    if !matches!(
        kind,
        PlacementKind::Append | PlacementKind::Before | PlacementKind::After | PlacementKind::Swap
    ) {
        return Err(LowerError::BadTarget.into());
    }
    let html = html.ok_or(LowerError::NoRootElement)?;
    let tree = frame_tree(
        ctx,
        &html,
        minimum
            .checked_add(1)
            .ok_or(LowerError::IdOverflow)?
            .max(FIRST_MOUNTED_NODE),
        None,
    )?;
    placement.root_node = tree.root;
    queue(out, tree, Some(placement), state)
}
