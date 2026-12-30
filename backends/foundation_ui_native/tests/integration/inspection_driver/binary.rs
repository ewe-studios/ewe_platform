//! End-to-end process-spawn tests for `inspect_validation_app`.
//!
//! These tests spawn the compiled standalone binary to verify all four build
//! and launch activation states, private Unix domain socket transport, secret
//! redaction, live state edits, immutable snapshot replay, and socket cleanup.

use std::process::Command;

use tempfile::TempDir;

const VALIDATION_BIN: &str = env!("CARGO_BIN_EXE_inspect_validation_app");

#[cfg(not(feature = "inspection-driver"))]
#[test]
fn feature_off_starts_normally_without_flag() {
    let output = Command::new(VALIDATION_BIN)
        .output()
        .expect("validation binary should run");

    assert!(output.status.success(), "expected exit code 0");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.lines().any(|line| line.trim() == "normal-startup"),
        "expected normal-startup on stdout, got: {stdout:?}"
    );
}

#[cfg(not(feature = "inspection-driver"))]
#[test]
fn feature_off_rejects_flag_and_creates_no_socket() {
    let temp_dir = TempDir::new().expect("temp directory should be created");
    let socket_path = temp_dir.path().join("inspect.sock");

    let output = Command::new(VALIDATION_BIN)
        .arg("--inspection-driver")
        .arg("--socket")
        .arg(&socket_path)
        .output()
        .expect("validation binary should run");

    assert_eq!(output.status.code(), Some(2), "expected exit code 2");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("feature-unavailable"),
        "expected feature-unavailable on stderr, got: {stderr:?}"
    );
    assert!(
        !socket_path.exists(),
        "feature-off build must not create a socket file"
    );
}

#[cfg(feature = "inspection-driver")]
#[test]
fn feature_on_starts_normally_without_flag_and_creates_no_socket() {
    let temp_dir = TempDir::new().expect("temp directory should be created");
    let socket_path = temp_dir.path().join("inspect.sock");

    let output = Command::new(VALIDATION_BIN)
        .arg("--socket")
        .arg(&socket_path)
        .output()
        .expect("validation binary should run");

    assert!(output.status.success(), "expected exit code 0");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.lines().any(|line| line.trim() == "normal-startup"),
        "expected normal-startup on stdout, got: {stdout:?}"
    );
    assert!(
        !socket_path.exists(),
        "feature-on build without --inspection-driver must not create a socket file"
    );
}

#[cfg(all(feature = "inspection-driver", unix))]
mod unix_live {
    use std::io::{BufRead, BufReader};
    use std::os::unix::net::UnixStream;
    use std::path::Path;
    use std::process::{Child, Command, Stdio};

    use foundation_inspect::shared::{evaluate, RuleSettings, Status};
    use foundation_inspect::window::WindowSource;
    use foundation_ui::inspection::{
        external_unix_session, ActionInput, ActionTarget, ControlTree, DriverLimits,
        EvidenceFamily, InspectionSession, ObservationRequest, Scope, TargetedAction, ViewRevision,
        PROTOCOL_VERSION,
    };
    use tempfile::TempDir;

    use super::VALIDATION_BIN;

    const RULE_SKIPPED_HEADING: &str = "skipped-heading";
    const RULE_EM_DASH_OVERUSE: &str = "em-dash-overuse";
    const WINDOW_NAME: &str = "validation";
    const INITIAL_SECRET: &str = "hunter2-secret";

