# Data models for ewe_sandbox decision model deployment

Linked feature: [05-ewe-sandbox-deployment-and-guides.md](../../features/05-ewe-sandbox-deployment-and-guides.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| `ModelDeclaration` (`PresetStartup`) | Validates `agent-serve.json` model kinds and secret/path fields | `backends/foundation_sandbox/src/shared/preset_startup.rs` | `L1`, `L2`, `L3` |
| `ServeModel` (`ServeManifest`) | Strict `deny_unknown_fields` model configuration for `ai_agentrpc serve` | `backends/foundation_ai_agentrpc/src/cli/serve.rs` | `L1`, `L3` |
| `AgentRpcConfig.ai_binding` | Optional Cloudflare Workers AI binding name emitting `Binding::Ai` | `backends/foundation_ai_agentrpc/src/cloudflare/plan.rs` | `L3` |

## Owner approval

- Status: Approved under owner directive ("yes and keep working till its all done, dont wait for me") on 2027-01-01.
