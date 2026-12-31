# model-descriptors-refresher

Worktree: .worktrees/ai-sdk-and-protocol-providers

Workbench: ai-sdk-and-protocol-providers

## Assignment

Run cargo run --bin ewe_platform -- gen_model_descriptors to refresh backends/foundation_ai/src/models/providers/ and verify compilation.

## 1 · completed

Fixed generator.rs Valtron pool self-deadlock (#3074) and Clippy template lints, disabled unused llamacpp/candle features in bin/platform, and regenerated all 13 provider catalogs (820 tool-capable models).

Evidence: gen_model_descriptors exit 0 (2.86s), fmt exit 0, clippy -D warnings exit 0 (multi and no-default-features), wasm32 exit 0, git diff --check exit 0.
