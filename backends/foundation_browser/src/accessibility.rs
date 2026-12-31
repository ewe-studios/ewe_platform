//! Chrome `DevTools` Protocol (CDP) accessibility tree discovery.
//!
//! This module defines typed accessibility structures and a pure parser for
//! CDP `Accessibility.getFullAXTree` responses. The parser preserves parent
//! links, computes focus order, redacts sensitive input values, and enforces
//! configured node and depth limits without changing browser focus.

use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{BrowserError, Result};
use crate::geometry::Rect;

/// Configuration limits for Chrome `DevTools` Protocol (CDP) accessibility discovery.
///
/// Defaults bound traversal to typical interactive documents, following the
/// bounded-tree convention used by Chromium `DevTools` inspection helpers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessibilityLimits {
    /// Maximum number of accessibility nodes returned in one capture. Default: 4096.
    pub max_nodes: usize,
    /// Maximum tree depth traversed from root nodes (root depth is 0). Default: 64.
    pub max_depth: usize,
}

/// Configuration for `Accessibility.getPartialAXTree` DOM-node identity stability checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AxStabilityConfig {
    /// Maximum retries when the target DOM node swaps or detaches mid-query. Default: 2.
    pub max_stability_retries: u32,
}

impl Default for AxStabilityConfig {
    fn default() -> Self {
        Self {
            max_stability_retries: 2,
        }
    }
}

impl AxStabilityConfig {
    /// Create stability check settings with default values.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the maximum retry count when a DOM node identity changes during an AX query.
    #[must_use]
    pub const fn with_max_stability_retries(mut self, retries: u32) -> Self {
        self.max_stability_retries = retries;
        self
    }
}

/// Verified accessibility summary for one DOM node queried via `Accessibility.getPartialAXTree`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartialAxNode {
    /// Stable CDP backend DOM node identifier verified before and after the query.
    pub backend_dom_node_id: i64,
    /// CDP accessibility node identifier.
    pub node_id: String,
    /// Computed accessibility role reported by the browser.
    pub role: String,
    /// Computed accessible name reported by the browser.
    pub accessible_name: String,
    /// Whether the browser marked the node as ignored in the accessibility tree.
    pub ignored: bool,
}

/// Verify that a DOM node kept the same backend identity and remained connected
/// before and after an `Accessibility.getPartialAXTree` call.
///
/// # Errors
/// Returns [`BrowserError::Protocol`] when the node detached or swapped identity.
pub fn verify_dom_node_identity_stable(
    before_backend_id: i64,
    after_backend_id: Option<i64>,
    is_connected: bool,
) -> Result<()> {
    if !is_connected {
        return Err(BrowserError::Protocol {
            code: 0,
            message: format!(
                "DOM node {before_backend_id} detached before Accessibility.getPartialAXTree completed"
            ),
        });
    }
    match after_backend_id {
        Some(after_id) if after_id == before_backend_id => Ok(()),
        Some(after_id) => Err(BrowserError::Protocol {
            code: 0,
            message: format!(
                "DOM node identity swapped during Accessibility.getPartialAXTree (before={before_backend_id}, after={after_id})"
            ),
        }),
        None => Err(BrowserError::Protocol {
            code: 0,
            message: format!(
                "DOM node {before_backend_id} disappeared during Accessibility.getPartialAXTree"
            ),
        }),
    }
}

