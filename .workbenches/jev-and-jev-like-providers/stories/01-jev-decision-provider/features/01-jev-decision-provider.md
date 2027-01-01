# Feature: TypeSafe Jev decision provider

## Context

A decision provider gives callers access to System One decision models without mixing them with conversational chat models.
A decision model evaluates a single snapshot of application state against one or more named typed questions in a single pass.
Each request carries a non-empty `state` (plain text or structured data), an optional `assets` map of named images, and a non-empty `questions` map.
Question identifiers and asset keys are case-sensitive unique strings and cannot be blank.
Each question uses one of four primitives:

- `noul`: a binary yes-or-no evaluation with independently optional non-blank `true` and `false` criteria. It returns a finite calibrated probability `P(true)` between 0 and 1 (values near 1 mean true; values near 0 mean false).
- `choice`: a discrete selection over a map of 1 to 255 named criteria. It returns a winning `choice` key from the requested criteria, a finite confidence score in 0 to 1, and finite probabilities for every requested option that sum to 1 within the configured probability tolerance.
- `score`: an ordered rubric over 2 to 10 non-blank levels. Rubric keys use 0-based string indices `"0"` through `"N - 1"`. It returns a finite weighted `score` in `0` to `N - 1`, a finite confidence score in 0 to 1, a `legend` map for keys `"0"` through `"N - 1"`, and finite level `probabilities` for those same keys that sum to 1 within the configured probability tolerance.
- `box`: a visual object localization over an attached image asset. It takes no criteria and returns fractional coordinates (`left`, `top`, `right`, `bottom`) with `0 <= left < right <= 1` and `0 <= top < bottom <= 1`, plus a finite confidence score in 0 to 1.

An image asset carries a non-empty image payload in a supported format (`png`, `jpg`, or `jpeg`, normalized case-insensitively).
An empty `assets` map counts as zero attached images.
The remote model resolves asset references across all attached images; unused attached assets are allowed.
When a request contains at least one attached image asset or any `box` question, the Jev provider enables image evaluation mode automatically.
Evaluation executes as a single-shot call without automatic retries and without forwarding credentials across redirects.
A decision router resolves a requested model identifier across registered decision providers without exposing or altering chat model routing.
When two decision providers serve the same model identifier, explicit routing rules take precedence; otherwise registration order resolves ties, and an empty router returns a model-not-found error.
Concurrent resolution and evaluation across tasks remain isolated and safe, and cancelling an in-flight evaluation aborts cleanly with no leaked state.

## Scenarios

