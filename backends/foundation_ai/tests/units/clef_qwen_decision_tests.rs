//! Unit tests for Cloudflare Clef decision providers, Qwen Jev HTTP config, and `MockDecisionProvider`.

#![allow(clippy::disallowed_methods, clippy::missing_panics_doc)]

use std::collections::BTreeMap;

use foundation_ai::backends::qwen_jev_provider::QwenJevConfig;
use foundation_ai::backends::workers_ai_decision::{
    normalize_clef_result, ClefBindingInput, ClefBindingQuestion, ClefBindingState,
    WorkersAiClefConfig,
};
use foundation_ai::types::{
    CostStatus, DecisionAnswer, DecisionAsset, DecisionError, DecisionImageFormat, DecisionModel,
    DecisionProvider, DecisionProviderLimits, DecisionQuestion, DecisionRequest, DecisionResponse,
    DecisionState, MockDecisionProvider, ModelId, UsageCosting, UsageReport,
};
use futures_lite::future::block_on;

fn sample_multi_request() -> DecisionRequest {
    let mut questions = BTreeMap::new();
    questions.insert(
        "is_billing".to_string(),
        DecisionQuestion::noul("Is this billing?", Some("invoice"), Some("other")),
    );
    let mut choices = BTreeMap::new();
    choices.insert("billing".to_string(), Some("Billing queue".to_string()));
    choices.insert("support".to_string(), Some("Support queue".to_string()));
    questions.insert(
        "queue".to_string(),
        DecisionQuestion::choice("Choose queue.", choices),
    );
    questions.insert(
        "urgency".to_string(),
        DecisionQuestion::score(
            "Rate urgency.",
            vec!["low".to_string(), "med".to_string(), "high".to_string()],
        ),
    );
    DecisionRequest::new(DecisionState::text("Duplicate invoice charge."), questions)
}

#[test]
fn clef_normalizes_probability_map_and_native_jev_shapes() {
    let request = sample_multi_request();
    let limits = DecisionProviderLimits::default();

    // Shape 1: Cloudflare Clef probability-map format
    let clef_payload = serde_json::json!({
        "is_billing": { "noul": { "true": 0.94, "false": 0.06 } },
        "queue": { "choice": { "billing": 0.91, "support": 0.09 } },
        "urgency": { "score": { "0": 0.1, "1": 0.2, "2": 0.7 } }
    });
    let resp_clef = normalize_clef_result(
        "@cf/cloudflare/clef-flash",
        &clef_payload,
        &request,
        &limits,
    )
    .expect("normalize clef probability-map payload");
    resp_clef
        .validate_against(&request, &limits)
        .expect("clef normalized response passes validation");
    assert!(matches!(
        resp_clef.answers.get("is_billing"),
        Some(DecisionAnswer::Noul { probability }) if (*probability - 0.94).abs() < 1e-6
    ));
    assert!(matches!(
        resp_clef.answers.get("queue"),
        Some(DecisionAnswer::Choice { choice, .. }) if choice == "billing"
    ));
    assert!(matches!(
        resp_clef.answers.get("urgency"),
        Some(DecisionAnswer::Score { score, legend, .. })
            if (*score - 1.6).abs() < 1e-6 && legend.get("2").map(String::as_str) == Some("high")
    ));

    // Shape 2: Native Jev tagged format (including `noul` field alias)
    let jev_payload = serde_json::json!({
        "model": "@cf/cloudflare/clef-2",
        "answers": {
            "is_billing": { "type": "noul", "noul": 0.88 },
            "queue": {
                "type": "choice",
                "choice": "billing",
                "confidence": 0.90,
                "probabilities": { "billing": 0.90, "support": 0.10 }
            },
            "urgency": {
                "type": "score",
                "score": 1.8,
                "confidence": 0.8,
                "legend": { "0": "low", "1": "med", "2": "high" },
                "probabilities": { "0": 0.0, "1": 0.2, "2": 0.8 }
            }
        },
        "usage": { "input_tokens": 12, "output_tokens": 6, "total_tokens": 18 }
    });
    let resp_jev =
        normalize_clef_result("@cf/cloudflare/clef-flash", &jev_payload, &request, &limits)
            .expect("normalize native jev payload");
    resp_jev
        .validate_against(&request, &limits)
        .expect("native jev response passes validation");
    assert_eq!(resp_jev.model, "@cf/cloudflare/clef-2");
    assert!((resp_jev.usage.total_tokens - 18.0).abs() < 1e-6);
}

#[test]
fn clef_rejects_noul_probability_map_violating_sum_tolerance() {
    let mut questions = BTreeMap::new();
    questions.insert(
        "is_billing".to_string(),
        DecisionQuestion::noul("Is this billing?", None, None),
    );
    let request = DecisionRequest::new(DecisionState::text("hello"), questions);
    let limits = DecisionProviderLimits::default();

    let bad_payload = serde_json::json!({
        "is_billing": { "noul": { "true": 0.80, "false": 0.80 } }
    });
    let err = normalize_clef_result("@cf/cloudflare/clef-flash", &bad_payload, &request, &limits)
        .expect_err("sum 1.6 must fail");
    assert!(matches!(err, DecisionError::ResponseIntegrity(_)));
}

