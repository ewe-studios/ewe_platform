# Data models for Cloudflare Clef and Qwen Jev-compatible HTTP providers

Linked feature: [02-cloudflare-clef-and-qwen-http-providers.md](../../features/02-cloudflare-clef-and-qwen-http-providers.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| `WorkersAiClefConfig` | Cloudflare account identifier, API token, base URL, and `DecisionProviderLimits` | Caller / `WorkersAiClefProvider` | `L3`, `L4` |
| `ClefBindingInput` | Typed serializable input struct for Cloudflare Workers `AI` binding (avoids untyped JSON maps) | `BindingClefModel` | `L6` |
| `DecisionAiBinding` | Async trait abstracting Cloudflare Workers `env.AI.run` for decision models | Worker host / test double | `L4`, `L6` |
| `QwenJevConfig` | Configurable base URL, endpoint path, auth header/token, model catalog, and `DecisionProviderLimits` | Caller / `QwenJevProvider` | `L3`, `L4` |
| `MockDecisionProvider` | Deterministic scripted `DecisionProvider` recording requests under `testing-mock` | Test harness / DST | `L1`, `I3` |
| Shared Story 01 models | `DecisionRequest`, `DecisionResponse`, `DecisionQuestion`, `DecisionAnswer`, `DecisionBox`, `DecisionProviderLimits`, `DecisionError` | `foundation_ai::types::decision_types` | `L1`, `L2`, `L5` |

## Compatibility requirements

- Existing `WorkersAiProvider`, `BindingAiProvider`, and `AiBinding` in `backends/foundation_ai/src/backends/workers_ai.rs` remain untouched and backward compatible.
- `WorkersAiClefProvider` and `BindingClefProvider` accept both Cloudflare Clef probability-map answer shapes (`{ "noul": { "true": 0.94, "false": 0.06 } }`, `{ "choice": { "billing": 0.98, ... } }`, `{ "score": { "0": 0.1, ... } }`) and native Jev answer shapes (`{ "type": "noul", "noul": 0.94 }`, etc.), normalizing both into verified `DecisionResponse` values.

## Owner approval

- Status: Approved under owner directive ("yes and keep working till its all done, dont wait for me") on 2027-01-01.
