//! Integration tests for `JevDecisionProvider` over local `TestHttpServer`.

use std::collections::BTreeMap;
use std::sync::Arc;

use foundation_ai::backends::jev_provider::{JevConfig, JevDecisionProvider};
use foundation_ai::types::{
    DecisionAnswer, DecisionError, DecisionModel, DecisionProvider, DecisionProviderLimits,
    DecisionQuestion, DecisionRequest, DecisionState,
};
use foundation_core::valtron::valtron_test;

use crate::infra::fixtures::jev_decision::{
    configured_jev_provider, default_jev_model_id, deterministic_ctx, json_response,
    local_http_client, sample_png_asset, simple_noul_request, MockJevServer,
};

#[valtron_test]
async fn wire_format_headers_and_request_body_for_text_and_image_requests() {
    let body = serde_json::json!({
        "model": "jev-latest",
        "answers": {
            "is_billing": { "type": "noul", "noul": 0.88 }
        },
        "usage": { "input_tokens": 20, "output_tokens": 4, "total_tokens": 24 }
    });
    let raw = serde_json::to_vec(&body).unwrap();
    let server = MockJevServer::start(move |_| json_response(200, "OK", &raw));

    let limits = DecisionProviderLimits::default();
    let client = local_http_client(server.base_url(), &limits);
    let config = JevConfig::new()
        .with_base_url(server.base_url())
        .with_api_key("secret-jev-key")
        .with_limits(limits)
        .with_danger_zone_long_context(true);

    // Ensure Debug output redacts the API key.
    let debug_str = format!("{config:?}");
    assert!(!debug_str.contains("secret-jev-key"));
    assert!(debug_str.contains("<redacted>"));

    let provider =
        JevDecisionProvider::with_http_client_and_config(client, config, deterministic_ctx())
            .create(None)
            .unwrap();
    let model = provider.get_model(default_jev_model_id()).unwrap();

    // 1. Text-only request: no image danger-zone header, long-context header present.
    let text_resp = model.decide(simple_noul_request()).await.unwrap();
    assert_eq!(text_resp.model, "jev-latest");
    let captured = server.requests();
    assert_eq!(captured.len(), 1);
    assert_eq!(captured[0].path, "/v1/systemone");
    assert_eq!(
        captured[0].authorization.as_deref(),
        Some("Bearer secret-jev-key")
    );
    assert_eq!(captured[0].danger_zone_images, None);
    assert_eq!(
        captured[0].danger_zone_long_context.as_deref(),
        Some("true")
    );
    let wire_json: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
    assert_eq!(wire_json["model"], "jev-latest");
    assert!(wire_json.get("assets").is_none());
    assert_eq!(wire_json["questions"]["is_billing"]["type"], "noul");
    assert_eq!(
        wire_json["questions"]["is_billing"]["criteria"]["true"],
        "Mentions invoice, payment, or refund."
    );
    assert_eq!(
        wire_json["questions"]["is_billing"]["criteria"]["false"],
        "Unrelated to billing."
    );
    assert!(wire_json["questions"]["is_billing"].get("true").is_none());
    assert!(wire_json["questions"]["is_billing"].get("false").is_none());

    // 2. Request with image asset: TypeSafe-Danger-Zone-Images header enabled automatically.
    let image_req = simple_noul_request().with_asset("receipt", sample_png_asset());
    let _ = model.decide(image_req).await.unwrap();
    let captured = server.requests();
    assert_eq!(captured.len(), 2);
    assert_eq!(captured[1].danger_zone_images.as_deref(), Some("true"));
    let wire_img_json: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
    assert_eq!(wire_img_json["assets"]["receipt"]["type"], "image");
    assert_eq!(wire_img_json["assets"]["receipt"]["format"], "png");
    assert_ne!(
        wire_img_json["assets"]["receipt"]["data_base64"]
            .as_str()
            .unwrap(),
        ""
    );
}

#[valtron_test]
async fn oversized_request_payload_is_rejected_before_network_call() {
    let server = MockJevServer::start(|_| json_response(200, "OK", b"{}"));
    let limits = DecisionProviderLimits::default().with_max_request_body_bytes(64);
    let provider = configured_jev_provider(server.base_url(), Some("jev-key"), limits);
    let model = provider.get_model(default_jev_model_id()).unwrap();

    let mut questions = BTreeMap::new();
    questions.insert(
        "q".to_string(),
        DecisionQuestion::noul("Long instructions ".repeat(10), None, None),
    );
    let req = DecisionRequest::new(DecisionState::text("Long state ".repeat(10)), questions);

    let err = model.decide(req).await.unwrap_err();
    assert!(matches!(err, DecisionError::Validation(_)));
    assert_eq!(server.calls(), 0);
}

