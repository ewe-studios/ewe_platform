# Plan for TypeSafe Jev decision provider

Linked feature: [01-jev-decision-provider.md](../../../features/01-jev-decision-provider.md).
Linked data models: [01-jev-decision-provider.md](../../data-models/01-jev-decision-provider.md).

## Scope

- **Story**: Story 01 (`01-jev-decision-provider`) in workbench `jev-and-jev-like-providers`.
- **Affected crate**: `backends/foundation_ai`.
- **Affected hosts**: Native hosts (macOS, Linux, Windows) and WebAssembly (WASM) target support (`DynNetClient` injection, Valtron runtime).
- **Outside this change**: Cloudflare Workers AI Clef providers, Qwen-backed Jev-compatible providers, `agentic_v2`, `foundation_ai_agentrpc`, `ewe_sandbox`, and existing conversational `Model` / `ModelProvider` traits.

## Outcomes

- Confirmed feature revision: Revision 2 (all 4 Critical, 4 High, 4 Medium, and 3 Low adversarial review findings resolved; awaiting final owner confirmation).
- All 8 laws (`L1`-`L8`) and 5 invariants (`I1`-`I5`) map to executable acceptance tests in `backends/foundation_ai/tests/acceptance/jev_decision_provider.rs`.

## Models and database

- Data models: [01-jev-decision-provider.md](../../data-models/01-jev-decision-provider.md).
- Database: Not applicable. Decision evaluation is stateless and single-shot; no database or persistent storage is created or read.

## Approved research

- Codebase inspection (`provider-research` and `trait-fit-research`) confirmed:
  - `ModelProvider` and `Model` in `backends/foundation_ai/src/types/base_types.rs` are chat-only (`ModelInteraction`, `ModelParams`, `Vec<Messages>`, `ModelStreamBox`, `ToolFormatter`).
  - `ImageContent` (`base_types.rs:803`) carries `b64: String` and `mime_type: MimeType`.
  - Providers in `backends/foundation_ai/src/backends/` inject `Ctx` and `Option<DynNetClient>`, use `foundation_netio` with bounded body reading, emit `tracing` spans, and run on Valtron (`#[valtron_test]`).
- External specification research confirmed TypeSafe AI Jev wire format (`POST https://api.typesafe.ai/v1/systemone`, `Authorization: Bearer <key>`, `TypeSafe-Danger-Zone-Images: true` header when images or `box` questions are present, `state` + `assets` + `questions` request, `model` + `answers` + `usage` response).
- Owner confirmed on 2027-01-01:
  - Dedicated `DecisionProvider` and `DecisionModel` sibling traits with an object-safe router adapter.
  - Reuse `AuthProvider`, `ModelId`, `ModelSpec`, `ModelProviderDescriptor`, `UsageReport`, `ModelUsageCosting`, `ImageContent`, `Ctx`, and `DynNetClient`.
  - Valtron asynchronous runtime and no UI design required.

## Agreed technical direction and governing rules

