//! Domain-specific language (DSL) for Story 02 shared inspection driver scenarios.
//!
//! This module resolves per-case aliases, invokes protocol operations, and owns
//! every business assertion with caller-location tracking.

use foundation_context::{ContextualAlias, Ctx};
use foundation_inspect::shared::{evaluate, CheckResult, RuleSettings, Snapshot, Status};
use foundation_inspect::window::Fact;
use foundation_ui::inspection::{
    ActionInput, Capabilities, ControlAction, ControlHandle, ControlRole, DriverError,
    SemanticMismatchKind, PROTOCOL_VERSION,
};
use foundation_ui_native::inspection_activation::{
    ActivationError, InspectionLaunchState, INSPECTION_DRIVER_FLAG,
};

use crate::protocol::{
    ActionOutcome, ActivationOutcome, DiscoveryObservation, InspectionDriverProtocol,
    SessionCloseOutcome, ViewPreset,
};

const FIX_ISSUES_CONTROL: &str = "fix-issues";
const SECRET_INPUT_CONTROL: &str = "api-secret";
const MISMATCH_CONTROL: &str = "status-badge";
const INITIAL_FOREGROUND_WINDOW: &str = "unrelated-foreground-window";
const INITIAL_POINTER_POSITION: (i32, i32) = (420, 310);

const RULE_SKIPPED_HEADING: &str = "skipped-heading";
const RULE_EM_DASH_OVERUSE: &str = "em-dash-overuse";

/// Shared step definitions and business assertions for Story 02 scenarios.
pub(crate) struct InspectionDriverDsl<'a, D> {
    driver: &'a mut D,
    primary_session: ContextualAlias,
    secondary_session: ContextualAlias,
    window_alias: ContextualAlias,
    unrelated_secret: ContextualAlias,
    build_enabled: Option<bool>,
    activation: Option<ActivationOutcome>,
    capabilities: Option<Capabilities>,
    discovery: Option<DiscoveryObservation>,
    captured_handle: Option<ControlHandle>,
    action_outcome: Option<ActionOutcome>,
    snapshot_a: Option<Snapshot>,
    initial_skipped_heading: Option<CheckResult>,
    initial_em_dash: Option<CheckResult>,
    snapshot_b: Option<Snapshot>,
    close_outcome: Option<SessionCloseOutcome>,
    settings: RuleSettings,
}

impl<'a, D: InspectionDriverProtocol> InspectionDriverDsl<'a, D> {
    /// Create a fresh DSL instance bound to one test context and protocol driver.
    pub(crate) fn new(ctx: &Ctx, driver: &'a mut D) -> Self {
        Self {
            driver,
            primary_session: ctx.alias("session-a"),
            secondary_session: ctx.alias("session-b"),
            window_alias: ctx.alias("validation-window"),
            unrelated_secret: ctx.alias("unrelated-secret"),
            build_enabled: None,
            activation: None,
            capabilities: None,
            discovery: None,
            captured_handle: None,
            action_outcome: None,
            snapshot_a: None,
            initial_skipped_heading: None,
            initial_em_dash: None,
            snapshot_b: None,
            close_outcome: None,
            settings: RuleSettings::default(),
        }
    }

    // -------------------------------------------------------------------------
    // Feature 01: Four-state activation steps
    // -------------------------------------------------------------------------

    /// Configure a release build compiled without inspection driver support.
    #[track_caller]
    pub(crate) fn given_a_release_build_without_the_driver(&mut self) {
        self.build_enabled = Some(false);
        assert_eq!(
            self.build_enabled,
            Some(false),
            "release build must omit driver support"
        );
    }

    /// Configure a build compiled with inspection driver support enabled.
    #[track_caller]
    pub(crate) fn given_a_driver_enabled_build(&mut self) {
        self.build_enabled = Some(true);
        assert_eq!(
            self.build_enabled,
            Some(true),
            "driver-enabled build must include driver support"
        );
    }

