//! Contract and unit tests for Story 11 platform behavior, preference, and region evaluators.

use foundation_inspect::window::{Bounds, CoordinateSpace, Fact, Unavailable, WindowSource};
use foundation_ui::inspection::{
    build_region_map, check_keyboard_and_assistive_parity, check_preference_response,
    check_touch_targets, AuditStatus, ControlAction, ControlHandle, ControlNode, ControlRole,
    ControlState, ControlTree, FocusOrderCheckConfig, PlatformPreferenceConfig, PreferenceSnapshot,
    RegionKind, SemanticMismatchKind, SessionId, ThemeAppearance, ViewRevision,
};

fn handle(control_id: &str) -> ControlHandle {
    ControlHandle::new(
        SessionId::new("behavior-session"),
        "main",
        ViewRevision::new(1),
        control_id,
    )
}

const fn rect(x: f64, y: f64, width: f64, height: f64) -> Bounds {
    Bounds {
        x,
        y,
        width,
        height,
    }
}

fn node(
    control_id: &str,
    parent: Option<&str>,
    role: ControlRole,
    author_name: Option<&str>,
    accessible_name: Option<&str>,
    bounds: Option<Bounds>,
) -> ControlNode {
    ControlNode {
        handle: handle(control_id),
        parent: parent.map(handle),
        author_name: author_name.map(str::to_owned),
        accessible_name: accessible_name.map(str::to_owned),
        role,
        declared_role: None,
        supported_actions: Vec::new(),
        state: ControlState::default().with_enabled(true),
        accessibility_bounds: bounds.map_or(
            Fact::Unknown(Unavailable::BoundsNotReported),
            Fact::Measured,
        ),
        hit_bounds: Fact::Unknown(Unavailable::HitBoundsNotReported),
        redacted_value: false,
    }
}

fn base_tree(coordinates: CoordinateSpace, scale_factor: f64) -> ControlTree {
    ControlTree {
        session_id: SessionId::new("behavior-session"),
        window_name: "main".to_owned(),
        view_revision: ViewRevision::new(1),
        coordinates,
        scale_factor,
        nodes: Vec::new(),
        focus_order: Vec::new(),
        active_descendant: None,
        semantic_mismatches: Vec::new(),
    }
}

#[test]
fn keyboard_parity_passes_reachable_controls_without_mutating_tree() {
    let mut tree = base_tree(CoordinateSpace::CssPixels, 1.0);
    let mut btn = node(
        "submit-btn",
        Some("root"),
        ControlRole::Button,
        Some("submit-btn"),
        Some("Submit"),
        Some(rect(16.0, 100.0, 120.0, 40.0)),
    );
    btn.declared_role = Some(ControlRole::Button);
    btn.supported_actions = vec![ControlAction::Click, ControlAction::Activate];

    let mut disabled_btn = node(
        "reset-btn",
        Some("root"),
        ControlRole::Button,
        Some("reset-btn"),
        Some("Reset"),
        Some(rect(150.0, 100.0, 100.0, 40.0)),
    );
    disabled_btn.state = ControlState::default().with_enabled(false);

    let mut active_tab = node(
        "tab-overview",
        Some("tabs"),
        ControlRole::Tab,
        Some("tab-overview"),
        Some("Overview"),
        Some(rect(16.0, 20.0, 90.0, 32.0)),
    );
    active_tab.supported_actions = vec![ControlAction::Click];

    tree.nodes = vec![
        node(
            "root",
            None,
            ControlRole::Window,
            Some("main-window"),
            Some("Main Window"),
            Some(rect(0.0, 0.0, 800.0, 600.0)),
        ),
        node(
            "title",
            Some("root"),
            ControlRole::Heading,
            Some("page-title"),
            Some("Settings"),
            Some(rect(16.0, 8.0, 200.0, 24.0)),
        ),
        btn,
        disabled_btn,
        active_tab,
    ];
    tree.focus_order = vec![handle("submit-btn")];
    tree.active_descendant = Some(handle("tab-overview"));

    let snapshot_before = tree.clone();
    let report = check_keyboard_and_assistive_parity(&tree, &FocusOrderCheckConfig::default());

    assert_eq!(tree, snapshot_before);
    assert!(report.is_pass());
    assert_eq!(report.status, AuditStatus::Pass);
    assert_eq!(report.checked_control_count, 5);
    assert_eq!(report.interactive_control_count, 2);
    assert_eq!(report.unreachable_controls, Vec::new());
    assert_eq!(report.semantic_mismatches, Vec::new());
}

