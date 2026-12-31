# antigravity-acp-and-example-builder

Worktree: .worktrees/ai-sdk-and-protocol-providers

Workbench: ai-sdk-and-protocol-providers

## Assignment

Add AcpHarnessKind::Antigravity (agy acp) with full real ACP wire support, add gpt-6.3-astra and gemini-4-neon defaults, and run live streaming proofs for both agy acp and embedded Deno SDK runner.

## 1 · completed

Implemented AcpHarnessKind::Antigravity (agy acp), @google/genai Interactions API streaming for antigravity-preview-09-2026, top flagship model defaults (gpt-6.3-astra, gemini-4-neon, gemini-4-neon-high), and removed all mock demo code from chatgpt_and_gemini_live.rs.

Evidence: 43 foundation_ai tests, 11/11 miniflare workerd tests, sdk_integration + compliance_router_e2e, wasm32, clippy -D warnings, and live agy acp streaming (gemini-4-neon-high) all passed.
