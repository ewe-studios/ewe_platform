//! Concrete protocol driver over [`foundation_ui::inspection::behavior`].
//!
//! This module translates domain scene presets into control trees and preference snapshots.
//! It invokes the platform behavior evaluators and returns raw typed reports without assertions.

use foundation_inspect::window::{Bounds, CoordinateSpace, Fact, Unavailable, WindowSource};
use foundation_ui::inspection::behavior::{
    build_region_map, check_keyboard_and_assistive_parity, check_preference_response,
    check_touch_targets, FocusOrderCheckConfig, PlatformPreferenceConfig, PreferenceAuditReport,
    PreferenceSnapshot, RegionMap, ThemeAppearance, TouchTargetReport,
};
use foundation_ui::inspection::{
    ControlAction, ControlHandle, ControlNode, ControlRole, ControlState, ControlTree, SessionId,
    ViewRevision,
};

use crate::protocol::{
    KeyboardParityObservation, KeyboardScenePreset, PlatformBehaviorProtocol,
    PreferenceScenePreset, RegionScenePreset, TouchTargetPreset,
};

/// Driver that executes Story 11 domain operations against `foundation_ui::inspection::behavior`.
#[derive(Default)]
pub(crate) struct FoundationUiBehaviorDriver;

impl FoundationUiBehaviorDriver {
    fn handle(session_id: &str, window_name: &str, control_id: &str) -> ControlHandle {
        ControlHandle::new(
            SessionId::new(session_id),
            window_name,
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

    fn base_tree(
        session_id: &str,
        window_name: &str,
        coordinates: CoordinateSpace,
        scale_factor: f64,
    ) -> ControlTree {
        ControlTree {
            session_id: SessionId::new(session_id),
            window_name: window_name.to_owned(),
            view_revision: ViewRevision::new(1),
            coordinates,
            scale_factor,
            nodes: Vec::new(),
            focus_order: Vec::new(),
            active_descendant: None,
            semantic_mismatches: Vec::new(),
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "Helper builds one deterministic control node for driver scene fixtures"
    )]
    fn node(
        session_id: &str,
        window_name: &str,
        control_id: &str,
        parent: Option<&str>,
        role: ControlRole,
        author_name: Option<&str>,
        accessible_name: Option<&str>,
        bounds: Option<Bounds>,
    ) -> ControlNode {
        ControlNode {
            handle: Self::handle(session_id, window_name, control_id),
            parent: parent.map(|parent_id| Self::handle(session_id, window_name, parent_id)),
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

    fn build_keyboard_tree(
        session_id: &str,
        window_name: &str,
        preset: KeyboardScenePreset,
    ) -> ControlTree {
        match preset {
            KeyboardScenePreset::ReachableInteractive => {
                Self::build_reachable_keyboard_tree(session_id, window_name)
            }
            KeyboardScenePreset::UnreachableAndCyclic => {
                Self::build_unreachable_and_cyclic_tree(session_id, window_name)
            }
            KeyboardScenePreset::SemanticMismatchAndMissingName => {
                Self::build_semantic_mismatch_tree(session_id, window_name)
            }
            KeyboardScenePreset::Empty => {
                Self::base_tree(session_id, window_name, CoordinateSpace::WindowPoints, 2.0)
            }
        }
    }

    fn build_reachable_keyboard_tree(session_id: &str, window_name: &str) -> ControlTree {
        let mut tree = Self::base_tree(session_id, window_name, CoordinateSpace::CssPixels, 1.0);
        let mut submit = Self::node(
            session_id,
            window_name,
            "submit-btn",
            Some("root"),
            ControlRole::Button,
            Some("submit-btn"),
            Some("Submit"),
            Some(Self::rect(16.0, 100.0, 120.0, 40.0)),
        );
        submit.declared_role = Some(ControlRole::Button);
        submit.supported_actions = vec![ControlAction::Click, ControlAction::Activate];

        let mut disabled = Self::node(
            session_id,
            window_name,
            "reset-btn",
            Some("root"),
            ControlRole::Button,
            Some("reset-btn"),
            Some("Reset"),
            Some(Self::rect(150.0, 100.0, 100.0, 40.0)),
        );
        disabled.state = ControlState::default().with_enabled(false);

        let mut tab = Self::node(
            session_id,
            window_name,
            "tab-overview",
            Some("root"),
            ControlRole::Tab,
            Some("tab-overview"),
            Some("Overview"),
            Some(Self::rect(16.0, 20.0, 90.0, 32.0)),
        );
        tab.supported_actions = vec![ControlAction::Click];

        tree.nodes = vec![
            Self::node(
                session_id,
                window_name,
                "root",
                None,
                ControlRole::Window,
                Some("main-window"),
                Some("Main Window"),
                Some(Self::rect(0.0, 0.0, 800.0, 600.0)),
            ),
            Self::node(
                session_id,
                window_name,
                "title",
                Some("root"),
                ControlRole::Heading,
                Some("page-title"),
                Some("Settings"),
                Some(Self::rect(16.0, 8.0, 200.0, 24.0)),
            ),
            submit,
            disabled,
            tab,
        ];
        tree.focus_order = vec![Self::handle(session_id, window_name, "submit-btn")];
        tree.active_descendant = Some(Self::handle(session_id, window_name, "tab-overview"));
        tree
    }

    fn build_unreachable_and_cyclic_tree(session_id: &str, window_name: &str) -> ControlTree {
        let mut tree = Self::base_tree(session_id, window_name, CoordinateSpace::CssPixels, 1.0);
        tree.nodes = vec![
            Self::node(
                session_id,
                window_name,
                "root",
                None,
                ControlRole::Window,
                Some("root"),
                Some("Root"),
                None,
            ),
            Self::node(
                session_id,
                window_name,
                "primary-btn",
                Some("root"),
                ControlRole::Button,
                Some("primary-btn"),
                Some("Primary"),
                Some(Self::rect(16.0, 40.0, 80.0, 32.0)),
            ),
            Self::node(
                session_id,
                window_name,
                "secondary-btn",
                Some("root"),
                ControlRole::Button,
                Some("secondary-btn"),
                Some("Secondary"),
                Some(Self::rect(16.0, 90.0, 80.0, 32.0)),
            ),
            Self::node(
                session_id,
                window_name,
                "alerts-switch",
                Some("root"),
                ControlRole::Switch,
                Some("alerts-switch"),
                Some("Alerts"),
                Some(Self::rect(16.0, 140.0, 50.0, 30.0)),
            ),
            Self::node(
                session_id,
                window_name,
                "cycle-a",
                Some("cycle-b"),
                ControlRole::Text,
                Some("cycle-a"),
                Some("A"),
                None,
            ),
            Self::node(
                session_id,
                window_name,
                "cycle-b",
                Some("cycle-a"),
                ControlRole::Text,
                Some("cycle-b"),
                Some("B"),
                None,
            ),
        ];
        tree.focus_order = vec![
            Self::handle(session_id, window_name, "primary-btn"),
            Self::handle(session_id, window_name, "secondary-btn"),
            Self::handle(session_id, window_name, "primary-btn"),
            Self::handle(session_id, window_name, "missing-node"),
        ];
        tree.active_descendant = Some(ControlHandle::new(
            SessionId::new("foreign-session"),
            window_name,
            ViewRevision::new(1),
            "foreign-node",
        ));
        tree
    }

    fn build_semantic_mismatch_tree(session_id: &str, window_name: &str) -> ControlTree {
        let mut tree = Self::base_tree(session_id, window_name, CoordinateSpace::CssPixels, 1.0);
        let mut mismatch_link = Self::node(
            session_id,
            window_name,
            "save-link",
            Some("root"),
            ControlRole::Link,
            Some("save-link"),
            Some("Save"),
            Some(Self::rect(16.0, 40.0, 80.0, 32.0)),
        );
        mismatch_link.declared_role = Some(ControlRole::Button);

        let unnamed_btn = Self::node(
            session_id,
            window_name,
            "unnamed-btn",
            Some("root"),
            ControlRole::Button,
            None,
            Some("   "),
            Some(Self::rect(16.0, 90.0, 80.0, 32.0)),
        );

        tree.nodes = vec![
            Self::node(
                session_id,
                window_name,
                "root",
                None,
                ControlRole::Window,
                Some("root"),
                Some("Root"),
                None,
            ),
            mismatch_link,
            unnamed_btn,
        ];
        tree.focus_order = vec![
            Self::handle(session_id, window_name, "save-link"),
            Self::handle(session_id, window_name, "unnamed-btn"),
        ];
        tree
    }

    const fn platform_coordinates(platform: WindowSource) -> (CoordinateSpace, f64) {
        match platform {
            WindowSource::Ios => (CoordinateSpace::WindowPoints, 3.0),
            WindowSource::Android | WindowSource::Gpui => (CoordinateSpace::WindowPixels, 2.0),
            WindowSource::Web => (CoordinateSpace::CssPixels, 1.0),
        }
    }

    fn build_touch_tree(
        session_id: &str,
        window_name: &str,
        platform: WindowSource,
        preset: TouchTargetPreset,
        min_size: f64,
    ) -> ControlTree {
        let (coordinates, scale_factor) = Self::platform_coordinates(platform);
        let mut tree = Self::base_tree(session_id, window_name, coordinates, scale_factor);

        match preset {
            TouchTargetPreset::CompliantWithExpandedHitBounds => {
                let mut hit_expanded = Self::node(
                    session_id,
                    window_name,
                    "icon-btn",
                    None,
                    ControlRole::Button,
                    Some("icon-btn"),
                    Some("Icon Action"),
                    Some(Self::rect(10.0, 10.0, 20.0, 20.0)),
                );
                hit_expanded.hit_bounds = Fact::Measured(Self::rect(0.0, 0.0, min_size, min_size));

                let exact_min = Self::node(
                    session_id,
                    window_name,
                    "primary-btn",
                    None,
                    ControlRole::Button,
                    Some("primary-btn"),
                    Some("Primary Action"),
                    Some(Self::rect(64.0, 0.0, min_size, min_size)),
                );
                let static_label = Self::node(
                    session_id,
                    window_name,
                    "caption-label",
                    None,
                    ControlRole::Text,
                    Some("caption-label"),
                    Some("Caption"),
                    Some(Self::rect(0.0, 64.0, 12.0, 12.0)),
                );
                tree.nodes = vec![hit_expanded, exact_min, static_label];
            }
            TouchTargetPreset::UndersizedTarget => {
                let undersized = Self::node(
                    session_id,
                    window_name,
                    "undersized-btn",
                    None,
                    ControlRole::Button,
                    Some("undersized-btn"),
                    Some("Compact Button"),
                    Some(Self::rect(0.0, 0.0, min_size, min_size - 0.5)),
                );
                tree.nodes = vec![undersized];
            }
            TouchTargetPreset::MissingBoundsTarget => {
                let unmeasured = Self::node(
                    session_id,
                    window_name,
                    "unmeasured-btn",
                    None,
                    ControlRole::Button,
                    Some("unmeasured-btn"),
                    Some("Unmeasured Button"),
                    None,
                );
                tree.nodes = vec![unmeasured];
            }
        }

        tree
    }

    fn build_preference_snapshots(
        platform: WindowSource,
        preset: PreferenceScenePreset,
    ) -> (PreferenceSnapshot, PreferenceSnapshot) {
        let baseline = PreferenceSnapshot::new(platform)
            .with_appearance(ThemeAppearance::Light)
            .with_text_scale(1.0)
            .with_reduced_motion(false)
            .with_color("surface", "#FFFFFF")
            .with_color("text", "#111111")
            .with_decorative_animations_active(true)
            .with_state_feedback_preserved(true);

        match preset {
            PreferenceScenePreset::CompliantAllPreferences => {
                let updated = PreferenceSnapshot::new(platform)
                    .with_appearance(ThemeAppearance::Dark)
                    .with_text_scale(1.5)
                    .with_reduced_motion(true)
                    .with_color("surface", "#121212")
                    .with_color("text", "#F5F5F5")
                    .with_decorative_animations_active(false)
                    .with_state_feedback_preserved(true);
                (baseline, updated)
            }
            PreferenceScenePreset::ClippedTextScaling => {
                let updated = PreferenceSnapshot::new(platform)
                    .with_appearance(ThemeAppearance::Dark)
                    .with_text_scale(1.5)
                    .with_reduced_motion(true)
                    .with_clipped_controls(vec!["header-title".to_owned()])
                    .with_color("surface", "#121212")
                    .with_color("text", "#F5F5F5")
                    .with_decorative_animations_active(false)
                    .with_state_feedback_preserved(true);
                (baseline, updated)
            }
            PreferenceScenePreset::StaleColorsAndActiveMotion => {
                let updated = PreferenceSnapshot::new(platform)
                    .with_appearance(ThemeAppearance::Dark)
                    .with_text_scale(1.5)
                    .with_reduced_motion(true)
                    .with_color("surface", "#FFFFFF")
                    .with_color("text", "#111111")
                    .with_decorative_animations_active(true)
                    .with_state_feedback_preserved(true);
                (baseline, updated)
            }
            PreferenceScenePreset::MissingPreferenceEvidence => (
                PreferenceSnapshot::new(platform),
                PreferenceSnapshot::new(platform),
            ),
        }
    }

    fn build_region_scene(
        session_id: &str,
        window_name: &str,
        preset: RegionScenePreset,
    ) -> (ControlTree, Bounds) {
        let default_viewport = Self::rect(0.0, 0.0, 1000.0, 800.0);
        match preset {
            RegionScenePreset::HierarchicalWithUnmappedControl => (
                Self::build_hierarchical_region_tree(session_id, window_name, default_viewport),
                default_viewport,
            ),
            RegionScenePreset::OverlappingSiblingRegions => (
                Self::build_overlapping_sibling_tree(session_id, window_name),
                default_viewport,
            ),
            RegionScenePreset::MissingRegionBounds => {
                let mut tree =
                    Self::base_tree(session_id, window_name, CoordinateSpace::WindowPoints, 2.0);
                tree.nodes = vec![Self::node(
                    session_id,
                    window_name,
                    "content",
                    None,
                    ControlRole::ScrollArea,
                    Some("content"),
                    Some("Scroll Content"),
                    None,
                )];
                (tree, default_viewport)
            }
            RegionScenePreset::InvalidViewport => (
                Self::build_overlapping_sibling_tree(session_id, window_name),
                Self::rect(0.0, 0.0, 0.0, 800.0),
            ),
        }
    }

    fn build_hierarchical_region_tree(
        session_id: &str,
        window_name: &str,
        viewport: Bounds,
    ) -> ControlTree {
        let mut tree = Self::base_tree(session_id, window_name, CoordinateSpace::CssPixels, 1.0);
        let mk = |id, parent, role, author, name, bounds| {
            Self::node(
                session_id,
                window_name,
                id,
                parent,
                role,
                author,
                name,
                bounds,
            )
        };
        tree.nodes = vec![
            mk(
                "root",
                None,
                ControlRole::Window,
                Some("app"),
                Some("App"),
                Some(viewport),
            ),
            mk(
                "hdr",
                Some("root"),
                ControlRole::Region,
                Some("header"),
                Some("Top Header"),
                Some(Self::rect(0.0, 0.0, 1000.0, 100.0)),
            ),
            mk(
                "hdr-title",
                Some("hdr"),
                ControlRole::Heading,
                Some("hdr-title"),
                Some("Workspace"),
                Some(Self::rect(20.0, 20.0, 200.0, 40.0)),
            ),
            mk(
                "nav",
                Some("root"),
                ControlRole::Region,
                Some("navigation"),
                Some("Primary Navigation"),
                Some(Self::rect(0.0, 100.0, 200.0, 600.0)),
            ),
            mk(
                "nav-home",
                Some("nav"),
                ControlRole::Link,
                Some("nav-home"),
                Some("Home"),
                Some(Self::rect(16.0, 120.0, 160.0, 32.0)),
            ),
            mk(
                "main",
                Some("root"),
                ControlRole::Region,
                Some("main"),
                Some("Main Workspace"),
                Some(Self::rect(200.0, 100.0, 800.0, 600.0)),
            ),
            mk(
                "toolbar",
                Some("main"),
                ControlRole::Toolbar,
                Some("editor-toolbar"),
                Some("Editor Toolbar"),
                Some(Self::rect(200.0, 100.0, 800.0, 50.0)),
            ),
            mk(
                "save-btn",
                Some("toolbar"),
                ControlRole::Button,
                Some("save-btn"),
                Some("Save"),
                Some(Self::rect(216.0, 108.0, 80.0, 32.0)),
            ),
            mk(
                "ftr",
                Some("root"),
                ControlRole::Region,
                Some("footer"),
                Some("Status Footer"),
                Some(Self::rect(0.0, 700.0, 1000.0, 100.0)),
            ),
            mk(
                "orphan-fab",
                Some("root"),
                ControlRole::Button,
                Some("orphan-fab"),
                Some("Floating Action"),
                Some(Self::rect(1050.0, 850.0, 40.0, 40.0)),
            ),
        ];
        tree
    }

    fn build_overlapping_sibling_tree(session_id: &str, window_name: &str) -> ControlTree {
        let mut tree = Self::base_tree(session_id, window_name, CoordinateSpace::CssPixels, 1.0);
        tree.nodes = vec![
            Self::node(
                session_id,
                window_name,
                "sidebar",
                None,
                ControlRole::Region,
                Some("sidebar"),
                Some("Sidebar"),
                Some(Self::rect(0.0, 0.0, 300.0, 800.0)),
            ),
            Self::node(
                session_id,
                window_name,
                "dialog",
                None,
                ControlRole::Dialog,
                Some("confirm-dialog"),
                Some("Confirm"),
                Some(Self::rect(200.0, 200.0, 400.0, 300.0)),
            ),
        ];
        tree
    }
}

impl PlatformBehaviorProtocol for FoundationUiBehaviorDriver {
    fn evaluate_keyboard_parity(
        &mut self,
        session_id: &str,
        window_name: &str,
        preset: KeyboardScenePreset,
        config: &FocusOrderCheckConfig,
    ) -> KeyboardParityObservation {
        let tree = Self::build_keyboard_tree(session_id, window_name, preset);
        let snapshot_before = tree.clone();
        let report = check_keyboard_and_assistive_parity(&tree, config);
        let tree_unchanged = tree == snapshot_before;
        KeyboardParityObservation {
            tree_unchanged,
            report,
        }
    }

    fn evaluate_touch_targets(
        &mut self,
        session_id: &str,
        window_name: &str,
        platform: WindowSource,
        preset: TouchTargetPreset,
        config: &PlatformPreferenceConfig,
    ) -> TouchTargetReport {
        let min_size = config.min_touch_target_for(platform);
        let tree = Self::build_touch_tree(session_id, window_name, platform, preset, min_size);
        check_touch_targets(&tree, min_size)
    }

    fn evaluate_preferences(
        &mut self,
        platform: WindowSource,
        preset: PreferenceScenePreset,
        config: &PlatformPreferenceConfig,
    ) -> PreferenceAuditReport {
        let (before, after) = Self::build_preference_snapshots(platform, preset);
        check_preference_response(&before, &after, config)
    }

    fn build_regions(
        &mut self,
        session_id: &str,
        window_name: &str,
        preset: RegionScenePreset,
    ) -> RegionMap {
        let (tree, viewport) = Self::build_region_scene(session_id, window_name, preset);
        build_region_map(&tree, viewport)
    }
}