    fn spawn_ready_binary(socket_path: &Path) -> Child {
        let mut child = Command::new(VALIDATION_BIN)
            .arg("--inspection-driver")
            .arg("--socket")
            .arg(socket_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("validation binary should spawn");

        let stdout = child.stdout.take().expect("child stdout should be piped");
        let mut reader = BufReader::new(stdout);
        let mut ready_line = String::new();
        reader
            .read_line(&mut ready_line)
            .expect("child should report readiness");
        let expected_ready = format!("ready:{}", socket_path.display());
        assert_eq!(ready_line.trim(), expected_ready);
        assert!(
            socket_path.exists(),
            "active driver must bind the requested Unix domain socket"
        );
        child
    }

    fn text_observation_request() -> ObservationRequest {
        ObservationRequest {
            window_name: WINDOW_NAME.to_owned(),
            rule_ids: vec![
                RULE_SKIPPED_HEADING.to_owned(),
                RULE_EM_DASH_OVERUSE.to_owned(),
            ],
            evidence_families: vec![EvidenceFamily::TextAndOrder],
            capture_scope: None,
            limits: DriverLimits::default(),
            include_accessibility_tree: true,
        }
    }

    fn assert_discovery_redaction_and_focus(tree: &ControlTree) {
        assert!(
            tree.nodes
                .iter()
                .any(|node| node.author_name.as_deref() == Some("fix-issues")),
            "fix-issues control must be discoverable"
        );
        let password_node = tree
            .nodes
            .iter()
            .find(|node| node.author_name.as_deref() == Some("secret-password"))
            .expect("password control must be discoverable");
        assert!(
            password_node.redacted_value,
            "password control must mark its value redacted"
        );
        for node in &tree.nodes {
            assert_ne!(
                node.state.focused,
                Some(true),
                "discovery must preserve focus"
            );
            assert!(
                node.accessible_name
                    .as_deref()
                    .is_none_or(|name| !name.contains(INITIAL_SECRET)),
                "secret password value must not leak into accessible_name"
            );
        }
    }

    async fn verify_live_edit_and_replay<S: InspectionSession>(
        session: &S,
        initial_revision: ViewRevision,
        settings: &RuleSettings,
    ) -> ViewRevision {
        let observe_request = text_observation_request();
        let snapshot_a = session
            .observe(observe_request.clone())
            .await
            .expect("initial observe should succeed");
        let serialized_a =
            serde_json::to_string(&snapshot_a).expect("snapshot should serialize cleanly");
        assert!(
            !serialized_a.contains(INITIAL_SECRET),
            "secret password value must not leak into snapshot"
        );

        let heading_a = evaluate(RULE_SKIPPED_HEADING, &snapshot_a, settings);
        let em_dash_a = evaluate(RULE_EM_DASH_OVERUSE, &snapshot_a, settings);
        assert_eq!(heading_a.status, Status::Fail);
        assert_eq!(heading_a.findings.len(), 1);
        assert_eq!(em_dash_a.status, Status::Advisory);
        assert_eq!(em_dash_a.findings.len(), 1);

        let receipt = session
            .perform(TargetedAction {
                target: ActionTarget::Named {
                    window_name: WINDOW_NAME.to_owned(),
                    author_name: "fix-issues".to_owned(),
                },
                action: ActionInput::Click,
                preserve_foreground: true,
            })
            .await
            .expect("clicking fix-issues should succeed");
        assert!(receipt.delivered_event_count > 0);
        assert!(receipt.foreground_preserved);
        assert!(receipt.view_revision > initial_revision);

        let snapshot_b = session
            .observe(observe_request)
            .await
            .expect("post-edit observe should succeed");
        let heading_b = evaluate(RULE_SKIPPED_HEADING, &snapshot_b, settings);
        let em_dash_b = evaluate(RULE_EM_DASH_OVERUSE, &snapshot_b, settings);
        assert_eq!(heading_b.status, Status::Pass);
        assert_eq!(heading_b.findings.len(), 0);
        assert_eq!(em_dash_b.status, Status::Pass);
        assert_eq!(em_dash_b.findings.len(), 0);

        // Replay the original snapshot to verify deterministic historical reproduction.
        let replayed_heading = evaluate(RULE_SKIPPED_HEADING, &snapshot_a, settings);
        let replayed_em_dash = evaluate(RULE_EM_DASH_OVERUSE, &snapshot_a, settings);
        assert_eq!(replayed_heading, heading_a);
        assert_eq!(replayed_em_dash, em_dash_a);
        assert_eq!(replayed_heading.status, Status::Fail);
        assert_eq!(replayed_em_dash.status, Status::Advisory);

        receipt.view_revision
    }

    async fn verify_missing_evidence_transition<S: InspectionSession>(
        session: &S,
        previous_revision: ViewRevision,
        settings: &RuleSettings,
    ) {
        let missing_receipt = session
            .perform(TargetedAction {
                target: ActionTarget::Named {
                    window_name: WINDOW_NAME.to_owned(),
                    author_name: "switch-missing-evidence".to_owned(),
                },
                action: ActionInput::Click,
                preserve_foreground: true,
            })
            .await
            .expect("clicking switch-missing-evidence should succeed");
        assert!(missing_receipt.view_revision > previous_revision);

        let snapshot_missing = session
            .observe(text_observation_request())
            .await
            .expect("missing-evidence observe should succeed");
        let heading_missing = evaluate(RULE_SKIPPED_HEADING, &snapshot_missing, settings);
        let em_dash_missing = evaluate(RULE_EM_DASH_OVERUSE, &snapshot_missing, settings);
        assert_eq!(heading_missing.status, Status::Unknown);
        assert_eq!(em_dash_missing.status, Status::Unknown);
    }

    #[test]
    fn feature_on_serves_live_unix_session_edit_replay_redaction_and_cleanup() {
        let temp_dir = TempDir::new().expect("temp directory should be created");
        let socket_path = temp_dir.path().join("inspect.sock");
        let mut child = spawn_ready_binary(&socket_path);

        let stream =
            UnixStream::connect(&socket_path).expect("client should connect to Unix socket");
        let session = external_unix_session(stream, DriverLimits::default())
            .expect("external Unix session should initialize");
        let settings = RuleSettings::default();

        futures_lite::future::block_on(async {
            let capabilities = session
                .capabilities()
                .await
                .expect("capabilities should succeed");
            assert_eq!(capabilities.protocol_version, PROTOCOL_VERSION);
            assert_eq!(capabilities.source, WindowSource::Gpui);
            assert!(!capabilities.supports_foreground_activation);

            let initial_tree = session
                .discover(Scope::window(WINDOW_NAME))
                .await
                .expect("discover should succeed");
            assert_discovery_redaction_and_focus(&initial_tree);

            let edited_revision =
                verify_live_edit_and_replay(&session, initial_tree.view_revision, &settings).await;
            verify_missing_evidence_transition(&session, edited_revision, &settings).await;

            session.close().await.expect("session close should succeed");
        });

        let status = child
            .wait()
            .expect("child process should exit after session close");
        assert!(
            status.success(),
            "expected child exit code 0, got: {status:?}"
        );
        assert!(
            !socket_path.exists(),
            "child process must remove the Unix domain socket before exiting"
        );
    }
}
