# Feature: Decision support in agentic_v2 and foundation_ai_agentrpc

## Context

`agentic_v2` manages durable agent conversations, sub-agent spawning, and built-in durable actions.
`foundation_ai_agentrpc` exposes model catalogs and RPC endpoints across native and Cloudflare Worker hosts, verified by `foundation_ai_agentrpc_dst`.
Adding a dedicated decision router and `Decide` RPC lets agents and remote clients evaluate System One decision models without misusing conversational chat endpoints.

## Scenarios

```gherkin
Feature: Support decision models in agentic_v2 and foundation_ai_agentrpc

  Rule: agentic_v2 evaluates decision requests through a configured decision router and enforces sub-agent non-escalation

    Scenario: Evaluate a decision request through AgenticHandle with a configured decision router
      Given an agentic_v2 context configured with a decision router and a ready decision model
      When I evaluate a typed decision request through the agentic handle
      Then the handle returns the verified typed decision response and records the completed durable step

    Scenario: Reject AgenticHandle decision evaluation when no decision router is configured
      Given an agentic_v2 context with no decision router configured
      When I evaluate a decision request through the agentic handle
      Then the call fails with a typed configuration error

    Scenario: Conversation fork propagates decision model and sub-agent spawn enforces non-escalation
      Given a conversation specification with a configured decision model
      When I fork the conversation and validate sub-agent spawn specifications
      Then the forked conversation preserves the decision model and non-escalation rules hold

  Rule: foundation_ai_agentrpc serves Decide RPC requests across catalogs and deterministic simulation tests

    Scenario: AgentService executes a Decide RPC request and returns verified typed answers
      Given a foundation_ai_agentrpc server configured with a decision catalog
      When an authorized client invokes Decide with noul, choice, and score questions
      Then the service returns verified typed answers and usage for all requested questions

    Scenario: AgentService rejects Decide RPC requests for unknown decision models or invalid inputs
      Given a foundation_ai_agentrpc server configured with a decision catalog
      When an authorized client invokes Decide with an unknown model or empty questions
      Then the service fails with a typed RPC error and zero partial answers
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Configure decision router on `AgenticContext` | Entity verb | Host attaches `Arc<DecisionRouter>` to `AgenticContextBuilder`. | Enables durable decision evaluation for `AgenticHandle` and `RunDecisionStep`. |
| Execute `AgenticHandle::decide` | Behaviour verb | Caller invokes `decide` with a model identifier and `DecisionRequest`. | Authorizes read access, runs `DecisionModel::decide`, and returns verified `DecisionResponse`. |
| Invoke `AgentService::Decide` RPC | Behaviour verb | Authorized RPC client sends `DecideRequest`. | Resolves decision model from catalog, validates request, runs `decide`, and returns `DecideResponse`. |

## Scope

### Inside

- `backends/foundation_ai/src/agentic_v2/` (`context.rs`, `state.rs`, `actions.rs`, `handle.rs`, `conversation.rs`).
- `backends/foundation_ai_agentrpc/` (`proto/ewe/agent_rpc/v1/agent.proto`, `src/proto.rs`, `src/core/model/`, `src/core/service.rs`, `src/host/native/`, `src/host/worker/`).
- `backends/foundation_ai_agentrpc_dst/` (`src/lib.rs`, `tests/dst_tests.rs`).

### Outside

- `ewe_sandbox` preset startup, `ServeManifest`, `agent_rpc_plan` `Binding::Ai`, and user guides (Story 05).

## Laws

| ID | Kind | Law |
| --- | --- | --- |
| L1 | Ordering | `AgenticHandle::decide` authorizes access and verifies router presence before invoking `DecisionModel::decide`. |
| L2 | Conservation | Forking a conversation preserves `decision_model` and never escalates permissions on spawned sub-agents. |
| L3 | Atomicity | Any unknown model, invalid request, or remote failure on `AgentService::Decide` returns a typed RPC error with zero partial answers. |
| L4 | Isolation | `foundation_ai_agentrpc_dst` compiles and passes with `testing-mock` and no `multi` feature. |

## Invariants

- I1: Existing `Chat`, `ChatStream`, and `ProviderRouter` paths remain unchanged.
- I2: All `Decide` RPC responses preserve Story 01 finite bounds and key-set bijections.
