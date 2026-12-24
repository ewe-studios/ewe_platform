//! Platform accessibility, responsive preference, and region-mapping evaluators.
//!
//! These evaluators inspect [`ControlTree`] and [`PreferenceSnapshot`] records outside the
//! 62 source catalog rules without mutating any discovered tree.

use std::collections::{BTreeMap, BTreeSet};

use foundation_inspect::window::{Bounds, CoordinateSpace, Fact, Unavailable, WindowSource};
use serde::{Deserialize, Serialize};

use crate::inspection::driver::{
    ControlHandle, ControlNode, ControlRole, ControlTree, SemanticMismatch, SemanticMismatchKind,
};

/// Outcome of one platform behavior evaluation.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AuditStatus {
    /// All checked controls or preferences satisfy the configured rules.
    Pass,
    /// One or more controls or preferences violate a configured rule.
    Fail,
    /// Required runtime evidence is missing or invalid.
    Unknown,
}

/// Configuration and bounded limits for keyboard and assistive parity checks.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default)]
pub struct FocusOrderCheckConfig {
    /// Maximum number of focus stops inspected in one traversal pass.
    ///
    /// Defaults to `4_096`, matching [`crate::inspection::DriverLimits::max_control_nodes`].
    pub max_focus_stops: usize,
    /// Maximum parent-chain steps inspected when checking for control tree cycles.
    ///
    /// Defaults to `4_096`, matching [`crate::inspection::DriverLimits::max_control_nodes`].
    pub max_cycle_depth: usize,
    /// Whether disabled interactive controls must appear in keyboard focus order.
    ///
    /// Defaults to `false` because disabled controls stay outside normal tab order.
    pub include_disabled_controls: bool,
    /// Whether interactive controls require an entry in `focus_order` or `active_descendant`.
    ///
    /// Defaults to `true`.
    pub require_focus_order_for_interactive: bool,
    /// Whether interactive controls require a non-empty computed accessible name.
    ///
    /// Defaults to `true`.
    pub require_accessible_name_for_interactive: bool,
}

impl Default for FocusOrderCheckConfig {
    fn default() -> Self {
        Self {
            max_focus_stops: 4_096,
            max_cycle_depth: 4_096,
            include_disabled_controls: false,
            require_focus_order_for_interactive: true,
            require_accessible_name_for_interactive: true,
        }
    }
}

impl FocusOrderCheckConfig {
    /// Set the maximum number of focus stops inspected in one pass.
    #[must_use]
    pub const fn with_max_focus_stops(mut self, max_focus_stops: usize) -> Self {
        self.max_focus_stops = max_focus_stops;
        self
    }

    /// Set the maximum parent-chain depth walked during cycle detection.
    #[must_use]
    pub const fn with_max_cycle_depth(mut self, max_cycle_depth: usize) -> Self {
        self.max_cycle_depth = max_cycle_depth;
        self
    }

    /// Set whether disabled interactive controls require focus reachability.
    #[must_use]
    pub const fn with_include_disabled_controls(mut self, include_disabled_controls: bool) -> Self {
        self.include_disabled_controls = include_disabled_controls;
        self
    }

    /// Set whether interactive controls must appear in `focus_order` or `active_descendant`.
    #[must_use]
    pub const fn with_require_focus_order_for_interactive(
        mut self,
        require_focus_order_for_interactive: bool,
    ) -> Self {
        self.require_focus_order_for_interactive = require_focus_order_for_interactive;
        self
    }

    /// Set whether interactive controls must expose a non-empty computed accessible name.
    #[must_use]
    pub const fn with_require_accessible_name_for_interactive(
        mut self,
        require_accessible_name_for_interactive: bool,
    ) -> Self {
        self.require_accessible_name_for_interactive = require_accessible_name_for_interactive;
        self
    }
}

/// Result of checking keyboard reachability, focus order, and semantic parity.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct KeyboardParityReport {
    /// Overall outcome of the keyboard and assistive parity check.
    pub status: AuditStatus,
    /// Total controls inspected in the control tree.
    pub checked_control_count: usize,
    /// Number of interactive controls evaluated for focus reachability.
    pub interactive_control_count: usize,
    /// Interactive controls not reachable via `focus_order` or `active_descendant`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unreachable_controls: Vec<ControlHandle>,
    /// Handles that appear more than once in `focus_order`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub duplicate_focus_stops: Vec<ControlHandle>,
    /// Repeated handle sequences detected in `focus_order`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub focus_cycles: Vec<Vec<ControlHandle>>,
    /// Controls whose parent chain forms a cycle or exceeds `max_cycle_depth`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parent_cycles: Vec<ControlHandle>,
    /// Handles in `focus_order` or `active_descendant` missing from `nodes` or failing validation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dangling_focus_handles: Vec<ControlHandle>,
    /// Controls that require an accessible name but lack a non-empty computed name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing_accessible_names: Vec<ControlHandle>,
    /// Authored-versus-platform role and name mismatches found without mutating the tree.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub semantic_mismatches: Vec<SemanticMismatch>,
    /// Whether `focus_order` exceeded `max_focus_stops`.
    pub focus_limit_exceeded: bool,
    /// Human-readable notes describing missing evidence or limit conditions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

impl KeyboardParityReport {
    /// Return true when the parity check passed without findings or missing evidence.
    #[must_use]
    pub const fn is_pass(&self) -> bool {
        matches!(self.status, AuditStatus::Pass)
    }
}