    /// Launch the application without the inspection launch switch.
    pub(crate) async fn when_i_launch_without_the_inspection_switch(&mut self) {
        let build_enabled = self.build_enabled.expect("configure build state first");
        let args = vec!["validation-app".to_owned(), "--verbose".to_owned()];
        self.activation = Some(self.driver.resolve_launch(build_enabled, &args).await);
    }

    /// Launch the application with the inspection launch switch enabled.
    pub(crate) async fn when_i_launch_with_the_inspection_switch(&mut self) {
        let build_enabled = self.build_enabled.expect("configure build state first");
        let args = vec![
            "validation-app".to_owned(),
            INSPECTION_DRIVER_FLAG.to_owned(),
        ];
        self.activation = Some(self.driver.resolve_launch(build_enabled, &args).await);
    }

    /// Launch and open a driver-enabled session with the launch switch enabled.
    pub(crate) async fn when_i_launch_and_connect_with_the_inspection_switch(&mut self) {
        self.when_i_launch_with_the_inspection_switch().await;
        let capabilities = self
            .driver
            .open_session(
                self.primary_session.value(),
                self.window_alias.value(),
                ViewPreset::Failing,
                false,
                self.unrelated_secret.value(),
            )
            .await
            .expect("driver-enabled session opens");
        self.capabilities = Some(capabilities);
    }

    /// Verify that startup stays disabled with zero open channels or listeners.
    #[track_caller]
    pub(crate) fn then_startup_stays_disabled_with_zero_channels(&self) {
        let outcome = self.activation.as_ref().expect("resolve launch first");
        assert_eq!(
            outcome.launch_result,
            Ok(InspectionLaunchState::Disabled),
            "startup must remain disabled without both switches"
        );
        assert_eq!(
            outcome.open_channel_count, 0,
            "disabled startup must open zero driver channels"
        );
        assert_eq!(
            outcome.listener_count, 0,
            "disabled startup must open zero network listeners"
        );
    }

    /// Verify that startup fails explicitly with `FeatureUnavailable`.
    #[track_caller]
    pub(crate) fn then_startup_rejects_with_feature_unavailable(&self) {
        let outcome = self.activation.as_ref().expect("resolve launch first");
        assert_eq!(
            outcome.launch_result,
            Err(ActivationError::FeatureUnavailable),
            "release build must reject the launch switch with FeatureUnavailable"
        );
        assert_eq!(
            outcome.open_channel_count, 0,
            "rejected startup must open zero driver channels"
        );
        assert_eq!(
            outcome.listener_count, 0,
            "rejected startup must open zero network listeners"
        );
    }

    /// Verify that startup activates one private session and reports capabilities first.
    #[track_caller]
    pub(crate) fn then_startup_activates_and_reports_capabilities_first(&self) {
        let outcome = self.activation.as_ref().expect("resolve launch first");
        assert_eq!(
            outcome.launch_result,
            Ok(InspectionLaunchState::Active),
            "enabled build with launch switch must activate"
        );
        assert_eq!(
            outcome.open_channel_count, 1,
            "active startup must open exactly one private channel"
        );
        assert_eq!(
            outcome.listener_count, 0,
            "active startup must not open any public network listener"
        );
        let capabilities = self
            .capabilities
            .as_ref()
            .expect("capabilities reported before input");
        assert_eq!(
            capabilities.protocol_version, PROTOCOL_VERSION,
            "session must report the active protocol version"
        );
        assert!(
            capabilities
                .supported_actions
                .contains(&ControlAction::Click),
            "session must report supported control actions"
        );
        assert!(
            !capabilities.supports_foreground_activation,
            "default isolated session must forbid foreground activation"
        );
    }

    // -------------------------------------------------------------------------
    // Session setup steps (Features 01, 02, and 04)
    // -------------------------------------------------------------------------

    /// Open an active session against the intentional failing validation view.
    pub(crate) async fn given_an_active_failing_application_session(&mut self) {
        let capabilities = self
            .driver
            .open_session(
                self.primary_session.value(),
                self.window_alias.value(),
                ViewPreset::Failing,
                false,
                self.unrelated_secret.value(),
            )
            .await
            .expect("failing validation session opens");
        self.capabilities = Some(capabilities);
        self.assert_capabilities_ready();
    }

