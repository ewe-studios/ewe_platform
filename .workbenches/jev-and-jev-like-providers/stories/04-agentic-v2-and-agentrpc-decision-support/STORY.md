---
status: completed
completed: 2027-01-01
---

# Support decision models in agentic_v2 and foundation_ai_agentrpc

## Product goals

- `../../GOAL.md#north-star`
- `../../GOAL.md#activities-across-the-stories`

## Context

`backends/foundation_ai/src/agentic_v2/` orchestrates durable conversations, actions, sub-agents, and tool authorizations.
`backends/foundation_ai_agentrpc/` exposes AI providers and models over ConnectRPC across native hosts and Cloudflare Workers, with deterministic simulation testing (DST) in `backends/foundation_ai_agentrpc_dst/`.
Story 04 wires `DecisionRouter`, `DecisionProvider`, and `DecisionModel` into both `agentic_v2` and `foundation_ai_agentrpc` (plus `_dst` without `multi`).

## Rust runtime

Valtron (confirmed by the owner on 2027-01-01).

## Owner's outcome

As an `agentic_v2` or `foundation_ai_agentrpc` caller, I want to configure decision routers and decision models, execute durable decision steps in `agentic_v2`, invoke `Decide` Remote Procedure Call (RPC) requests on `AgentService`, and verify deterministic simulation tests in `foundation_ai_agentrpc_dst`.

## Start

An `agentic_v2` host or `foundation_ai_agentrpc` server registers one or more `DecisionProvider` instances (`jev`, `workers-ai-clef`, `qwen-jev`, `llamacpp`, or `MockDecisionProvider`).

## Behaviours

- B1: `agentic_v2` stores `decision_router` on `AgenticContext`, propagates `decision_model` on `ConversationSpec`/`ConversationState`/`SubAgentSpawnSpec` with non-escalation checks, registers `RunDecisionStep`, and executes `AgenticHandle::decide`.
- B2: `foundation_ai_agentrpc` exposes `rpc Decide(DecideRequest) returns (DecideResponse)` and `MODEL_KIND_DECISION` on `AgentService`, resolving decision models from `RemoteCatalog`, `NativeHost`, and `WorkerHost`.
- B3: `foundation_ai_agentrpc_dst` runs deterministic `Decide` simulation tests through `ScriptedDecisionCatalog` and `MockDecisionProvider` with `testing-mock` and no `multi` feature.
- B4: Missing decision router, unauthorized callers, unknown decision models, or invalid decision requests fail atomically with typed errors.

## End

`agentic_v2`, `foundation_ai_agentrpc`, and `foundation_ai_agentrpc_dst` fully support System One decision models with passing acceptance, unit, and DST tests.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | agentic-v2-decision-acceptance | after-feature | Executable `ewe_specs` acceptance tests pass for `agentic_v2` decision execution and routing. |
| 02 | agentrpc-dst-verification | after-story | `foundation_ai_agentrpc` and `foundation_ai_agentrpc_dst` pass `fmt`, `clippy -D warnings`, and live tests. |

## Authority and boundaries

- **Owned by Story 04**: `agentic_v2` decision integration, `foundation_ai_agentrpc` `Decide` RPC + catalogs, and `foundation_ai_agentrpc_dst` simulation tests.
- **Outside Story 04**: `ewe_sandbox` deployment manifests, `agent_rpc_plan` `Binding::Ai`, and sandbox user guides (Story 05).
