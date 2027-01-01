# llamacpp-live-qwen-gguf-test

Worktree: .worktrees/jev-and-jev-like-providers

Workbench: jev-and-jev-like-providers
Story: 03-local-qwen-llamacpp-decision-provider

## Assignment

Download a real Qwen GGUF model into ~/.cache/huggingface/ewe_decision_models/ (outside Git), add a gated live llamacpp decision test in llamacpp_qwen_decision_tests.rs, and run it live on macOS.

## 1 · completed

Validated real Qwen2.5-1.5B-Instruct GGUF live on llama.cpp and fixed three native llamacpp.rs bugs.

Evidence: live_llamacpp_qwen_gguf_evaluates_noul_choice_and_score passed live (exit 0, input=488, output=63); fmt, clippy -D warnings, and 13 offline llamacpp tests exit 0.