/// Parse one [`PartialAxNode`] from a CDP `Accessibility.getPartialAXTree` response.
///
/// # Errors
/// Returns [`BrowserError::Protocol`] when `nodes` is missing or no node matches
/// `expected_backend_dom_node_id`.
pub fn parse_partial_ax_node(
    response: &Value,
    expected_backend_dom_node_id: i64,
) -> Result<PartialAxNode> {
    let raw_nodes = response
        .get("nodes")
        .and_then(Value::as_array)
        .ok_or_else(|| BrowserError::Protocol {
            code: 0,
            message: "Accessibility.getPartialAXTree returned no nodes array".into(),
        })?;

    let matched = raw_nodes
        .iter()
        .find(|raw| raw.get("backendDOMNodeId").and_then(Value::as_i64) == Some(expected_backend_dom_node_id))
        .ok_or_else(|| BrowserError::Protocol {
            code: 0,
            message: format!(
                "Accessibility.getPartialAXTree returned no node for backendDOMNodeId {expected_backend_dom_node_id}"
            ),
        })?;

    let node_id = matched
        .get("nodeId")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let role = ax_string_field(matched, "role").unwrap_or_default();
    let accessible_name = ax_string_field(matched, "name").unwrap_or_default();
    let ignored = matched
        .get("ignored")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    Ok(PartialAxNode {
        backend_dom_node_id: expected_backend_dom_node_id,
        node_id,
        role,
        accessible_name,
        ignored,
    })
}

impl Default for AccessibilityLimits {
    fn default() -> Self {
        Self {
            max_nodes: 4_096,
            max_depth: 64,
        }
    }
}

impl AccessibilityLimits {
    /// Create accessibility limits with default values.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the maximum number of nodes to include in the result.
    #[must_use]
    pub const fn with_max_nodes(mut self, max_nodes: usize) -> Self {
        self.max_nodes = max_nodes;
        self
    }

    /// Set the maximum tree depth to traverse from root nodes.
    #[must_use]
    pub const fn with_max_depth(mut self, max_depth: usize) -> Self {
        self.max_depth = max_depth;
        self
    }
}

/// Accessibility state flags for one discovered node.
#[expect(
    clippy::struct_excessive_bools,
    reason = "AccessibilityState mirrors the independent boolean state flags reported by CDP"
)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessibilityState {
    /// Whether the control accepts interaction.
    pub enabled: bool,
    /// Whether the control is selected when the role supports selection.
    pub selected: Option<bool>,
    /// Whether the control is checked when the role supports a checked state.
    ///
    /// A mixed or indeterminate value maps to `None`.
    pub checked: Option<bool>,
    /// Whether the control is expanded when the role supports expansion.
    pub expanded: Option<bool>,
    /// Whether the control currently holds focus.
    pub focused: bool,
    /// Whether the control is hidden from accessibility or layout.
    pub hidden: bool,
    /// Whether the control is explicitly disabled.
    pub disabled: bool,
}

/// Optional Document Object Model (DOM) metadata for one backend node.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DomNodeMetadata {
    /// Authored HTML `id` attribute, if present.
    pub author_id: Option<String>,
    /// Authored Accessible Rich Internet Applications (ARIA) `role` attribute, if present.
    pub declared_role: Option<String>,
    /// Authored HTML `type` attribute (for example, `"password"`), if present.
    pub input_type: Option<String>,
    /// Authored HTML `tabindex` attribute, if present.
    pub tab_index: Option<i32>,
    /// Viewport bounds in Cascading Style Sheets (CSS) pixels, if available.
    pub bounds: Option<Rect>,
}

/// One node in the discovered browser accessibility tree.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AccessibilityNode {
    /// CDP accessibility node identifier.
    pub node_id: String,
    /// Identifier of the parent accessibility node, if this node is not a root.
    pub parent_id: Option<String>,
    /// CDP backend DOM node identifier, if backed by a DOM node.
    pub backend_dom_node_id: Option<i64>,
    /// Authored HTML `id` attribute from the DOM, if present.
    pub author_id: Option<String>,
    /// Computed accessibility role reported by the browser.
    pub role: String,
    /// Authored ARIA `role` attribute from the DOM, if present.
    pub declared_role: Option<String>,
    /// Computed accessible name reported by the browser.
    pub accessible_name: String,
    /// Non-sensitive control value, or `None` when absent or redacted.
    pub value: Option<String>,
    /// Reported accessibility state flags.
    pub state: AccessibilityState,
    /// Viewport bounding box in CSS pixels, if available.
    pub bounds: Option<Rect>,
    /// Whether a sensitive control value was redacted.
    pub redacted_value: bool,
    /// Whether the node can receive focus.
    pub focusable: bool,
}

