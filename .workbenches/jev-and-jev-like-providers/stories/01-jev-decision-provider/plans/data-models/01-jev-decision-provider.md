# Data models for TypeSafe Jev decision provider

Linked feature: [01-jev-decision-provider.md](../../features/01-jev-decision-provider.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| `DecisionProviderLimits` | Configurable timeouts, payload limits, and probability tolerance | Caller / `DecisionProvider` | `L2`, `L3`, `L7` |
| `DecisionState` | Text or structured application state evaluated by the model | Caller | `L3`, `L4` |
| `DecisionAsset` | Named image asset (`png`, `jpg`, `jpeg`) for visual evaluation | Caller | `L3`, `L5` |
| `DecisionQuestion` | Typed evaluation primitive (`noul`, `choice`, `score`, `box`) | Caller | `L1`, `L3`, `L5` |
| `DecisionRequest` | Complete single-pass input bundle (`state`, `assets`, `questions`) | Caller | `L1`, `L3`, `L4`, `L5` |
| `DecisionBox` | Fractional bounding box (`left`, `top`, `right`, `bottom`) | `DecisionModel` | `L2` |
| `DecisionAnswer` | Typed answer matching one requested question primitive | `DecisionModel` | `L1`, `L2`, `L6` |
| `DecisionResponse` | Resolved model identifier, verified answer map, and `UsageReport` | `DecisionModel` | `L1`, `L2`, `L6` |
| `DecisionError` | Typed error enum for validation, auth, transport, limit, and integrity failures | `DecisionModel` / `DecisionProvider` | `L4`, `L6`, `L7` |
| Shared `foundation_ai` types | `AuthProvider`, `ModelId`, `ModelSpec`, `ModelProviderDescriptor`, `UsageReport`, `ModelUsageCosting`, `ImageContent`, `MimeType` | `foundation_ai::types::base_types` | `L8` |

## Model definition for `DecisionProviderLimits`

Identity: Value object owned by `JevConfig` (and reusable by other `DecisionProvider` configs).
Lifetime: Immutable for the life of a provider instance; constructed via builder methods with documented defaults.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `request_timeout_ms` | Total request timeout in milliseconds | `u64` (`>= 1`) | No | `30_000` (30s, matches Caddy/Go `net/http` client defaults) | Reject `0` |
| `max_request_body_bytes` | Maximum serialized request payload bytes | `usize` (`>= 1`) | No | `10 * 1024 * 1024` (10 MiB) | Reject `0` or request exceeding cap |
| `max_asset_bytes` | Maximum decoded or encoded bytes per image asset | `usize` (`>= 1`) | No | `5 * 1024 * 1024` (5 MiB) | Reject `0` or asset exceeding cap |
| `max_asset_count` | Maximum number of attached image assets | `usize` (`>= 1`) | No | `16` | Reject `0` or map exceeding cap |
| `max_response_body_bytes` | Maximum success response body bytes | `usize` (`>= 1`) | No | `4 * 1024 * 1024` (4 MiB) | Reject `0` or success body exceeding cap |
| `max_error_body_bytes` | Maximum error response body bytes | `usize` (`>= 1`) | No | `16 * 1024` (16 KiB) | Reject `0`; cap error read at this limit |
| `probability_sum_tolerance` | Allowed deviation from `1.0` for probability distributions | `f64` (finite, `>= 0.0` and `<= 0.1`) | No | `0.02` | Reject `NaN`, `Inf`, `< 0.0`, or `> 0.1` |

## Model definition for `DecisionState`

Identity: Value object inside `DecisionRequest`.
Lifetime: Immutable per request.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `Text(String)` | Plain text state | Non-blank `String` | Variant | None | Reject empty or whitespace-only string |
| `Structured(serde_json::Value)` | Structured JSON object or array | Non-null JSON object or array with finite numbers | Variant | None | Reject `Null`, empty string, or non-finite numbers |

## Model definition for `DecisionAsset`

Identity: Value stored in `BTreeMap<String, DecisionAsset>` keyed by case-sensitive non-blank `asset_key`.
Lifetime: Immutable per request.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `format` | Image format | `DecisionImageFormat` (`Png`, `Jpg`, `Jpeg`) | Yes | None | Reject unsupported `MimeType` when converting from `ImageContent` |
| `data` | Image bytes | `DecisionImageData` (`Base64(String)` or `Bytes(Vec<u8>)`) | Yes | None | Reject empty payload, invalid Base64, or payload exceeding `max_asset_bytes` |

Valid example: `DecisionAsset::from_image_content(&ImageContent { b64: "...", mime_type: MimeType::ImagePng })`.
Rejected example: `ImageContent` with `MimeType::ImageGif` or empty `b64` fails with `DecisionError::Validation(...)` before transmission.

## Model definition for `DecisionQuestion`

Identity: Value stored in `BTreeMap<String, DecisionQuestion>` keyed by case-sensitive non-blank `question_id`.
Lifetime: Immutable per request.

| Variant | Fields | Validation or failure |
| --- | --- | --- |
| `Noul` | `instructions: String`, `true_criterion: Option<String>`, `false_criterion: Option<String>` | Reject blank `instructions`; reject blank `true_criterion` or `false_criterion` when `Some` |
| `Choice` | `instructions: String`, `criteria: BTreeMap<String, Option<String>>` | Reject blank `instructions`; require `1..=255` entries; reject blank option keys |
| `Score` | `instructions: String`, `criteria: Vec<String>` | Reject blank `instructions`; require `2..=10` entries; reject blank level strings |
| `Box` | `instructions: String` | Reject blank `instructions`; require at least 1 attached image asset in `DecisionRequest.assets` |

## Model definition for `DecisionRequest`

Identity: Value object submitted to `DecisionModel::decide`.
Lifetime: Immutable per evaluation call; never mutated by the provider.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `state` | Application state to evaluate | `DecisionState` | Yes | None | Validated by `DecisionState` rules |
| `assets` | Named image assets | `BTreeMap<String, DecisionAsset>` | No | Empty map | Reject blank keys, count `> max_asset_count`, invalid asset; empty map means zero images |
| `questions` | Named typed questions | `BTreeMap<String, DecisionQuestion>` | Yes | None | Reject empty map, blank keys, invalid question, or `Box` when `assets` is empty |

## Model definition for `DecisionAnswer` and `DecisionBox`

Identity: Value stored in `BTreeMap<String, DecisionAnswer>` keyed by the exact `question_id` set from `DecisionRequest`.
Lifetime: Immutable once returned in `DecisionResponse`.

| Variant | Fields | Integrity validation |
| --- | --- | --- |
| `Noul` | `probability: f64` (`P(true)`) | Finite, `0.0 <= probability <= 1.0` |
| `Choice` | `choice: String`, `confidence: f64`, `probabilities: BTreeMap<String, f64>` | `choice` in requested criteria keys; `confidence` finite in `[0.0, 1.0]`; `probabilities` key set equals requested criteria key set; each probability finite in `[0.0, 1.0]`; sum within `1.0 +/- probability_sum_tolerance` |
| `Score` | `score: f64`, `confidence: f64`, `legend: BTreeMap<String, String>`, `probabilities: BTreeMap<String, f64>` | `score` finite in `[0.0, (N - 1) as f64]`; `confidence` finite in `[0.0, 1.0]`; `legend` and `probabilities` key sets equal `{"0", ..., "(N - 1)"}`; each probability finite in `[0.0, 1.0]`; sum within `1.0 +/- probability_sum_tolerance` |
| `Box` | `bbox: DecisionBox { left, top, right, bottom: f64 }`, `confidence: f64` | All coordinates finite; `0.0 <= left < right <= 1.0`; `0.0 <= top < bottom <= 1.0`; `confidence` finite in `[0.0, 1.0]` |

## Model definition for `DecisionResponse`

Identity: Immutable output of `DecisionModel::decide`.

| Field | Meaning | Type and allowed values | Required | Validation or failure |
| --- | --- | --- | --- | --- |
| `model` | Resolved remote model identifier | Non-blank `String` | Yes | Reject blank `model` |
| `answers` | Verified answers keyed by `question_id` | `BTreeMap<String, DecisionAnswer>` | Yes | Exact key-set equality and primitive-type match with `DecisionRequest.questions` |
| `usage` | Token usage report | `UsageReport` (reused from `base_types.rs`) | Yes | Non-negative token counts |

## Relationships and model diagram

```mermaid
erDiagram
    DecisionProvider ||--o{ DecisionModel : creates
    DecisionProvider ||--|| DecisionProviderLimits : configures
    DecisionRequest ||--|| DecisionState : evaluates
    DecisionRequest ||--o{ DecisionAsset : attaches
    DecisionRequest ||--|{ DecisionQuestion : asks
    DecisionResponse ||--|{ DecisionAnswer : returns
    DecisionAnswer ||--o| DecisionBox : localizes
```

Each `DecisionRequest` owns one `DecisionState`, zero or more `DecisionAsset` entries, and one or more `DecisionQuestion` entries.
Each `DecisionResponse` has a strict 1-to-1 bijection between `DecisionRequest.questions` keys and `DecisionResponse.answers` keys.

## State transitions

```mermaid
stateDiagram-v2
    [*] --> Constructed : Caller builds DecisionRequest
    Constructed --> Validated : Local validation passes
    Constructed --> ValidationFailed : Invalid state, questions, assets, or credentials
    Validated --> Transmitted : Single-shot HTTP request sent
    Transmitted --> VerifiedResponse : 2xx within size limit and integrity checks pass
    Transmitted --> RemoteFailed : Non-2xx, auth error, timeout, size limit, or integrity mismatch
```

All failures leave zero partial answers and mutate no caller-owned request data.

## Compatibility requirements

- Existing `ModelProvider`, `Model`, `ProviderRouter`, and `ModelOutput` types in `backends/foundation_ai/src/types/base_types.rs` stay unchanged.
- `DecisionAsset` provides fallible conversion from existing `ImageContent` (`base_types.rs`).
- Wire serialization for TypeSafe Jev (`POST /v1/systemone`) maps cleanly to `DecisionRequest` and `DecisionResponse`, while keeping domain types independent so Cloudflare Clef and Qwen-backed providers reuse the exact same domain models in later stories.

## Owner approval

- Revision: Revision 1 (incorporates all adversarial feature review findings C1-C4, H1-H4, M1-M4, L1-L3).
- Status: Approved by the owner on 2027-01-01 ("Approved").