| Outcome | Decision and governing rule | Responsibility and dependency | Prohibited choice and reason | Evidence |
| --- | --- | --- | --- | --- |
| Clean non-chat surface (`L8`, `I5`) | Define dedicated `DecisionProvider`, `DecisionModel`, `RoutableDecisionProvider`, and `DecisionRouter` | `src/types/decision_types.rs` and `src/types/decision_router.rs` | Never shoehorn Jev into `Model` or `ModelInteraction`; it breaks type safety and pollutes `ProviderRouter` | `trait-fit-research` report; owner approval 2027-01-01 |
| Local validation before network (`L3`, `L4`, `I1`) | Validate endpoint, credentials, state, questions, assets, and limits before calling `DynNetClient` | `DecisionRequest::validate` and `JevDecisionModel::decide` | Never send invalid requests or missing credentials over the network | Adversarial review C1, H3 |
| Bounded streaming and timeouts (`L7`, `I4`) | Stream both success and error response bodies with `collect_bytes_bounded` using `DecisionProviderLimits` | `src/backends/jev_provider.rs` using `foundation_netio` | Never buffer unbounded response bodies or hard-code byte caps as `const` | `AGENTS.md` Rules 4 & 8; Adversarial review C4 |
| Strict response integrity (`L1`, `L2`, `L6`, `I2`, `I3`) | Verify exact key-set bijection, primitive match, finite bounds, probability sum tolerance, and non-degenerate box bounds | `DecisionResponse::validate_against` | Never return partial answers or unchecked remote floats | Adversarial review C2, C3, L2 |
| Effect injection and telemetry | Inject `Ctx` and `DynNetClient`; instrument public operations with `#[tracing::instrument]` and `tracing` macros | `JevDecisionProvider` and `JevDecisionModel` | Never use global clocks, global HTTP clients, or `println!`/`eprintln!` | `AGENTS.md` Rule 11; `letsbegin` telemetry check |

## Design

```mermaid
flowchart LR
    Caller[Caller] --> Router[DecisionRouter or JevDecisionProvider]
    Router --> Model[JevDecisionModel]
    Model --> Validate{Local validation passes?}
    Validate -->|No| ErrVal[Return DecisionError::Validation or MissingCredentials]
    Validate -->|Yes| Headers[Add Bearer auth and optional TypeSafe-Danger-Zone-Images header]
    Headers --> Net[DynNetClient POST /v1/systemone]
    Net --> Status{HTTP 2xx?}
    Status -->|401/403| ErrAuth[Read bounded body and return DecisionError::Authentication]
    Status -->|Other non-2xx| ErrHttp[Read bounded body and return DecisionError::RemoteHttp]
    Status -->|2xx| Parse[Read bounded success body and parse JSON]
    Parse --> Integrity{Exact key-set and finite bounds valid?}
    Integrity -->|No| ErrInt[Return DecisionError::ResponseIntegrity]
    Integrity -->|Yes| OkResp[Return DecisionResponse]
```

### Interface pages

Not applicable. The owner confirmed no UI design is required (`design/` omitted).

## Trait shapes and public signatures

```rust
pub trait DecisionProvider: Send + Sync {
    type Config: AuthProvider;
    type Model: DecisionModel;

    fn create(self, config: Option<Self::Config>) -> DecisionResult<Self>
    where
        Self: Sized;

    fn describe(&self) -> DecisionResult<ModelProviderDescriptor>;
    fn get_model(&self, model_id: ModelId) -> DecisionResult<Self::Model>;
    fn get_model_by_spec(&self, model_spec: ModelSpec) -> DecisionResult<Self::Model>;
    fn get_one(&self, model_id: ModelId) -> DecisionResult<ModelSpec>;
    fn get_all(&self) -> DecisionResult<Vec<ModelSpec>>;
}

#[async_trait::async_trait]
pub trait DecisionModel: Send + Sync {
    fn spec(&self) -> ModelSpec;
    fn descriptor(&self) -> Option<ModelProviderDescriptor>;
    fn costing(&self) -> DecisionResult<UsageReport>;
    async fn decide(&self, request: DecisionRequest) -> DecisionResult<DecisionResponse>;
}

pub type BoxDecisionModel = Box<dyn DecisionModel + Send + Sync>;

pub trait RoutableDecisionProvider: Send + Sync {
    fn provider_id(&self) -> ModelProviders;
    fn serves(&self, model_id: &ModelId) -> bool;
    fn get_model(&self, model_id: ModelId) -> DecisionResult<BoxDecisionModel>;
    fn get_all(&self) -> DecisionResult<Vec<ModelSpec>>;
}

pub struct DecisionRouter { /* registered Box<dyn RoutableDecisionProvider>, explicit rules */ }

impl DecisionRouter {
    pub fn new() -> Self;
    pub fn register<P>(&mut self, provider: P)
    where
        P: DecisionProvider + Send + Sync + 'static,
        P::Model: Send + Sync + 'static;
    pub fn get_model(&self, model_id: ModelId) -> DecisionResult<BoxDecisionModel>;
}

pub struct JevConfig {
    pub base_url: String,
    pub api_key: Option<String>,
    pub limits: DecisionProviderLimits,
    pub danger_zone_long_context: bool,
}

pub struct JevDecisionProvider { /* ctx: Ctx, config: JevConfig, client: Option<DynNetClient> */ }
```