#[test]
fn keyboard_parity_detects_unreachable_cycles_duplicates_and_semantic_mismatches() {
    let mut tree = base_tree(CoordinateSpace::CssPixels, 1.0);
    let mut mismatch_btn = node(
        "save-link",
        Some("root"),
        ControlRole::Link,
        Some("save-link"),
        Some("Save"),
        Some(rect(16.0, 40.0, 80.0, 32.0)),
    );
    mismatch_btn.declared_role = Some(ControlRole::Button);

    let unnamed_btn = node(
        "unnamed-btn",
        Some("root"),
        ControlRole::Button,
        None,
        Some("   "),
        Some(rect(16.0, 90.0, 80.0, 32.0)),
    );

    let unreachable_switch = node(
        "alerts-switch",
        Some("root"),
        ControlRole::Switch,
        Some("alerts-switch"),
        Some("Alerts"),
        Some(rect(16.0, 140.0, 50.0, 30.0)),
    );

    let cycle_a = node(
        "cycle-a",
        Some("cycle-b"),
        ControlRole::Text,
        Some("cycle-a"),
        Some("A"),
        None,
    );
    let cycle_b = node(
        "cycle-b",
        Some("cycle-a"),
        ControlRole::Text,
        Some("cycle-b"),
        Some("B"),
        None,
    );

    tree.nodes = vec![
        node(
            "root",
            None,
            ControlRole::Window,
            Some("root"),
            Some("Root"),
            None,
        ),
        mismatch_btn,
        unnamed_btn,
        unreachable_switch,
        cycle_a,
        cycle_b,
    ];
    tree.focus_order = vec![
        handle("save-link"),
        handle("unnamed-btn"),
        handle("save-link"),
        handle("missing-node"),
    ];
    tree.active_descendant = Some(ControlHandle::new(
        SessionId::new("other-session"),
        "main",
        ViewRevision::new(1),
        "foreign-node",
    ));

    let report = check_keyboard_and_assistive_parity(&tree, &FocusOrderCheckConfig::default());

    assert_eq!(report.status, AuditStatus::Fail);
    assert!(!report.is_pass());
    assert_eq!(report.unreachable_controls, vec![handle("alerts-switch")]);
    assert_eq!(report.duplicate_focus_stops, vec![handle("save-link")]);
    assert_eq!(
        report.focus_cycles,
        vec![vec![
            handle("save-link"),
            handle("unnamed-btn"),
            handle("save-link"),
        ]]
    );
    assert_eq!(
        report.parent_cycles,
        vec![handle("cycle-a"), handle("cycle-b")]
    );
    assert_eq!(report.dangling_focus_handles.len(), 2);
    assert_eq!(report.missing_accessible_names, vec![handle("unnamed-btn")]);
    assert!(report
        .semantic_mismatches
        .iter()
        .any(|m| m.kind == SemanticMismatchKind::RoleMismatch && m.handle == handle("save-link")));
    assert!(report
        .semantic_mismatches
        .iter()
        .any(|m| m.kind == SemanticMismatchKind::MissingAccessibleName
            && m.handle == handle("unnamed-btn")));
}

