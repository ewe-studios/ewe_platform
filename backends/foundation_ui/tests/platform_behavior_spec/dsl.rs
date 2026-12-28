//! Domain-specific language (DSL) for Story 11 platform behavior scenarios.
//!
//! This module resolves per-case aliases, invokes protocol operations, and owns every
//! business assertion with caller-location tracking.

use foundation_context::{ContextualAlias, Ctx};
use foundation_inspect::window::WindowSource;
use foundation_ui::inspection::behavior::{
    AuditStatus, FocusOrderCheckConfig, PlatformPreferenceConfig, PreferenceAuditReport,
    RegionKind, RegionMap, TouchTargetReport,
};
use foundation_ui::inspection::{ControlRole, SemanticMismatchKind};

use crate::protocol::{
    KeyboardParityObservation, KeyboardScenePreset, PlatformBehaviorProtocol,
    PreferenceScenePreset, RegionScenePreset, TouchTargetPreset,
};

/// Shared step definitions and business assertions for Story 11 scenarios.
pub(crate) struct PlatformBehaviorDsl<'a, D> {
    driver: &'a mut D,
    session_alias: ContextualAlias,
    window_alias: ContextualAlias,
    keyboard_preset: Option<KeyboardScenePreset>,
    keyboard_config: FocusOrderCheckConfig,
    keyboard_observation: Option<KeyboardParityObservation>,
    touch_platform: Option<WindowSource>,
    touch_preset: Option<TouchTargetPreset>,
    preference_config: PlatformPreferenceConfig,
    touch_report: Option<TouchTargetReport>,
    preference_platform: Option<WindowSource>,
    preference_preset: Option<PreferenceScenePreset>,
    preference_report: Option<PreferenceAuditReport>,
    region_preset: Option<RegionScenePreset>,
    region_map: Option<RegionMap>,
}

impl<'a, D: PlatformBehaviorProtocol> PlatformBehaviorDsl<'a, D> {
    /// Create a fresh DSL instance bound to one test context and protocol driver.
    pub(crate) fn new(ctx: &Ctx, driver: &'a mut D) -> Self {
        Self {
            driver,
            session_alias: ctx.alias("behavior-session"),
            window_alias: ctx.alias("behavior-window"),
            keyboard_preset: None,
            keyboard_config: FocusOrderCheckConfig::default(),
            keyboard_observation: None,
            touch_platform: None,
            touch_preset: None,
            preference_config: PlatformPreferenceConfig::default(),
            touch_report: None,
            preference_platform: None,
            preference_preset: None,
            preference_report: None,
            region_preset: None,
            region_map: None,
        }
    }

    // -------------------------------------------------------------------------
    // Feature 01: Keyboard traversal, focus order, and assistive parity
    // -------------------------------------------------------------------------

    /// Configure a control tree where every enabled interactive control is reachable.
    #[track_caller]
    pub(crate) fn given_a_control_tree_with_reachable_interactive_controls(&mut self) {
        self.keyboard_preset = Some(KeyboardScenePreset::ReachableInteractive);
        assert_eq!(
            self.keyboard_preset,
            Some(KeyboardScenePreset::ReachableInteractive),
            "reachable keyboard scene must be selected"
        );
    }

    /// Configure a control tree with an unreachable control, focus cycles, and dangling handles.
    #[track_caller]
    pub(crate) fn given_a_control_tree_with_unreachable_controls_and_focus_cycles(&mut self) {
        self.keyboard_preset = Some(KeyboardScenePreset::UnreachableAndCyclic);
        assert_eq!(
            self.keyboard_preset,
            Some(KeyboardScenePreset::UnreachableAndCyclic),
            "unreachable and cyclic keyboard scene must be selected"
        );
    }

    /// Configure a control tree with missing accessible names and authored-versus-platform role mismatches.
    #[track_caller]
    pub(crate) fn given_a_control_tree_with_missing_names_and_role_mismatches(&mut self) {
        self.keyboard_preset = Some(KeyboardScenePreset::SemanticMismatchAndMissingName);
        assert_eq!(
            self.keyboard_preset,
            Some(KeyboardScenePreset::SemanticMismatchAndMissingName),
            "semantic mismatch keyboard scene must be selected"
        );
    }

