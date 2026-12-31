# foundation-jsonrpc-builder

Worktree: .worktrees/ai-sdk-and-protocol-providers

Workbench: ai-sdk-and-protocol-providers

## Assignment

Create backends/foundation_jsonrpc crate, wire into foundation_ai (ACP and A2A) and foundation_connectrpc (re-export as jsonrpc), register in workspace Cargo.toml and ci/packages.toml, and verify across native and wasm32.

## 1 · completed

Extracted shared JSON-RPC 2.0 codec, dialects, and incremental stream framing into backends/foundation_jsonrpc, wired into foundation_ai (ACP and A2A) and foundation_connectrpc (re-exported as jsonrpc), registered in workspace Cargo.toml and ci/packages.toml, and updated progress.md and learnings.md.

Evidence: fmt/clippy/wasm32 exit 0 across foundation_jsonrpc, foundation_connectrpc, and foundation_ai ACP/A2A targets; foundation_jsonrpc 5/5; foundation_ai ACP+A2A 25/25; foundation_connectrpc jsonrpc_reexport 2/2; foundation_ai_js_providers 20/20; foundation_ci list and plan exit 0; pre-existing file_tools_tests.rs:548 Clippy warning filed as #3080.