#[test]
fn keyboard_parity_enforces_configurable_limits_and_unknown_for_missing_tree() {
    let empty_tree = base_tree(CoordinateSpace::WindowPoints, 2.0);
    let empty_report =
        check_keyboard_and_assistive_parity(&empty_tree, &FocusOrderCheckConfig::default());
    assert_eq!(empty_report.status, AuditStatus::Unknown);

    let mut tree = base_tree(CoordinateSpace::WindowPoints, 2.0);
    tree.nodes = vec![
        node(
            "btn-1",
            None,
            ControlRole::Button,
            Some("btn-1"),
            Some("One"),
            Some(rect(0.0, 0.0, 44.0, 44.0)),
        ),
        node(
            "btn-2",
            None,
            ControlRole::Button,
            Some("btn-2"),
            Some("Two"),
            Some(rect(50.0, 0.0, 44.0, 44.0)),
        ),
    ];
    tree.focus_order = vec![handle("btn-1"), handle("btn-2")];

    let boundary_pass = check_keyboard_and_assistive_parity(
        &tree,
        &FocusOrderCheckConfig::default().with_max_focus_stops(2),
    );
    assert_eq!(boundary_pass.status, AuditStatus::Pass);
    assert!(!boundary_pass.focus_limit_exceeded);

    let boundary_fail = check_keyboard_and_assistive_parity(
        &tree,
        &FocusOrderCheckConfig::default().with_max_focus_stops(1),
    );
    assert_eq!(boundary_fail.status, AuditStatus::Fail);
    assert!(boundary_fail.focus_limit_exceeded);
    assert_eq!(boundary_fail.unreachable_controls, vec![handle("btn-2")]);

    let disabled_tree = {
        let mut t = base_tree(CoordinateSpace::WindowPoints, 2.0);
        let mut disabled = node(
            "btn-disabled",
            None,
            ControlRole::Button,
            Some("btn-disabled"),
            Some("Disabled"),
            Some(rect(0.0, 0.0, 44.0, 44.0)),
        );
        disabled.state = ControlState::default().with_enabled(false);
        t.nodes = vec![disabled];
        t
    };
    let include_disabled_report = check_keyboard_and_assistive_parity(
        &disabled_tree,
        &FocusOrderCheckConfig::default().with_include_disabled_controls(true),
    );
    assert_eq!(include_disabled_report.status, AuditStatus::Fail);
    assert_eq!(
        include_disabled_report.unreachable_controls,
        vec![handle("btn-disabled")]
    );

    let zero_limit = check_keyboard_and_assistive_parity(
        &tree,
        &FocusOrderCheckConfig::default().with_max_focus_stops(0),
    );
    assert_eq!(zero_limit.status, AuditStatus::Unknown);
}

