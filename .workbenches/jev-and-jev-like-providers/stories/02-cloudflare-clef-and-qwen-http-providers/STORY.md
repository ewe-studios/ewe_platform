---
status: completed
completed: 2027-01-01
---

# Evaluate state with Cloudflare Clef and Qwen Jev-compatible HTTP providers

## Product goals

- `../../GOAL.md#north-star`
- `../../GOAL.md#what-we-want`

## Context

Cloudflare Workers Artificial Intelligence (AI) hosts Qwen-backed System One decision models (`@cf/cloudflare/clef`, `@cf/cloudflare/clef-flash`, `@cf/cloudflare/clef-2`) that use a Jev-compatible `state` and `questions` schema.
Callers reach Cloudflare Clef models either over Hypertext Transfer Protocol (HTTP) (`POST /client/v4/accounts/{account_id}/ai/run/{model}`) or inside a Cloudflare Worker through a typed `AI` binding (`DecisionAiBinding`).
Self-hosted or third-party Qwen-backed Jev-compatible servers expose the Jev HTTP schema at a configurable endpoint address and path.
All three providers implement the shared `DecisionProvider` and `DecisionModel` contracts from Story 01 and reuse `DecisionRequest`, `DecisionResponse`, `DecisionProviderLimits`, and `DecisionRouter`.
A deterministic mock decision provider under `testing-mock` enables offline simulation testing without the `multi` feature.

## Rust runtime

Valtron (confirmed by the owner on 2027-01-01).

## Owner's outcome

As a `foundation_ai` caller, I want Cloudflare Workers AI Clef providers (over HTTP and typed Workers binding), a configurable Qwen-backed Jev-compatible HTTP provider, and a `testing-mock` decision provider.
I can then route and evaluate decision requests across TypeSafe Jev, Cloudflare Clef, and remote Qwen decision servers through one shared contract.

## Start

The caller configures `WorkersAiClefProvider`, `BindingClefProvider`, or `QwenJevProvider` with valid settings and selects a decision model directly or through `DecisionRouter`.

## Behaviours

- B1: A caller evaluates `noul`, `choice`, `score`, and `box` questions against Cloudflare Workers AI Clef over HTTP, unwrapping the Cloudflare envelope and enforcing response integrity and byte limits.
- B2: A caller inside a Cloudflare Worker evaluates `noul`, `choice`, and `score` questions through `BindingClefProvider` using a typed `ClefBindingInput` struct (never untyped JSON maps).
- B3: A caller evaluates decision requests against a configurable Qwen-backed Jev-compatible HTTP endpoint with custom base address, endpoint path, and authentication header.
- B4: A caller routes across TypeSafe Jev, Cloudflare Clef, and Qwen-backed providers in one `DecisionRouter` without affecting chat routing.
- B5: Invalid configurations, missing credentials, Cloudflare `success: false` envelopes, remote HTTP errors, binding failures, and integrity violations fail atomically with typed errors.
- B6: Deterministic simulation tests use `MockDecisionProvider` under `testing-mock` without requiring the `multi` feature.

## Examples

### Example: Evaluate a support ticket on Cloudflare Workers AI Clef over HTTP

The caller configures `WorkersAiClefProvider` with a Cloudflare account identifier and token, selects `@cf/cloudflare/clef-flash`, and submits `noul`, `choice`, and `score` questions.
The provider posts the Jev-compatible payload to the Workers AI endpoint, unwraps `{ success: true, result }`, normalizes Clef probability maps into verified `DecisionResponse` answers, and returns them.

### Example: Evaluate decisions inside a Cloudflare Worker via typed AI binding

A Cloudflare Worker binds `BindingClefProvider` to its `DecisionAiBinding`, selects `@cf/cloudflare/clef-flash`, and submits typed questions.
The provider passes a typed `ClefBindingInput` struct to the binding, parses and verifies the returned answers, and returns a `DecisionResponse`.

### Example: Evaluate decisions against a self-hosted Qwen Jev-compatible HTTP server

The caller configures `QwenJevProvider` with a custom server URL, custom path, and bearer token, selects a Qwen decision model, and submits a multi-question request.
The provider sends the request to the configured endpoint and returns verified typed answers.

### Example: Reject Cloudflare API error envelopes and invalid configurations safely

When Cloudflare returns `success: false` with error entries, or when account identifier or token is missing, the provider returns a typed error and zero partial answers.

## Entities and aggregates

- **Workers AI Clef Provider**: Configures Cloudflare account identifier, API token, base URL, and `DecisionProviderLimits`, and creates `WorkersAiClefModel` instances.
- **Binding Clef Provider**: Wraps a typed `DecisionAiBinding` implementation for Cloudflare Workers and creates `BindingClefModel` instances.
- **Qwen Jev Provider**: Configures a custom Jev-compatible HTTP endpoint (base URL, path, credentials, limits) for Qwen-backed decision servers.
- **Mock Decision Provider**: Scripted deterministic `DecisionProvider` under `testing-mock` (no `multi` required).

## End

Callers evaluate System One decisions across Cloudflare Workers AI Clef (HTTP and typed binding), Qwen-backed Jev-compatible HTTP endpoints, and deterministic `testing-mock` providers through the shared `DecisionProvider`, `DecisionModel`, and `DecisionRouter` contracts.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | clef-qwen-http-acceptance | after-feature | Executable acceptance scenarios pass for Cloudflare Clef HTTP, typed binding, Qwen HTTP, multi-provider routing, and failure cases. |
| 02 | story-verification | after-story | Scenario parity, `fmt`, `clippy -D warnings`, `testing-mock` check, telemetry check, and live tests pass in a fresh verifier. |

## Authority and boundaries

- **Owned by Story 02**: `WorkersAiClefProvider`, `BindingClefProvider` + `DecisionAiBinding` + `ClefBindingInput`, `QwenJevProvider`, and `MockDecisionProvider` (`testing-mock`).
- **Outside Story 02**: Local `llamacpp` Qwen decision execution (Story 03), `agentic_v2` and `foundation_ai_agentrpc` (Story 04), and `ewe_sandbox` deployment (Story 05).