/// Evaluate keyboard reachability, focus-order integrity, and semantic parity without mutating `tree`.
#[must_use]
pub fn check_keyboard_and_assistive_parity(
    tree: &ControlTree,
    config: &FocusOrderCheckConfig,
) -> KeyboardParityReport {
    if config.max_focus_stops == 0 || config.max_cycle_depth == 0 {
        return empty_parity_report(
            AuditStatus::Unknown,
            tree.nodes.len(),
            "focus check limits must exceed zero",
        );
    }

    if tree.nodes.is_empty() {
        return empty_parity_report(
            AuditStatus::Unknown,
            0,
            "control tree contains no nodes; runtime accessibility evidence is unavailable",
        );
    }

    let node_map: BTreeMap<&ControlHandle, &ControlNode> =
        tree.nodes.iter().map(|node| (&node.handle, node)).collect();

    let mut notes = Vec::new();
    let parent_cycles = detect_parent_cycles(tree, &node_map, config.max_cycle_depth);
    let focus_scan = scan_focus_order(tree, &node_map, config.max_focus_stops, &mut notes);

    let mut interactive_control_count = 0;
    let mut unreachable_controls = Vec::new();
    for node in &tree.nodes {
        if !is_interactive_node(node) {
            continue;
        }
        if node.state.is_disabled() && !config.include_disabled_controls {
            continue;
        }
        interactive_control_count += 1;
        if config.require_focus_order_for_interactive {
            let in_focus_order = focus_scan.seen.contains_key(&node.handle);
            let is_active_descendant = tree.active_descendant.as_ref() == Some(&node.handle);
            if !in_focus_order && !is_active_descendant {
                unreachable_controls.push(node.handle.clone());
            }
        }
    }

    let (semantic_mismatches, missing_accessible_names) =
        collect_semantic_mismatches(tree, config.require_accessible_name_for_interactive);

    let has_failures = focus_scan.limit_exceeded
        || !unreachable_controls.is_empty()
        || !focus_scan.duplicates.is_empty()
        || !focus_scan.cycles.is_empty()
        || !parent_cycles.is_empty()
        || !focus_scan.dangling.is_empty()
        || !missing_accessible_names.is_empty()
        || !semantic_mismatches.is_empty();

    let status = if has_failures {
        AuditStatus::Fail
    } else {
        AuditStatus::Pass
    };

    KeyboardParityReport {
        status,
        checked_control_count: tree.nodes.len(),
        interactive_control_count,
        unreachable_controls,
        duplicate_focus_stops: focus_scan.duplicates,
        focus_cycles: focus_scan.cycles,
        parent_cycles,
        dangling_focus_handles: focus_scan.dangling,
        missing_accessible_names,
        semantic_mismatches,
        focus_limit_exceeded: focus_scan.limit_exceeded,
        notes,
    }
}

fn empty_parity_report(
    status: AuditStatus,
    checked_control_count: usize,
    reason: &str,
) -> KeyboardParityReport {
    KeyboardParityReport {
        status,
        checked_control_count,
        interactive_control_count: 0,
        unreachable_controls: Vec::new(),
        duplicate_focus_stops: Vec::new(),
        focus_cycles: Vec::new(),
        parent_cycles: Vec::new(),
        dangling_focus_handles: Vec::new(),
        missing_accessible_names: Vec::new(),
        semantic_mismatches: Vec::new(),
        focus_limit_exceeded: false,
        notes: vec![reason.to_owned()],
    }
}

struct FocusOrderScan<'a> {
    seen: BTreeMap<&'a ControlHandle, usize>,
    duplicates: Vec<ControlHandle>,
    cycles: Vec<Vec<ControlHandle>>,
    dangling: Vec<ControlHandle>,
    limit_exceeded: bool,
}

fn scan_focus_order<'a>(
    tree: &'a ControlTree,
    node_map: &BTreeMap<&'a ControlHandle, &'a ControlNode>,
    max_focus_stops: usize,
    notes: &mut Vec<String>,
) -> FocusOrderScan<'a> {
    let mut seen = BTreeMap::new();
    let mut duplicates = Vec::new();
    let mut duplicate_set = BTreeSet::new();
    let mut cycles = Vec::new();
    let mut dangling = Vec::new();
    let mut dangling_set = BTreeSet::new();

    let limit_exceeded = tree.focus_order.len() > max_focus_stops;
    if limit_exceeded {
        notes.push(format!(
            "focus_order length {} exceeds configured max_focus_stops {}",
            tree.focus_order.len(),
            max_focus_stops
        ));
    }

    for (index, handle) in tree.focus_order.iter().take(max_focus_stops).enumerate() {
        let valid_scope = handle
            .validate(&tree.session_id, &tree.window_name, tree.view_revision)
            .is_ok();
        if (!valid_scope || !node_map.contains_key(handle)) && dangling_set.insert(handle) {
            dangling.push(handle.clone());
        }

        if let Some(&first_index) = seen.get(handle) {
            if duplicate_set.insert(handle) {
                duplicates.push(handle.clone());
            }
            cycles.push(tree.focus_order[first_index..=index].to_vec());
        } else {
            seen.insert(handle, index);
        }
    }

    if let Some(active) = &tree.active_descendant {
        let valid_scope = active
            .validate(&tree.session_id, &tree.window_name, tree.view_revision)
            .is_ok();
        if (!valid_scope || !node_map.contains_key(active)) && dangling_set.insert(active) {
            dangling.push(active.clone());
        }
    }

    FocusOrderScan {
        seen,
        duplicates,
        cycles,
        dangling,
        limit_exceeded,
    }
}

fn detect_parent_cycles(
    tree: &ControlTree,
    node_map: &BTreeMap<&ControlHandle, &ControlNode>,
    max_cycle_depth: usize,
) -> Vec<ControlHandle> {
    let mut cycle_nodes = Vec::new();
    for node in &tree.nodes {
        let mut visited = BTreeSet::new();
        visited.insert(&node.handle);
        let mut current = node;
        let mut steps = 0;

        while let Some(parent_handle) = &current.parent {
            steps += 1;
            if steps > max_cycle_depth || !visited.insert(parent_handle) {
                cycle_nodes.push(node.handle.clone());
                break;
            }
            let Some(parent_node) = node_map.get(parent_handle).copied() else {
                break;
            };
            current = parent_node;
        }
    }
    cycle_nodes
}