#[test]
fn touch_target_checks_enforce_platform_boundaries_hit_bounds_and_unknowns() {
    let config = PlatformPreferenceConfig::default();
    assert!((config.min_touch_target_for(WindowSource::Ios) - 44.0).abs() < f64::EPSILON);
    assert!((config.min_touch_target_for(WindowSource::Android) - 48.0).abs() < f64::EPSILON);
    assert!((config.min_touch_target_for(WindowSource::Web) - 24.0).abs() < f64::EPSILON);
    assert!((config.min_touch_target_for(WindowSource::Gpui) - 24.0).abs() < f64::EPSILON);

    let mut ios_tree = base_tree(CoordinateSpace::WindowPoints, 3.0);
    let mut hit_expanded = node(
        "small-visual-big-hit",
        None,
        ControlRole::Button,
        Some("small-visual-big-hit"),
        Some("Icon"),
        Some(rect(10.0, 10.0, 24.0, 24.0)),
    );
    hit_expanded.hit_bounds = Fact::Measured(rect(0.0, 0.0, 44.0, 44.0));

    let exact_min = node(
        "exact-ios",
        None,
        ControlRole::Button,
        Some("exact-ios"),
        Some("Exact"),
        Some(rect(60.0, 0.0, 44.0, 44.0)),
    );
    let static_label = node(
        "static-label",
        None,
        ControlRole::Text,
        Some("static-label"),
        Some("Tiny Text"),
        Some(rect(0.0, 60.0, 12.0, 12.0)),
    );

    ios_tree.nodes = vec![hit_expanded, exact_min, static_label];
    let pass_report =
        check_touch_targets(&ios_tree, config.min_touch_target_for(WindowSource::Ios));
    assert!(pass_report.is_pass());
    assert_eq!(pass_report.checked_count, 2);
    assert_eq!(pass_report.passed_count, 2);
    assert!(pass_report.findings[0].hit_bounds_verified);
    assert!(!pass_report.findings[1].hit_bounds_verified);

    // Boundary failure: 43.99 < 44.0 on iOS.
    let mut below_ios = base_tree(CoordinateSpace::WindowPoints, 3.0);
    below_ios.nodes = vec![node(
        "just-under",
        None,
        ControlRole::Button,
        Some("just-under"),
        Some("Under"),
        Some(rect(0.0, 0.0, 43.99, 44.0)),
    )];
    let fail_report =
        check_touch_targets(&below_ios, config.min_touch_target_for(WindowSource::Ios));
    assert_eq!(fail_report.status, AuditStatus::Fail);
    assert_eq!(fail_report.failed_findings().len(), 1);

    // Android 48.0 dp boundary check.
    let mut android_tree = base_tree(CoordinateSpace::WindowPixels, 2.0);
    android_tree.nodes = vec![node(
        "fab",
        None,
        ControlRole::Button,
        Some("fab"),
        Some("Add"),
        Some(rect(16.0, 16.0, 48.0, 47.5)),
    )];
    let android_fail = check_touch_targets(
        &android_tree,
        config.min_touch_target_for(WindowSource::Android),
    );
    assert_eq!(android_fail.status, AuditStatus::Fail);

    // Missing bounds return Unknown rather than Pass.
    let mut missing_bounds_tree = base_tree(CoordinateSpace::CssPixels, 1.0);
    missing_bounds_tree.nodes = vec![node(
        "unmeasured",
        None,
        ControlRole::Button,
        Some("unmeasured"),
        Some("Unmeasured"),
        None,
    )];
    let unknown_report = check_touch_targets(
        &missing_bounds_tree,
        config.min_touch_target_for(WindowSource::Web),
    );
    assert_eq!(unknown_report.status, AuditStatus::Unknown);
    assert_eq!(unknown_report.unknown_findings().len(), 1);

    let empty_report = check_touch_targets(&base_tree(CoordinateSpace::CssPixels, 1.0), 24.0);
    assert_eq!(empty_report.status, AuditStatus::Unknown);

    let invalid_min_report = check_touch_targets(&ios_tree, 0.0);
    assert_eq!(invalid_min_report.status, AuditStatus::Unknown);
}

