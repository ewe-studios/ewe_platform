---
status: completed
completed: 2027-01-01
---

# Evaluate decisions locally with Qwen models on llamacpp

## Product goals

- `../../GOAL.md#north-star`
- `../../GOAL.md#what-we-want`

## Context

Open-weight Qwen-backed decision models (such as Clef, Clef-flash, and Qwen GGUF checkpoints) can run locally on native hosts through `llamacpp`.
`backends/foundation_ai` already integrates `llamacpp` (`src/backends/llamacpp.rs`) for local GGUF text inference.
Story 03 adds a dedicated `LlamaCppDecisionProvider` and `LlamaCppDecisionModel` implementing the shared `DecisionProvider` and `DecisionModel` traits for local Qwen decision models without polluting chat `Model` traits.
A pluggable `LlamaDecisionExecutor` port separates deterministic prompt/calibration/validation logic from the `#[cfg(feature = "llamacpp")]` native `LlamaBackends` engine, and real `llamacpp` builds validate full compilation and execution against `tools/llama.cpp`.

## Rust runtime

Valtron (confirmed by the owner on 2027-01-01).

## Owner's outcome

As a `foundation_ai` caller on a native host, I want to run local Qwen-backed decision models through `llamacpp` using the shared `DecisionProvider`, `DecisionModel`, and `DecisionRouter` contracts.
I can then evaluate `noul`, `choice`, and `score` questions offline with validated local GGUF models and real `llamacpp` support.

## Start

The caller configures `LlamaCppDecisionProvider` with a local Qwen GGUF model specification (or injected executor for offline tests) and selects a decision model directly or through `DecisionRouter`.

## Behaviours

- B1: A caller selects a local Qwen decision model from `LlamaCppDecisionProvider` or routes to it through `DecisionRouter` without affecting chat routing.
- B2: A caller evaluates `noul`, `choice`, and `score` questions on a local Qwen decision model and receives verified typed `DecisionResponse` answers with finite probabilities and token usage.
- B3: The local Qwen decision provider normalizes raw model JSON or log-probability outputs into verified `DecisionResponse` values enforcing all Story 01 bounds and key-set bijections.
- B4: When a caller submits an invalid request, requests a `box` or image evaluation on a text-only GGUF model without a vision projector, or specifies a missing model file, the provider rejects locally with a typed error.
- B5: When the underlying `llamacpp` engine fails or returns malformed output, the provider fails atomically with zero partial answers.
- B6: Real `llamacpp` feature compilation and tests pass live against `tools/llama.cpp` while `--no-default-features --features testing-mock` continues to compile cleanly.

## Examples

### Example: Evaluate a ticket locally with a Qwen GGUF decision model

The caller configures `LlamaCppDecisionProvider` with a Qwen decision model descriptor and submits `noul`, `choice`, and `score` questions.
The provider builds the deterministic System One decision prompt, invokes the `llamacpp` executor, parses and calibrates the output, verifies response integrity, and returns `DecisionResponse`.

### Example: Reject visual `box` questions on a text-only local Qwen GGUF model

The caller submits a `box` question with an image asset to a text-only `LlamaCppDecisionModel` configured with `vision_enabled: false`.
The provider rejects the request locally with `DecisionError::Validation` before invoking the `llamacpp` engine.

### Example: Handle malformed engine output atomically

When the local `llamacpp` engine returns truncated or non-JSON text, or probabilities outside `[0.0, 1.0]`, the provider returns `DecisionError::ResponseIntegrity` and zero partial answers.

## Entities and aggregates

- **LlamaCpp Decision Config**: Model catalog, GGUF paths, sampling/context settings, vision capability flag, and `DecisionProviderLimits`.
- **LlamaDecisionExecutor**: Async port trait bridging `LlamaCppDecisionModel` to the real `#[cfg(feature = "llamacpp")]` `LlamaBackends` engine or a deterministic test executor.
- **LlamaCpp Decision Provider / Model**: Implements `DecisionProvider` and `DecisionModel` with `tracing` instrumentation.

## End

Local Qwen decision models run through `DecisionProvider`, `DecisionModel`, and `DecisionRouter` with full `llamacpp` feature compilation and passing acceptance and unit tests.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | llamacpp-qwen-decision-acceptance | after-feature | Executable acceptance scenarios pass for local Qwen decision evaluation, routing, text-only vision rejection, and malformed output handling. |
| 02 | story-verification | after-story | Scenario parity, `fmt`, `clippy -D warnings`, `--features llamacpp` live tests, and `testing-mock` check pass. |

## Authority and boundaries

- **Owned by Story 03**: `LlamaCppDecisionProvider`, `LlamaCppDecisionModel`, `LlamaDecisionExecutor`, real `#[cfg(feature = "llamacpp")]` `LlamaCppEngineExecutor`, Qwen/Clef GGUF presets, and acceptance/unit suites.
- **Outside Story 03**: `agentic_v2` and `foundation_ai_agentrpc` (Story 04) and `ewe_sandbox` deployment (Story 05).
