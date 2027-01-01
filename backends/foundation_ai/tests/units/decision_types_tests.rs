//! Unit tests for `decision_types` and `decision_router` covering laws `L1` through `L8`.

#![allow(clippy::too_many_lines)]

use std::collections::BTreeMap;

use foundation_ai::types::{
    CostStatus, DecisionAnswer, DecisionAsset, DecisionBox, DecisionError, DecisionImageFormat,
    DecisionModel, DecisionProvider, DecisionProviderLimits, DecisionQuestion, DecisionRequest,
    DecisionResponse, DecisionResult, DecisionRouter, DecisionRoutingRule, DecisionState,
    ImageContent, MimeType, ModelAPI, ModelId, ModelProviderDescriptor, ModelProviders, ModelSpec,
    ModelUsageCosting, RoutableDecisionProviderBox, UsageCosting, UsageReport,
};

fn zero_usage() -> UsageReport {
    UsageReport {
        input: 10.0,
        output: 5.0,
        cache_read: 0.0,
        cache_write: 0.0,
        total_tokens: 15.0,
        cost: UsageCosting::zero(CostStatus::Actual),
    }
}

fn single_noul_request() -> DecisionRequest {
    let mut questions = BTreeMap::new();
    questions.insert(
        "q1".to_string(),
        DecisionQuestion::noul("Is it true?", Some("Yes"), Some("No")),
    );
    DecisionRequest::new(DecisionState::text("Some state"), questions)
}

#[test]
fn limits_defaults_are_valid_and_zero_or_invalid_tolerance_rejected() {
    let defaults = DecisionProviderLimits::default();
    assert!(defaults.validate().is_ok());
    assert_eq!(defaults.max_asset_bytes, 16 * 1024 * 1024);

    assert!(DecisionProviderLimits::default()
        .with_request_timeout_ms(0)
        .validate()
        .is_err());
    assert!(DecisionProviderLimits::default()
        .with_max_request_body_bytes(0)
        .validate()
        .is_err());
    assert!(DecisionProviderLimits::default()
        .with_max_asset_bytes(0)
        .validate()
        .is_err());
    assert!(DecisionProviderLimits::default()
        .with_max_asset_count(0)
        .validate()
        .is_err());
    assert!(DecisionProviderLimits::default()
        .with_max_response_body_bytes(0)
        .validate()
        .is_err());
    assert!(DecisionProviderLimits::default()
        .with_max_error_body_bytes(0)
        .validate()
        .is_err());

    for bad_tol in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.001, 0.11] {
        assert!(
            DecisionProviderLimits::default()
                .with_probability_sum_tolerance(bad_tol)
                .validate()
                .is_err(),
            "expected tolerance {bad_tol} to be rejected"
        );
    }
    assert!(DecisionProviderLimits::default()
        .with_probability_sum_tolerance(0.0)
        .validate()
        .is_ok());
    assert!(DecisionProviderLimits::default()
        .with_probability_sum_tolerance(0.1)
        .validate()
        .is_ok());
}

#[test]
fn decision_state_validation_covers_text_and_structured() {
    assert!(DecisionState::text("valid").validate().is_ok());
    assert!(DecisionState::text("   ").validate().is_err());
    assert!(DecisionState::structured(serde_json::json!({"a": 1}))
        .validate()
        .is_ok());
    assert!(DecisionState::structured(serde_json::json!([1, 2]))
        .validate()
        .is_ok());
    assert!(DecisionState::structured(serde_json::Value::Null)
        .validate()
        .is_err());
    assert!(DecisionState::structured(serde_json::json!(""))
        .validate()
        .is_err());
    assert!(DecisionState::structured(serde_json::json!(42))
        .validate()
        .is_err());
}