    /// Configure an empty control tree without runtime accessibility nodes.
    #[track_caller]
    pub(crate) fn given_an_empty_control_tree(&mut self) {
        self.keyboard_preset = Some(KeyboardScenePreset::Empty);
        assert_eq!(
            self.keyboard_preset,
            Some(KeyboardScenePreset::Empty),
            "empty keyboard scene must be selected"
        );
    }

    /// Evaluate keyboard reachability, focus order, and assistive parity on the selected tree.
    pub(crate) fn when_i_evaluate_keyboard_and_assistive_parity(&mut self) {
        let preset = self.keyboard_preset.expect("select a keyboard scene first");
        let observation = self.driver.evaluate_keyboard_parity(
            self.session_alias.value(),
            self.window_alias.value(),
            preset,
            &self.keyboard_config,
        );
        self.keyboard_observation = Some(observation);
    }

    /// Verify that keyboard parity passes without mutating the discovered control tree.
    #[track_caller]
    pub(crate) fn then_keyboard_parity_passes_without_mutating_the_tree(&self) {
        let observed = self
            .keyboard_observation
            .as_ref()
            .expect("evaluate keyboard parity first");
        assert!(
            observed.tree_unchanged,
            "keyboard parity evaluation must not mutate the control tree"
        );
        assert!(observed.report.is_pass(), "keyboard parity must pass");
        assert_eq!(observed.report.status, AuditStatus::Pass);
        assert_eq!(observed.report.interactive_control_count, 2);
        assert_eq!(observed.report.unreachable_controls, Vec::new());
        assert_eq!(observed.report.focus_cycles, Vec::<Vec<_>>::new());
        assert_eq!(observed.report.semantic_mismatches, Vec::new());
    }

    /// Verify that unreachable controls, duplicate stops, focus cycles, parent cycles, and dangling handles fail.
    #[track_caller]
    pub(crate) fn then_keyboard_parity_flags_unreachable_controls_and_cycles(&self) {
        let observed = self
            .keyboard_observation
            .as_ref()
            .expect("evaluate keyboard parity first");
        assert!(
            observed.tree_unchanged,
            "keyboard parity evaluation must not mutate the control tree"
        );
        assert_eq!(observed.report.status, AuditStatus::Fail);
        assert!(
            observed
                .report
                .unreachable_controls
                .iter()
                .any(|handle| handle.control_id == "alerts-switch"),
            "unreachable interactive switch must be flagged"
        );
        assert!(
            observed
                .report
                .duplicate_focus_stops
                .iter()
                .any(|handle| handle.control_id == "primary-btn"),
            "duplicate focus stop must be flagged"
        );
        assert!(
            !observed.report.focus_cycles.is_empty(),
            "repeated focus sequence must report a focus cycle"
        );
        assert_eq!(
            observed.report.parent_cycles.len(),
            2,
            "parent cycle nodes must be reported"
        );
        assert_eq!(
            observed.report.dangling_focus_handles.len(),
            2,
            "missing and foreign focus handles must be reported"
        );
    }

    /// Verify that missing accessible names and authored-versus-platform role mismatches fail.
    #[track_caller]
    pub(crate) fn then_keyboard_parity_flags_missing_names_and_role_mismatches(&self) {
        let observed = self
            .keyboard_observation
            .as_ref()
            .expect("evaluate keyboard parity first");
        assert!(
            observed.tree_unchanged,
            "keyboard parity evaluation must not mutate the control tree"
        );
        assert_eq!(observed.report.status, AuditStatus::Fail);
        assert!(
            observed
                .report
                .missing_accessible_names
                .iter()
                .any(|handle| handle.control_id == "unnamed-btn"),
            "unnamed interactive button must be flagged"
        );
        let has_role_mismatch = observed.report.semantic_mismatches.iter().any(|mismatch| {
            mismatch.handle.control_id == "save-link"
                && mismatch.kind == SemanticMismatchKind::RoleMismatch
                && mismatch.declared_role == Some(ControlRole::Button)
                && mismatch.computed_role == ControlRole::Link
        });
        assert!(
            has_role_mismatch,
            "authored-versus-platform role mismatch must report both roles"
        );
    }

    /// Verify that an empty control tree returns `unknown` instead of passing.
    #[track_caller]
    pub(crate) fn then_keyboard_parity_returns_unknown_instead_of_pass(&self) {
        let observed = self
            .keyboard_observation
            .as_ref()
            .expect("evaluate keyboard parity first");
        assert_eq!(observed.report.status, AuditStatus::Unknown);
        assert!(!observed.report.is_pass());
        assert!(
            !observed.report.notes.is_empty(),
            "unknown parity status must include an explanatory note"
        );
    }