    /// Open an active session that explicitly forbids foreground activation.
    pub(crate) async fn given_an_active_non_activating_session(&mut self) {
        self.given_an_active_failing_application_session().await;
        self.assert_foreground_activation_disabled();
    }

    /// Open an active session against a view that omits semantic heading evidence.
    pub(crate) async fn given_an_active_missing_evidence_session(&mut self) {
        let capabilities = self
            .driver
            .open_session(
                self.primary_session.value(),
                self.window_alias.value(),
                ViewPreset::MissingEvidence,
                false,
                self.unrelated_secret.value(),
            )
            .await
            .expect("missing-evidence session opens");
        self.capabilities = Some(capabilities);
        self.assert_capabilities_ready();
    }

    /// Open two independent sessions bound to the same running application host.
    pub(crate) async fn given_two_active_sessions_connected_to_the_application(&mut self) {
        self.given_an_active_failing_application_session().await;
        let second_capabilities = self
            .driver
            .open_second_session(self.secondary_session.value())
            .await
            .expect("second session opens");
        assert_eq!(second_capabilities.protocol_version, PROTOCOL_VERSION);
    }

    /// Discover controls on session A and record one handle for later reuse.
    pub(crate) async fn and_session_a_holds_a_control_handle(&mut self) {
        self.when_i_discover_visible_controls().await;
        let handle = self.find_control_handle(FIX_ISSUES_CONTROL);
        self.captured_handle = Some(handle);
    }

    /// Capture the initial failing snapshot and confirm its rule findings.
    pub(crate) async fn and_i_capture_the_initial_failing_snapshot(&mut self) {
        let snapshot = self
            .driver
            .observe_view(self.window_alias.value())
            .await
            .expect("initial snapshot observes");
        let skipped = evaluate(RULE_SKIPPED_HEADING, &snapshot, &self.settings);
        let em_dash = evaluate(RULE_EM_DASH_OVERUSE, &snapshot, &self.settings);
        assert_eq!(
            skipped.status,
            Status::Fail,
            "initial view must fail skipped-heading"
        );
        assert_eq!(skipped.findings.len(), 1);
        assert_eq!(
            em_dash.status,
            Status::Advisory,
            "initial view must report em-dash advisory"
        );
        assert_eq!(em_dash.findings.len(), 1);
        self.snapshot_a = Some(snapshot);
        self.initial_skipped_heading = Some(skipped);
        self.initial_em_dash = Some(em_dash);
    }

    // -------------------------------------------------------------------------
    // Action steps (When)
    // -------------------------------------------------------------------------

    /// Discover visible controls in the active window.
    pub(crate) async fn when_i_discover_visible_controls(&mut self) {
        let observation = self
            .driver
            .discover_controls(self.window_alias.value())
            .await
            .expect("control discovery succeeds");
        self.discovery = Some(observation);
    }

    /// Send an action from session B using the control handle issued to session A.
    pub(crate) async fn when_session_b_sends_an_action_with_session_a_handle(&mut self) {
        let handle = self
            .captured_handle
            .clone()
            .expect("capture session A handle first");
        let outcome = self
            .driver
            .perform_handle_action_on_second_session(handle, ActionInput::Click, true)
            .await;
        self.action_outcome = Some(outcome);
    }

    /// Advance the view revision and replay an action with the earlier handle.
    pub(crate) async fn when_the_view_advances_and_i_reuse_the_earlier_handle(&mut self) {
        let stale_handle = self
            .captured_handle
            .clone()
            .expect("capture initial handle first");
        let advance = self
            .driver
            .perform_named_action(
                self.window_alias.value(),
                FIX_ISSUES_CONTROL,
                ActionInput::Click,
                true,
            )
            .await;
        assert!(
            advance.result.is_ok(),
            "named action must advance the view revision"
        );
        let stale_outcome = self
            .driver
            .perform_handle_action(stale_handle, ActionInput::Click, true)
            .await;
        self.action_outcome = Some(stale_outcome);
    }

    /// Close the active session and record post-close behavior.
    pub(crate) async fn when_i_close_the_active_session(&mut self) {
        let outcome = self.driver.close_active_session().await;
        self.close_outcome = Some(outcome);
    }