fn collect_semantic_mismatches(
    tree: &ControlTree,
    require_name_for_interactive: bool,
) -> (Vec<SemanticMismatch>, Vec<ControlHandle>) {
    let mut mismatches = ControlTree::detect_semantic_mismatches(&tree.nodes);
    let mut missing_name_handles: Vec<ControlHandle> = mismatches
        .iter()
        .filter(|mismatch| mismatch.kind == SemanticMismatchKind::MissingAccessibleName)
        .map(|mismatch| mismatch.handle.clone())
        .collect();
    let mut recorded_missing: BTreeSet<ControlHandle> =
        missing_name_handles.iter().cloned().collect();

    if require_name_for_interactive {
        for node in &tree.nodes {
            if !is_interactive_node(node) {
                continue;
            }
            let missing_name = node
                .accessible_name
                .as_deref()
                .is_none_or(|name| name.trim().is_empty());
            if missing_name && recorded_missing.insert(node.handle.clone()) {
                missing_name_handles.push(node.handle.clone());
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
    }

    (mismatches, missing_name_handles)
}

const fn is_interactive_role(role: &ControlRole) -> bool {
    matches!(
        role,
        ControlRole::Button
            | ControlRole::Link
            | ControlRole::TextInput
            | ControlRole::Checkbox
            | ControlRole::Radio
            | ControlRole::Switch
            | ControlRole::MenuItem
            | ControlRole::Tab
            | ControlRole::Slider
    )
}

fn is_interactive_node(node: &ControlNode) -> bool {
    !node.supported_actions.is_empty() || is_interactive_role(&node.role)
}

/// Configuration for platform touch target, text scaling, theme, and motion checks.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct PlatformPreferenceConfig {
    /// Minimum touch target side length for iOS controls in window points.
    ///
    /// Defaults to `44.0` points per Apple Human Interface Guidelines (HIG).
    pub ios_min_touch_target: f64,
    /// Minimum touch target side length for Android controls in density-independent pixels.
    ///
    /// Defaults to `48.0` density-independent pixels per Material Design 3.
    pub android_min_touch_target: f64,
    /// Minimum touch target side length for Web and desktop controls in CSS or window pixels.
    ///
    /// Defaults to `24.0` pixels per Web Content Accessibility Guidelines (WCAG) 2.2.
    pub web_desktop_min_touch_target: f64,
    /// Minimum enlarged text-scale factor verified during scaling checks.
    ///
    /// Defaults to `1.5` (150 percent scale).
    pub min_text_scale_factor: f64,
    /// Whether reduced-motion checks require decorative animations to be disabled.
    ///
    /// Defaults to `true`.
    pub require_reduced_motion_disable_decorative: bool,
    /// Whether appearance changes require updated semantic color token values.
    ///
    /// Defaults to `true`.
    pub require_theme_color_update: bool,
}

impl Default for PlatformPreferenceConfig {
    fn default() -> Self {
        Self {
            ios_min_touch_target: 44.0,
            android_min_touch_target: 48.0,
            web_desktop_min_touch_target: 24.0,
            min_text_scale_factor: 1.5,
            require_reduced_motion_disable_decorative: true,
            require_theme_color_update: true,
        }
    }
}

impl PlatformPreferenceConfig {
    /// Return the configured minimum touch target side length for `source`.
    #[must_use]
    pub const fn min_touch_target_for(&self, source: WindowSource) -> f64 {
        match source {
            WindowSource::Ios => self.ios_min_touch_target,
            WindowSource::Android => self.android_min_touch_target,
            WindowSource::Web | WindowSource::Gpui => self.web_desktop_min_touch_target,
        }
    }

    /// Set the minimum iOS touch target side length in points.
    #[must_use]
    pub const fn with_ios_min_touch_target(mut self, min_size: f64) -> Self {
        self.ios_min_touch_target = min_size;
        self
    }

    /// Set the minimum Android touch target side length in density-independent pixels.
    #[must_use]
    pub const fn with_android_min_touch_target(mut self, min_size: f64) -> Self {
        self.android_min_touch_target = min_size;
        self
    }

    /// Set the minimum Web and desktop touch target side length in pixels.
    #[must_use]
    pub const fn with_web_desktop_min_touch_target(mut self, min_size: f64) -> Self {
        self.web_desktop_min_touch_target = min_size;
        self
    }

    /// Set the minimum required enlarged text-scale factor.
    #[must_use]
    pub const fn with_min_text_scale_factor(mut self, min_text_scale_factor: f64) -> Self {
        self.min_text_scale_factor = min_text_scale_factor;
        self
    }

    /// Set whether reduced-motion checks require decorative animations to stop.
    #[must_use]
    pub const fn with_require_reduced_motion_disable_decorative(mut self, required: bool) -> Self {
        self.require_reduced_motion_disable_decorative = required;
        self
    }

    /// Set whether theme switches require color token updates.
    #[must_use]
    pub const fn with_require_theme_color_update(mut self, required: bool) -> Self {
        self.require_theme_color_update = required;
        self
    }
}

/// Measured touch target result for one interactive control.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct TouchTargetFinding {
    /// Scoped handle of the evaluated control.
    pub handle: ControlHandle,
    /// Author-assigned control name when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_name: Option<String>,
    /// Platform role of the evaluated control.
    pub role: ControlRole,
    /// Measured bounds used for touch target sizing when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub measured_bounds: Option<Bounds>,
    /// Separate hit-test bounds when reported by the host.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hit_bounds: Option<Bounds>,
    /// Minimum required side length in the tree's coordinate space.
    pub min_required: f64,
    /// Coordinate space and unit of the measured bounds.
    pub coordinates: CoordinateSpace,
    /// Whether separate hit-test bounds were measured.
    pub hit_bounds_verified: bool,
    /// Touch target evaluation status for this control.
    pub status: AuditStatus,
    /// Unavailable reason when bounds were omitted by the host.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unavailable: Option<Unavailable>,
    /// Human-readable explanation when the target failed or stayed unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// Summary of touch target evaluations across one control tree.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct TouchTargetReport {
    /// Overall touch target audit status.
    pub status: AuditStatus,
    /// Minimum required side length applied to interactive controls.
    pub min_size: f64,
    /// Coordinate space and unit of the inspected control tree.
    pub coordinates: CoordinateSpace,
    /// Number of enabled interactive controls evaluated.
    pub checked_count: usize,
    /// Number of interactive controls that met `min_size`.
    pub passed_count: usize,
    /// Number of interactive controls smaller than `min_size` or with invalid bounds.
    pub failed_count: usize,
    /// Number of interactive controls without measured bounds.
    pub unknown_count: usize,
    /// Number of disabled interactive controls skipped during evaluation.
    pub skipped_disabled_count: usize,
    /// Per-control touch target findings.
    pub findings: Vec<TouchTargetFinding>,
    /// Human-readable notes describing unavailable bounds or configuration issues.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

impl TouchTargetReport {
    /// Return true when all evaluated touch targets met the minimum size.
    #[must_use]
    pub const fn is_pass(&self) -> bool {
        matches!(self.status, AuditStatus::Pass)
    }

    /// Return findings that failed the touch target check.
    #[must_use]
    pub fn failed_findings(&self) -> Vec<&TouchTargetFinding> {
        self.findings
            .iter()
            .filter(|finding| finding.status == AuditStatus::Fail)
            .collect()
    }

    /// Return findings whose runtime bounds were unavailable.
    #[must_use]
    pub fn unknown_findings(&self) -> Vec<&TouchTargetFinding> {
        self.findings
            .iter()
            .filter(|finding| finding.status == AuditStatus::Unknown)
            .collect()
    }
}

/// Check interactive touch target bounds against `min_size` in the tree's coordinate unit.
#[must_use]
pub fn check_touch_targets(tree: &ControlTree, min_size: f64) -> TouchTargetReport {
    if !min_size.is_finite() || min_size <= 0.0 {
        return TouchTargetReport {
            status: AuditStatus::Unknown,
            min_size,
            coordinates: tree.coordinates,
            checked_count: 0,
            passed_count: 0,
            failed_count: 0,
            unknown_count: 0,
            skipped_disabled_count: 0,
            findings: Vec::new(),
            notes: vec!["touch target minimum size must be a finite positive number".to_owned()],
        };
    }

    if tree.nodes.is_empty() {
        return TouchTargetReport {
            status: AuditStatus::Unknown,
            min_size,
            coordinates: tree.coordinates,
            checked_count: 0,
            passed_count: 0,
            failed_count: 0,
            unknown_count: 0,
            skipped_disabled_count: 0,
            findings: Vec::new(),
            notes: vec![
                "control tree contains no nodes; touch target bounds are unavailable".to_owned(),
            ],
        };
    }

    let mut checked_count = 0;
    let mut passed_count = 0;
    let mut failed_count = 0;
    let mut unknown_count = 0;
    let mut skipped_disabled_count = 0;
    let mut findings = Vec::new();
    let mut notes = Vec::new();

    for node in &tree.nodes {
        if !is_interactive_node(node) {
            continue;
        }
        if node.state.is_disabled() {
            skipped_disabled_count += 1;
            continue;
        }
        checked_count += 1;

        let finding = evaluate_touch_target(node, tree.coordinates, min_size);
        match finding.status {
            AuditStatus::Pass => passed_count += 1,
            AuditStatus::Fail => failed_count += 1,
            AuditStatus::Unknown => unknown_count += 1,
        }
        findings.push(finding);
    }

    if checked_count == 0 {
        notes.push("no enabled interactive controls found for touch target checks".to_owned());
    }

    let status = if failed_count > 0 {
        AuditStatus::Fail
    } else if unknown_count > 0 {
        AuditStatus::Unknown
    } else {
        AuditStatus::Pass
    };

    TouchTargetReport {
        status,
        min_size,
        coordinates: tree.coordinates,
        checked_count,
        passed_count,
        failed_count,
        unknown_count,
        skipped_disabled_count,
        findings,
        notes,
    }
}

fn evaluate_touch_target(
    node: &ControlNode,
    coordinates: CoordinateSpace,
    min_size: f64,
) -> TouchTargetFinding {
    let hit_bounds = match &node.hit_bounds {
        Fact::Measured(bounds) => Some(*bounds),
        Fact::Unknown(_) => None,
    };
    let accessibility_bounds = match &node.accessibility_bounds {
        Fact::Measured(bounds) => Some(*bounds),
        Fact::Unknown(_) => None,
    };

    let (measured_bounds, hit_bounds_verified) = match (hit_bounds, accessibility_bounds) {
        (Some(hit), _) => (Some(hit), true),
        (None, Some(access)) => (Some(access), false),
        (None, None) => (None, false),
    };

    let unavailable = if measured_bounds.is_none() {
        match (&node.hit_bounds, &node.accessibility_bounds) {
            (_, Fact::Unknown(reason)) | (Fact::Unknown(reason), _) => Some(*reason),
            _ => None,
        }
    } else {
        None
    };

    let (status, reason) = match measured_bounds {
        None => (
            AuditStatus::Unknown,
            Some("missing runtime bounds for touch target".to_owned()),
        ),
        Some(bounds)
            if !bounds.width.is_finite()
                || !bounds.height.is_finite()
                || bounds.width < 0.0
                || bounds.height < 0.0 =>
        {
            (
                AuditStatus::Fail,
                Some("touch target reported non-finite or negative bounds".to_owned()),
            )
        }
        Some(bounds) if bounds.width < min_size || bounds.height < min_size => (
            AuditStatus::Fail,
            Some(format!(
                "touch target {:.2}x{:.2} is smaller than minimum {:.2}",
                bounds.width, bounds.height, min_size
            )),
        ),
        Some(_) => (AuditStatus::Pass, None),
    };

    TouchTargetFinding {
        handle: node.handle.clone(),
        author_name: node.author_name.clone(),
        role: node.role.clone(),
        measured_bounds,
        hit_bounds,
        min_required: min_size,
        coordinates,
        hit_bounds_verified,
        status,
        unavailable,
        reason,
    }
}

/// Active color appearance mode in a preference snapshot.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeAppearance {
    /// Light interface appearance.
    Light,
    /// Dark interface appearance.
    Dark,
    /// High-contrast interface appearance.
    HighContrast,
}

