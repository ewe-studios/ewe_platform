//! Executable specification for Story 11 platform accessibility, preferences, and region mapping.
//!
//! Each scenario calls named domain steps in Given, When, Then order without
//! constructing drivers or executing assertions directly.

use foundation_context::Ctx;
use foundation_inspect::window::WindowSource;

use crate::dsl::PlatformBehaviorDsl;
use crate::protocol::PlatformBehaviorProtocol;

/// Fixture that owns the isolated context and one behavior protocol driver.
pub(crate) struct PlatformBehaviorFixture<D> {
    ctx: Ctx,
    driver: D,
}

impl<D: Default + PlatformBehaviorProtocol> PlatformBehaviorFixture<D> {
    /// Create a fresh isolated fixture for one scenario run.
    pub(crate) fn setup() -> Self {
        Self {
            ctx: Ctx::host(),
            driver: D::default(),
        }
    }

    fn dsl(&mut self) -> PlatformBehaviorDsl<'_, D> {
        PlatformBehaviorDsl::new(&self.ctx, &mut self.driver)
    }
}

/// Shared executable specification run identically over any [`PlatformBehaviorProtocol`] driver.
pub(crate) struct PlatformBehaviorSpec<'a, D> {
    fixture: &'a mut PlatformBehaviorFixture<D>,
}

impl<'a, D: Default + PlatformBehaviorProtocol> PlatformBehaviorSpec<'a, D> {
    /// Bind the specification to one scenario fixture.
    pub(crate) fn new(fixture: &'a mut PlatformBehaviorFixture<D>) -> Self {
        Self { fixture }
    }

    // -------------------------------------------------------------------------
    // Story 11 Feature 01: Keyboard traversal, focus order, and assistive parity
    // -------------------------------------------------------------------------

    /// Feature 01 (L1, L2): Keyboard traversal reaches every enabled interactive control without mutating the tree.
    pub(crate) fn keyboard_traversal_reaches_all_interactive_controls_without_mutating_tree(
        &mut self,
    ) {
        let mut dsl = self.fixture.dsl();
        dsl.given_a_control_tree_with_reachable_interactive_controls();
        dsl.when_i_evaluate_keyboard_and_assistive_parity();
        dsl.then_keyboard_parity_passes_without_mutating_the_tree();
    }

    /// Feature 01 (L1): Unreachable interactive controls, focus cycles, parent cycles, and dangling handles fail.
    pub(crate) fn keyboard_parity_flags_unreachable_controls_and_focus_cycles(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_a_control_tree_with_unreachable_controls_and_focus_cycles();
        dsl.when_i_evaluate_keyboard_and_assistive_parity();
        dsl.then_keyboard_parity_flags_unreachable_controls_and_cycles();
    }

    /// Feature 01 (L3): Missing accessible names and authored-versus-platform role mismatches fail.
    pub(crate) fn keyboard_parity_flags_missing_names_and_role_mismatches(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_a_control_tree_with_missing_names_and_role_mismatches();
        dsl.when_i_evaluate_keyboard_and_assistive_parity();
        dsl.then_keyboard_parity_flags_missing_names_and_role_mismatches();
    }

    /// Feature 01 (L4): Empty control trees return status `unknown` instead of passing.
    pub(crate) fn empty_control_tree_returns_unknown_for_keyboard_parity(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_an_empty_control_tree();
        dsl.when_i_evaluate_keyboard_and_assistive_parity();
        dsl.then_keyboard_parity_returns_unknown_instead_of_pass();
    }

    // -------------------------------------------------------------------------
    // Story 11 Feature 02: Native touch targets, text scaling, theme, and reduced motion
    // -------------------------------------------------------------------------

    /// Feature 02 (L1): iOS touch targets enforce a 44-point minimum using verified hit bounds.
    pub(crate) fn ios_touch_targets_enforce_44_point_minimum_using_hit_bounds(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_compliant_touch_targets_with_hit_bounds(WindowSource::Ios);
        dsl.when_i_audit_touch_targets();
        dsl.then_touch_targets_pass_at_platform_minimum(44.0);
    }

