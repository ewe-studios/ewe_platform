# Data models for agentic_v2 and foundation_ai_agentrpc decision support

Linked feature: [04-agentic-v2-and-agentrpc-decision-support.md](../../features/04-agentic-v2-and-agentrpc-decision-support.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| `AgenticContext.decision_router` | Optional `Arc<DecisionRouter>` injected into `agentic_v2` | `backends/foundation_ai/src/agentic_v2/context.rs` | `L1` |
| `ConversationSpec.decision_model` | Optional `ModelId` for conversation-scoped decision calls | `backends/foundation_ai/src/agentic_v2/state.rs` | `L2` |
| `RunDecisionStep` | Built-in `DurableAction` (`"agentic_v2.run_decision_step"`) | `backends/foundation_ai/src/agentic_v2/actions.rs` | `L1` |
| `DecideRequest` / `DecideResponse` | Protobuf RPC messages for `AgentService::Decide` | `backends/foundation_ai_agentrpc/src/proto.rs` | `L3`, `I2` |
| `DecisionCatalog` / `ScriptedDecisionCatalog` | Decision model lookup trait for `AgentService` and DST | `backends/foundation_ai_agentrpc/src/core/model/` | `L3`, `L4` |

## Owner approval

- Status: Approved under owner directive ("yes and keep working till its all done, dont wait for me") on 2027-01-01.