/// Captured preference state and visual response metrics for one inspection pass.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct PreferenceSnapshot {
    /// Platform surface that captured this preference pass.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform: Option<WindowSource>,
    /// Active color scheme during this pass.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appearance: Option<ThemeAppearance>,
    /// Active text scaling factor during this pass.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_scale: Option<f64>,
    /// Whether reduced-motion preference was active during this pass.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reduced_motion: Option<bool>,
    /// Controls reported as clipped or overlapping at this text scale.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clipped_controls: Vec<String>,
    /// Controls failing color contrast in this appearance.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contrast_failures: Vec<String>,
    /// Resolved semantic color token or element color readings.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub resolved_colors: BTreeMap<String, String>,
    /// Whether decorative animations stayed active during this pass.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decorative_animations_active: Option<bool>,
    /// Whether functional state feedback stayed visible during this pass.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_feedback_preserved: Option<bool>,
    /// Optional relative path to a rendered Portable Network Graphics (PNG) capture.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screenshot_path: Option<String>,
}

impl PreferenceSnapshot {
    /// Create an empty preference snapshot for one platform.
    #[must_use]
    pub fn new(platform: WindowSource) -> Self {
        Self {
            platform: Some(platform),
            ..Self::default()
        }
    }

    /// Set the active color scheme.
    #[must_use]
    pub const fn with_appearance(mut self, appearance: ThemeAppearance) -> Self {
        self.appearance = Some(appearance);
        self
    }

    /// Set the active text scaling factor.
    #[must_use]
    pub const fn with_text_scale(mut self, text_scale: f64) -> Self {
        self.text_scale = Some(text_scale);
        self
    }

    /// Set the reduced-motion flag.
    #[must_use]
    pub const fn with_reduced_motion(mut self, reduced_motion: bool) -> Self {
        self.reduced_motion = Some(reduced_motion);
        self
    }

    /// Set the list of clipped or overlapping controls.
    #[must_use]
    pub fn with_clipped_controls(mut self, clipped_controls: Vec<String>) -> Self {
        self.clipped_controls = clipped_controls;
        self
    }

    /// Set the list of controls with contrast failures.
    #[must_use]
    pub fn with_contrast_failures(mut self, contrast_failures: Vec<String>) -> Self {
        self.contrast_failures = contrast_failures;
        self
    }

    /// Insert one resolved semantic color reading.
    #[must_use]
    pub fn with_color(mut self, token: impl Into<String>, value: impl Into<String>) -> Self {
        self.resolved_colors.insert(token.into(), value.into());
        self
    }

    /// Set whether decorative spatial animations were active.
    #[must_use]
    pub const fn with_decorative_animations_active(mut self, active: bool) -> Self {
        self.decorative_animations_active = Some(active);
        self
    }

    /// Set whether functional state feedback remained preserved.
    #[must_use]
    pub const fn with_state_feedback_preserved(mut self, preserved: bool) -> Self {
        self.state_feedback_preserved = Some(preserved);
        self
    }

