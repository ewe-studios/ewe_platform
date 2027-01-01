---
status: completed
completed: 2026-12-31
---

# Run official JavaScript vendor SDK providers

## Product goals

- [North star](../../GOAL.md#north-star)
- [What we want](../../GOAL.md#what-we-want)
- [Hard compliance rules](../../GOAL.md#hard-compliance-rules)

## Context

The Artificial Intelligence (AI) platform runs official Anthropic, OpenAI, and Google Gemini model providers through the isolated JavaScript (JS) provider runtime.
One shared TypeScript (TS) provider package wraps the official vendor Software Development Kits (SDKs) for both native hosts and edge workers.
Each provider accepts only explicit authentication credentials and binds outbound network access to its own vendor host.
Callers stream text chunks, tool calls, usage updates, and completion events through the standard model and provider router interfaces.
Story 02 has no visual user interface (UI) and requires no `design/` directory.

## Rust runtime

Valtron

## Owner's outcome

As an AI platform developer, I want official Anthropic, OpenAI, and Google Gemini providers built on one shared TS SDK package.
I can then stream text, tool calls, usage updates, and structured errors safely across native hosts and edge workers through the provider router.

## Start

The isolated JS provider runtime from Story 01 is ready.
The shared TS SDK package bundles the official Anthropic, OpenAI, and Google Gemini client libraries with zero host Node.js built-ins.
Each provider configuration carries an explicit authentication mode and a strict per-provider host allowlist.

## Behaviours

- B1: The Anthropic provider streams incremental text chunks, tool calls, usage updates, and completion events through the official Anthropic SDK.
- B2: The OpenAI provider streams incremental text chunks, tool calls, usage updates, and completion events through the official OpenAI SDK.
- B3: The Google Gemini provider streams incremental text chunks, tool calls, usage updates, and completion events through the official Google Gemini SDK.
- B4: Every official provider maps upstream authentication failures to authentication errors and rate limits to rate limit errors with positive whole-millisecond retry delays.
- B5: Each official provider restricts outbound network requests to its own declared vendor host and blocks undeclared hosts with a permission denial error.
- B6: Every official provider redacts explicit authentication secrets from errors, diagnostic logs, and stream events.
- B7: Native hosts and edge workers execute the same shared provider package and produce matching stream events and error categories.
- B8: All three providers register cleanly in the model provider router and expose standard model streaming and generation interfaces.

## Examples

### Example: Stream text and tool calls from an official vendor SDK

I configure an Anthropic, OpenAI, or Google Gemini provider with an explicit application programming interface (API) key.
I submit a model interaction with a user message and one tool declaration.
The provider runs the official vendor SDK inside the isolated runtime and emits ordered text chunks, tool calls, usage updates, and completion.

#### Narratives

1. I construct the provider configuration with an explicit API key and its isolated host profile.
2. I resolve a model through the provider router and start a stream.
3. The shared TS adapter calls the official vendor SDK over the guarded streaming fetch bridge.
4. The consumer receives ordered text chunks, tool calls, usage updates, and completion.

#### Activities

- Configure provider: I supply an explicit authentication mode and default or test endpoint for one vendor.
- Stream generation: I start a model stream and read text chunks, tool calls, usage updates, and completion.

### Example: Map upstream authentication and rate limit failures safely

I run an official provider against an endpoint that returns an unauthorized or rate limit response.
The provider maps the failure to a structured authentication or rate limit error with any positive retry delay in whole milliseconds.
Every error message and diagnostic log omits the secret credential value.

#### Narratives

1. I submit a request with an explicit secret credential.
2. The upstream endpoint rejects authentication or throttles the request with a retry delay header.
3. The adapter maps the vendor error to a structured authentication or rate limit error.
4. The runtime redacts the secret credential from all error messages and logs.

#### Activities

- Handle vendor error: The adapter translates official SDK errors into structured runtime categories.
- Redact secrets: The runtime strips raw and encoded credentials before delivering any error or log.

### Example: Isolate each provider to its own vendor host

I register Anthropic, OpenAI, and Google Gemini providers side by side in the same runtime.
Each provider receives an immutable permission snapshot naming only its own vendor host.
When one provider tries to call another vendor host, the runtime blocks the request with a permission denial error.

#### Narratives

1. I register separate Anthropic, OpenAI, and Google Gemini providers in one runtime.
2. An Anthropic execution attempts an outbound request to an OpenAI host.
3. The guarded fetch bridge rejects the request before opening a connection.
4. The stream ends with a permission denial error and zero secret leakage.

#### Activities

- Enforce host boundary: Each provider allows outbound calls only to its own declared host.
- Report denial: The runtime fails the execution with permission denial before network dispatch.

## Entities and aggregates

- **Official provider configuration**: Declares the vendor kind, explicit authentication mode, optional endpoint override, default model catalog, and execution limits.
- **Official JS provider** (aggregate): Registers the vendor adapter and strict permission profile in the JS provider runtime and resolves models for the provider router.
- **Official JS model**: Converts model interactions and parameters into the shared wire request and streams ordered output messages through Valtron.
- **Shared wire request**: Carries provider kind, model identifier, system prompt, conversation messages, tool schemas, tool choice, and generation parameters.
- **Router extension**: Registers official JS providers into the multi-provider router with one method call.

## End

Each official provider completes streaming runs with contiguous ordered events and zero leaked runtime resources.
Each failed provider run maps the vendor or sandbox failure to a structured, secret-free error and releases all sockets, timers, and isolates.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | research-approval | during-writing | Every research note has the owner's approval. |
| 02 | 02-official-js-sdk-providers-feature | after-feature | Scenarios cover all three official vendor SDKs, error mapping, isolation, and parity. |
| 03 | 02-official-js-sdk-providers-story | after-story | Both native host and edge worker pass all Story 02 acceptance checks. |

## Authority and boundaries

- This story owns the shared TS SDK adapter package, native Transport Layer Security (TLS) and streaming fetch bridge upgrades, and the Anthropic, OpenAI, and Google Gemini Rust providers.
- This story does not modify the Story 01 runtime specification or core `foundation_ai` crate definitions.
- This story does not own Command Line Interface (CLI) coding harness adapters or Agent2Agent (A2A) remote agent clients.
- Story 02 has no visual user interface (UI) and requires no `design/` directory.