    /// Request an action that asks to bring the window to the foreground.
    pub(crate) async fn when_i_request_foreground_activation(&mut self) {
        let outcome = self
            .driver
            .perform_named_action(
                self.window_alias.value(),
                FIX_ISSUES_CONTROL,
                ActionInput::Click,
                false,
            )
            .await;
        self.action_outcome = Some(outcome);
    }

    /// Dispatch an isolated click on the fix-issues control.
    pub(crate) async fn when_i_dispatch_an_isolated_edit_action(&mut self) {
        let outcome = self
            .driver
            .perform_named_action(
                self.window_alias.value(),
                FIX_ISSUES_CONTROL,
                ActionInput::Click,
                true,
            )
            .await;
        self.action_outcome = Some(outcome);
    }

    /// Trigger the live edit via isolated input and capture snapshot B.
    pub(crate) async fn when_i_apply_a_live_edit_and_capture_the_updated_snapshot(&mut self) {
        self.when_i_dispatch_an_isolated_edit_action().await;
        let snapshot_b = self
            .driver
            .observe_view(self.window_alias.value())
            .await
            .expect("updated snapshot observes");
        self.snapshot_b = Some(snapshot_b);
    }

    /// Observe the current view without performing an edit.
    pub(crate) async fn when_i_observe_the_current_view(&mut self) {
        let snapshot = self
            .driver
            .observe_view(self.window_alias.value())
            .await
            .expect("current view observes");
        self.snapshot_b = Some(snapshot);
    }

    // -------------------------------------------------------------------------
    // Assertion steps (Then)
    // -------------------------------------------------------------------------

    /// Verify that session B rejects session A's handle with `SessionMismatch`.
    #[track_caller]
    pub(crate) fn then_the_session_rejects_the_handle_as_session_mismatch(&self) {
        let outcome = self.action_outcome.as_ref().expect("perform action first");
        assert_eq!(
            outcome.result,
            Err(DriverError::SessionMismatch),
            "foreign handle must fail with SessionMismatch"
        );
    }

    /// Verify that reusing an outdated handle fails with `StaleHandle`.
    #[track_caller]
    pub(crate) fn then_the_session_rejects_the_handle_as_stale(&self) {
        let outcome = self.action_outcome.as_ref().expect("perform action first");
        assert_eq!(
            outcome.result,
            Err(DriverError::StaleHandle),
            "outdated handle must fail with StaleHandle"
        );
    }

    /// Verify that closing a session runs cleanup once and rejects later requests.
    #[track_caller]
    pub(crate) fn then_the_session_releases_resources_and_rejects_later_requests(&self) {
        let outcome = self.close_outcome.as_ref().expect("close session first");
        assert_eq!(
            outcome.close_result,
            Ok(()),
            "closing an active session must succeed"
        );
        assert_eq!(
            outcome.disconnect_count, 1,
            "disconnect cleanup must run exactly once"
        );
        assert_eq!(
            outcome.post_close_capabilities,
            Err(DriverError::Disconnected),
            "requests after close must fail with Disconnected"
        );
    }

    /// Verify named controls, focus order, and separate accessibility vs hit bounds.
    #[track_caller]
    pub(crate) fn then_discovery_returns_named_controls_and_distinct_hit_bounds(&self) {
        let observed = self.discovery.as_ref().expect("discover controls first");
        assert!(
            !observed.tree.focus_order.is_empty(),
            "discovery must report focus order separately"
        );
        let fix_node = observed
            .tree
            .nodes
            .iter()
            .find(|node| node.author_name.as_deref() == Some(FIX_ISSUES_CONTROL))
            .expect("fix-issues control must be present");
        match (&fix_node.accessibility_bounds, &fix_node.hit_bounds) {
            (Fact::Measured(acc_bounds), Fact::Measured(hit_bounds)) => {
                assert_ne!(
                    acc_bounds, hit_bounds,
                    "accessibility bounds and hit bounds must stay distinct"
                );
            }
            other => panic!("expected measured accessibility and hit bounds, got {other:?}"),
        }
    }