    /// Attach a rendered screenshot path.
    #[must_use]
    pub fn with_screenshot_path(mut self, path: impl Into<String>) -> Self {
        self.screenshot_path = Some(path.into());
        self
    }
}

/// Outcome of verifying text scaling, theme switching, and reduced-motion preferences.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct PreferenceAuditReport {
    /// Overall preference audit verdict.
    pub status: AuditStatus,
    /// Verdict for enlarged text scaling without clipping.
    pub text_scaling_status: AuditStatus,
    /// Verdict for appearance switch color updates and contrast.
    pub theme_switch_status: AuditStatus,
    /// Verdict for reduced-motion animation handling and state preservation.
    pub reduced_motion_status: AuditStatus,
    /// Baseline text scale factor when reported.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale_factor_before: Option<f64>,
    /// Updated text scale factor when reported.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale_factor_after: Option<f64>,
    /// Controls clipped or overlapping in the updated snapshot.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clipped_controls: Vec<String>,
    /// Controls failing contrast in the updated snapshot.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contrast_failures: Vec<String>,
    /// Semantic color token keys whose values changed after the theme switch.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub updated_color_keys: Vec<String>,
    /// Whether decorative animations are disabled under reduced motion, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decorative_animations_disabled: Option<bool>,
    /// Whether functional state feedback stayed preserved under reduced motion, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_feedback_preserved: Option<bool>,
    /// Notes explaining failures or missing evidence.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

impl PreferenceAuditReport {
    /// Return true when text scaling, theme switching, and reduced motion all passed.
    #[must_use]
    pub const fn is_pass(&self) -> bool {
        matches!(self.status, AuditStatus::Pass)
    }
}

/// Evaluate text scaling, theme color updates, and reduced-motion response between snapshots.
#[must_use]
pub fn check_preference_response(
    before: &PreferenceSnapshot,
    after: &PreferenceSnapshot,
    config: &PlatformPreferenceConfig,
) -> PreferenceAuditReport {
    let mut notes = Vec::new();

    let text_scaling_status = evaluate_text_scaling(before, after, config, &mut notes);
    let (theme_switch_status, updated_color_keys) =
        evaluate_theme_switch(before, after, config, &mut notes);
    let reduced_motion_status = evaluate_reduced_motion(before, after, config, &mut notes);

    let status = combine_audit_statuses([
        text_scaling_status,
        theme_switch_status,
        reduced_motion_status,
    ]);

    PreferenceAuditReport {
        status,
        text_scaling_status,
        theme_switch_status,
        reduced_motion_status,
        scale_factor_before: before.text_scale,
        scale_factor_after: after.text_scale,
        clipped_controls: after.clipped_controls.clone(),
        contrast_failures: after.contrast_failures.clone(),
        updated_color_keys,
        decorative_animations_disabled: after.decorative_animations_active.map(|active| !active),
        state_feedback_preserved: after.state_feedback_preserved,
        notes,
    }
}

fn evaluate_text_scaling(
    before: &PreferenceSnapshot,
    after: &PreferenceSnapshot,
    config: &PlatformPreferenceConfig,
    notes: &mut Vec<String>,
) -> AuditStatus {
    if !config.min_text_scale_factor.is_finite() || config.min_text_scale_factor <= 0.0 {
        notes.push("configured min_text_scale_factor must be a finite positive number".to_owned());
        return AuditStatus::Unknown;
    }

    let (Some(before_scale), Some(after_scale)) = (before.text_scale, after.text_scale) else {
        notes.push("missing text_scale evidence in baseline or updated snapshot".to_owned());
        return AuditStatus::Unknown;
    };

    if !before_scale.is_finite()
        || before_scale <= 0.0
        || !after_scale.is_finite()
        || after_scale <= 0.0
    {
        notes.push("text_scale values must be finite positive numbers".to_owned());
        return AuditStatus::Unknown;
    }

    if !after.clipped_controls.is_empty() {
        notes.push(format!(
            "text scaling caused {} clipped control(s)",
            after.clipped_controls.len()
        ));
        return AuditStatus::Fail;
    }

    if after_scale < config.min_text_scale_factor {
        notes.push(format!(
            "updated text scale {after_scale:.2} is below minimum {:.2}",
            config.min_text_scale_factor
        ));
        return AuditStatus::Fail;
    }

    AuditStatus::Pass
}

fn evaluate_theme_switch(
    before: &PreferenceSnapshot,
    after: &PreferenceSnapshot,
    config: &PlatformPreferenceConfig,
    notes: &mut Vec<String>,
) -> (AuditStatus, Vec<String>) {
    let mut updated_keys = Vec::new();
    let all_keys: BTreeSet<&str> = before
        .resolved_colors
        .keys()
        .chain(after.resolved_colors.keys())
        .map(String::as_str)
        .collect();
    for key in all_keys {
        if before.resolved_colors.get(key) != after.resolved_colors.get(key) {
            updated_keys.push(key.to_owned());
        }
    }

    if !after.contrast_failures.is_empty() {
        notes.push(format!(
            "theme switch reported {} contrast failure(s)",
            after.contrast_failures.len()
        ));
        return (AuditStatus::Fail, updated_keys);
    }

    let (Some(before_appearance), Some(after_appearance)) = (before.appearance, after.appearance)
    else {
        notes.push("missing appearance evidence in baseline or updated snapshot".to_owned());
        return (AuditStatus::Unknown, updated_keys);
    };

    if before_appearance == after_appearance {
        notes.push("appearance did not switch between baseline and updated snapshots".to_owned());
        return (AuditStatus::Unknown, updated_keys);
    }

    if config.require_theme_color_update {
        if before.resolved_colors.is_empty() || after.resolved_colors.is_empty() {
            notes.push("missing resolved_colors evidence for theme switch verification".to_owned());
            return (AuditStatus::Unknown, updated_keys);
        }
        if updated_keys.is_empty() {
            notes.push("appearance changed but no resolved color token values updated".to_owned());
            return (AuditStatus::Fail, updated_keys);
        }
    }

    (AuditStatus::Pass, updated_keys)
}

fn evaluate_reduced_motion(
    before: &PreferenceSnapshot,
    after: &PreferenceSnapshot,
    config: &PlatformPreferenceConfig,
    notes: &mut Vec<String>,
) -> AuditStatus {
    let (Some(_before_motion), Some(after_motion)) = (before.reduced_motion, after.reduced_motion)
    else {
        notes.push("missing reduced_motion evidence in baseline or updated snapshot".to_owned());
        return AuditStatus::Unknown;
    };

    if !after_motion {
        notes.push("reduced_motion was not enabled in updated snapshot".to_owned());
        return AuditStatus::Unknown;
    }

    if config.require_reduced_motion_disable_decorative {
        match after.decorative_animations_active {
            None => {
                notes.push(
                    "missing decorative_animations_active evidence under reduced motion".to_owned(),
                );
                return AuditStatus::Unknown;
            }
            Some(true) => {
                notes.push(
                    "decorative animations remained active with reduced_motion enabled".to_owned(),
                );
                return AuditStatus::Fail;
            }
            Some(false) => {}
        }
    }

    match after.state_feedback_preserved {
        Some(false) => {
            notes.push("functional state feedback was lost under reduced motion".to_owned());
            AuditStatus::Fail
        }
        None => {
            notes.push("missing state_feedback_preserved evidence under reduced motion".to_owned());
            AuditStatus::Unknown
        }
        Some(true) => AuditStatus::Pass,
    }
}