#[valtron_test]
async fn remote_403_maps_to_authentication_and_malformed_json_maps_to_integrity() {
    let auth_server =
        MockJevServer::start(|_| json_response(403, "Forbidden", br#"{"error":"forbidden"}"#));
    let auth_provider = configured_jev_provider(
        auth_server.base_url(),
        Some("jev-key"),
        DecisionProviderLimits::default(),
    );
    let auth_model = auth_provider.get_model(default_jev_model_id()).unwrap();
    let auth_err = auth_model.decide(simple_noul_request()).await.unwrap_err();
    assert!(matches!(
        auth_err,
        DecisionError::Authentication { status: 403, .. }
    ));

    let bad_json_server =
        MockJevServer::start(|_| json_response(200, "OK", b"not-valid-json-at-all"));
    let bad_provider = configured_jev_provider(
        bad_json_server.base_url(),
        Some("jev-key"),
        DecisionProviderLimits::default(),
    );
    let bad_model = bad_provider.get_model(default_jev_model_id()).unwrap();
    let bad_err = bad_model.decide(simple_noul_request()).await.unwrap_err();
    assert!(matches!(bad_err, DecisionError::ResponseIntegrity(_)));
}

#[valtron_test]
async fn concurrent_valtron_evaluations_remain_isolated() {
    let body = serde_json::json!({
        "model": "jev-latest",
        "answers": {
            "is_billing": { "type": "noul", "noul": 0.75 }
        },
        "usage": { "input_tokens": 10, "output_tokens": 2, "total_tokens": 12 }
    });
    let raw = serde_json::to_vec(&body).unwrap();
    let server = MockJevServer::start(move |_| json_response(200, "OK", &raw));
    let provider = configured_jev_provider(
        server.base_url(),
        Some("jev-key"),
        DecisionProviderLimits::default(),
    );
    let model = Arc::new(provider.get_model(default_jev_model_id()).unwrap());

    let (r1, (r2, r3)) = futures_lite::future::zip(
        model.decide(simple_noul_request()),
        futures_lite::future::zip(
            model.decide(simple_noul_request()),
            model.decide(simple_noul_request()),
        ),
    )
    .await;

    for res in [r1, r2, r3] {
        let resp = res.expect("concurrent evaluation succeeds");
        assert!(matches!(
            resp.answers.get("is_billing"),
            Some(DecisionAnswer::Noul { probability }) if (probability - 0.75).abs() < 1e-9
        ));
    }
    assert_eq!(server.calls(), 3);
}

#[cfg(feature = "external-service-tests")]
const SOLID_320X320_RED_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x01, 0x40, 0x00, 0x00, 0x01, 0x40, 0x01, 0x03, 0x00, 0x00, 0x00, 0xF7, 0x5E, 0x37,
    0xE9, 0x00, 0x00, 0x00, 0x03, 0x50, 0x4C, 0x54, 0x45, 0xE0, 0x30, 0x30, 0xF7, 0x07, 0xEB, 0x25,
    0x00, 0x00, 0x00, 0x23, 0x49, 0x44, 0x41, 0x54, 0x78, 0xDA, 0xED, 0xC1, 0x01, 0x0D, 0x00, 0x00,
    0x00, 0xC2, 0xA0, 0xF7, 0x4F, 0x6D, 0x0F, 0x07, 0x14, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0xFC, 0x1A, 0x33, 0x40, 0x00, 0x01, 0x64, 0x28, 0x31, 0xF3, 0x00,
    0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];

#[cfg(feature = "external-service-tests")]
#[ignore = "requires TYPESAFE_API_TOKEN and live network access"]
#[valtron_test]
async fn live_typesafe_systemone_evaluates_noul_choice_and_score() {
    let Ok(token) = std::env::var("TYPESAFE_API_TOKEN") else {
        return;
    };
    if token.trim().is_empty() {
        return;
    }

    let config = JevConfig::new().with_api_key(token);
    let provider = JevDecisionProvider::with_config(config, deterministic_ctx())
        .create(None)
        .expect("initialize live JevDecisionProvider");
    let model = provider
        .get_model(default_jev_model_id())
        .expect("resolve jev-latest model");

    let mut questions = BTreeMap::new();
    questions.insert(
        "is_billing".to_string(),
        DecisionQuestion::noul(
            "Is this customer message about billing or a refund?",
            Some("Mentions invoice, charge, payment, or refund."),
            Some("Unrelated to billing."),
        ),
    );
    let mut category_criteria = BTreeMap::new();
    category_criteria.insert(
        "billing".to_string(),
        Some("Billing or invoice issue".into()),
    );
    category_criteria.insert(
        "technical".to_string(),
        Some("Software bug or outage".into()),
    );
    category_criteria.insert("account".to_string(), Some("Login or password help".into()));
    questions.insert(
        "category".to_string(),
        DecisionQuestion::choice("Select the best support category.", category_criteria),
    );
    questions.insert(
        "urgency".to_string(),
        DecisionQuestion::score(
            "Rate customer urgency from calm to critical.",
            vec![
                "Calm inquiry".into(),
                "Moderate frustration".into(),
                "Urgent billing dispute".into(),
            ],
        ),
    );

    let request = DecisionRequest::new(
        DecisionState::text(
            "My credit card was charged twice for invoice #4821. Please refund the duplicate charge today.",
        ),
        questions,
    );

    let response = model
        .decide(request)
        .await
        .expect("live TypeSafe SystemOne evaluation succeeds");

    assert_ne!(response.model.trim(), "");
    assert_eq!(response.answers.len(), 3);

    match response.answers.get("is_billing") {
        Some(DecisionAnswer::Noul { probability }) => {
            assert!(probability.is_finite() && (0.0..=1.0).contains(probability));
            assert!(
                *probability > 0.5,
                "expected billing probability > 0.5, got {probability}"
            );
        }
        other => panic!("expected Noul answer for is_billing, got {other:?}"),
    }

    match response.answers.get("category") {
        Some(DecisionAnswer::Choice {
            choice,
            confidence,
            probabilities,
        }) => {
            assert_eq!(choice, "billing");
            assert!(confidence.is_finite() && (0.0..=1.0).contains(confidence));
            assert_eq!(probabilities.len(), 3);
        }
        other => panic!("expected Choice answer for category, got {other:?}"),
    }

    match response.answers.get("urgency") {
        Some(DecisionAnswer::Score {
            score,
            confidence,
            legend,
            probabilities,
        }) => {
            assert!(score.is_finite() && (0.0..=2.0).contains(score));
            assert!(confidence.is_finite() && (0.0..=1.0).contains(confidence));
            assert_eq!(legend.len(), 3);
            assert_eq!(probabilities.len(), 3);
        }
        other => panic!("expected Score answer for urgency, got {other:?}"),
    }

    assert!(response.usage.input >= 0.0);
    assert!(response.usage.output >= 0.0);
    assert!(response.usage.total_tokens >= 0.0);
}

#[cfg(feature = "external-service-tests")]
#[ignore = "requires TYPESAFE_API_TOKEN and live network access"]
#[valtron_test]
async fn live_typesafe_systemone_evaluates_image_question() {
    use foundation_ai::types::{DecisionAsset, DecisionImageFormat};

    let Ok(token) = std::env::var("TYPESAFE_API_TOKEN") else {
        return;
    };
    if token.trim().is_empty() {
        return;
    }

    let config = JevConfig::new().with_api_key(token);
    let provider = JevDecisionProvider::with_config(config, deterministic_ctx())
        .create(None)
        .expect("initialize live JevDecisionProvider");
    let model = provider
        .get_model(default_jev_model_id())
        .expect("resolve jev-latest model");

    let mut questions = BTreeMap::new();
    questions.insert(
        "is_solid_red".to_string(),
        DecisionQuestion::noul(
            "Is the attached image named 'swatch' predominantly red?",
            Some("The image pixels are mostly red."),
            Some("The image pixels are mostly another color."),
        ),
    );

    let request = DecisionRequest::new(
        DecisionState::text("Inspect the attached color swatch image named 'swatch'."),
        questions,
    )
    .with_asset(
        "swatch",
        DecisionAsset::from_bytes(DecisionImageFormat::Png, SOLID_320X320_RED_PNG.to_vec()),
    );

    let response = model
        .decide(request)
        .await
        .expect("live TypeSafe SystemOne image evaluation succeeds");

    assert_ne!(response.model.trim(), "");
    match response.answers.get("is_solid_red") {
        Some(DecisionAnswer::Noul { probability }) => {
            assert!(probability.is_finite() && (0.0..=1.0).contains(probability));
        }
        other => panic!("expected Noul answer for is_solid_red, got {other:?}"),
    }
}
