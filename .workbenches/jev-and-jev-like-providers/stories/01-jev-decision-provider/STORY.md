---
status: completed
completed: 2027-01-01
---

# Evaluate state with the TypeSafe Jev decision provider

## Product goals

- `../../GOAL.md#north-star`
- `../../GOAL.md#what-we-want`

## Context

A caller in `foundation_ai` evaluates an application state against named typed questions in one pass.
A decision provider exposes decision models separately from conversational chat models.
A decision model receives a state, optional named image assets, and a non-empty set of typed questions.
Each question uses one of four primitives: a binary yes-or-no check (`noul`), a discrete selection (`choice`), an ordered rubric (`score`), or an image object localization (`box`).
The decision model returns typed answers keyed by each requested question identifier, together with calibrated probabilities, confidence scores, bounding boxes, and token usage.
TypeSafe Artificial Intelligence (AI) Jev is the first provider backed by this shared decision contract.

## Rust runtime

Valtron (confirmed by the owner on 2027-01-01).

## Owner's outcome

As a `foundation_ai` caller, I want a dedicated decision provider and decision model surface backed by TypeSafe AI Jev.
I can then evaluate text, structured state, and images against typed questions in one pass without parsing generated text or misusing conversational chat traits.

## Start

The caller holds a configured TypeSafe AI Jev decision provider (with or without valid credentials) and selects a Jev decision model.
The caller prepares an application state, optional named image assets, and one or more typed questions.

## Behaviours

- B1: A caller discovers and selects a Jev decision model from a configured decision provider or routes to it through a shared decision router without affecting chat routing.
- B2: A caller evaluates text or structured state against `noul`, `choice`, and `score` questions in one pass and receives exact typed answers, calibrated probabilities, confidence scores, and token usage.
- B3: A caller evaluates image assets with visual or `box` questions and receives valid localized bounding boxes and confidence scores while the provider enables image mode automatically.
- B4: The provider rejects invalid decision requests locally (missing credentials, invalid endpoint, empty questions, blank keys or instructions, out-of-range choice or score definitions, unsupported or empty images, oversized payloads, or `box` without images) before sending any remote request.
- B5: When the remote Jev service fails, times out, returns an oversized response, or violates answer integrity, the provider caps response reading and returns a typed failure with zero partial answers.

## Examples

### Example: Classify and score a support ticket in one pass

The caller submits a customer billing complaint as the state with three questions: a `noul` check for billing relevance, a `choice` over issue categories, and a `score` over a three-level frustration rubric.
The Jev decision model evaluates all three questions in one pass and returns the `noul` probability of true, the winning `choice` with full category probabilities and confidence, the weighted `score` with 0-based rubric legend and level probabilities, and the token usage report.

#### Narratives

1. The caller configures the TypeSafe AI Jev decision provider with valid credentials.
2. The caller selects a Jev decision model.
3. The caller submits the complaint state and the three typed questions.
4. The provider sends the decision request and checks response integrity.
5. The caller receives typed answers for all three question identifiers plus token usage.

#### Activities

- Obtain a decision model: configure the provider, select the Jev model.
- Evaluate structured decisions: submit state and typed questions, validate response integrity, receive typed answers and usage.

### Example: Locate an object in an image asset

The caller attaches a named image asset to the decision request, references that asset key in the state and question instructions, and asks a `box` question.
The provider marks the request for image evaluation automatically and returns fractional bounding box coordinates (`0.0 <= left < right <= 1.0`, `0.0 <= top < bottom <= 1.0`) and confidence for that question identifier.

#### Narratives

1. The caller attaches a named non-empty image asset in a supported format (`png`, `jpg`, or `jpeg`).
2. The caller references that image key in the state and adds a `box` question.
3. The provider enables image evaluation mode automatically and sends the request.
4. The caller receives the fractional bounding box coordinates and confidence score for the question.

#### Activities

- Prepare visual input: attach named image asset, reference asset key in state and `box` question.
- Evaluate visual localization: enable image mode automatically, return valid bounding box and confidence.

### Example: Reject an invalid request before remote transmission

The caller submits a decision request with missing credentials, an empty question map, a `choice` question with more than 255 options, a `score` question with fewer than 2 levels, an unsupported image format, or a `box` question with no attached image.
The provider rejects the request locally with a typed validation error and sends no remote request.

#### Narratives

1. The caller builds a decision request that violates a credential, question, or image constraint.
2. The caller submits the request to the decision model.
3. The provider detects the invalid request locally.
4. The provider returns a typed error and makes no network call.

#### Activities

- Validate locally: check credentials, endpoint, questions, payload limits, and image constraints before transmission.
- Reject safely: return a typed error without sending a remote request.

### Example: Handle a remote service error or integrity mismatch safely

The remote Jev service responds with an error status and a large body, times out, or returns a malformed answer map with missing, extra, or out-of-range values.
The provider reads at most the configured response-body limit and returns a typed failure without returning partial answers.

#### Narratives

1. The caller submits a valid decision request.
2. The remote Jev service fails, returns an oversized body, or returns an invalid answer payload.
3. The provider caps body reading and checks response integrity.
4. The caller receives a typed failure and no partial answer map.

#### Activities

- Handle remote failure: enforce timeouts and byte limits, check answer integrity, return typed failure.

## Entities and aggregates

- **Decision Provider**: Owns provider configuration (endpoint, credentials, limits), model discovery, and creation of decision models.
- **Decision Model**: Evaluates a decision request in one pass and reports its model descriptor and usage costing.
- **Decision Request**: Aggregates `state`, optional named `assets`, and a non-empty map of named `questions`.
- **Decision Question**: One typed evaluation primitive (`noul`, `choice`, `score`, or `box`) identified by a caller-chosen case-sensitive key.
- **Decision Asset**: A named non-empty image item in `png`, `jpg`, or `jpeg` format referenced by key inside `state`, `instructions`, or `criteria`.
- **Decision Response**: Aggregates the resolved `model` identifier, the `answers` map matching every requested question identifier, and the `usage` report.

## End

The caller obtains a TypeSafe AI Jev decision model through the dedicated decision provider surface, evaluates text, structured state, and image requests across all four Jev primitives, and receives verified typed answers or bounded typed errors.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | research-approval | during-writing | Every research note has the owner's approval. |
| 02 | jev-decision-acceptance | after-feature | Executable acceptance scenarios pass for all four primitives, routing, local validation, and remote errors. |
| 03 | story-verification | after-story | Full crate tests, telemetry check, scenario parity, and spec lock pass in fresh agents. |

## Authority and boundaries

- **Owned by Story 01**: The shared decision provider and decision model contract, the object-safe decision router adapter, typed request/asset/question/answer models, and the TypeSafe AI Jev provider.
- **Outside Story 01**: Cloudflare Workers AI Clef providers, Qwen-backed Jev-compatible providers, `agentic_v2`, `foundation_ai_agentrpc`, `ewe_sandbox` deployment (covered by later stories in this workbench), and conversational chat `Model` traits (unchanged).