const fn combine_audit_statuses<const N: usize>(statuses: [AuditStatus; N]) -> AuditStatus {
    let mut has_unknown = false;
    let mut idx = 0;
    while idx < N {
        match statuses[idx] {
            AuditStatus::Fail => return AuditStatus::Fail,
            AuditStatus::Unknown => has_unknown = true,
            AuditStatus::Pass => {}
        }
        idx += 1;
    }
    if has_unknown {
        AuditStatus::Unknown
    } else {
        AuditStatus::Pass
    }
}

/// Semantic kind of a structured review region.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RegionKind {
    /// Navigation bar, menu, or tab strip.
    Navigation,
    /// Top header banner or title region.
    Header,
    /// Primary main content landmark.
    Main,
    /// Secondary side panel or navigation rail.
    Sidebar,
    /// Bottom footer region.
    Footer,
    /// Modal or modeless dialog overlay.
    Dialog,
    /// Action toolbar region.
    Toolbar,
    /// General content group or scrollable region.
    Content,
}

/// One named review region discovered in a control tree.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct RegionEntry {
    /// Unique identifier for this region entry.
    pub id: String,
    /// Display or accessible name of the region.
    pub name: String,
    /// Semantic region classification.
    pub kind: RegionKind,
    /// Scoped handle of the backing control node.
    pub handle: ControlHandle,
    /// Parent region identifier when nested inside another region.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_region_id: Option<String>,
    /// Direct child region identifiers nested inside this region.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub child_region_ids: Vec<String>,
    /// Measured bounds of the region when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounds: Option<Bounds>,
    /// Percentage of the viewport area covered by this region's clamped bounds.
    pub coverage_percent: f64,
    /// Handles of non-region controls assigned directly to this region.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub control_handles: Vec<ControlHandle>,
    /// Number of non-region controls assigned directly to this region.
    pub control_count: usize,
}

/// Structured map of non-overlapping and hierarchical review regions for one viewport.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct RegionMap {
    /// Evaluation status of the region map build.
    pub status: AuditStatus,
    /// Window name from the inspected control tree.
    pub window_name: String,
    /// Coordinate space of the inspected control tree.
    pub coordinates: CoordinateSpace,
    /// Viewport bounds used for coverage calculations.
    pub viewport: Bounds,
    /// Discovered region entries in tree order.
    pub regions: Vec<RegionEntry>,
    /// Pairs of non-hierarchical region identifiers whose bounds overlap.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub overlapping_regions: Vec<(String, String)>,
    /// Non-region controls that could not be assigned to any region.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unmapped_controls: Vec<ControlHandle>,
    /// Count of non-region controls not assigned to any region.
    pub unmapped_control_count: usize,
    /// Count of non-region controls assigned to a region.
    pub mapped_control_count: usize,
    /// Total union percentage of the viewport covered by region bounds.
    pub total_coverage_percent: f64,
    /// Human-readable notes describing missing bounds, overlaps, or unmapped controls.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

impl RegionMap {
    /// Return true when the region map built with valid bounds and no non-hierarchical overlaps.
    #[must_use]
    pub const fn is_pass(&self) -> bool {
        matches!(self.status, AuditStatus::Pass)
    }
}

/// Group discovered controls into named hierarchical review regions for `viewport`.
#[must_use]
pub fn build_region_map(tree: &ControlTree, viewport: Bounds) -> RegionMap {
    if !is_valid_positive_bounds(&viewport) {
        return empty_region_map(
            tree,
            viewport,
            "viewport bounds must be finite with positive width and height",
        );
    }

    if tree.nodes.is_empty() {
        return empty_region_map(
            tree,
            viewport,
            "control tree contains no nodes; region map evidence is unavailable",
        );
    }

    let node_map: BTreeMap<&ControlHandle, &ControlNode> =
        tree.nodes.iter().map(|node| (&node.handle, node)).collect();
    let viewport_area = viewport.width * viewport.height;

    let (mut regions, region_indices) = collect_regions(tree, viewport, viewport_area);
    link_region_hierarchy(&mut regions, &node_map, &region_indices);
    let (mapped_control_count, unmapped_controls) =
        assign_controls_to_regions(tree, &node_map, &region_indices, &mut regions);

    let overlapping_regions = find_non_hierarchical_overlaps(&regions);
    let clamped_rects: Vec<Bounds> = regions
        .iter()
        .filter_map(|region| {
            region
                .bounds
                .and_then(|rect| clip_to_viewport(rect, viewport))
        })
        .collect();
    let union_area = rectangle_union_area(&clamped_rects);
    let total_coverage_percent = ((union_area / viewport_area) * 100.0).clamp(0.0, 100.0);

    let missing_bounds = regions.iter().any(|region| region.bounds.is_none());
    let notes = build_region_map_notes(
        regions.is_empty(),
        missing_bounds,
        overlapping_regions.len(),
        unmapped_controls.len(),
    );

    let status = if regions.is_empty() || missing_bounds {
        AuditStatus::Unknown
    } else if !overlapping_regions.is_empty() {
        AuditStatus::Fail
    } else {
        AuditStatus::Pass
    };

    let unmapped_control_count = unmapped_controls.len();
    RegionMap {
        status,
        window_name: tree.window_name.clone(),
        coordinates: tree.coordinates,
        viewport,
        regions,
        overlapping_regions,
        unmapped_controls,
        unmapped_control_count,
        mapped_control_count,
        total_coverage_percent,
        notes,
    }
}

