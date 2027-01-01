# Plan for Cloudflare Clef and Qwen Jev-compatible HTTP providers

Linked feature: [02-cloudflare-clef-and-qwen-http-providers.md](../../../features/02-cloudflare-clef-and-qwen-http-providers.md).
Linked data models: [02-cloudflare-clef-and-qwen-http-providers.md](../../data-models/02-cloudflare-clef-and-qwen-http-providers.md).

## Scope

- **Story**: Story 02 (`02-cloudflare-clef-and-qwen-http-providers`) in workbench `jev-and-jev-like-providers`.
- **Affected crate**: `backends/foundation_ai`.
- **Affected hosts**: Native hosts (macOS, Linux, Windows) and WebAssembly (WASM) Cloudflare Workers.

## Trait shapes and public signatures

```rust
pub struct WorkersAiClefConfig {
    pub account_id: String,
    pub api_token: Option<String>,
    pub base_url: String,
    pub limits: DecisionProviderLimits,
}

pub struct WorkersAiClefProvider { /* ctx: Ctx, config: WorkersAiClefConfig, client: Option<DynNetClient> */ }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClefBindingInput {
    pub state: ClefBindingState,
    pub assets: Vec<ClefBindingAsset>,
    pub questions: Vec<ClefBindingQuestion>,
}

#[async_trait::async_trait]
pub trait DecisionAiBinding: Send + Sync {
    async fn run_decision(&self, model: &str, input: ClefBindingInput) -> Result<String, String>;
}

pub struct BindingClefProvider<B: DecisionAiBinding> { /* binding: Arc<B>, limits: DecisionProviderLimits */ }

pub struct QwenJevConfig {
    pub base_url: String,
    pub endpoint_path: String,
    pub api_key: Option<String>,
    pub auth_header: String,
    pub auth_scheme: Option<String>,
    pub limits: DecisionProviderLimits,
}

pub struct QwenJevProvider { /* ctx: Ctx, config: QwenJevConfig, client: Option<DynNetClient> */ }
```

## Code layout

- Production code (`backends/foundation_ai/src/`):
  - `src/backends/workers_ai_decision.rs`: `WorkersAiClefConfig`, `WorkersAiClefProvider`, `WorkersAiClefModel`, `ClefBindingInput`, `DecisionAiBinding`, `BindingClefProvider`, `BindingClefModel`, Clef envelope + dual-shape answer normalization, `tracing` instrumentation.
  - `src/backends/qwen_jev_provider.rs`: `QwenJevConfig`, `QwenJevProvider`, `QwenJevModel`, configurable endpoint/path/header support, `tracing` instrumentation.
  - `src/backends/mod.rs`: Export `workers_ai_decision` and `qwen_jev_provider`.
  - `src/types/decision_testing.rs` (gated on `#[cfg(any(feature = "testing-mock", feature = "testing"))]`): `MockDecisionProvider` and `MockDecisionModel`.
- Test code (`backends/foundation_ai/tests/`):
  - `tests/clef_qwen_decision_acceptance.rs`: `ewe_specs` executable specification covering all 9 Story 02 scenarios.
  - `tests/units/clef_qwen_decision_tests.rs`: Unit tests for Clef normalization, binding input typing, Qwen config validation, and `MockDecisionProvider`.

## Executable specification

```text
acceptance-source: backends/foundation_ai/tests/clef_qwen_decision_acceptance.rs
acceptance-package: foundation_ai
acceptance-target: clef_qwen_decision_acceptance
```

| Scenario | Rust test |
| --- | --- |
| Evaluate noul, choice, and score questions on Cloudflare Clef over HTTP | `native::evaluate_noul_choice_and_score_questions_on_cloudflare_clef_over_http` |
| Evaluate a visual box question on Cloudflare Clef over HTTP | `native::evaluate_visual_box_question_on_cloudflare_clef_over_http` |
| Reject Cloudflare Clef HTTP evaluation when account identifier or credentials are missing | `native::reject_cloudflare_clef_http_evaluation_when_account_identifier_or_credentials_missing` |
| Fail atomically when Cloudflare Clef HTTP returns an error envelope or oversized body | `native::fail_atomically_when_cloudflare_clef_http_returns_error_envelope_or_oversized_body` |
| Evaluate noul, choice, and score questions through the typed Cloudflare AI binding | `native::evaluate_noul_choice_and_score_questions_through_typed_cloudflare_ai_binding` |
| Fail atomically when the Cloudflare AI binding returns an error or malformed response | `native::fail_atomically_when_cloudflare_ai_binding_returns_error_or_malformed_response` |
| Evaluate decisions on a configurable Qwen Jev-compatible HTTP server | `native::evaluate_decisions_on_configurable_qwen_jev_compatible_http_server` |
| Route requests across TypeSafe Jev, Cloudflare Clef, and Qwen HTTP providers in one decision router | `native::route_requests_across_typesafe_jev_cloudflare_clef_and_qwen_http_providers_in_one_decision_router` |
| Deterministic mock decision provider evaluates scripted responses offline | `native::deterministic_mock_decision_provider_evaluates_scripted_responses_offline` |

## Owner approval

- Status: Approved under owner directive ("yes and keep working till its all done, dont wait for me") on 2027-01-01.
