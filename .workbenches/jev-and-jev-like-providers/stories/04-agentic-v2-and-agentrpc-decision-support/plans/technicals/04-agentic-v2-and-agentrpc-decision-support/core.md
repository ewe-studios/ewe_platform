# Plan for agentic_v2 and foundation_ai_agentrpc decision support

Linked feature: [04-agentic-v2-and-agentrpc-decision-support.md](../../../features/04-agentic-v2-and-agentrpc-decision-support.md).
Linked data models: [04-agentic-v2-and-agentrpc-decision-support.md](../../data-models/04-agentic-v2-and-agentrpc-decision-support.md).

## Scope

- **Story**: Story 04 (`04-agentic-v2-and-agentrpc-decision-support`).
- **Affected crates**: `backends/foundation_ai`, `backends/foundation_ai_agentrpc`, `backends/foundation_ai_agentrpc_dst`.

## Trait shapes and public signatures

```rust
// agentic_v2
impl AgenticContextBuilder {
    pub fn with_decision_router(self, router: Arc<DecisionRouter>) -> Self;
}
impl AgenticHandle {
    pub async fn decide(&self, model_id: ModelId, request: DecisionRequest) -> AgenticResult<DecisionResponse>;
}

// foundation_ai_agentrpc
pub trait DecisionCatalog: Send + Sync {
    fn resolve_decision(&self, model_id: &ModelId) -> Result<BoxDecisionModel, CatalogError>;
    fn list_decision_models(&self) -> Vec<ModelInfo>;
}
```

## Executable specification

```text
acceptance-source: backends/foundation_ai/tests/agentic_v2_decision_acceptance.rs
acceptance-package: foundation_ai
acceptance-target: agentic_v2_decision_acceptance
```

| Scenario | Rust test |
| --- | --- |
| Evaluate a decision request through AgenticHandle with a configured decision router | `native::evaluate_decision_request_through_agentic_handle_with_configured_decision_router` |
| Reject AgenticHandle decision evaluation when no decision router is configured | `native::reject_agentic_handle_decision_evaluation_when_no_decision_router_is_configured` |
| Conversation fork propagates decision model and sub-agent spawn enforces non-escalation | `native::conversation_fork_propagates_decision_model_and_sub_agent_spawn_enforces_non_escalation` |
| AgentService executes a Decide RPC request and returns verified typed answers | `native::agent_service_executes_decide_rpc_request_and_returns_verified_typed_answers` |
| AgentService rejects Decide RPC requests for unknown decision models or invalid inputs | `native::agent_service_rejects_decide_rpc_requests_for_unknown_decision_models_or_invalid_inputs` |

## Owner approval

- Status: Approved under owner directive on 2027-01-01.