    /// Feature 02 (L1): An iOS touch target smaller than 44 points fails the audit.
    pub(crate) fn ios_touch_target_below_44_points_fails_audit(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_an_undersized_touch_target(WindowSource::Ios);
        dsl.when_i_audit_touch_targets();
        dsl.then_touch_targets_fail_below_platform_minimum(44.0);
    }

    /// Feature 02 (L1): Android touch targets enforce a 48-dp minimum using verified hit bounds.
    pub(crate) fn android_touch_targets_enforce_48_dp_minimum_using_hit_bounds(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_compliant_touch_targets_with_hit_bounds(WindowSource::Android);
        dsl.when_i_audit_touch_targets();
        dsl.then_touch_targets_pass_at_platform_minimum(48.0);
    }

    /// Feature 02 (L1): An Android touch target smaller than 48 dp fails the audit.
    pub(crate) fn android_touch_target_below_48_dp_fails_audit(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_an_undersized_touch_target(WindowSource::Android);
        dsl.when_i_audit_touch_targets();
        dsl.then_touch_targets_fail_below_platform_minimum(48.0);
    }

    /// Feature 02 (L1): Web touch targets enforce a 24-pixel minimum using verified hit bounds.
    pub(crate) fn web_touch_targets_enforce_24_pixel_minimum_using_hit_bounds(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_compliant_touch_targets_with_hit_bounds(WindowSource::Web);
        dsl.when_i_audit_touch_targets();
        dsl.then_touch_targets_pass_at_platform_minimum(24.0);
    }

    /// Feature 02 (L1): A desktop GPUI touch target smaller than 24 pixels fails the audit.
    pub(crate) fn gpui_touch_target_below_24_pixels_fails_audit(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_an_undersized_touch_target(WindowSource::Gpui);
        dsl.when_i_audit_touch_targets();
        dsl.then_touch_targets_fail_below_platform_minimum(24.0);
    }

    /// Feature 02 (L1): Touch targets without runtime bounds return status `unknown`.
    pub(crate) fn missing_touch_target_bounds_return_unknown(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_a_touch_target_with_missing_bounds(WindowSource::Web);
        dsl.when_i_audit_touch_targets();
        dsl.then_touch_targets_return_unknown_for_missing_bounds();
    }

    /// Feature 02 (L2): Enlarged text scaling without clipped controls passes.
    pub(crate) fn enlarged_text_scaling_without_clipping_passes(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_compliant_preference_transition(WindowSource::Web);
        dsl.when_i_audit_user_preferences();
        dsl.then_text_scaling_passes_without_clipping();
    }

    /// Feature 02 (L2): Clipped controls under enlarged text scaling fail the preference audit.
    pub(crate) fn clipped_text_scaling_fails_preference_audit(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_clipped_text_scaling_transition(WindowSource::Web);
        dsl.when_i_audit_user_preferences();
        dsl.then_clipped_text_scaling_fails_audit();
    }

    /// Feature 02 (L2, L3): Theme switching updates colors and reduced motion disables decorative animations while keeping state feedback.
    pub(crate) fn theme_switch_updates_colors_and_reduced_motion_preserves_state_feedback(
        &mut self,
    ) {
        let mut dsl = self.fixture.dsl();
        dsl.given_compliant_preference_transition(WindowSource::Web);
        dsl.when_i_audit_user_preferences();
        dsl.then_theme_updates_colors_and_reduced_motion_preserves_state_feedback();
    }

    /// Feature 02 (L2, L3): Unchanged theme colors and active decorative motion fail the audit.
    pub(crate) fn stale_theme_colors_and_active_decorative_motion_fail_preference_audit(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_stale_theme_and_active_decorative_motion(WindowSource::Web);
        dsl.when_i_audit_user_preferences();
        dsl.then_stale_theme_and_active_decorative_motion_fail_audit();
    }