#[test]
fn preference_response_verifies_scaling_theme_switch_and_reduced_motion() {
    let config = PlatformPreferenceConfig::default();

    let before = PreferenceSnapshot::new(WindowSource::Web)
        .with_appearance(ThemeAppearance::Light)
        .with_text_scale(1.0)
        .with_reduced_motion(false)
        .with_color("surface", "#FFFFFF")
        .with_color("text", "#111111")
        .with_decorative_animations_active(true)
        .with_state_feedback_preserved(true);

    let after_ok = PreferenceSnapshot::new(WindowSource::Web)
        .with_appearance(ThemeAppearance::Dark)
        .with_text_scale(1.5)
        .with_reduced_motion(true)
        .with_color("surface", "#121212")
        .with_color("text", "#F5F5F5")
        .with_decorative_animations_active(false)
        .with_state_feedback_preserved(true);

    let pass_report = check_preference_response(&before, &after_ok, &config);
    assert!(pass_report.is_pass());
    assert_eq!(pass_report.text_scaling_status, AuditStatus::Pass);
    assert_eq!(pass_report.theme_switch_status, AuditStatus::Pass);
    assert_eq!(pass_report.reduced_motion_status, AuditStatus::Pass);
    assert_eq!(
        pass_report.updated_color_keys,
        vec!["surface".to_owned(), "text".to_owned()]
    );
    assert_eq!(pass_report.decorative_animations_disabled, Some(true));
    assert_eq!(pass_report.state_feedback_preserved, Some(true));

    // Negative cases: clipping, under-scale, stale colors, active decorative motion.
    let after_bad = PreferenceSnapshot::new(WindowSource::Web)
        .with_appearance(ThemeAppearance::Dark)
        .with_text_scale(1.49)
        .with_reduced_motion(true)
        .with_clipped_controls(vec!["header-title".to_owned()])
        .with_color("surface", "#FFFFFF")
        .with_color("text", "#111111")
        .with_decorative_animations_active(true)
        .with_state_feedback_preserved(false);

    let fail_report = check_preference_response(&before, &after_bad, &config);
    assert_eq!(fail_report.status, AuditStatus::Fail);
    assert_eq!(fail_report.text_scaling_status, AuditStatus::Fail);
    assert_eq!(fail_report.theme_switch_status, AuditStatus::Fail);
    assert_eq!(fail_report.reduced_motion_status, AuditStatus::Fail);

    // Under-scale boundary without clipping.
    let after_underscale = after_ok.clone().with_text_scale(1.49);
    let underscale_report = check_preference_response(&before, &after_underscale, &config);
    assert_eq!(underscale_report.text_scaling_status, AuditStatus::Fail);
    assert_eq!(underscale_report.status, AuditStatus::Fail);

    // Missing evidence yields Unknown instead of Pass.
    let incomplete_before = PreferenceSnapshot::new(WindowSource::Ios);
    let incomplete_after = PreferenceSnapshot::new(WindowSource::Ios);
    let unknown_report = check_preference_response(&incomplete_before, &incomplete_after, &config);
    assert_eq!(unknown_report.status, AuditStatus::Unknown);
    assert_eq!(unknown_report.text_scaling_status, AuditStatus::Unknown);
    assert_eq!(unknown_report.theme_switch_status, AuditStatus::Unknown);
    assert_eq!(unknown_report.reduced_motion_status, AuditStatus::Unknown);
}

fn sample_hierarchical_region_tree(viewport: Bounds) -> ControlTree {
    let mut tree = base_tree(CoordinateSpace::CssPixels, 1.0);
    tree.nodes = vec![
        node(
            "root",
            None,
            ControlRole::Window,
            Some("app"),
            Some("App"),
            Some(viewport),
        ),
        node(
            "hdr",
            Some("root"),
            ControlRole::Region,
            Some("header"),
            Some("Top Header"),
            Some(rect(0.0, 0.0, 1000.0, 100.0)),
        ),
        node(
            "hdr-title",
            Some("hdr"),
            ControlRole::Heading,
            Some("hdr-title"),
            Some("Workspace"),
            Some(rect(20.0, 20.0, 200.0, 40.0)),
        ),
        node(
            "nav",
            Some("root"),
            ControlRole::Region,
            Some("navigation"),
            Some("Primary Navigation"),
            Some(rect(0.0, 100.0, 200.0, 600.0)),
        ),
        node(
            "nav-home",
            Some("nav"),
            ControlRole::Link,
            Some("nav-home"),
            Some("Home"),
            Some(rect(16.0, 120.0, 160.0, 32.0)),
        ),
        node(
            "main",
            Some("root"),
            ControlRole::Region,
            Some("main"),
            Some("Main Workspace"),
            Some(rect(200.0, 100.0, 800.0, 600.0)),
        ),
        node(
            "toolbar",
            Some("main"),
            ControlRole::Toolbar,
            Some("editor-toolbar"),
            Some("Editor Toolbar"),
            Some(rect(200.0, 100.0, 800.0, 50.0)),
        ),
        node(
            "save-btn",
            Some("toolbar"),
            ControlRole::Button,
            Some("save-btn"),
            Some("Save"),
            Some(rect(216.0, 108.0, 80.0, 32.0)),
        ),
        node(
            "ftr",
            Some("root"),
            ControlRole::Region,
            Some("footer"),
            Some("Status Footer"),
            Some(rect(0.0, 700.0, 1000.0, 100.0)),
        ),
        node(
            "orphan-fab",
            Some("root"),
            ControlRole::Button,
            Some("orphan-fab"),
            Some("Floating Action"),
            Some(rect(1050.0, 850.0, 40.0, 40.0)),
        ),
    ];
    tree
}

