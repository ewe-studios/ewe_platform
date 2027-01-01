//! Integration tests for `JevDecisionProvider` over local `TestHttpServer`.

#![allow(clippy::disallowed_methods)]

#[path = "../infra/fixtures/jev_decision.rs"]
mod jev_fixture;

use std::collections::BTreeMap;
use std::sync::Arc;

use foundation_ai::backends::jev_provider::{JevConfig, JevDecisionProvider};
use foundation_ai::types::{
    DecisionAnswer, DecisionError, DecisionModel, DecisionProvider, DecisionProviderLimits,
    DecisionQuestion, DecisionRequest, DecisionState,
};
use foundation_core::valtron::valtron_test;

use jev_fixture::{
    configured_jev_provider, default_jev_model_id, deterministic_ctx, json_response,
    local_http_client, sample_png_asset, simple_noul_request, MockJevServer,
};

#[valtron_test]
async fn wire_format_headers_and_request_body_for_text_and_image_requests() {
    let body = serde_json::json!({
        "model": "jev-1",
        "answers": {
            "is_billing": { "type": "noul", "probability": 0.88 }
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
    assert_eq!(text_resp.model, "jev-1");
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
    assert_eq!(wire_json["model"], "jev-1");
    assert!(wire_json.get("assets").is_none());
    assert_eq!(wire_json["questions"]["is_billing"]["type"], "noul");

    // 2. Request with image asset: TypeSafe-Danger-Zone-Images header enabled automatically.
    let image_req = simple_noul_request().with_asset("receipt", sample_png_asset());
    let _ = model.decide(image_req).await.unwrap();
    let captured = server.requests();
    assert_eq!(captured.len(), 2);
    assert_eq!(captured[1].danger_zone_images.as_deref(), Some("true"));
    let wire_img_json: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
    assert_eq!(wire_img_json["assets"]["receipt"]["format"], "png");
    assert_ne!(
        wire_img_json["assets"]["receipt"]["data"].as_str().unwrap(),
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
        "model": "jev-1",
        "answers": {
            "is_billing": { "type": "noul", "probability": 0.75 }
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