/// Discovered browser accessibility tree and derived focus metadata.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AccessibilityTree {
    /// Discovered nodes in pre-order traversal order.
    pub nodes: Vec<AccessibilityNode>,
    /// Node identifiers of focusable, visible, enabled controls in Tab order.
    pub focus_order: Vec<String>,
    /// Resolved node identifier of the active descendant, if reported.
    pub active_descendant: Option<String>,
    /// Whether traversal stopped early because of `max_nodes` or `max_depth`.
    pub truncated: bool,
}

/// Parse a CDP `Accessibility.getFullAXTree` response into an [`AccessibilityTree`].
///
/// The `dom_metadata` map keys optional DOM metadata by CDP `backendDOMNodeId`.
/// This function is pure and never mutates browser focus.
///
/// # Errors
/// Returns [`BrowserError::Protocol`] when `response` does not contain a `nodes` array.
pub fn parse_cdp_ax_tree<S: BuildHasher>(
    response: &Value,
    dom_metadata: &HashMap<i64, DomNodeMetadata, S>,
    limits: &AccessibilityLimits,
) -> Result<AccessibilityTree> {
    let raw_nodes = response
        .get("nodes")
        .and_then(Value::as_array)
        .ok_or_else(|| BrowserError::Protocol {
            code: 0,
            message: "Accessibility.getFullAXTree returned no nodes array".into(),
        })?;

    let (by_id, roots) = index_raw_nodes(raw_nodes);
    let mut nodes: Vec<AccessibilityNode> = Vec::new();
    let mut truncated = false;
    let mut visited: HashSet<&str> = HashSet::with_capacity(by_id.len());
    let mut raw_active_descendants: Vec<(bool, ActiveDescendantRef)> = Vec::new();

    // Stack holds (node_id, kept_parent_id, depth).
    let mut stack: Vec<(&str, Option<String>, usize)> = roots
        .into_iter()
        .rev()
        .map(|root_id| (root_id, None, 0))
        .collect();

    while let Some((node_id, parent_id, depth)) = stack.pop() {
        if !visited.insert(node_id) {
            continue;
        }
        let Some(raw) = by_id.get(node_id).copied() else {
            continue;
        };

        let ignored = raw.get("ignored").and_then(Value::as_bool).unwrap_or(false);
        let backend_dom_node_id = raw.get("backendDOMNodeId").and_then(Value::as_i64);
        let meta = backend_dom_node_id.and_then(|id| dom_metadata.get(&id));
        let role = ax_string_field(raw, "role").unwrap_or_default();
        let props = raw
            .get("properties")
            .and_then(Value::as_array)
            .map(Vec::as_slice);
        let hidden_prop = props.and_then(|p| prop_bool(p, "hidden")).unwrap_or(false);

        let skip_uninteresting = should_skip_uninteresting(ignored, hidden_prop, meta, &role);
        let next_parent = if skip_uninteresting {
            parent_id
        } else {
            if depth > limits.max_depth || nodes.len() >= limits.max_nodes {
                truncated = true;
                continue;
            }
            let (node, ad_ref) = build_ax_node(
                node_id,
                parent_id,
                backend_dom_node_id,
                raw,
                role,
                props,
                meta,
                ignored,
            );
            if let Some(ad) = ad_ref {
                raw_active_descendants.push((node.state.focused, ad));
            }
            nodes.push(node);
            Some(node_id.to_owned())
        };

        let child_depth = if skip_uninteresting {
            depth
        } else {
            depth.saturating_add(1)
        };
        if let Some(children) = raw.get("childIds").and_then(Value::as_array) {
            for child_id in children.iter().filter_map(Value::as_str).rev() {
                stack.push((child_id, next_parent.clone(), child_depth));
            }
        }
    }

    let focus_order = compute_focus_order(&nodes, dom_metadata);
    let active_descendant = resolve_active_descendant(&nodes, &raw_active_descendants);

    Ok(AccessibilityTree {
        nodes,
        focus_order,
        active_descendant,
        truncated,
    })
}

