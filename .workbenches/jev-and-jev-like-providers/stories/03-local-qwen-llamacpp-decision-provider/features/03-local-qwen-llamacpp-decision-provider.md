# Feature: Local Qwen llamacpp decision provider

## Context

Native hosts can execute open-weight Qwen-backed decision models locally through `llamacpp` without remote network access.
A local Qwen decision provider exposes local decision models through the shared `DecisionProvider` and `DecisionModel` contracts.
Each evaluation formats the application `state` and typed `questions` (`noul`, `choice`, `score`) into a deterministic System One prompt, executes inference through the local engine, normalizes raw scores or probabilities, and enforces Story 01 integrity laws.
Text-only local models reject image assets and `box` questions locally before invoking the engine.
Models configured with vision support permit image assets and `box` questions and verify fractional bounding boxes.

## Scenarios

```gherkin
Feature: Evaluate decisions locally with Qwen models on llamacpp

  Rule: Local Qwen llamacpp decision provider resolves models and evaluates typed questions offline

    Scenario: Caller selects and routes a local Qwen decision model through the decision router
      Given a decision router registered with a local Qwen llamacpp decision provider
      When I resolve the configured local Qwen decision model through the router
      Then the router returns the matching local decision model without altering chat routing

    Scenario: Evaluate noul, choice, and score questions on a local Qwen llamacpp decision model
      Given a ready local Qwen llamacpp decision model
      When I evaluate noul, choice, and score questions against an application state
      Then the provider executes deterministic local inference and returns verified typed answers and token usage

    Scenario: Evaluate a visual box question when local Qwen vision support is enabled
      Given a ready local Qwen llamacpp decision model with vision support enabled
      When I evaluate a box question with a named image asset
      Then the response returns a valid fractional bounding box and confidence score

  Rule: Local Qwen llamacpp decision provider rejects unsupported visual requests and invalid inputs locally

    Scenario: Reject image assets or box questions on a text-only local Qwen model
      Given a ready text-only local Qwen llamacpp decision model with vision support disabled
      When I evaluate a box question or attach an image asset
      Then the call fails locally with a validation error
      And the local inference engine is not invoked

    Scenario: Reject an invalid decision request or missing model path before running local inference
      Given a local Qwen llamacpp decision provider with an invalid request or missing model path
      When I evaluate the decision request
      Then the call fails locally with a validation or configuration error
      And the local inference engine is not invoked

  Rule: Local engine errors and malformed model outputs fail atomically with zero partial answers

    Scenario: Fail atomically when the local llamacpp engine errors or returns malformed output
      Given a ready local Qwen llamacpp decision model whose engine fails or returns malformed output
      When I evaluate a valid decision request
      Then the call fails with a typed backend or response integrity error and zero partial answers
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Configure local Qwen decision provider | Entity verb | Caller supplies model descriptors, vision capability flag, limits, and local executor. | Validates settings and creates a `LlamaCppDecisionProvider`. |
| Format local decision prompt | Entity verb | Caller submits a validated `DecisionRequest`. | Produces a deterministic System One prompt encoding `state` and typed `questions`. |
| Evaluate local decision request | Behaviour verb | Caller invokes `decide` on `LlamaCppDecisionModel`. | Validates request and vision capability, runs local inference, parses and verifies answers, and returns `DecisionResponse` or a typed error. |

## Scope

### Inside

- `LlamaCppDecisionConfig`, `LlamaCppDecisionProvider`, `LlamaCppDecisionModel`, `LlamaDecisionExecutor`, deterministic prompt builder, response parser/normalizer, and `#[cfg(feature = "llamacpp")]` `LlamaCppEngineExecutor`.
- Qwen/Clef GGUF presets in `src/harness/providers.rs`.
- Real `llamacpp` feature build and test validation in `backends/foundation_ai`.

### Outside

- `agentic_v2` and `foundation_ai_agentrpc` integration (Story 04) and `ewe_sandbox` deployment (Story 05).

## Laws

| ID | Kind | Law |
| --- | --- | --- |
| L1 | Linkage | Every successful local Qwen response satisfies Story 01 exact key-set equality and primitive matching. |
| L2 | Bound | Every floating-point value in a successful response is finite and within defined probability, score, or bounding-box ranges. |
| L3 | Ordering | Request validation, vision capability checks, and model configuration checks complete before invoking the local `llamacpp` engine. |
| L4 | Atomicity | Any engine failure, non-JSON output, or integrity violation returns a typed error and zero partial answers. |
| L5 | Conservation | Registering `LlamaCppDecisionProvider` in `DecisionRouter` never alters conversational chat routing. |

## Invariants

- I1: No invalid request or unsupported visual request on a text-only model invokes the local `llamacpp` engine.
- I2: Local Qwen decision execution compiles and passes live tests with `--features llamacpp` and preserves `--no-default-features --features testing-mock`.