    /// Verify private value redaction and zero leakage of unrelated window content.
    #[track_caller]
    pub(crate) fn and_discovery_redacts_private_values_without_leaking_unrelated_windows(&self) {
        let observed = self.discovery.as_ref().expect("discover controls first");
        let secret_node = observed
            .tree
            .nodes
            .iter()
            .find(|node| node.author_name.as_deref() == Some(SECRET_INPUT_CONTROL))
            .expect("sensitive input control must be present");
        assert!(
            secret_node.redacted_value,
            "private input control must report redacted_value = true"
        );
        let serialized_tree =
            serde_json::to_string(&observed.tree).expect("serialize discovered control tree");
        assert!(
            !serialized_tree.contains(self.unrelated_secret.value()),
            "discovery report must not leak unrelated window content"
        );
    }

    /// Verify semantic mismatch detection and zero focus disturbance during discovery.
    #[track_caller]
    pub(crate) fn and_discovery_reports_semantic_mismatches_without_changing_focus(&self) {
        let observed = self.discovery.as_ref().expect("discover controls first");
        assert_eq!(
            observed.focus_change_count, 0,
            "discovery must not change keyboard focus"
        );
        assert_eq!(
            observed.focused_control, None,
            "discovery must not focus any control"
        );
        assert_eq!(
            observed.foreground_window, INITIAL_FOREGROUND_WINDOW,
            "discovery must not change the foreground window"
        );
        assert_eq!(
            observed.system_pointer_position, INITIAL_POINTER_POSITION,
            "discovery must not move the system pointer"
        );
        let has_role_mismatch = observed.tree.semantic_mismatches.iter().any(|mismatch| {
            mismatch.author_name.as_deref() == Some(MISMATCH_CONTROL)
                && mismatch.kind == SemanticMismatchKind::RoleMismatch
                && mismatch.declared_role == Some(ControlRole::Button)
                && mismatch.computed_role == ControlRole::Text
        });
        let has_missing_name = observed.tree.semantic_mismatches.iter().any(|mismatch| {
            mismatch.author_name.as_deref() == Some(MISMATCH_CONTROL)
                && mismatch.kind == SemanticMismatchKind::MissingAccessibleName
        });
        assert!(
            has_role_mismatch,
            "discovery must report declared vs computed role mismatch"
        );
        assert!(
            has_missing_name,
            "discovery must report missing accessible name mismatch"
        );
    }

    /// Verify that foreground activation fails explicitly without changing focus.
    #[track_caller]
    pub(crate) fn then_the_session_denies_foreground_activation_and_preserves_focus(&self) {
        let outcome = self.action_outcome.as_ref().expect("perform action first");
        assert_eq!(
            outcome.result,
            Err(DriverError::ForegroundActivationDenied),
            "non-activating session must deny foreground activation"
        );
        assert_eq!(
            outcome.foreground_window, INITIAL_FOREGROUND_WINDOW,
            "denied activation must leave the foreground window unchanged"
        );
        assert_eq!(
            outcome.focus_change_count, 0,
            "denied activation must leave keyboard focus unchanged"
        );
    }

    /// Verify that isolated input succeeds while preserving foreground window and pointer.
    #[track_caller]
    pub(crate) fn then_the_action_succeeds_without_disturbing_foreground_or_pointer(&self) {
        let outcome = self.action_outcome.as_ref().expect("perform action first");
        let receipt = outcome
            .result
            .as_ref()
            .expect("isolated action must return a receipt");
        assert!(
            receipt.delivered_event_count > 0,
            "action receipt must record delivered events"
        );
        assert!(
            receipt.foreground_preserved,
            "action receipt must confirm foreground preservation"
        );
        assert_eq!(
            outcome.focus_change_count, 0,
            "isolated action must not disturb keyboard focus"
        );
        assert_eq!(
            outcome.foreground_window, INITIAL_FOREGROUND_WINDOW,
            "isolated action must not disturb the foreground window"
        );
        assert_eq!(
            outcome.system_pointer_position, INITIAL_POINTER_POSITION,
            "isolated action must not move the system pointer"
        );
    }