fn index_raw_nodes(raw_nodes: &[Value]) -> (HashMap<&str, &Value>, Vec<&str>) {
    let mut ordered_ids: Vec<&str> = Vec::with_capacity(raw_nodes.len());
    let mut by_id: HashMap<&str, &Value> = HashMap::with_capacity(raw_nodes.len());
    let mut inferred_parent: HashMap<&str, &str> = HashMap::with_capacity(raw_nodes.len());

    for raw in raw_nodes {
        let Some(node_id) = raw.get("nodeId").and_then(Value::as_str) else {
            continue;
        };
        if by_id.insert(node_id, raw).is_none() {
            ordered_ids.push(node_id);
        }
        if let Some(parent_id) = raw.get("parentId").and_then(Value::as_str) {
            inferred_parent.insert(node_id, parent_id);
        }
    }

    for raw in raw_nodes {
        let Some(parent_id) = raw.get("nodeId").and_then(Value::as_str) else {
            continue;
        };
        if let Some(children) = raw.get("childIds").and_then(Value::as_array) {
            for child in children.iter().filter_map(Value::as_str) {
                inferred_parent.entry(child).or_insert(parent_id);
            }
        }
    }

    let roots = ordered_ids
        .into_iter()
        .filter(|id| {
            inferred_parent
                .get(id)
                .is_none_or(|parent| !by_id.contains_key(parent))
        })
        .collect();

    (by_id, roots)
}

fn should_skip_uninteresting(
    ignored: bool,
    hidden_prop: bool,
    meta: Option<&DomNodeMetadata>,
    role: &str,
) -> bool {
    ignored
        && !hidden_prop
        && meta.and_then(|m| m.author_id.as_ref()).is_none()
        && (role.is_empty()
            || role.eq_ignore_ascii_case("none")
            || role.eq_ignore_ascii_case("ignored"))
}

#[expect(
    clippy::too_many_arguments,
    reason = "internal helper groups pre-extracted CDP fields for one node"
)]
fn build_ax_node(
    node_id: &str,
    parent_id: Option<String>,
    backend_dom_node_id: Option<i64>,
    raw: &Value,
    role: String,
    props: Option<&[Value]>,
    meta: Option<&DomNodeMetadata>,
    ignored: bool,
) -> (AccessibilityNode, Option<ActiveDescendantRef>) {
    let disabled = props
        .and_then(|p| prop_bool(p, "disabled"))
        .unwrap_or(false);
    let focused = props.and_then(|p| prop_bool(p, "focused")).unwrap_or(false);
    let focusable = props
        .and_then(|p| prop_bool(p, "focusable"))
        .unwrap_or(false);
    let hidden = props.and_then(|p| prop_bool(p, "hidden")).unwrap_or(false) || ignored;

    let state = AccessibilityState {
        enabled: !disabled,
        selected: props.and_then(|p| prop_bool(p, "selected")),
        checked: props.and_then(|p| prop_bool(p, "checked")),
        expanded: props.and_then(|p| prop_bool(p, "expanded")),
        focused,
        hidden,
        disabled,
    };

    let sensitive = is_sensitive_control(&role, props, meta);
    let value = if sensitive {
        None
    } else {
        ax_string_field(raw, "value")
    };
    let ad_ref = props.and_then(extract_active_descendant);

    let node = AccessibilityNode {
        node_id: node_id.to_owned(),
        parent_id,
        backend_dom_node_id,
        author_id: meta.and_then(|m| m.author_id.clone()),
        role,
        declared_role: meta.and_then(|m| m.declared_role.clone()),
        accessible_name: ax_string_field(raw, "name").unwrap_or_default(),
        value,
        state,
        bounds: meta.and_then(|m| m.bounds),
        redacted_value: sensitive,
        focusable,
    };

    (node, ad_ref)
}