    // -------------------------------------------------------------------------
    // Feature 02: Native touch targets, text scaling, theme, and reduced motion
    // -------------------------------------------------------------------------

    /// Configure a platform control tree with compliant hit bounds meeting the platform minimum.
    #[track_caller]
    pub(crate) fn given_compliant_touch_targets_with_hit_bounds(&mut self, platform: WindowSource) {
        self.touch_platform = Some(platform);
        self.touch_preset = Some(TouchTargetPreset::CompliantWithExpandedHitBounds);
        assert_eq!(self.touch_platform, Some(platform));
    }

    /// Configure a platform control tree with an undersized interactive control.
    #[track_caller]
    pub(crate) fn given_an_undersized_touch_target(&mut self, platform: WindowSource) {
        self.touch_platform = Some(platform);
        self.touch_preset = Some(TouchTargetPreset::UndersizedTarget);
        assert_eq!(self.touch_platform, Some(platform));
    }

    /// Configure a platform control tree whose interactive control omits runtime bounds.
    #[track_caller]
    pub(crate) fn given_a_touch_target_with_missing_bounds(&mut self, platform: WindowSource) {
        self.touch_platform = Some(platform);
        self.touch_preset = Some(TouchTargetPreset::MissingBoundsTarget);
        assert_eq!(self.touch_platform, Some(platform));
    }

    /// Run native touch target evaluation for the selected platform scene.
    pub(crate) fn when_i_audit_touch_targets(&mut self) {
        let platform = self.touch_platform.expect("select a touch platform first");
        let preset = self.touch_preset.expect("select a touch scene first");
        let report = self.driver.evaluate_touch_targets(
            self.session_alias.value(),
            self.window_alias.value(),
            platform,
            preset,
            &self.preference_config,
        );
        self.touch_report = Some(report);
    }

