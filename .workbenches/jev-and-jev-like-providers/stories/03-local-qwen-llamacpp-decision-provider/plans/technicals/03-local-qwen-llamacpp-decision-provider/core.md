# Plan for local Qwen llamacpp decision provider

Linked feature: [03-local-qwen-llamacpp-decision-provider.md](../../../features/03-local-qwen-llamacpp-decision-provider.md).
Linked data models: [03-local-qwen-llamacpp-decision-provider.md](../../data-models/03-local-qwen-llamacpp-decision-provider.md).

## Scope

- **Story**: Story 03 (`03-local-qwen-llamacpp-decision-provider`) in workbench `jev-and-jev-like-providers`.
- **Affected crate**: `backends/foundation_ai`.
- **Affected hosts**: Native hosts (macOS, Linux, Windows with `llamacpp`; trait/executor layer also compiles cleanly without `llamacpp` for WASM and `testing-mock`).

## Trait shapes and public signatures

```rust
pub struct LlamaDecisionPrompt {
    pub model_id: String,
    pub system_prompt: String,
    pub user_prompt: String,
    pub max_tokens: u32,
    pub has_images: bool,
}

pub struct LlamaDecisionRawOutput {
    pub content: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
}

#[async_trait::async_trait]
pub trait LlamaDecisionExecutor: Send + Sync {
    async fn execute(&self, prompt: LlamaDecisionPrompt) -> DecisionResult<LlamaDecisionRawOutput>;
}

pub struct LlamaCppDecisionConfig {
    pub model_id: String,
    pub model_path: Option<String>,
    pub vision_enabled: bool,
    pub max_output_tokens: u32,
    pub limits: DecisionProviderLimits,
}

pub struct LlamaCppDecisionProvider { /* config, executor: Arc<dyn LlamaDecisionExecutor> */ }
```

## Executable specification

```text
acceptance-source: backends/foundation_ai/tests/llamacpp_qwen_decision_acceptance.rs
acceptance-package: foundation_ai
acceptance-target: llamacpp_qwen_decision_acceptance
```

| Scenario | Rust test |
| --- | --- |
| Caller selects and routes a local Qwen decision model through the decision router | `native::caller_selects_and_routes_local_qwen_decision_model_through_decision_router` |
| Evaluate noul, choice, and score questions on a local Qwen llamacpp decision model | `native::evaluate_noul_choice_and_score_questions_on_local_qwen_llamacpp_decision_model` |
| Evaluate a visual box question when local Qwen vision support is enabled | `native::evaluate_visual_box_question_when_local_qwen_vision_support_is_enabled` |
| Reject image assets or box questions on a text-only local Qwen model | `native::reject_image_assets_or_box_questions_on_text_only_local_qwen_model` |
| Reject an invalid decision request or missing model path before running local inference | `native::reject_invalid_decision_request_or_missing_model_path_before_running_local_inference` |
| Fail atomically when the local llamacpp engine errors or returns malformed output | `native::fail_atomically_when_local_llamacpp_engine_errors_or_returns_malformed_output` |

## Owner approval

- Status: Approved under owner directive on 2027-01-01.