/// Extract DOM node metadata keyed by `backendNodeId` from a CDP `DOM.getDocument` payload.
#[must_use]
pub fn extract_dom_metadata(document_response: &Value) -> HashMap<i64, DomNodeMetadata> {
    let mut map = HashMap::new();
    let Some(root) = document_response.get("root") else {
        return map;
    };

    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        let node_type = node.get("nodeType").and_then(Value::as_i64).unwrap_or(0);
        if node_type == 1 {
            if let Some(backend_id) = node.get("backendNodeId").and_then(Value::as_i64) {
                let meta = parse_dom_attributes(
                    node.get("attributes")
                        .and_then(Value::as_array)
                        .map(Vec::as_slice),
                );
                map.insert(backend_id, meta);
            }
        }

        if let Some(doc) = node.get("contentDocument") {
            stack.push(doc);
        }
        if let Some(shadows) = node.get("shadowRoots").and_then(Value::as_array) {
            for shadow in shadows {
                stack.push(shadow);
            }
        }
        if let Some(children) = node.get("children").and_then(Value::as_array) {
            for child in children {
                stack.push(child);
            }
        }
    }

    map
}

fn parse_dom_attributes(attrs: Option<&[Value]>) -> DomNodeMetadata {
    let mut meta = DomNodeMetadata::default();
    let Some(attrs) = attrs else {
        return meta;
    };

    let mut iter = attrs.iter();
    while let (Some(name_val), Some(val_val)) = (iter.next(), iter.next()) {
        let (Some(name), Some(val)) = (name_val.as_str(), val_val.as_str()) else {
            continue;
        };
        if name.eq_ignore_ascii_case("id") && !val.is_empty() {
            meta.author_id = Some(val.to_owned());
        } else if name.eq_ignore_ascii_case("role") && !val.is_empty() {
            meta.declared_role = Some(val.to_owned());
        } else if name.eq_ignore_ascii_case("type") && !val.is_empty() {
            meta.input_type = Some(val.to_owned());
        } else if name.eq_ignore_ascii_case("tabindex") {
            if let Ok(parsed) = val.trim().parse::<i32>() {
                meta.tab_index = Some(parsed);
            }
        }
    }

    meta
}

fn ax_string_field(raw: &Value, field: &str) -> Option<String> {
    let entry = raw.get(field)?;
    let value = entry.get("value")?;
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn prop_bool(props: &[Value], name: &str) -> Option<bool> {
    let prop = props
        .iter()
        .find(|p| p.get("name").and_then(Value::as_str) == Some(name))?;
    let val = prop.get("value")?.get("value")?;
    match val {
        Value::Bool(b) => Some(*b),
        Value::String(s) if s.eq_ignore_ascii_case("true") => Some(true),
        Value::String(s) if s.eq_ignore_ascii_case("false") => Some(false),
        _ => None,
    }
}

fn prop_str<'a>(props: &'a [Value], name: &str) -> Option<&'a str> {
    let prop = props
        .iter()
        .find(|p| p.get("name").and_then(Value::as_str) == Some(name))?;
    prop.get("value")?.get("value")?.as_str()
}

fn is_sensitive_control(
    role: &str,
    props: Option<&[Value]>,
    meta: Option<&DomNodeMetadata>,
) -> bool {
    if meta
        .and_then(|m| m.input_type.as_deref())
        .is_some_and(|t| t.eq_ignore_ascii_case("password"))
    {
        return true;
    }
    if role.eq_ignore_ascii_case("password") || role.eq_ignore_ascii_case("passwordtext") {
        return true;
    }
    if let Some(props) = props {
        if prop_bool(props, "protected") == Some(true) {
            return true;
        }
        if prop_str(props, "inputType")
            .or_else(|| prop_str(props, "type"))
            .is_some_and(|t| t.eq_ignore_ascii_case("password"))
        {
            return true;
        }
    }
    false
}

