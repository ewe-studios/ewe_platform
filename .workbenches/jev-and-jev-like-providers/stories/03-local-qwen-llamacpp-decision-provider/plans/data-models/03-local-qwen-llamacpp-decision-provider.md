# Data models for local Qwen llamacpp decision provider

Linked feature: [03-local-qwen-llamacpp-decision-provider.md](../../features/03-local-qwen-llamacpp-decision-provider.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| `LlamaCppDecisionConfig` | Local Qwen model specs, GGUF path/repo metadata, vision flag, max tokens, and `DecisionProviderLimits` | Caller / `LlamaCppDecisionProvider` | `L3`, `L5` |
| `LlamaDecisionPrompt` | Deterministic rendered prompt + optional image assets sent to the local engine | `LlamaCppDecisionModel` | `L1`, `L3` |
| `LlamaDecisionRawOutput` | Raw structured output text and token usage returned by `LlamaDecisionExecutor` | `LlamaDecisionExecutor` | `L1`, `L2`, `L4` |
| `LlamaDecisionExecutor` | Async port trait decoupling prompt/integrity logic from native `llamacpp` FFI | `LlamaCppDecisionProvider` | `L3`, `L4`, `I2` |

## Owner approval

- Status: Approved under owner directive ("yes and keep working till its all done, dont wait for me, also we ensure we validate qwen decision models runnable via llamacpp is fully supported") on 2027-01-01.