    /// Verify that evaluating snapshot B clears all rule findings.
    #[track_caller]
    pub(crate) fn then_the_updated_snapshot_clears_all_findings(&self) {
        self.then_the_action_succeeds_without_disturbing_foreground_or_pointer();
        let snapshot_b = self.snapshot_b.as_ref().expect("capture snapshot B first");
        let skipped = evaluate(RULE_SKIPPED_HEADING, snapshot_b, &self.settings);
        let em_dash = evaluate(RULE_EM_DASH_OVERUSE, snapshot_b, &self.settings);
        assert_eq!(
            skipped.status,
            Status::Pass,
            "edited view must pass skipped-heading"
        );
        assert_eq!(skipped.findings.len(), 0);
        assert_eq!(
            em_dash.status,
            Status::Pass,
            "edited view must pass em-dash-overuse"
        );
        assert_eq!(em_dash.findings.len(), 0);
    }

    /// Verify that replaying snapshot A reproduces the exact initial findings.
    #[track_caller]
    pub(crate) fn and_replaying_the_original_snapshot_reproduces_the_exact_original_findings(
        &self,
    ) {
        let snapshot_a = self.snapshot_a.as_ref().expect("capture snapshot A first");
        let expected_skipped = self
            .initial_skipped_heading
            .as_ref()
            .expect("record initial skipped-heading result");
        let expected_em_dash = self
            .initial_em_dash
            .as_ref()
            .expect("record initial em-dash result");

        let replayed_skipped = evaluate(RULE_SKIPPED_HEADING, snapshot_a, &self.settings);
        let replayed_em_dash = evaluate(RULE_EM_DASH_OVERUSE, snapshot_a, &self.settings);

        assert_eq!(
            &replayed_skipped, expected_skipped,
            "replaying snapshot A must reproduce the exact skipped-heading finding"
        );
        assert_eq!(
            &replayed_em_dash, expected_em_dash,
            "replaying snapshot A must reproduce the exact em-dash finding"
        );
        assert_eq!(replayed_skipped.status, Status::Fail);
        assert_eq!(replayed_em_dash.status, Status::Advisory);
    }

    /// Verify that missing semantic evidence reports `Unknown` and never `Pass`.
    #[track_caller]
    pub(crate) fn then_missing_evidence_reports_unknown_and_never_passes(&self) {
        let snapshot = self
            .snapshot_b
            .as_ref()
            .expect("observe missing-evidence view");
        let skipped = evaluate(RULE_SKIPPED_HEADING, snapshot, &self.settings);
        let em_dash = evaluate(RULE_EM_DASH_OVERUSE, snapshot, &self.settings);
        assert_eq!(
            skipped.status,
            Status::Unknown,
            "missing heading evidence must report Unknown, never Pass"
        );
        assert_ne!(skipped.status, Status::Pass);
        assert_eq!(
            em_dash.status,
            Status::Unknown,
            "incomplete separator evidence must report Unknown, never Pass"
        );
        assert_ne!(em_dash.status, Status::Pass);
    }

    // -------------------------------------------------------------------------
    // Internal tracked assertion helpers
    // -------------------------------------------------------------------------

    #[track_caller]
    fn assert_capabilities_ready(&self) {
        let capabilities = self
            .capabilities
            .as_ref()
            .expect("capabilities must be negotiated");
        assert_eq!(capabilities.protocol_version, PROTOCOL_VERSION);
    }

    #[track_caller]
    fn assert_foreground_activation_disabled(&self) {
        let capabilities = self
            .capabilities
            .as_ref()
            .expect("capabilities must be negotiated");
        assert!(
            !capabilities.supports_foreground_activation,
            "non-activating session must disable foreground activation"
        );
    }

    #[track_caller]
    fn find_control_handle(&self, author_name: &str) -> ControlHandle {
        let observed = self.discovery.as_ref().expect("discover controls first");
        observed
            .tree
            .nodes
            .iter()
            .find(|node| node.author_name.as_deref() == Some(author_name))
            .expect("requested control must exist in discovery tree")
            .handle
            .clone()
    }
}