    /// Feature 02 (L2, L3): Missing preference evidence returns status `unknown`.
    pub(crate) fn missing_preference_evidence_returns_unknown(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_missing_preference_evidence(WindowSource::Ios);
        dsl.when_i_audit_user_preferences();
        dsl.then_missing_preference_evidence_returns_unknown();
    }

    // -------------------------------------------------------------------------
    // Story 11 Feature 03: Structured region mapping
    // -------------------------------------------------------------------------

    /// Feature 03 (L3): Structured region maps group hierarchical regions without double-counting nested coverage and track unmapped controls.
    pub(crate) fn structured_region_map_groups_hierarchical_regions_without_double_counting_coverage(
        &mut self,
    ) {
        let mut dsl = self.fixture.dsl();
        dsl.given_a_hierarchical_region_tree_with_an_unmapped_control();
        dsl.when_i_build_the_structured_region_map();
        dsl.then_regions_group_hierarchically_without_double_counting_coverage();
    }

    /// Feature 03 (L3): Overlapping non-hierarchical sibling regions fail region mapping.
    pub(crate) fn region_map_flags_non_hierarchical_sibling_overlap(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_overlapping_sibling_regions();
        dsl.when_i_build_the_structured_region_map();
        dsl.then_region_map_flags_sibling_overlap();
    }

    /// Feature 03 (L3): Missing region bounds return status `unknown`.
    pub(crate) fn region_map_returns_unknown_on_missing_region_bounds(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_a_region_with_missing_bounds();
        dsl.when_i_build_the_structured_region_map();
        dsl.then_region_map_returns_unknown_with_note();
    }

    /// Feature 03 (L3): Invalid zero-width viewports return status `unknown`.
    pub(crate) fn region_map_returns_unknown_on_invalid_viewport(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_an_invalid_viewport_for_region_mapping();
        dsl.when_i_build_the_structured_region_map();
        dsl.then_region_map_returns_unknown_with_note();
    }
}

/// Register every Story 11 scenario for one concrete fixture module.
macro_rules! platform_behavior_cases {
    ($module:ident, $fixture:ty) => {
        mod $module {
            use super::{$fixture, PlatformBehaviorSpec};

            macro_rules! run_case {
                ($name:ident) => {
                    #[test]
                    fn $name() {
                        let mut fixture = <$fixture>::setup();
                        let mut spec = PlatformBehaviorSpec::new(&mut fixture);
                        spec.$name();
                    }
                };
            }

            run_case!(keyboard_traversal_reaches_all_interactive_controls_without_mutating_tree);
            run_case!(keyboard_parity_flags_unreachable_controls_and_focus_cycles);
            run_case!(keyboard_parity_flags_missing_names_and_role_mismatches);
            run_case!(empty_control_tree_returns_unknown_for_keyboard_parity);
            run_case!(ios_touch_targets_enforce_44_point_minimum_using_hit_bounds);
            run_case!(ios_touch_target_below_44_points_fails_audit);
            run_case!(android_touch_targets_enforce_48_dp_minimum_using_hit_bounds);
            run_case!(android_touch_target_below_48_dp_fails_audit);
            run_case!(web_touch_targets_enforce_24_pixel_minimum_using_hit_bounds);
            run_case!(gpui_touch_target_below_24_pixels_fails_audit);
            run_case!(missing_touch_target_bounds_return_unknown);
            run_case!(enlarged_text_scaling_without_clipping_passes);
            run_case!(clipped_text_scaling_fails_preference_audit);
            run_case!(theme_switch_updates_colors_and_reduced_motion_preserves_state_feedback);
            run_case!(stale_theme_colors_and_active_decorative_motion_fail_preference_audit);
            run_case!(missing_preference_evidence_returns_unknown);
            run_case!(
                structured_region_map_groups_hierarchical_regions_without_double_counting_coverage
            );
            run_case!(region_map_flags_non_hierarchical_sibling_overlap);
            run_case!(region_map_returns_unknown_on_missing_region_bounds);
            run_case!(region_map_returns_unknown_on_invalid_viewport);
        }
    };
}

pub(crate) use platform_behavior_cases;
