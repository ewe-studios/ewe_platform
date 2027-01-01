# Feature: Cloudflare Clef and Qwen Jev-compatible HTTP providers

## Context

Cloudflare Workers Artificial Intelligence (AI) hosts Qwen-backed Clef decision models (`@cf/cloudflare/clef`, `@cf/cloudflare/clef-flash`, `@cf/cloudflare/clef-2`) that accept Jev-compatible `state`, optional `assets`, and `questions` (`noul`, `choice`, `score`, `box`) and return structured answers inside a Cloudflare result envelope.
A Cloudflare Worker can also invoke Clef locally through a typed runtime binding that avoids untyped map serialization.
Self-hosted Qwen-backed Jev-compatible services expose the Jev decision contract at a caller-configured endpoint address and path.
All three providers obey the shared decision validation, bounded response reading, finite probability bounds, and atomic error laws from Story 01.
A scripted mock decision provider supports deterministic offline simulation without multi-threaded runtime dependencies.

## Scenarios

```gherkin
Feature: Evaluate state with Cloudflare Clef and Qwen Jev-compatible HTTP providers

  Rule: Cloudflare Workers AI Clef HTTP provider evaluates typed questions and unwraps the Cloudflare envelope

    Scenario: Evaluate noul, choice, and score questions on Cloudflare Clef over HTTP
      Given a configured Cloudflare Clef HTTP decision provider with valid account identifier and credentials
      When I evaluate noul, choice, and score questions on the Cloudflare Clef model
      Then the provider sends the request to the Cloudflare account model endpoint with bearer authentication
      And the response contains verified typed answers for all three requested question identifiers

    Scenario: Evaluate a visual box question on Cloudflare Clef over HTTP
      Given a configured Cloudflare Clef HTTP decision provider with valid account identifier and credentials
      When I evaluate a box question with a named image asset on the Cloudflare Clef model
      Then the response returns a valid fractional bounding box and confidence score

    Scenario: Reject Cloudflare Clef HTTP evaluation when account identifier or credentials are missing
      Given a Cloudflare Clef HTTP decision provider with a missing account identifier or missing credentials
      When I submit a valid decision request
      Then the call fails with a validation or missing credentials error
      And no remote request is sent

    Scenario: Fail atomically when Cloudflare Clef HTTP returns an error envelope or oversized body
      Given a configured Cloudflare Clef HTTP decision provider
      And the remote Cloudflare service returns a failure envelope or an oversized error body
      When I evaluate a valid decision request
      Then the call fails with a bounded provider error and zero partial answers

  Rule: Cloudflare Workers AI Clef binding provider uses typed binding input and verifies responses

    Scenario: Evaluate noul, choice, and score questions through the typed Cloudflare AI binding
      Given a Cloudflare Clef binding decision provider backed by a typed AI binding
      When I evaluate noul, choice, and score questions through the binding model
      Then the binding receives typed structured input with no untyped map coercion
      And the response contains verified typed answers for all three requested question identifiers

    Scenario: Fail atomically when the Cloudflare AI binding returns an error or malformed response
      Given a Cloudflare Clef binding decision provider whose binding fails or returns invalid output
      When I evaluate a valid decision request
      Then the call fails with a typed provider or response integrity error and zero partial answers

  Rule: Qwen Jev-compatible HTTP provider evaluates decisions at a configurable endpoint and routes alongside other providers

    Scenario: Evaluate decisions on a configurable Qwen Jev-compatible HTTP server
      Given a configured Qwen Jev-compatible HTTP decision provider with custom base address, endpoint path, and credentials
      When I evaluate a multi-question decision request on the Qwen decision model
      Then the provider sends the request to the configured custom endpoint path
      And the response contains verified typed answers and usage

    Scenario: Route requests across TypeSafe Jev, Cloudflare Clef, and Qwen HTTP providers in one decision router
      Given a decision router registered with TypeSafe Jev, Cloudflare Clef HTTP, and Qwen HTTP decision providers
      When I resolve each provider's model identifier through the decision router
      Then the router returns the matching decision model for each provider without altering chat routing

    Scenario: Deterministic mock decision provider evaluates scripted responses offline
      Given a scripted mock decision provider with a programmed decision response
      When I evaluate a valid decision request on the mock decision model
      Then the mock model records the request and returns the verified scripted response
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Configure Cloudflare Clef HTTP provider | Entity verb | Caller supplies Cloudflare account identifier, token, endpoint settings, and limits. | Validates configuration and creates a Cloudflare Clef HTTP decision provider. |
| Configure Cloudflare Clef binding provider | Entity verb | Caller supplies a typed AI binding and limits. | Creates a binding-backed Cloudflare Clef decision provider. |
| Configure Qwen Jev HTTP provider | Entity verb | Caller supplies custom base address, endpoint path, credentials, and limits. | Validates endpoint settings and creates a Qwen Jev-compatible HTTP decision provider. |
| Evaluate decision request | Behaviour verb | Caller evaluates a validated request on a Clef HTTP, Clef binding, Qwen HTTP, or mock decision model. | Executes the single-shot decision call, enforces limits and response integrity, and returns verified typed answers or a typed error. |

## Scope

### Inside

- Cloudflare Workers AI Clef HTTP provider (`WorkersAiClefProvider`, `WorkersAiClefConfig`, `WorkersAiClefModel`).
- Cloudflare Workers AI typed binding provider (`DecisionAiBinding`, `ClefBindingInput`, `BindingClefProvider`, `BindingClefModel`).
- Configurable Qwen-backed Jev-compatible HTTP provider (`QwenJevConfig`, `QwenJevProvider`, `QwenJevModel`).
- Deterministic mock decision provider (`MockDecisionProvider`, `MockDecisionModel`) compiled under `testing-mock` without `multi`.

### Outside

- Local `llamacpp` Qwen execution (Story 03), `agentic_v2` and `foundation_ai_agentrpc` (Story 04), and `ewe_sandbox` deployment (Story 05).

## Laws

| ID | Kind | Law |
| --- | --- | --- |
| L1 | Linkage | Every successful response from Clef HTTP, Clef binding, Qwen HTTP, or MockDecisionProvider obeys Story 01 exact key-set equality and primitive matching. |
| L2 | Bound | Every floating-point value in a successful response is finite and within defined probability, score, or bounding-box ranges. |
| L3 | Ordering | Missing Cloudflare account identifier, missing credentials, invalid custom endpoint URL, or invalid request fields fail locally before any remote or binding call. |
| L4 | Atomicity | Any Cloudflare `success: false` envelope, HTTP error, binding error, oversized body, or response integrity mismatch returns a typed error and zero partial answers. |
| L5 | Conservation | Multi-provider registration in `DecisionRouter` resolves each provider's models accurately and never alters conversational chat routing. |
| L6 | Isolation | `BindingClefProvider` passes a typed structured input payload to `DecisionAiBinding` and never relies on untyped JSON map serialization. |

## Invariants

- I1: No invalid request or missing credential triggers a remote HTTP or binding call.
- I2: Both Clef probability-map responses and Jev native responses normalize to the exact same verified `DecisionResponse` invariants.
- I3: `MockDecisionProvider` compiles and executes under `--no-default-features --features testing-mock` without `multi`.