## Code layout

- Production code (`backends/foundation_ai/src/`):
  - `src/types/decision_types.rs`: `DecisionProvider`, `DecisionModel`, `BoxDecisionModel`, `DecisionProviderLimits`, `DecisionState`, `DecisionAsset`, `DecisionImageFormat`, `DecisionImageData`, `DecisionQuestion`, `DecisionAnswer`, `DecisionBox`, `DecisionRequest`, `DecisionResponse`, `DecisionError`, `DecisionResult`, local validation, and response integrity verification.
  - `src/types/decision_router.rs`: `RoutableDecisionProvider`, `RoutableDecisionProviderBox<P>`, `DecisionRoutingRule`, and `DecisionRouter`.
  - `src/types/mod.rs`: Re-export decision types and router.
  - `src/backends/jev_provider.rs`: `JevConfig`, `JevDecisionProvider`, `JevDecisionModel`, wire request/response serialization, automatic `TypeSafe-Danger-Zone-Images: true` header handling, bounded `foundation_netio` streaming, `tracing` instrumentation.
  - `src/backends/mod.rs`: Export `jev_provider`.
- Test code (`backends/foundation_ai/tests/`):
  - `tests/infra/fixtures/jev_decision.rs`: Deterministic `Ctx` + `TestHttpServer` fixture and fake remote Jev server helpers.
  - `tests/acceptance/jev_decision_provider/dsl.rs`: Domain-specific language (DSL) owning aliases, defaults, and assertions.
  - `tests/acceptance/jev_decision_provider/protocol.rs`: Protocol driver calling `JevDecisionProvider`, `DecisionRouter`, and `DecisionModel`.
  - `tests/acceptance/jev_decision_provider/spec.rs`: Executable Gherkin scenarios mapped 1-to-1 to `features/01-jev-decision-provider.md`.
  - `tests/jev_decision_acceptance.rs`: Cargo test target entry point.
  - `tests/units/decision_types_tests.rs`: Unit and property tests covering all laws, bounds, NaN/Inf, key-set bijections, and 100% coverage of decision validation and parsing.
  - `tests/integration/jev_provider_integration.rs`: Integration tests over local `TestHttpServer` (and gated live test under `external-service-tests`).

## Implementation steps

1. Create acceptance infrastructure (`tests/infra/fixtures/jev_decision.rs`), protocol driver, DSL, and executable specification (`tests/jev_decision_acceptance.rs`) covering all scenarios in `features/01-jev-decision-provider.md`.
2. Confirm scenario parity and lock the feature, data model plan, technical plan, and acceptance suite together.
3. Implement `src/types/decision_types.rs` and `src/types/decision_router.rs`, plus `src/backends/jev_provider.rs` with `tracing` instrumentation and bounded `foundation_netio` streaming.
4. Make all acceptance tests pass under `#[valtron_test]`.
5. Write unit tests (including property tests) in `tests/units/` and integration tests in `tests/integration/`.
6. Run full crate tests, clippy, rustfmt, telemetry verification, and fresh adversarial verification.

## Executable specification

```text
acceptance-source: backends/foundation_ai/tests/jev_decision_acceptance.rs
acceptance-package: foundation_ai
acceptance-target: jev_decision_acceptance
```