#[test]
fn region_map_groups_hierarchical_and_non_overlapping_regions_with_coverage() {
    let viewport = rect(0.0, 0.0, 1000.0, 800.0);
    let tree = sample_hierarchical_region_tree(viewport);

    let map = build_region_map(&tree, viewport);

    assert!(map.is_pass());
    assert_eq!(map.status, AuditStatus::Pass);
    assert_eq!(map.regions.len(), 5);
    assert_eq!(map.overlapping_regions, Vec::new());
    assert_eq!(map.mapped_control_count, 3);
    assert_eq!(map.unmapped_control_count, 1);
    assert_eq!(map.unmapped_controls, vec![handle("orphan-fab")]);
    // Nested toolbar inside main must not double-count total viewport coverage.
    assert!((map.total_coverage_percent - 100.0).abs() < 1e-6);

    let main_region = map
        .regions
        .iter()
        .find(|region| region.id == "main")
        .expect("main region");
    assert_eq!(main_region.kind, RegionKind::Main);
    assert_eq!(
        main_region.child_region_ids,
        vec!["editor-toolbar".to_owned()]
    );
    assert!((main_region.coverage_percent - 60.0).abs() < 1e-6);

    let toolbar_region = map
        .regions
        .iter()
        .find(|region| region.id == "editor-toolbar")
        .expect("toolbar region");
    assert_eq!(toolbar_region.kind, RegionKind::Toolbar);
    assert_eq!(toolbar_region.parent_region_id.as_deref(), Some("main"));
    assert_eq!(toolbar_region.control_count, 1);
    assert_eq!(toolbar_region.control_handles, vec![handle("save-btn")]);
}

#[test]
fn region_map_flags_sibling_overlaps_and_missing_evidence() {
    let viewport = rect(0.0, 0.0, 1000.0, 800.0);
    let mut overlap_tree = base_tree(CoordinateSpace::CssPixels, 1.0);
    overlap_tree.nodes = vec![
        node(
            "sidebar",
            None,
            ControlRole::Region,
            Some("sidebar"),
            Some("Sidebar"),
            Some(rect(0.0, 0.0, 300.0, 800.0)),
        ),
        node(
            "dialog",
            None,
            ControlRole::Dialog,
            Some("confirm-dialog"),
            Some("Confirm"),
            Some(rect(200.0, 200.0, 400.0, 300.0)),
        ),
    ];

    let overlap_map = build_region_map(&overlap_tree, viewport);
    assert_eq!(overlap_map.status, AuditStatus::Fail);
    assert_eq!(
        overlap_map.overlapping_regions,
        vec![("sidebar".to_owned(), "confirm-dialog".to_owned())]
    );

    let empty_map = build_region_map(&base_tree(CoordinateSpace::CssPixels, 1.0), viewport);
    assert_eq!(empty_map.status, AuditStatus::Unknown);

    let invalid_viewport_map = build_region_map(&overlap_tree, rect(0.0, 0.0, 0.0, 800.0));
    assert_eq!(invalid_viewport_map.status, AuditStatus::Unknown);

    let mut unbounded_region_tree = base_tree(CoordinateSpace::WindowPoints, 2.0);
    unbounded_region_tree.nodes = vec![node(
        "content",
        None,
        ControlRole::ScrollArea,
        Some("content"),
        Some("Scroll Content"),
        None,
    )];
    let unbounded_map = build_region_map(&unbounded_region_tree, viewport);
    assert_eq!(unbounded_map.status, AuditStatus::Unknown);
}
