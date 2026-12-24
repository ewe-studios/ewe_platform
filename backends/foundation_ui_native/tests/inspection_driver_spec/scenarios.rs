//! Executable specification for Story 02 shared inspection driver scenarios.
//!
//! Each scenario calls named domain steps in Given, When, Then order without
//! constructing drivers or executing assertions directly.

use core::future::Future;

use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_context::Ctx;

use crate::dsl::InspectionDriverDsl;
use crate::protocol::InspectionDriverProtocol;

pub(crate) mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

/// Fixture that owns the isolated context and one transport protocol driver.
pub(crate) struct InspectionDriverFixture<D> {
    ctx: Ctx,
    driver: D,
}

impl<D: InspectionDriverProtocol> InspectionDriverFixture<D> {
    fn dsl(&mut self) -> InspectionDriverDsl<'_, D> {
        InspectionDriverDsl::new(&self.ctx, &mut self.driver)
    }
}

impl<D: Default + InspectionDriverProtocol> AsyncFixture for InspectionDriverFixture<D> {
    type ProtocolDriver = D;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            ctx: foundation_core::env::host(),
            driver: D::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut D {
        &mut self.driver
    }

    async fn shutdown(mut self) {
        self.driver.finish().await;
    }
}

/// Shared executable specification run identically on every driver transport.
pub(crate) struct InspectionDriverSpec<'a, D> {
    fixture: &'a mut InspectionDriverFixture<D>,
}

#[specification(tests = inspection_driver_cases, async_fixture)]
impl<'a, D> InspectionDriverSpec<'a, D>
where
    D: InspectionDriverProtocol,
{
    pub(crate) fn new(fixture: &'a mut InspectionDriverFixture<D>) -> Self {
        Self { fixture }
    }

    // -------------------------------------------------------------------------
    // Story 02 Feature 01: Four-state activation and transport
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn release_build_without_switch_starts_normally(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_a_release_build_without_the_driver();
        dsl.when_i_launch_without_the_inspection_switch().await;
        dsl.then_startup_stays_disabled_with_zero_channels();
    }

    #[scenario]
    #[valtron::test]
    pub async fn release_build_with_switch_rejects_with_feature_unavailable(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_a_release_build_without_the_driver();
        dsl.when_i_launch_with_the_inspection_switch().await;
        dsl.then_startup_rejects_with_feature_unavailable();
    }

    #[scenario]
    #[valtron::test]
    pub async fn driver_enabled_build_without_switch_stays_dormant(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_a_driver_enabled_build();
        dsl.when_i_launch_without_the_inspection_switch().await;
        dsl.then_startup_stays_disabled_with_zero_channels();
    }

    #[scenario]
    #[valtron::test]
    pub async fn driver_enabled_build_with_switch_activates_and_reports_capabilities(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_a_driver_enabled_build();
        dsl.when_i_launch_and_connect_with_the_inspection_switch()
            .await;
        dsl.then_startup_activates_and_reports_capabilities_first();
    }

    #[scenario]
    #[valtron::test]
    pub async fn session_rejects_handle_from_different_session(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_two_active_sessions_connected_to_the_application()
            .await;
        dsl.and_session_a_holds_a_control_handle().await;
        dsl.when_session_b_sends_an_action_with_session_a_handle()
            .await;
        dsl.then_the_session_rejects_the_handle_as_session_mismatch();
    }

    #[scenario]
    #[valtron::test]
    pub async fn session_rejects_stale_handle_after_view_revision_change(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_an_active_failing_application_session().await;
        dsl.and_session_a_holds_a_control_handle().await;
        dsl.when_the_view_advances_and_i_reuse_the_earlier_handle()
            .await;
        dsl.then_the_session_rejects_the_handle_as_stale();
    }

    #[scenario]
    #[valtron::test]
    pub async fn closing_a_session_releases_resources_and_rejects_later_requests(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_an_active_failing_application_session().await;
        dsl.when_i_close_the_active_session().await;
        dsl.then_the_session_releases_resources_and_rejects_later_requests();
    }

    // -------------------------------------------------------------------------
    // Story 02 Feature 02: Host accessibility and isolated input
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn discover_controls_redacts_secrets_and_preserves_focus(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_an_active_failing_application_session().await;
        dsl.when_i_discover_visible_controls().await;
        dsl.then_discovery_returns_named_controls_and_distinct_hit_bounds();
        dsl.and_discovery_redacts_private_values_without_leaking_unrelated_windows();
        dsl.and_discovery_reports_semantic_mismatches_without_changing_focus();
    }

    #[scenario]
    #[valtron::test]
    pub async fn non_activating_session_denies_foreground_activation(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_an_active_non_activating_session().await;
        dsl.when_i_request_foreground_activation().await;
        dsl.then_the_session_denies_foreground_activation_and_preserves_focus();
    }

    #[scenario]
    #[valtron::test]
    pub async fn isolated_input_preserves_foreground_window_and_system_pointer(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_an_active_failing_application_session().await;
        dsl.when_i_dispatch_an_isolated_edit_action().await;
        dsl.then_the_action_succeeds_without_disturbing_foreground_or_pointer();
    }

    // -------------------------------------------------------------------------
    // Story 02 Feature 04: Live edit, immutable replay, and missing evidence
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn live_edit_clears_findings_and_immutable_replay_reproduces_original(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_an_active_failing_application_session().await;
        dsl.and_i_capture_the_initial_failing_snapshot().await;
        dsl.when_i_apply_a_live_edit_and_capture_the_updated_snapshot()
            .await;
        dsl.then_the_updated_snapshot_clears_all_findings();
        dsl.and_replaying_the_original_snapshot_reproduces_the_exact_original_findings();
    }

    #[scenario]
    #[valtron::test]
    pub async fn missing_semantic_evidence_reports_unknown_not_pass(&mut self) {
        let mut dsl = self.fixture.dsl();
        dsl.given_an_active_missing_evidence_session().await;
        dsl.when_i_observe_the_current_view().await;
        dsl.then_missing_evidence_reports_unknown_and_never_passes();
    }
}

#[expect(
    clippy::single_component_path_imports,
    reason = "Re-export macro_rules! generated by #[specification]"
)]
pub(crate) use inspection_driver_cases;