#[test]
fn image_format_and_image_content_conversion_and_base64_validation() {
    assert_eq!(
        DecisionImageFormat::from_format_str("PNG").unwrap(),
        DecisionImageFormat::Png
    );
    assert_eq!(
        DecisionImageFormat::from_format_str("JpG").unwrap(),
        DecisionImageFormat::Jpg
    );
    assert_eq!(
        DecisionImageFormat::from_format_str("jpeg").unwrap(),
        DecisionImageFormat::Jpeg
    );
    assert!(DecisionImageFormat::from_format_str("gif").is_err());

    let valid_img = ImageContent {
        b64: "AQID".to_string(),
        mime_type: MimeType::ImagePng,
    };
    let asset = DecisionAsset::from_image_content(&valid_img).unwrap();
    assert_eq!(asset.format, DecisionImageFormat::Png);
    assert!(asset.validate(&DecisionProviderLimits::default()).is_ok());

    let invalid_mime = ImageContent {
        b64: "AQID".to_string(),
        mime_type: MimeType::ImageWebp,
    };
    assert!(DecisionAsset::from_image_content(&invalid_mime).is_err());

    for bad_b64 in ["", "not_base64!", "ABC", "====", "A=AA"] {
        let bad = DecisionAsset::from_base64(DecisionImageFormat::Jpeg, bad_b64);
        assert!(
            bad.validate(&DecisionProviderLimits::default()).is_err(),
            "expected invalid Base64 {bad_b64:?} to fail"
        );
    }

    let oversized = DecisionAsset::from_bytes(DecisionImageFormat::Png, vec![1u8; 64]);
    let tiny_limits = DecisionProviderLimits::default().with_max_asset_bytes(32);
    assert!(oversized.validate(&tiny_limits).is_err());
}

#[test]
fn choice_and_score_boundary_counts_and_empty_assets_map() {
    let limits = DecisionProviderLimits::default();

    // Choice boundary: 1 option passes, 255 options pass, 0 and 256 fail.
    let mut one_opt = BTreeMap::new();
    one_opt.insert("only".to_string(), None);
    assert!(DecisionQuestion::choice("pick", one_opt)
        .validate(false)
        .is_ok());

    let mut max_opts = BTreeMap::new();
    for idx in 0..255 {
        max_opts.insert(format!("k{idx}"), Some("desc".to_string()));
    }
    assert!(DecisionQuestion::choice("pick", max_opts)
        .validate(false)
        .is_ok());

    assert!(DecisionQuestion::choice("pick", BTreeMap::new())
        .validate(false)
        .is_err());

    let mut over_opts = BTreeMap::new();
    for idx in 0..256 {
        over_opts.insert(format!("k{idx}"), None);
    }
    assert!(DecisionQuestion::choice("pick", over_opts)
        .validate(false)
        .is_err());

    // Score boundary: 2 levels pass, 10 levels pass, 1 and 11 fail, blank level fails.
    assert!(
        DecisionQuestion::score("rate", vec!["a".into(), "b".into()])
            .validate(false)
            .is_ok()
    );
    let ten_levels: Vec<String> = (0..10).map(|i| format!("L{i}")).collect();
    assert!(DecisionQuestion::score("rate", ten_levels)
        .validate(false)
        .is_ok());
    assert!(DecisionQuestion::score("rate", vec!["only".into()])
        .validate(false)
        .is_err());
    let eleven_levels: Vec<String> = (0..11).map(|i| format!("L{i}")).collect();
    assert!(DecisionQuestion::score("rate", eleven_levels)
        .validate(false)
        .is_err());
    assert!(
        DecisionQuestion::score("rate", vec!["good".into(), "   ".into()])
            .validate(false)
            .is_err()
    );

    // Empty assets map counts as zero attached images (rejects box, does not enable image mode).
    let mut box_q = BTreeMap::new();
    box_q.insert("b".to_string(), DecisionQuestion::bounding_box("find item"));
    let req =
        DecisionRequest::new(DecisionState::text("state"), box_q).with_assets(BTreeMap::new());
    assert!(req.validate(&limits).is_err());
    assert!(req.requires_image_mode());

    let noul_req = single_noul_request().with_assets(BTreeMap::new());
    assert!(noul_req.validate(&limits).is_ok());
    assert!(!noul_req.requires_image_mode());
}

