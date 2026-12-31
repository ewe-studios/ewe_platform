# valtron-guard-builder

Worktree: .worktrees/ai-sdk-and-protocol-providers

Workbench: ai-sdk-and-protocol-providers

## Assignment

Add already-initialized no-op guard to #[valtron] macro (preserving #[valtron_test] serialization) and add tests in tests/

## 1 · completed

Added is_pool_initialized and initialize_pool_if_uninitialized_with_slow_poll_warning in sendables.rs and non_sendables.rs, updated #[valtron] to no-op when a pool already runs (preserving #[valtron_test] serialization), and added standalone and nested integration tests.

Evidence: fmt/clippy/wasm32 exit 0; foundation_macros all pass; foundation_core multi valtron 569/569; valtron_entry_standalone 6/6; valtron_macro_tests 14/14; foundation_core std-only 365/365.