| Scenario | Rust test |
| --- | --- |
| Caller discovers and selects a Jev decision model from a configured provider | `native::caller_discovers_and_selects_a_jev_decision_model_from_a_configured_provider` |
| Caller routes a decision model identifier through the decision router | `native::caller_routes_a_decision_model_identifier_through_the_decision_router` |
| Decision router keeps chat model routing unchanged | `native::decision_router_keeps_chat_model_routing_unchanged` |
| Provider and router reject lookup of an unknown model identifier | `native::provider_and_router_reject_lookup_of_an_unknown_model_identifier` |
| Provider rejects decision evaluation when credentials are missing | `native::provider_rejects_decision_evaluation_when_credentials_are_missing` |
| Evaluate noul, choice, and score questions in one pass | `native::evaluate_noul_choice_and_score_questions_in_one_pass` |
| Evaluate structured data state | `native::evaluate_structured_data_state` |
| Locate an object in an attached image asset with a box question | `native::locate_an_object_in_an_attached_image_asset_with_a_box_question` |
| Evaluate a non-box question against an attached image asset | `native::evaluate_a_non_box_question_against_an_attached_image_asset` |
| Reject a decision request with no questions or blank keys and instructions | `native::reject_a_decision_request_with_no_questions_or_blank_keys_and_instructions` |
| Reject a choice question with zero options or more than 255 options | `native::reject_a_choice_question_with_zero_options_or_more_than_255_options` |
| Reject a score question with fewer than 2 levels or more than 10 levels | `native::reject_a_score_question_with_fewer_than_2_levels_or_more_than_10_levels` |
| Reject an image asset with an unsupported format or empty payload | `native::reject_an_image_asset_with_an_unsupported_format_or_empty_payload` |
| Reject a box question when no image asset is attached | `native::reject_a_box_question_when_no_image_asset_is_attached` |
| Reject a provider configuration with an invalid endpoint address | `native::reject_a_provider_configuration_with_an_invalid_endpoint_address` |
| Remote service returns an error response with an oversized body | `native::remote_service_returns_an_error_response_with_an_oversized_body` |
| Remote service rejects authentication credentials | `native::remote_service_rejects_authentication_credentials` |
| Remote service times out or returns an oversized success body | `native::remote_service_times_out_or_returns_an_oversized_success_body` |
| Remote service returns malformed output, extra or missing answers, or out-of-range values | `native::remote_service_returns_malformed_output_extra_or_missing_answers_or_out_of_range_values` |

## Tests and evidence

| Scenario or risk | Host and command | Expected result | Evidence |
| --- | --- | --- | --- |
| Story 01 acceptance suite | macOS (local) & Linux/Windows (Dark Tower): `cargo test -p foundation_ai --test jev_decision_acceptance` | All 19 scenarios pass | Recorded in `progress.md` |
| Unit and integration tests | macOS (local) & Linux/Windows (Dark Tower): `cargo test -p foundation_ai` | All tests pass, zero warnings | Recorded in `progress.md` |
| Clippy and formatting | `cargo clippy -p foundation_ai --all-targets` and `cargo fmt --check` | Exit 0 | Recorded in `progress.md` |

## Risks and rollback

- **Risk**: Upstream TypeSafe Jev API schema changes for experimental `box` or `assets` fields. **Mitigation**: Keep wire DTOs private inside `jev_provider.rs`, separate from public `DecisionRequest`/`DecisionResponse` types, and cover both wire format and integrity rules in tests.
- **Risk**: Unbounded body reads or blocking I/O on WASM. **Mitigation**: Use `foundation_netio` async streaming with `collect_bytes_bounded` and `DynNetClient` injection only.
- **Rollback**: Remove `jev_provider.rs`, `decision_types.rs`, `decision_router.rs`, and their test targets; zero existing chat code paths are modified.

## Owner approval

- Revision: Revision 1.
- Status: Approved by the owner on 2027-01-01 ("Approved").