#[test]
fn response_integrity_rejects_nan_inf_sum_drift_and_degenerate_boxes() {
    let limits = DecisionProviderLimits::default().with_probability_sum_tolerance(0.02);

    // Noul NaN / Inf / out-of-range
    let noul_req = single_noul_request();
    for bad_prob in [f64::NAN, f64::INFINITY, -0.01, 1.01] {
        let mut answers = BTreeMap::new();
        answers.insert(
            "q1".to_string(),
            DecisionAnswer::Noul {
                probability: bad_prob,
            },
        );
        let resp = DecisionResponse {
            model: "jev-1".to_string(),
            answers,
            usage: zero_usage(),
        };
        assert!(
            matches!(
                resp.validate_against(&noul_req, &limits),
                Err(DecisionError::ResponseIntegrity(_))
            ),
            "expected ResponseIntegrity for noul probability {bad_prob}"
        );
    }

    // Choice probability sum tolerance
    let mut criteria = BTreeMap::new();
    criteria.insert("a".to_string(), None);
    criteria.insert("b".to_string(), None);
    let mut choice_qs = BTreeMap::new();
    choice_qs.insert("c1".to_string(), DecisionQuestion::choice("pick", criteria));
    let choice_req = DecisionRequest::new(DecisionState::text("state"), choice_qs);

    let mut within_tol = BTreeMap::new();
    within_tol.insert("a".to_string(), 0.51);
    within_tol.insert("b".to_string(), 0.50); // sum = 1.01 <= 1.02
    let mut ok_answers = BTreeMap::new();
    ok_answers.insert(
        "c1".to_string(),
        DecisionAnswer::Choice {
            choice: "a".to_string(),
            confidence: 0.51,
            probabilities: within_tol,
        },
    );
    let ok_resp = DecisionResponse {
        model: "jev-1".to_string(),
        answers: ok_answers,
        usage: zero_usage(),
    };
    assert!(ok_resp.validate_against(&choice_req, &limits).is_ok());

    let mut outside_tol = BTreeMap::new();
    outside_tol.insert("a".to_string(), 0.55);
    outside_tol.insert("b".to_string(), 0.50); // sum = 1.05 > 1.02
    let mut bad_answers = BTreeMap::new();
    bad_answers.insert(
        "c1".to_string(),
        DecisionAnswer::Choice {
            choice: "a".to_string(),
            confidence: 0.55,
            probabilities: outside_tol,
        },
    );
    let bad_resp = DecisionResponse {
        model: "jev-1".to_string(),
        answers: bad_answers,
        usage: zero_usage(),
    };
    assert!(matches!(
        bad_resp.validate_against(&choice_req, &limits),
        Err(DecisionError::ResponseIntegrity(_))
    ));

    // Bounding box degeneracy and bounds
    assert!(DecisionBox {
        left: 0.0,
        top: 0.0,
        right: 1.0,
        bottom: 1.0,
    }
    .validate()
    .is_ok());

    for bad_box in [
        DecisionBox {
            left: 0.5,
            top: 0.1,
            right: 0.5,
            bottom: 0.9,
        },
        DecisionBox {
            left: 0.1,
            top: 0.6,
            right: 0.9,
            bottom: 0.6,
        },
        DecisionBox {
            left: -0.1,
            top: 0.1,
            right: 0.5,
            bottom: 0.5,
        },
        DecisionBox {
            left: 0.1,
            top: 0.1,
            right: 1.1,
            bottom: 0.5,
        },
        DecisionBox {
            left: f64::NAN,
            top: 0.1,
            right: 0.5,
            bottom: 0.5,
        },
    ] {
        assert!(bad_box.validate().is_err());
    }
}

// Stub decision provider for testing DecisionRouter precedence and tie-breaking.
struct StubDecisionProvider {
    name: &'static str,
    models: Vec<String>,
}

struct StubDecisionModel {
    provider_name: &'static str,
    model_name: String,
}

#[async_trait::async_trait]
impl DecisionModel for StubDecisionModel {
    fn spec(&self) -> ModelSpec {
        ModelSpec {
            name: format!("{}:{}", self.provider_name, self.model_name),
            id: ModelId::Name(self.model_name.clone(), None),
            devices: None,
            model_location: None,
            lora_location: None,
        }
    }

    fn descriptor(&self) -> Option<ModelProviderDescriptor> {
        None
    }

    fn costing(&self) -> DecisionResult<UsageReport> {
        Ok(zero_usage())
    }

    async fn decide(&self, _request: DecisionRequest) -> DecisionResult<DecisionResponse> {
        Err(DecisionError::Transport("stub".to_string()))
    }
}

struct EmptyConfig;
impl foundation_ai::types::AuthProvider for EmptyConfig {
    fn auth(&self) -> Option<&foundation_auth::AuthCredential> {
        None
    }
}