    /// Verify that touch target evaluation passes at the expected platform minimum using hit bounds.
    #[track_caller]
    pub(crate) fn then_touch_targets_pass_at_platform_minimum(&self, expected_min: f64) {
        let report = self
            .touch_report
            .as_ref()
            .expect("audit touch targets first");
        assert!(report.is_pass(), "compliant touch targets must pass");
        assert_eq!(report.status, AuditStatus::Pass);
        assert!(
            (report.min_size - expected_min).abs() < f64::EPSILON,
            "platform minimum must equal {expected_min}"
        );
        assert_eq!(report.checked_count, 2);
        assert_eq!(report.passed_count, 2);
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.hit_bounds_verified),
            "expanded hit bounds must be verified"
        );
    }

    /// Verify that an undersized interactive target fails at the expected platform minimum.
    #[track_caller]
    pub(crate) fn then_touch_targets_fail_below_platform_minimum(&self, expected_min: f64) {
        let report = self
            .touch_report
            .as_ref()
            .expect("audit touch targets first");
        assert_eq!(report.status, AuditStatus::Fail);
        assert!(
            (report.min_size - expected_min).abs() < f64::EPSILON,
            "platform minimum must equal {expected_min}"
        );
        assert_eq!(report.failed_findings().len(), 1);
    }

    /// Verify that missing touch target bounds return `unknown` instead of passing.
    #[track_caller]
    pub(crate) fn then_touch_targets_return_unknown_for_missing_bounds(&self) {
        let report = self
            .touch_report
            .as_ref()
            .expect("audit touch targets first");
        assert_eq!(report.status, AuditStatus::Unknown);
        assert!(!report.is_pass());
        assert_eq!(report.unknown_findings().len(), 1);
    }

    /// Configure compliant text scaling, theme switching, and reduced-motion snapshots.
    #[track_caller]
    pub(crate) fn given_compliant_preference_transition(&mut self, platform: WindowSource) {
        self.preference_platform = Some(platform);
        self.preference_preset = Some(PreferenceScenePreset::CompliantAllPreferences);
        assert_eq!(self.preference_platform, Some(platform));
    }

    /// Configure a preference transition where enlarged text causes clipped controls.
    #[track_caller]
    pub(crate) fn given_clipped_text_scaling_transition(&mut self, platform: WindowSource) {
        self.preference_platform = Some(platform);
        self.preference_preset = Some(PreferenceScenePreset::ClippedTextScaling);
        assert_eq!(self.preference_platform, Some(platform));
    }

    /// Configure a transition with stale theme colors and active decorative motion under reduced motion.
    #[track_caller]
    pub(crate) fn given_stale_theme_and_active_decorative_motion(
        &mut self,
        platform: WindowSource,
    ) {
        self.preference_platform = Some(platform);
        self.preference_preset = Some(PreferenceScenePreset::StaleColorsAndActiveMotion);
        assert_eq!(self.preference_platform, Some(platform));
    }

    /// Configure preference snapshots that omit scaling, theme, and reduced-motion evidence.
    #[track_caller]
    pub(crate) fn given_missing_preference_evidence(&mut self, platform: WindowSource) {
        self.preference_platform = Some(platform);
        self.preference_preset = Some(PreferenceScenePreset::MissingPreferenceEvidence);
        assert_eq!(self.preference_platform, Some(platform));
    }

    /// Evaluate text scaling, theme switching, and reduced-motion response.
    pub(crate) fn when_i_audit_user_preferences(&mut self) {
        let platform = self
            .preference_platform
            .expect("select a preference platform first");
        let preset = self
            .preference_preset
            .expect("select a preference scene first");
        let report = self
            .driver
            .evaluate_preferences(platform, preset, &self.preference_config);
        self.preference_report = Some(report);
    }

    /// Verify that enlarged text scaling passes without clipped controls.
    #[track_caller]
    pub(crate) fn then_text_scaling_passes_without_clipping(&self) {
        let report = self
            .preference_report
            .as_ref()
            .expect("audit preferences first");
        assert!(report.is_pass(), "compliant preference audit must pass");
        assert_eq!(report.text_scaling_status, AuditStatus::Pass);
        assert_eq!(report.clipped_controls, Vec::<String>::new());
    }

    /// Verify that clipped controls fail the text scaling audit.
    #[track_caller]
    pub(crate) fn then_clipped_text_scaling_fails_audit(&self) {
        let report = self
            .preference_report
            .as_ref()
            .expect("audit preferences first");
        assert_eq!(report.status, AuditStatus::Fail);
        assert_eq!(report.text_scaling_status, AuditStatus::Fail);
        assert_eq!(report.clipped_controls, vec!["header-title".to_owned()]);
    }

    /// Verify that theme switching updates colors and reduced motion disables decorative animations while keeping state feedback.
    #[track_caller]
    pub(crate) fn then_theme_updates_colors_and_reduced_motion_preserves_state_feedback(&self) {
        let report = self
            .preference_report
            .as_ref()
            .expect("audit preferences first");
        assert!(report.is_pass(), "compliant preference audit must pass");
        assert_eq!(report.theme_switch_status, AuditStatus::Pass);
        assert_eq!(
            report.updated_color_keys,
            vec!["surface".to_owned(), "text".to_owned()]
        );
        assert_eq!(report.contrast_failures, Vec::<String>::new());
        assert_eq!(report.reduced_motion_status, AuditStatus::Pass);
        assert_eq!(report.decorative_animations_disabled, Some(true));
        assert_eq!(report.state_feedback_preserved, Some(true));
    }

    /// Verify that stale theme colors and active decorative animations both fail.
    #[track_caller]
    pub(crate) fn then_stale_theme_and_active_decorative_motion_fail_audit(&self) {
        let report = self
            .preference_report
            .as_ref()
            .expect("audit preferences first");
        assert_eq!(report.status, AuditStatus::Fail);
        assert_eq!(report.theme_switch_status, AuditStatus::Fail);
        assert_eq!(report.updated_color_keys, Vec::<String>::new());
        assert_eq!(report.reduced_motion_status, AuditStatus::Fail);
        assert_eq!(report.decorative_animations_disabled, Some(false));
    }

    /// Verify that missing preference evidence yields `unknown` across all preference checks.
    #[track_caller]
    pub(crate) fn then_missing_preference_evidence_returns_unknown(&self) {
        let report = self
            .preference_report
            .as_ref()
            .expect("audit preferences first");
        assert_eq!(report.status, AuditStatus::Unknown);
        assert_eq!(report.text_scaling_status, AuditStatus::Unknown);
        assert_eq!(report.theme_switch_status, AuditStatus::Unknown);
        assert_eq!(report.reduced_motion_status, AuditStatus::Unknown);
    }

    // -------------------------------------------------------------------------
    // Feature 03: Structured region mapping
    // -------------------------------------------------------------------------

    /// Configure a viewport tree with hierarchical regions and one unmapped floating button.
    #[track_caller]
    pub(crate) fn given_a_hierarchical_region_tree_with_an_unmapped_control(&mut self) {
        self.region_preset = Some(RegionScenePreset::HierarchicalWithUnmappedControl);
        assert_eq!(
            self.region_preset,
            Some(RegionScenePreset::HierarchicalWithUnmappedControl)
        );
    }

    /// Configure a viewport tree with overlapping non-hierarchical sibling regions.
    #[track_caller]
    pub(crate) fn given_overlapping_sibling_regions(&mut self) {
        self.region_preset = Some(RegionScenePreset::OverlappingSiblingRegions);
        assert_eq!(
            self.region_preset,
            Some(RegionScenePreset::OverlappingSiblingRegions)
        );
    }

    /// Configure a viewport tree with a region missing measured runtime bounds.
    #[track_caller]
    pub(crate) fn given_a_region_with_missing_bounds(&mut self) {
        self.region_preset = Some(RegionScenePreset::MissingRegionBounds);
        assert_eq!(
            self.region_preset,
            Some(RegionScenePreset::MissingRegionBounds)
        );
    }

    /// Configure a region scene evaluated against an invalid zero-width viewport.
    #[track_caller]
    pub(crate) fn given_an_invalid_viewport_for_region_mapping(&mut self) {
        self.region_preset = Some(RegionScenePreset::InvalidViewport);
        assert_eq!(self.region_preset, Some(RegionScenePreset::InvalidViewport));
    }

    /// Build the structured region map for the selected scene.
    pub(crate) fn when_i_build_the_structured_region_map(&mut self) {
        let preset = self.region_preset.expect("select a region scene first");
        let map = self.driver.build_regions(
            self.session_alias.value(),
            self.window_alias.value(),
            preset,
        );
        self.region_map = Some(map);
    }

    /// Verify hierarchical region linkage, non-double-counted coverage, and unmapped control tracking.
    #[track_caller]
    pub(crate) fn then_regions_group_hierarchically_without_double_counting_coverage(&self) {
        let map = self.region_map.as_ref().expect("build region map first");
        assert!(map.is_pass(), "valid hierarchical region map must pass");
        assert_eq!(map.status, AuditStatus::Pass);
        assert_eq!(map.regions.len(), 5);
        assert_eq!(map.overlapping_regions, Vec::new());
        assert!(
            (map.total_coverage_percent - 100.0).abs() < 1e-6,
            "nested toolbar must not double-count total viewport coverage"
        );

        let main_region = map
            .regions
            .iter()
            .find(|region| region.id == "main")
            .expect("main region must exist");
        assert_eq!(main_region.kind, RegionKind::Main);
        assert_eq!(
            main_region.child_region_ids,
            vec!["editor-toolbar".to_owned()]
        );

        let toolbar_region = map
            .regions
            .iter()
            .find(|region| region.id == "editor-toolbar")
            .expect("toolbar region must exist");
        assert_eq!(toolbar_region.kind, RegionKind::Toolbar);
        assert_eq!(toolbar_region.parent_region_id.as_deref(), Some("main"));
        assert_eq!(toolbar_region.control_count, 1);

        assert_eq!(map.mapped_control_count, 3);
        assert_eq!(map.unmapped_control_count, 1);
        assert!(
            map.unmapped_controls
                .iter()
                .any(|handle| handle.control_id == "orphan-fab"),
            "control outside all regions must be tracked as unmapped"
        );
    }

    /// Verify that overlapping non-hierarchical sibling regions fail the region map check.
    #[track_caller]
    pub(crate) fn then_region_map_flags_sibling_overlap(&self) {
        let map = self.region_map.as_ref().expect("build region map first");
        assert_eq!(map.status, AuditStatus::Fail);
        assert_eq!(
            map.overlapping_regions,
            vec![("sidebar".to_owned(), "confirm-dialog".to_owned())]
        );
    }

    /// Verify that missing region bounds or an invalid viewport return `unknown`.
    #[track_caller]
    pub(crate) fn then_region_map_returns_unknown_with_note(&self) {
        let map = self.region_map.as_ref().expect("build region map first");
        assert_eq!(map.status, AuditStatus::Unknown);
        assert!(!map.is_pass());
        assert!(
            !map.notes.is_empty(),
            "unknown region map status must include an explanatory note"
        );
    }
}
