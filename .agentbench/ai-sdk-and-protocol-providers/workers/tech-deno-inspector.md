# tech-deno-inspector

Worktree: .worktrees/ai-sdk-and-protocol-providers

Workbench: ai-sdk-and-protocol-providers

## Assignment

Inspect foundation_testbed Deno runtime setup and workspace dependencies

## 1 · completed

Inspected foundation_testbed embedded_js.rs and Cargo.toml. Confirmed deno_core 0.414.0 + deno_web + deno_fetch + deno_net + deno_permissions composition avoids deno_crypto aes conflict and omits deno_fs/deno_process/deno_ffi.

Evidence: backends/foundation_testbed/Cargo.toml lines 57-143 and src/wasm/embedded_js.rs lines 1-483.