#[test]
fn clef_config_redacts_api_token_and_validates_base_url() {
    let cfg = WorkersAiClefConfig::new()
        .with_account_id("acct-123")
        .with_api_token("super-secret-cf-token");
    let debug = format!("{cfg:?}");
    assert!(!debug.contains("super-secret-cf-token"));
    assert!(debug.contains("<redacted>"));
    assert!(cfg.validate().is_ok());

    let bad = WorkersAiClefConfig::new().with_base_url("ftp://invalid.example");
    assert!(matches!(bad.validate(), Err(DecisionError::Validation(_))));
}

#[test]
fn clef_binding_input_serializes_typed_structs_without_untyped_maps() {
    let mut request = sample_multi_request();
    request.state = DecisionState::structured(serde_json::json!({ "ticket_id": 42 }));
    request.assets.insert(
        "shot".to_string(),
        DecisionAsset::from_bytes(DecisionImageFormat::Png, vec![1, 2, 3, 4]),
    );
    request.questions.insert(
        "btn".to_string(),
        DecisionQuestion::bounding_box("Locate submit button."),
    );

    let input = ClefBindingInput::from_request(&request, &DecisionProviderLimits::default())
        .expect("build typed ClefBindingInput");
    assert!(matches!(input.state, ClefBindingState::StructuredJson(_)));
    assert_eq!(input.assets.len(), 1);
    assert_eq!(input.assets[0].name, "shot");
    assert_eq!(input.questions.len(), 4);
    assert!(input
        .questions
        .iter()
        .any(|q| matches!(q, ClefBindingQuestion::Choice { options, .. } if options.len() == 2)));

    let serialized = serde_json::to_value(&input).expect("serialize ClefBindingInput");
    assert!(serialized["questions"].is_array());
    assert!(serialized["assets"].is_array());
}

#[test]
fn qwen_jev_config_validates_custom_endpoints_and_redacts_key() {
    let valid = QwenJevConfig::new()
        .with_base_url("https://qwen.internal.example")
        .with_endpoint_path("/custom/decide")
        .with_api_key("qwen-secret-key")
        .with_auth_header("X-Custom-Auth")
        .with_auth_scheme(None);
    assert!(valid.validate().is_ok());
    assert_eq!(
        valid.full_endpoint_url(),
        "https://qwen.internal.example/custom/decide"
    );

    let debug = format!("{valid:?}");
    assert!(!debug.contains("qwen-secret-key"));
    assert!(debug.contains("<redacted>"));

    let missing_slash = QwenJevConfig::new()
        .with_base_url("https://qwen.internal.example")
        .with_endpoint_path("v1/decide");
    assert!(matches!(
        missing_slash.validate(),
        Err(DecisionError::Validation(_))
    ));

    let blank_header = QwenJevConfig::new()
        .with_base_url("https://qwen.internal.example")
        .with_auth_header("bad header");
    assert!(matches!(
        blank_header.validate(),
        Err(DecisionError::Validation(_))
    ));
}

#[test]
fn mock_decision_provider_records_requests_and_enforces_integrity() {
    let mut questions = BTreeMap::new();
    questions.insert(
        "is_billing".to_string(),
        DecisionQuestion::noul("Is this billing?", None, None),
    );
    let request = DecisionRequest::new(DecisionState::text("Invoice #100"), questions);

    let mut valid_answers = BTreeMap::new();
    valid_answers.insert(
        "is_billing".to_string(),
        DecisionAnswer::Noul { probability: 0.77 },
    );
    let valid_resp = DecisionResponse {
        model: "mock-decision-1".to_string(),
        answers: valid_answers,
        usage: UsageReport {
            input: 5.0,
            output: 2.0,
            cache_read: 0.0,
            cache_write: 0.0,
            total_tokens: 7.0,
            cost: UsageCosting::zero(CostStatus::Unknown),
        },
    };

    let mut bad_answers = BTreeMap::new();
    bad_answers.insert(
        "wrong_key".to_string(),
        DecisionAnswer::Noul { probability: 0.5 },
    );
    let bad_resp = DecisionResponse {
        model: "mock-decision-1".to_string(),
        answers: bad_answers,
        usage: UsageReport {
            input: 1.0,
            output: 1.0,
            cache_read: 0.0,
            cache_write: 0.0,
            total_tokens: 2.0,
            cost: UsageCosting::zero(CostStatus::Unknown),
        },
    };

    let provider = MockDecisionProvider::new()
        .with_response(Ok(valid_resp.clone()))
        .with_response(Ok(bad_resp))
        .create(None)
        .expect("create mock decision provider");

    assert!(matches!(
        provider.get_model(ModelId::Name("unknown-model".to_string(), None)),
        Err(DecisionError::ModelNotFound(_))
    ));

    let model = provider
        .get_model(ModelId::Name("mock-decision-1".to_string(), None))
        .expect("get mock model");

    let first = block_on(model.decide(request.clone())).expect("first scripted response succeeds");
    assert_eq!(first, valid_resp);

    let second = block_on(model.decide(request.clone()));
    assert!(matches!(second, Err(DecisionError::ResponseIntegrity(_))));

    let third = block_on(model.decide(request));
    assert!(matches!(third, Err(DecisionError::Transport(_))));

    assert_eq!(provider.call_count(), 3);
    assert_eq!(model.recorded_requests().len(), 3);
}