impl DecisionProvider for StubDecisionProvider {
    type Config = EmptyConfig;
    type Model = StubDecisionModel;

    fn create(self, _config: Option<Self::Config>) -> DecisionResult<Self> {
        Ok(self)
    }

    fn describe(&self) -> DecisionResult<ModelProviderDescriptor> {
        Ok(ModelProviderDescriptor {
            id: self.name,
            name: self.name,
            reasoning: false,
            api: ModelAPI::Custom(self.name.to_string()),
            provider: ModelProviders::Custom(self.name.to_string()),
            base_url: None,
            inputs: foundation_ai::types::MessageType::Text,
            cost: ModelUsageCosting::default(),
            context_window: 0,
            max_tokens: 0,
        })
    }

    fn get_model(&self, model_id: ModelId) -> DecisionResult<Self::Model> {
        let name = model_id.name().to_string();
        if self.models.iter().any(|m| m == &name) {
            Ok(StubDecisionModel {
                provider_name: self.name,
                model_name: name,
            })
        } else {
            Err(DecisionError::ModelNotFound(name))
        }
    }

    fn get_model_by_spec(&self, model_spec: ModelSpec) -> DecisionResult<Self::Model> {
        self.get_model(model_spec.id)
    }

    fn get_one(&self, model_id: ModelId) -> DecisionResult<ModelSpec> {
        let name = model_id.name().to_string();
        if self.models.iter().any(|m| m == &name) {
            Ok(ModelSpec {
                name,
                id: model_id,
                devices: None,
                model_location: None,
                lora_location: None,
            })
        } else {
            Err(DecisionError::ModelNotFound(name))
        }
    }

    fn get_all(&self) -> DecisionResult<Vec<ModelSpec>> {
        Ok(self
            .models
            .iter()
            .map(|m| ModelSpec {
                name: m.clone(),
                id: ModelId::Name(m.clone(), None),
                devices: None,
                model_location: None,
                lora_location: None,
            })
            .collect())
    }
}

#[test]
fn decision_router_empty_tie_breaking_and_explicit_rule_precedence() {
    let empty_router = DecisionRouter::new();
    assert!(matches!(
        empty_router.get_model(ModelId::Name("jev-1".into(), None)),
        Err(DecisionError::ModelNotFound(_))
    ));

    let first = StubDecisionProvider {
        name: "first-provider",
        models: vec!["shared-model".to_string()],
    };
    let second = StubDecisionProvider {
        name: "second-provider",
        models: vec!["shared-model".to_string()],
    };

    // Registration order resolves ties when no explicit rule exists.
    let mut tie_router = DecisionRouter::new();
    tie_router.register(first);
    tie_router.register(second);
    let resolved = tie_router
        .get_model(ModelId::Name("shared-model".into(), None))
        .unwrap();
    assert_eq!(resolved.spec().name, "first-provider:shared-model");

    // Explicit routing rule overrides registration order.
    let first_again = RoutableDecisionProviderBox::new(StubDecisionProvider {
        name: "first-provider",
        models: vec!["shared-model".to_string()],
    })
    .unwrap();
    let second_again = RoutableDecisionProviderBox::new(StubDecisionProvider {
        name: "second-provider",
        models: vec!["shared-model".to_string()],
    })
    .unwrap();
    let mut rule_router = DecisionRouter::new().with_rule(DecisionRoutingRule::new(
        ModelId::Name("shared-model".into(), None),
        "second-provider",
    ));
    rule_router.register_boxed(Box::new(first_again));
    rule_router.register_boxed(Box::new(second_again));
    let resolved_rule = rule_router
        .get_model(ModelId::Name("shared-model".into(), None))
        .unwrap();
    assert_eq!(resolved_rule.spec().name, "second-provider:shared-model");

    // Rule referencing an unregistered provider fails with RuleMismatch.
    let bad_rule_router = DecisionRouter::new().with_rule(DecisionRoutingRule::new(
        ModelId::Name("shared-model".into(), None),
        "missing-provider",
    ));
    assert!(matches!(
        bad_rule_router.get_model(ModelId::Name("shared-model".into(), None)),
        Err(DecisionError::RuleMismatch { .. })
    ));
}