fn collect_regions(
    tree: &ControlTree,
    viewport: Bounds,
    viewport_area: f64,
) -> (Vec<RegionEntry>, BTreeMap<&ControlHandle, usize>) {
    let mut region_indices = BTreeMap::new();
    let mut used_ids = BTreeSet::new();
    let mut regions = Vec::new();

    for node in &tree.nodes {
        let Some(kind) = classify_region_node(node) else {
            continue;
        };
        let id = allocate_region_id(node, &mut used_ids);
        let name = node
            .accessible_name
            .as_deref()
            .filter(|text| !text.trim().is_empty())
            .or(node.author_name.as_deref())
            .unwrap_or(&node.handle.control_id)
            .to_owned();
        let bounds = measured_node_bounds(node);
        let coverage_percent = bounds.map_or(0.0, |rect| {
            let area = intersect_area(rect, viewport);
            ((area / viewport_area) * 100.0).clamp(0.0, 100.0)
        });

        let index = regions.len();
        region_indices.insert(&node.handle, index);
        regions.push(RegionEntry {
            id,
            name,
            kind,
            handle: node.handle.clone(),
            parent_region_id: None,
            child_region_ids: Vec::new(),
            bounds,
            coverage_percent,
            control_handles: Vec::new(),
            control_count: 0,
        });
    }

    (regions, region_indices)
}

fn link_region_hierarchy(
    regions: &mut [RegionEntry],
    node_map: &BTreeMap<&ControlHandle, &ControlNode>,
    region_indices: &BTreeMap<&ControlHandle, usize>,
) {
    let mut ancestor_pairs = Vec::new();
    for (index, region) in regions.iter().enumerate() {
        if let Some(node) = node_map.get(&region.handle).copied() {
            if let Some(parent_index) = find_ancestor_region(node, node_map, region_indices) {
                ancestor_pairs.push((index, parent_index));
            }
        }
    }
    for (child_idx, parent_idx) in ancestor_pairs {
        let parent_id = regions[parent_idx].id.clone();
        let child_id = regions[child_idx].id.clone();
        regions[child_idx].parent_region_id = Some(parent_id);
        regions[parent_idx].child_region_ids.push(child_id);
    }
}

fn assign_controls_to_regions(
    tree: &ControlTree,
    node_map: &BTreeMap<&ControlHandle, &ControlNode>,
    region_indices: &BTreeMap<&ControlHandle, usize>,
    regions: &mut [RegionEntry],
) -> (usize, Vec<ControlHandle>) {
    let mut unmapped_controls = Vec::new();
    let mut mapped_control_count = 0;

    for node in &tree.nodes {
        if node.role == ControlRole::Window || region_indices.contains_key(&node.handle) {
            continue;
        }
        let target_region = find_ancestor_region(node, node_map, region_indices)
            .or_else(|| find_containing_region(node, regions));
        if let Some(region_idx) = target_region {
            regions[region_idx]
                .control_handles
                .push(node.handle.clone());
            regions[region_idx].control_count += 1;
            mapped_control_count += 1;
        } else {
            unmapped_controls.push(node.handle.clone());
        }
    }

    (mapped_control_count, unmapped_controls)
}

fn build_region_map_notes(
    no_regions: bool,
    missing_bounds: bool,
    overlap_count: usize,
    unmapped_count: usize,
) -> Vec<String> {
    let mut notes = Vec::new();
    if no_regions {
        notes.push("no region or landmark controls found in control tree".to_owned());
    }
    if missing_bounds {
        notes.push("one or more regions omitted measured bounds".to_owned());
    }
    if overlap_count > 0 {
        notes.push(format!(
            "detected {overlap_count} non-hierarchical overlapping region pair(s)"
        ));
    }
    if unmapped_count > 0 {
        notes.push(format!(
            "{unmapped_count} control(s) fell outside all mapped regions"
        ));
    }
    notes
}

fn empty_region_map(tree: &ControlTree, viewport: Bounds, reason: &str) -> RegionMap {
    RegionMap {
        status: AuditStatus::Unknown,
        window_name: tree.window_name.clone(),
        coordinates: tree.coordinates,
        viewport,
        regions: Vec::new(),
        overlapping_regions: Vec::new(),
        unmapped_controls: Vec::new(),
        unmapped_control_count: 0,
        mapped_control_count: 0,
        total_coverage_percent: 0.0,
        notes: vec![reason.to_owned()],
    }
}

fn allocate_region_id(node: &ControlNode, used_ids: &mut BTreeSet<String>) -> String {
    let base = node
        .author_name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or(&node.handle.control_id);
    if used_ids.insert(base.to_owned()) {
        return base.to_owned();
    }
    if used_ids.insert(node.handle.control_id.clone()) {
        return node.handle.control_id.clone();
    }
    let mut suffix = 2_usize;
    loop {
        let candidate = format!("{base}-{suffix}");
        if used_ids.insert(candidate.clone()) {
            return candidate;
        }
        suffix += 1;
    }
}

fn classify_region_node(node: &ControlNode) -> Option<RegionKind> {
    match &node.role {
        ControlRole::Dialog => Some(RegionKind::Dialog),
        ControlRole::Toolbar => Some(RegionKind::Toolbar),
        ControlRole::Menu | ControlRole::TabList => Some(RegionKind::Navigation),
        ControlRole::Region | ControlRole::ScrollArea => {
            Some(classify_node_keywords(node).unwrap_or(RegionKind::Content))
        }
        ControlRole::Group => classify_node_keywords(node),
        ControlRole::Custom(label) => {
            classify_label_keywords(label).or_else(|| classify_node_keywords(node))
        }
        _ => None,
    }
}

fn classify_node_keywords(node: &ControlNode) -> Option<RegionKind> {
    if let Some(author) = node.author_name.as_deref() {
        if let Some(kind) = classify_label_keywords(author) {
            return Some(kind);
        }
    }
    if let Some(accessible) = node.accessible_name.as_deref() {
        if let Some(kind) = classify_label_keywords(accessible) {
            return Some(kind);
        }
    }
    None
}

fn classify_label_keywords(label: &str) -> Option<RegionKind> {
    let normalized = label.trim().to_ascii_lowercase();
    if normalized.is_empty() {
        return None;
    }
    if contains_any_token(
        &normalized,
        &[
            "nav",
            "navigation",
            "navbar",
            "menu",
            "tablist",
            "tabs",
            "breadcrumb",
        ],
    ) {
        return Some(RegionKind::Navigation);
    }
    if contains_any_token(
        &normalized,
        &["header", "banner", "topbar", "appbar", "titlebar"],
    ) {
        return Some(RegionKind::Header);
    }
    if contains_any_token(
        &normalized,
        &["sidebar", "side-bar", "aside", "drawer", "rail"],
    ) {
        return Some(RegionKind::Sidebar);
    }
    if contains_any_token(
        &normalized,
        &["footer", "bottombar", "statusbar", "status-bar"],
    ) {
        return Some(RegionKind::Footer);
    }
    if contains_any_token(
        &normalized,
        &["dialog", "modal", "sheet", "alertdialog", "popover"],
    ) {
        return Some(RegionKind::Dialog);
    }
    if contains_any_token(&normalized, &["toolbar", "actionbar"]) {
        return Some(RegionKind::Toolbar);
    }
    if contains_any_token(&normalized, &["main", "workspace", "primary"]) {
        return Some(RegionKind::Main);
    }
    if contains_any_token(
        &normalized,
        &[
            "content", "body", "feed", "scroll", "article", "section", "panel",
        ],
    ) {
        return Some(RegionKind::Content);
    }
    None
}

