//! Unit and property tests for the pure-Rust `Agent2Agent` (A2A) provider.

use foundation_ai::backends::a2a::{
    decode_connect_json, encode_connect_json, parse_a2a_sse_data, A2aAuthMode, A2aConfig, A2aError,
    A2aRedactor, A2aStreamEvent, A2aTaskState, AgentCapabilities, AgentCard, AgentSkill,
};
use proptest::prelude::*;
use serde_json::json;

proptest! {
    #[test]
    fn proptest_agent_card_connect_json_roundtrip(
        name in "[a-zA-Z0-9_-]{1,32}",
        desc in "[a-zA-Z0-9 .,]{0,64}",
        streaming in any::<bool>(),
        skill_id in "[a-z0-9_-]{1,16}",
    ) {
        let card = AgentCard {
            name: name.clone(),
            description: desc,
            url: format!("https://{name}.example.test"),
            version: String::from("1.0.0"),
            capabilities: AgentCapabilities {
                streaming,
                push_notifications: false,
                state_transition_history: true,
            },
            skills: vec![AgentSkill {
                id: skill_id,
                name: String::from("Skill"),
                description: String::from("Does work"),
                tags: vec![String::from("tag")],
                examples: Vec::new(),
            }],
            authentication: None,
            default_input_modes: vec![String::from("text")],
            default_output_modes: vec![String::from("text")],
        };

        let bytes = encode_connect_json(&card).expect("marshal card");
        let parsed = AgentCard::from_json_bytes(&bytes).expect("unmarshal card");
        prop_assert_eq!(parsed, card);
    }

    #[test]
    fn proptest_a2a_sse_artifact_event_roundtrip(
        task_id in "[a-z0-9_-]{1,20}",
        text in "[a-zA-Z0-9 .,!?]{0,120}",
        index in 0usize..8,
    ) {
        let payload = json!({
            "jsonrpc": "2.0",
            "id": "1",
            "result": {
                "id": task_id,
                "artifact": {
                    "index": index,
                    "parts": [{ "type": "text", "text": text }]
                }
            }
        });
        let raw = serde_json::to_string(&payload).expect("serialize");
        let parsed = parse_a2a_sse_data(&raw).expect("parse SSE");
        match parsed {
            A2aStreamEvent::ArtifactUpdate { id, artifact } => {
                prop_assert_eq!(id, task_id);
                prop_assert_eq!(artifact.index, index);
                prop_assert_eq!(artifact.extract_text(), text);
            }
            other @ A2aStreamEvent::StatusUpdate { .. } => {
                prop_assert!(false, "expected ArtifactUpdate, got {:?}", other);
            }
        }
    }
}

#[test]
fn task_state_machine_enforces_monotonic_transitions() {
    assert!(A2aTaskState::Submitted.can_transition_to(A2aTaskState::Working));
    assert!(A2aTaskState::Working.can_transition_to(A2aTaskState::InputRequired));
    assert!(A2aTaskState::InputRequired.can_transition_to(A2aTaskState::Working));
    assert!(A2aTaskState::Working.can_transition_to(A2aTaskState::Completed));
    assert!(A2aTaskState::Working.can_transition_to(A2aTaskState::Canceled));
    assert!(A2aTaskState::Working.can_transition_to(A2aTaskState::Failed));

    // Backward transition from Working to Submitted is illegal.
    assert!(!A2aTaskState::Working.can_transition_to(A2aTaskState::Submitted));

    // Terminal states never transition to any state.
    for terminal in [
        A2aTaskState::Completed,
        A2aTaskState::Canceled,
        A2aTaskState::Failed,
    ] {
        assert!(terminal.is_terminal());
        for next in [
            A2aTaskState::Submitted,
            A2aTaskState::Working,
            A2aTaskState::InputRequired,
            A2aTaskState::Completed,
            A2aTaskState::Canceled,
            A2aTaskState::Failed,
        ] {
            assert!(matches!(
                terminal.validate_transition(next),
                Err(A2aError::InvalidStateTransition { .. })
            ));
        }
    }
}

#[test]
fn explicit_auth_and_config_limits_validate_strictly() {
    let no_auth = A2aConfig::new("https://agent.example.test");
    assert!(matches!(
        no_auth.validate_for_discovery(),
        Err(A2aError::MissingAuthentication { .. })
    ));
    assert!(matches!(
        no_auth.validate_for_execution(),
        Err(A2aError::MissingAuthentication { .. })
    ));

    let none_without_opt =
        A2aConfig::new("https://agent.example.test").with_auth_mode(A2aAuthMode::None);
    assert!(matches!(
        none_without_opt.validate_for_discovery(),
        Err(A2aError::MissingAuthentication { .. })
    ));

    let none_with_opt = none_without_opt.with_allow_unauthenticated_discovery(true);
    assert!(none_with_opt.validate_for_discovery().is_ok());
    assert!(matches!(
        none_with_opt.validate_for_execution(),
        Err(A2aError::MissingAuthentication { .. })
    ));

    let empty_bearer = A2aConfig::new("https://agent.example.test")
        .with_auth_mode(A2aAuthMode::bearer_token("   "));
    assert!(matches!(
        empty_bearer.validate_for_execution(),
        Err(A2aError::InvalidAuthentication { .. })
    ));

    let bad_header = A2aConfig::new("https://agent.example.test")
        .with_auth_mode(A2aAuthMode::api_key_header("bad:header", "key-123"));
    assert!(matches!(
        bad_header.validate_for_execution(),
        Err(A2aError::InvalidAuthentication { .. })
    ));

    let valid = A2aConfig::new("https://agent.example.test")
        .with_auth_mode(A2aAuthMode::bearer_token("tok-valid-123456"));
    assert!(valid.validate_for_execution().is_ok());
    assert!(matches!(
        valid
            .clone()
            .with_max_card_bytes(0)
            .validate_for_execution(),
        Err(A2aError::InvalidConfig { .. })
    ));
    assert!(matches!(
        valid
            .clone()
            .with_max_sse_event_bytes(0)
            .validate_for_execution(),
        Err(A2aError::InvalidConfig { .. })
    ));
    assert!(matches!(
        valid
            .clone()
            .with_queue_capacity(0)
            .validate_for_execution(),
        Err(A2aError::InvalidConfig { .. })
    ));
}

#[test]
fn redactor_and_debug_scrub_all_a2a_credentials() {
    let secret = "a2a-secret-token-778899";
    let mode = A2aAuthMode::bearer_token(secret);
    let debug_text = format!("{mode:?}");
    assert!(!debug_text.contains(secret));
    assert!(debug_text.contains("<redacted>"));

    let mut redactor = A2aRedactor::new(6);
    redactor.add_secret(secret);
    let err = redactor.redact_error(A2aError::HttpStatus {
        status: 403,
        body: format!("rejected Authorization: Bearer {secret} and ?token=extra_secret_99"),
    });
    let text = err.to_string();
    assert!(!text.contains(secret));
    assert!(!text.contains("extra_secret_99"));
    assert!(text.contains("<redacted>"));
}

#[test]
fn connect_json_rejects_empty_slice() {
    let err = decode_connect_json::<AgentCard>(b"").unwrap_err();
    assert!(matches!(err, A2aError::ProtocolViolation { .. }));
}
