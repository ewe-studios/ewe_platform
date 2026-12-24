//! Executable specification-by-example scenarios for Stories 04 to 10.
//!
//! Each scenario calls named domain steps in Given, When, Then order without
//! constructing drivers or executing assertions directly.

use ewe_specs::{scenario, specification, Fixture};

use crate::dsl::CatalogInspectionDsl;
use crate::protocol::CatalogInspectionProtocol;

/// Fixture owning one catalog inspection protocol driver instance.
pub(crate) struct CatalogRulesFixture<D> {
    driver: D,
}

impl<D: Default + CatalogInspectionProtocol> Fixture for CatalogRulesFixture<D> {
    type ProtocolDriver = D;

    fn setup() -> Self {
        Self {
            driver: D::default(),
        }
    }

    fn protocol_driver(&mut self) -> &mut D {
        &mut self.driver
    }

    fn shutdown(self) {}
}

/// Shared executable specification covering Stories 04 to 10 and the 62-rule catalog law.
pub(crate) struct CatalogRulesSpec<'a, F> {
    fixture: &'a mut F,
}

#[specification(tests = catalog_rules_cases, fixture)]
impl<'a, F> CatalogRulesSpec<'a, F>
where
    F: Fixture,
    F::ProtocolDriver: CatalogInspectionProtocol,
{
    pub(crate) fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    // -------------------------------------------------------------------------
    // Story 04: Static HTML capture, text rules, live edit, and immutable replay
    // -------------------------------------------------------------------------

    #[scenario]
    pub fn story04_static_html_detects_heading_buzzword_and_repeated_container_findings(&mut self) {
        let mut dsl = CatalogInspectionDsl::new(self.fixture.protocol_driver());
        dsl.given_a_failing_static_html_document();
        dsl.when_i_evaluate_the_story04_rules();
        dsl.then_story04_rules_report_heading_buzzword_and_repeated_text_findings();
    }

    #[scenario]
    pub fn story04_live_edit_clears_findings_and_immutable_replay_reproduces_original(&mut self) {
        let mut dsl = CatalogInspectionDsl::new(self.fixture.protocol_driver());
        dsl.given_a_failing_static_html_document();
        dsl.when_i_evaluate_the_story04_rules();
        dsl.when_i_apply_a_clean_html_edit_and_replay_the_original_snapshot();
        dsl.then_the_edit_clears_findings_and_replay_reproduces_originals();
    }

    // -------------------------------------------------------------------------
    // Story 05: Typography and rendered line-box rules
    // -------------------------------------------------------------------------

    #[scenario]
    pub fn story05_typography_flags_tiny_text_and_straggler(&mut self) {
        let mut dsl = CatalogInspectionDsl::new(self.fixture.protocol_driver());
        dsl.given_a_typography_snapshot_with_tiny_text_and_straggler();
        dsl.when_i_evaluate_typography_rules();
        dsl.then_typography_flags_tiny_text_and_straggler();
    }

    #[scenario]
    pub fn story05_typography_passes_compliant_type_and_reports_unknown_when_missing(&mut self) {
        let mut dsl = CatalogInspectionDsl::new(self.fixture.protocol_driver());
        dsl.given_compliant_and_missing_typography_snapshots();
        dsl.when_i_evaluate_typography_rules();
        dsl.then_compliant_typography_passes_and_missing_reports_unknown();
    }

    // -------------------------------------------------------------------------
    // Story 06: Geometry, spacing, overflow, and hit-occlusion rules
    // -------------------------------------------------------------------------

    #[scenario]
    pub fn story06_geometry_flags_nested_cards_and_text_occlusion(&mut self) {
        let mut dsl = CatalogInspectionDsl::new(self.fixture.protocol_driver());
        dsl.given_a_geometry_snapshot_with_nested_cards_and_occlusion();
        dsl.when_i_evaluate_geometry_rules();
        dsl.then_geometry_flags_nested_cards_and_text_occlusion();
    }

    #[scenario]
    pub fn story06_geometry_passes_clean_layout_and_reports_unknown_when_absent(&mut self) {
        let mut dsl = CatalogInspectionDsl::new(self.fixture.protocol_driver());
        dsl.given_clean_and_missing_geometry_snapshots();
        dsl.when_i_evaluate_geometry_rules();
        dsl.then_clean_geometry_passes_and_missing_reports_unknown();
    }

    // -------------------------------------------------------------------------
    // Story 07: Paint, border, shadow, and visible contrast rules
    // -------------------------------------------------------------------------

    #[scenario]
    pub fn story07_paint_flags_low_contrast_and_hard_offset_shadow(&mut self) {
        let mut dsl = CatalogInspectionDsl::new(self.fixture.protocol_driver());
        dsl.given_a_paint_snapshot_with_low_contrast_and_hard_shadow();
        dsl.when_i_evaluate_paint_rules();
        dsl.then_paint_flags_low_contrast_and_hard_offset_shadow();
    }

    #[scenario]
    pub fn story07_paint_passes_wcag_colors_and_reports_unknown_when_missing(&mut self) {
        let mut dsl = CatalogInspectionDsl::new(self.fixture.protocol_driver());
        dsl.given_wcag_compliant_and_missing_paint_snapshots();
        dsl.when_i_evaluate_paint_rules();
        dsl.then_wcag_paint_passes_and_missing_reports_unknown();
    }

    // -------------------------------------------------------------------------
    // Story 08: Motion, browser broken-image, and runtime script errors
    // -------------------------------------------------------------------------

    #[scenario]
    pub fn story08_motion_flags_bounce_easing_browser_broken_image_and_script_error(&mut self) {
        let mut dsl = CatalogInspectionDsl::new(self.fixture.protocol_driver());
        dsl.given_a_browser_snapshot_with_motion_and_runtime_defects();
        dsl.when_i_evaluate_motion_and_runtime_rules();
        dsl.then_motion_and_runtime_defects_are_flagged_on_browser();
    }

    #[scenario]
    pub fn story08_motion_passes_clean_browser_runtime_state(&mut self) {
        let mut dsl = CatalogInspectionDsl::new(self.fixture.protocol_driver());
        dsl.given_a_clean_browser_runtime_snapshot();
        dsl.when_i_evaluate_motion_and_runtime_rules();
        dsl.then_clean_browser_runtime_passes_all_checks();
    }

    // -------------------------------------------------------------------------
    // Story 09: Design system discovery and token drift rules
    // -------------------------------------------------------------------------

    #[scenario]
    pub fn story09_design_system_discovery_flags_drift_and_passes_within_tolerance(&mut self) {
        let mut dsl = CatalogInspectionDsl::new(self.fixture.protocol_driver());
        dsl.given_a_workspace_with_design_md_and_sidecar();
        dsl.when_i_evaluate_drifted_and_compliant_design_tokens();
        dsl.then_drifted_tokens_are_flagged_and_in_tolerance_tokens_pass();
    }

    #[scenario]
    pub fn story09_absent_design_md_reports_not_applicable(&mut self) {
        let mut dsl = CatalogInspectionDsl::new(self.fixture.protocol_driver());
        dsl.given_a_workspace_without_design_md();
        dsl.when_i_evaluate_token_rules_without_a_design_record();
        dsl.then_token_rules_report_not_applicable();
    }

    // -------------------------------------------------------------------------
    // Story 10: Raster comp-diff, reused comp crop detection, and font ranking
    // -------------------------------------------------------------------------

    #[scenario]
    pub fn story10_comp_diff_scores_identical_images_at_one_and_flags_altered_builds(&mut self) {
        let mut dsl = CatalogInspectionDsl::new(self.fixture.protocol_driver());
        dsl.given_a_design_composition_and_altered_build_image();
        dsl.when_i_compare_identical_and_altered_builds();
        dsl.then_identical_scores_one_and_altered_fails_with_visual_evidence();
    }

    #[scenario]
    pub fn story10_source_pixels_detects_reused_comp_crop_and_clears_distinct_plate(&mut self) {
        let mut dsl = CatalogInspectionDsl::new(self.fixture.protocol_driver());
        dsl.given_a_reused_comp_crop_and_a_distinct_plate();
        dsl.when_i_check_plates_for_reused_source_pixels();
        dsl.then_reused_crop_is_detected_and_distinct_plate_stays_clear();
    }

    #[scenario]
    pub fn story10_font_fingerprint_ranks_matching_family_first(&mut self) {
        let mut dsl = CatalogInspectionDsl::new(self.fixture.protocol_driver());
        dsl.given_a_lettering_specimen_and_candidate_font_index();
        dsl.when_i_rank_font_fingerprints();
        dsl.then_the_matching_font_family_ranks_first();
    }

    // -------------------------------------------------------------------------
    // Catalog law: All 62 catalog rule identifiers are recognized
    // -------------------------------------------------------------------------

    #[scenario]
    pub fn catalog_law_all_62_rules_are_registered_without_unsupported_errors(&mut self) {
        let mut dsl = CatalogInspectionDsl::new(self.fixture.protocol_driver());
        dsl.given_a_versioned_browser_snapshot_for_catalog_verification();
        dsl.when_i_evaluate_all_62_catalog_rule_identifiers();
        dsl.then_every_catalog_rule_is_recognized_without_unsupported_errors();
    }
}

#[expect(
    clippy::single_component_path_imports,
    reason = "Re-export macro_rules! generated by #[specification]"
)]
pub(crate) use catalog_rules_cases;