```gherkin
Feature: Evaluate state with the TypeSafe Jev decision provider

  Rule: A configured decision provider discovers, resolves, and routes decision models without exposing chat models

    Scenario: Caller discovers and selects a Jev decision model from a configured provider
      Given a configured TypeSafe Jev decision provider with valid credentials
      When I discover available decision models and request the configured Jev decision model
      Then I receive a non-empty list of decision model descriptors
      And I receive a ready decision model for that model identifier
      And its descriptor reports the TypeSafe Jev provider identity

    Scenario: Caller routes a decision model identifier through the decision router
      Given a decision router with a registered TypeSafe Jev decision provider
      When I resolve the configured Jev decision model through the router
      Then the router returns the matching decision model

    Scenario: Decision router keeps chat model routing unchanged
      Given a chat router with a registered chat provider and a decision router with a registered TypeSafe Jev decision provider
      When I resolve the configured Jev decision model through the decision router
      Then the decision router returns the Jev decision model
      And the chat router still resolves only its registered chat model

    Scenario: Provider and router reject lookup of an unknown model identifier
      Given a decision router with a registered TypeSafe Jev decision provider
      When I request an unknown decision model identifier from the provider and the router
      Then both lookups fail with a model-not-found error

    Scenario: Provider rejects decision evaluation when credentials are missing
      Given a TypeSafe Jev decision provider configured with no credentials
      When I submit a valid decision request to a selected model
      Then the call fails with a missing credentials error
      And no remote request is sent

  Rule: A valid multi-question decision request returns exact typed answers for every requested question identifier and usage

    Scenario: Evaluate noul, choice, and score questions in one pass
      Given a ready TypeSafe Jev decision model
      And an application state describing a customer billing complaint
      When I evaluate a noul question, a choice question, and a score question together
      Then the response contains typed answers for exactly those three requested question identifiers
      And the noul answer provides a finite probability of true between 0 and 1
      And the choice answer provides a winning choice from the requested options, a finite confidence score in 0 to 1, and option probabilities summing to 1 within tolerance
      And the score answer provides a finite weighted score within 0 to N minus 1, a finite confidence score in 0 to 1, a 0-based legend, and level probabilities summing to 1 within tolerance
      And the response reports non-negative token usage and the resolved model identifier

    Scenario: Evaluate structured data state
      Given a ready TypeSafe Jev decision model
      And a structured key-value application state
      When I evaluate a choice question against the structured state
      Then the response returns the typed choice answer for that question identifier

  Rule: Requests with image assets or box questions enable image mode automatically and return valid fractional boxes

    Scenario: Locate an object in an attached image asset with a box question
      Given a ready TypeSafe Jev decision model
      And a named non-empty image asset in a supported format referenced by the state and box question
      When I evaluate the box question
      Then the provider enables image evaluation mode automatically on the remote request
      And the response returns a box answer with finite fractional coordinates satisfying left less than right and top less than bottom in 0 to 1 and a finite confidence score

    Scenario: Evaluate a non-box question against an attached image asset
      Given a ready TypeSafe Jev decision model
      And a named non-empty image asset in a supported format referenced by the state
      When I evaluate a noul question against that state
      Then the provider enables image evaluation mode automatically on the remote request
      And the response returns the typed noul answer

  Rule: Invalid decision requests fail locally before any remote request is sent

    Scenario: Reject a decision request with no questions or blank keys and instructions
      Given a ready TypeSafe Jev decision model
      When I evaluate a request with an empty questions map or a blank question key or blank instructions or blank text state
      Then the call fails with a validation error
      And no remote request is sent

    Scenario: Reject a choice question with zero options or more than 255 options
      Given a ready TypeSafe Jev decision model
      When I evaluate a choice question with an out-of-range criteria count
      Then the call fails with a validation error
      And no remote request is sent

    Scenario: Reject a score question with fewer than 2 levels or more than 10 levels
      Given a ready TypeSafe Jev decision model
      When I evaluate a score question with an out-of-range rubric level count
      Then the call fails with a validation error
      And no remote request is sent

    Scenario: Reject an image asset with an unsupported format or empty payload
      Given a ready TypeSafe Jev decision model
      When I evaluate a request containing an image asset with an unsupported format or zero bytes
      Then the call fails with a validation error
      And no remote request is sent

    Scenario: Reject a box question when no image asset is attached
      Given a ready TypeSafe Jev decision model
      When I evaluate a box question with no attached image assets or an empty assets map
      Then the call fails with a validation error
      And no remote request is sent

    Scenario: Reject a provider configuration with an invalid endpoint address
      Given a TypeSafe Jev decision provider configuration with a malformed or empty endpoint address
      When I configure the provider
      Then configuration fails with a validation error

  Rule: Remote errors, timeouts, oversized bodies, and integrity violations fail atomically with bounded reading

    Scenario: Remote service returns an error response with an oversized body
      Given a ready TypeSafe Jev decision model
      And the remote service responds with an error status and a body exceeding the configured error-body limit
      When I evaluate a valid decision request
      Then the call fails with a provider error containing at most the configured error-body limit
      And no partial answers are returned

    Scenario: Remote service rejects authentication credentials
      Given a ready TypeSafe Jev decision model
      And the remote service responds with an unauthorized status
      When I evaluate a valid decision request
      Then the call fails with an authentication error
      And no partial answers are returned

    Scenario: Remote service times out or returns an oversized success body
      Given a ready TypeSafe Jev decision model
      And the remote service exceeds the configured timeout or sends a success body exceeding the configured success-body limit
      When I evaluate a valid decision request
      Then the call fails with a transport or size-limit error
      And no partial answers are returned

    Scenario: Remote service returns malformed output, extra or missing answers, or out-of-range values
      Given a ready TypeSafe Jev decision model
      And the remote service returns malformed output, omits a requested question, includes an extra question, returns a wrong answer type, returns a non-finite or out-of-range probability, returns an invalid choice winner, or returns an inverted box
      When I evaluate a valid decision request
      Then the call fails with a response integrity error
      And no partial answers are returned
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Configure decision provider | Entity verb | Caller supplies endpoint address, credentials, configurable limits, and runtime environment. | Validates the endpoint and limits and creates a decision provider bound to its configuration. |
| Discover decision models | Entity verb | Caller requests the provider's model catalog or one model descriptor. | Returns available decision model descriptors or a model-not-found error. |
| Resolve decision model | Entity verb | Caller requests a model identifier directly or through a decision router. | Returns a ready decision model for that identifier or a typed model-not-found error. |
| Validate decision request | Entity verb | Caller submits a decision request to a decision model. | Checks credentials, non-empty state, non-empty questions, non-blank keys and instructions, primitive bounds, image format and size limits, and `box` image requirements locally before transmission. |
| Evaluate decision request | Behaviour verb | Caller evaluates a validated decision request on a decision model. | Sends one single-shot remote evaluation request with automatic image mode when needed, enforces timeout and response byte caps, verifies exact answer integrity and bounds, and returns typed answers and usage or a typed failure. |

## Scope

### Inside

- Shared decision provider contract, decision model contract, and object-safe decision router adapter.
- Domain models for decision requests, state inputs, named image assets, typed questions (`noul`, `choice`, `score`, `box`), typed answers, bounding boxes, model descriptors, token usage, and configurable limits.
- Local request validation rules and response integrity checks.
- TypeSafe AI Jev provider configuration, authentication, request formatting, automatic image-mode signaling, bounded success and error reading, and response parsing.

### Outside

- Conversational chat providers, chat model contracts, streaming token generation, and tool formatters (owned by existing `foundation_ai` chat abstractions and unchanged by this feature).
- Cloudflare Workers AI Clef providers, Qwen-backed Jev-compatible providers, `agentic_v2`, `foundation_ai_agentrpc`, and `ewe_sandbox` deployment (owned by later stories in this workbench).
- Underlying network transport, wall clock, and identifier generation (injected through existing platform runtime environment and network client abstractions).

### Data models (domain terms)

| Model | Owner | Fields and constraints |
| --- | --- | --- |
| Decision Provider Limits | Caller / Provider | Configurable request timeout, maximum request payload bytes, maximum image asset bytes, maximum image asset count, maximum success response bytes, maximum error response bytes, and probability-sum tolerance. |
| Decision Request | Caller (consumed by Decision Model) | Non-empty `state` (non-blank plain text or structured data with finite numbers), optional `assets` map (unique non-blank case-sensitive `asset_key` to `Decision Asset`; an empty map means zero images), `questions` map (at least 1 entry with unique non-blank case-sensitive `question_id` to `Decision Question`). |
| Decision Asset | Caller (validated by Decision Model) | Named image with supported format (`png`, `jpg`, or `jpeg`, case-insensitive) and non-empty encoded image bytes within the configured asset size cap. |
| Decision Question | Caller (validated by Decision Model) | One of: `noul` (non-blank `instructions`, independently optional non-blank `true` and `false` criteria); `choice` (non-blank `instructions`, `criteria` map with 1 to 255 unique non-blank keys and optional descriptions); `score` (non-blank `instructions`, `criteria` list of 2 to 10 non-blank rubric levels); `box` (non-blank `instructions`, no criteria, requires at least 1 attached image asset). |
| Decision Answer | Decision Model (produced from remote response) | One of: `noul` (finite `probability` of true in 0 to 1); `choice` (`choice` key present in requested criteria, finite `confidence` in 0 to 1, finite `probabilities` map with exact criteria key set summing to 1 within tolerance); `score` (finite weighted `score` in 0 to `N - 1`, finite `confidence` in 0 to 1, `legend` map and finite `probabilities` map with exact 0-based keys `"0"` to `"N - 1"` summing to 1 within tolerance); `box` (finite `left`, `top`, `right`, `bottom` in 0 to 1 with `left < right` and `top < bottom`, finite `confidence` in 0 to 1). |
| Decision Response | Decision Model | Non-empty resolved `model` identifier, `answers` map with exact key-set equality to requested `questions` and matching primitive types, and non-negative `usage` token report. |

### One writer per entity

- The caller owns and constructs each decision request, asset, and question; the provider never mutates caller-owned inputs.
- The decision provider owns its configuration, limits, and model descriptors.
- The decision model owns each evaluation call and produces each immutable decision response.

## Laws

| ID | Kind | Law |
| --- | --- | --- |
| L1 | Linkage | Every successful response has exact key-set equality between requested `questions` and returned `answers`, matching each question's primitive type, with `choice.choice` in requested criteria and exact key-set equality for `choice.probabilities`, `score.legend`, and `score.probabilities`. |
| L2 | Bound | Every floating-point value in a successful response is finite; probabilities and confidence scores stay in 0 to 1; `score.score` stays in 0 to `N - 1`; `choice.probabilities` and `score.probabilities` sum to 1 within the configured tolerance; `box` coordinates satisfy `0 <= left < right <= 1` and `0 <= top < bottom <= 1`. |
| L3 | Bound | A request requires non-empty `state`, at least 1 entry in `questions`, non-blank keys and instructions, 1 to 255 entries for `choice`, 2 to 10 non-blank levels for `score`, and supported non-empty image assets (`png`, `jpg`, `jpeg`) within configured size and count limits. |
| L4 | Ordering | Local validation of endpoint configuration, credentials, state, questions, and image assets completes before any remote network call is sent. |
| L5 | Linkage | Any request with at least one attached image asset or a `box` question enables image evaluation mode automatically; a `box` question with zero attached images (including an empty `assets` map) is rejected locally. |
| L6 | Atomicity | Any validation failure, authentication error, transport error, timeout, oversized body, non-success status, or response integrity violation returns a typed error and zero partial answers. |
| L7 | Bound | On every remote response (both success and error), the provider enforces the configured timeout and reads at most the configured success-body or error-body byte limit. |
| L8 | Conservation | Registering a decision provider in a decision router exposes decision models only and never alters or pollutes conversational chat model routing. |

## Invariants

- I1: No invalid decision request triggers a remote network request.
- I2: No successful decision response omits a requested question, includes an unrequested question, or mismatches a requested question's primitive type or key sets.
- I3: Every floating-point value in a successful decision response is finite and within its defined probability, score, or bounding-box range.
- I4: No remote response (success or error) causes unbounded response body buffering.
- I5: Conversational chat model contracts remain unchanged and accept no decision-specific operations.