#[derive(Debug)]
struct ActiveDescendantRef {
    backend_dom_node_id: Option<i64>,
    idref: Option<String>,
    direct_value: Option<String>,
}

fn extract_active_descendant(props: &[Value]) -> Option<ActiveDescendantRef> {
    let prop = props.iter().find(|p| {
        p.get("name")
            .and_then(Value::as_str)
            .is_some_and(|n| n.eq_ignore_ascii_case("activedescendant"))
    })?;
    let val = prop.get("value")?;
    let first_related = val
        .get("relatedNodes")
        .and_then(Value::as_array)
        .and_then(|arr| arr.first());

    let backend_dom_node_id = first_related
        .and_then(|r| r.get("backendDOMNodeId"))
        .and_then(Value::as_i64);
    let idref = first_related
        .and_then(|r| r.get("idref"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    let direct_value = val
        .get("value")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);

    if backend_dom_node_id.is_none() && idref.is_none() && direct_value.is_none() {
        return None;
    }

    Some(ActiveDescendantRef {
        backend_dom_node_id,
        idref,
        direct_value,
    })
}

fn resolve_active_descendant(
    nodes: &[AccessibilityNode],
    candidates: &[(bool, ActiveDescendantRef)],
) -> Option<String> {
    let resolve_one = |candidate: &ActiveDescendantRef| -> Option<String> {
        if let Some(backend_id) = candidate.backend_dom_node_id {
            if let Some(node) = nodes
                .iter()
                .find(|n| n.backend_dom_node_id == Some(backend_id))
            {
                return Some(node.node_id.clone());
            }
        }
        if let Some(ref idref) = candidate.idref {
            if let Some(node) = nodes
                .iter()
                .find(|n| n.author_id.as_deref() == Some(idref.as_str()) || n.node_id == *idref)
            {
                return Some(node.node_id.clone());
            }
        }
        if let Some(ref direct) = candidate.direct_value {
            if let Some(node) = nodes
                .iter()
                .find(|n| n.node_id == *direct || n.author_id.as_deref() == Some(direct.as_str()))
            {
                return Some(node.node_id.clone());
            }
            return Some(direct.clone());
        }
        None
    };

    // Prefer the active descendant reported by the currently focused node.
    for (focused, candidate) in candidates {
        if *focused {
            if let Some(resolved) = resolve_one(candidate) {
                return Some(resolved);
            }
        }
    }
    for (_, candidate) in candidates {
        if let Some(resolved) = resolve_one(candidate) {
            return Some(resolved);
        }
    }
    None
}

fn compute_focus_order<S: BuildHasher>(
    nodes: &[AccessibilityNode],
    dom_metadata: &HashMap<i64, DomNodeMetadata, S>,
) -> Vec<String> {
    let mut positive: Vec<(i32, usize, String)> = Vec::new();
    let mut sequential: Vec<String> = Vec::new();

    for (index, node) in nodes.iter().enumerate() {
        if !node.focusable || node.state.hidden || node.state.disabled {
            continue;
        }
        let tab_index = node
            .backend_dom_node_id
            .and_then(|id| dom_metadata.get(&id))
            .and_then(|m| m.tab_index);
        match tab_index {
            Some(t) if t < 0 => {}
            Some(t) if t > 0 => positive.push((t, index, node.node_id.clone())),
            _ => sequential.push(node.node_id.clone()),
        }
    }

    positive.sort_by_key(|(tab_index, index, _)| (*tab_index, *index));
    let mut order: Vec<String> = positive.into_iter().map(|(_, _, id)| id).collect();
    order.extend(sequential);
    order
}