fn contains_any_token(haystack: &str, tokens: &[&str]) -> bool {
    tokens.iter().any(|token| haystack.contains(token))
}

fn find_ancestor_region(
    node: &ControlNode,
    node_map: &BTreeMap<&ControlHandle, &ControlNode>,
    region_indices: &BTreeMap<&ControlHandle, usize>,
) -> Option<usize> {
    let mut visited = BTreeSet::new();
    visited.insert(&node.handle);
    let mut current = node;

    while let Some(parent_handle) = &current.parent {
        if !visited.insert(parent_handle) {
            return None;
        }
        if let Some(&region_idx) = region_indices.get(parent_handle) {
            return Some(region_idx);
        }
        current = node_map.get(parent_handle).copied()?;
    }
    None
}

fn find_containing_region(node: &ControlNode, regions: &[RegionEntry]) -> Option<usize> {
    let control_bounds = measured_node_bounds(node)?;
    let mut best: Option<(usize, f64)> = None;
    for (idx, region) in regions.iter().enumerate() {
        let Some(region_bounds) = region.bounds else {
            continue;
        };
        if bounds_contains(region_bounds, control_bounds) {
            let area = region_bounds.width * region_bounds.height;
            if best.is_none_or(|(_, best_area)| area < best_area) {
                best = Some((idx, area));
            }
        }
    }
    best.map(|(idx, _)| idx)
}

fn find_non_hierarchical_overlaps(regions: &[RegionEntry]) -> Vec<(String, String)> {
    let id_to_parent: BTreeMap<&str, Option<&str>> = regions
        .iter()
        .map(|region| (region.id.as_str(), region.parent_region_id.as_deref()))
        .collect();

    let mut overlaps = Vec::new();
    for left_idx in 0..regions.len() {
        let Some(left_bounds) = regions[left_idx].bounds else {
            continue;
        };
        for right_idx in (left_idx + 1)..regions.len() {
            let Some(right_bounds) = regions[right_idx].bounds else {
                continue;
            };
            let left_id = regions[left_idx].id.as_str();
            let right_id = regions[right_idx].id.as_str();
            if is_region_ancestor(left_id, right_id, &id_to_parent)
                || is_region_ancestor(right_id, left_id, &id_to_parent)
            {
                continue;
            }
            if intersect_area(left_bounds, right_bounds) > 1e-6 {
                overlaps.push((left_id.to_owned(), right_id.to_owned()));
            }
        }
    }
    overlaps
}

fn is_region_ancestor(
    candidate_ancestor: &str,
    node_id: &str,
    id_to_parent: &BTreeMap<&str, Option<&str>>,
) -> bool {
    let mut visited = BTreeSet::new();
    let mut cursor = node_id;
    while let Some(parent_id) = id_to_parent.get(cursor).copied().flatten() {
        if !visited.insert(parent_id) {
            return false;
        }
        if parent_id == candidate_ancestor {
            return true;
        }
        cursor = parent_id;
    }
    false
}

fn measured_node_bounds(node: &ControlNode) -> Option<Bounds> {
    let candidate = match (&node.accessibility_bounds, &node.hit_bounds) {
        (Fact::Measured(bounds), _) | (Fact::Unknown(_), Fact::Measured(bounds)) => Some(*bounds),
        (Fact::Unknown(_), Fact::Unknown(_)) => None,
    }?;
    is_valid_non_negative_bounds(&candidate).then_some(candidate)
}

const fn is_valid_non_negative_bounds(bounds: &Bounds) -> bool {
    bounds.x.is_finite()
        && bounds.y.is_finite()
        && bounds.width.is_finite()
        && bounds.height.is_finite()
        && bounds.width >= 0.0
        && bounds.height >= 0.0
}

const fn is_valid_positive_bounds(bounds: &Bounds) -> bool {
    is_valid_non_negative_bounds(bounds) && bounds.width > 0.0 && bounds.height > 0.0
}

fn clip_to_viewport(rect: Bounds, viewport: Bounds) -> Option<Bounds> {
    let x0 = rect.x.max(viewport.x);
    let y0 = rect.y.max(viewport.y);
    let x1 = (rect.x + rect.width).min(viewport.x + viewport.width);
    let y1 = (rect.y + rect.height).min(viewport.y + viewport.height);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    Some(Bounds {
        x: x0,
        y: y0,
        width: x1 - x0,
        height: y1 - y0,
    })
}

fn intersect_area(left: Bounds, right: Bounds) -> f64 {
    let x0 = left.x.max(right.x);
    let y0 = left.y.max(right.y);
    let x1 = (left.x + left.width).min(right.x + right.width);
    let y1 = (left.y + left.height).min(right.y + right.height);
    if x1 <= x0 || y1 <= y0 {
        0.0
    } else {
        (x1 - x0) * (y1 - y0)
    }
}

fn bounds_contains(outer: Bounds, inner: Bounds) -> bool {
    const EPS: f64 = 1e-6;
    inner.x + EPS >= outer.x
        && inner.y + EPS >= outer.y
        && (inner.x + inner.width) <= (outer.x + outer.width) + EPS
        && (inner.y + inner.height) <= (outer.y + outer.height) + EPS
}

fn rectangle_union_area(rects: &[Bounds]) -> f64 {
    if rects.is_empty() {
        return 0.0;
    }

    let mut xs = Vec::with_capacity(rects.len() * 2);
    for rect in rects {
        xs.push(rect.x);
        xs.push(rect.x + rect.width);
    }
    xs.sort_by(f64::total_cmp);
    xs.dedup_by(|left, right| (*left - *right).abs() <= 1e-9);

    let mut total_area = 0.0;
    for pair in xs.windows(2) {
        let x0 = pair[0];
        let x1 = pair[1];
        let width = x1 - x0;
        if width <= 1e-9 {
            continue;
        }

        let mut ys: Vec<(f64, f64)> = rects
            .iter()
            .filter(|rect| rect.x <= x0 + 1e-9 && (rect.x + rect.width) >= x1 - 1e-9)
            .map(|rect| (rect.y, rect.y + rect.height))
            .collect();
        if ys.is_empty() {
            continue;
        }
        ys.sort_by(|left, right| left.0.total_cmp(&right.0));

        let mut covered_y = 0.0;
        let mut active_start = ys[0].0;
        let mut active_end = ys[0].1;
        for &(start, end) in &ys[1..] {
            if start <= active_end {
                active_end = active_end.max(end);
            } else {
                covered_y += active_end - active_start;
                active_start = start;
                active_end = end;
            }
        }
        covered_y += active_end - active_start;
        total_area += width * covered_y;
    }

    total_area
}
