# Plan for ewe_sandbox decision model deployment

Linked feature: [05-ewe-sandbox-deployment-and-guides.md](../../../features/05-ewe-sandbox-deployment-and-guides.md).
Linked data models: [05-ewe-sandbox-deployment-and-guides.md](../../data-models/05-ewe-sandbox-deployment-and-guides.md).

## Scope

- **Story**: Story 05 (`05-ewe-sandbox-deployment-and-guides`).
- **Affected crates**: `backends/foundation_sandbox`, `backends/foundation_ai_agentrpc`.

## Trait shapes and public signatures

```rust
// foundation_ai_agentrpc/src/cloudflare/plan.rs
pub struct AgentRpcConfig {
    // existing fields...
    pub ai_binding: Option<String>,
}

// foundation_ai_agentrpc/src/cli/serve.rs
pub enum ServeModel {
    Gguf { /* existing */ },
    Api { /* existing */ },
    Jev { id: String, base_url: Option<String>, api_key_secret: String },
    WorkersAiClef { id: String, account_id_secret: String, api_token_secret: String, base_url: Option<String> },
    WorkersAiClefBinding { id: String, binding: Option<String> },
    QwenJev { id: String, base_url: String, endpoint_path: Option<String>, api_key_secret: Option<String> },
    LlamaCppDecision { id: String, path: String, vision_enabled: Option<bool> },
}
```

## Executable specification

```text
acceptance-source: backends/foundation_sandbox/tests/decision_deployment_acceptance.rs
acceptance-package: foundation_sandbox
acceptance-target: decision_deployment_acceptance
```

| Scenario | Rust test |
| --- | --- |
| PresetStartup accepts Jev, Cloudflare Clef, Qwen HTTP, and local Qwen llamacpp decision models | `native::preset_startup_accepts_jev_cloudflare_clef_qwen_http_and_local_qwen_llamacpp_decision_models` |
| PresetStartup rejects unsupported model kinds or missing required decision fields | `native::preset_startup_rejects_unsupported_model_kinds_or_missing_required_decision_fields` |
| Cloudflare AgentRpc deployment plan includes the AI binding when configured | `native::cloudflare_agent_rpc_deployment_plan_includes_ai_binding_when_configured` |
| Cloudflare AgentRpc deployment plan omits the AI binding when not configured | `native::cloudflare_agent_rpc_deployment_plan_omits_ai_binding_when_not_configured` |

## Owner approval

- Status: Approved under owner directive on 2027-01-01.
