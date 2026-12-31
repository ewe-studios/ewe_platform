# example-app-builder

Worktree: .worktrees/ai-sdk-and-protocol-providers

Workbench: ai-sdk-and-protocol-providers

## Assignment

Build and run chatgpt_and_gemini_live example app in foundation_ai_js_providers supporting live SDK, local V8 demo, and ACP CLI modes

## 1 · completed

Built and verified chatgpt_and_gemini_live example app in foundation_ai_js_providers supporting live SDK, local V8 demo, and ACP CLI modes.

Evidence: cargo fmt --check, clippy --no-deps --all-targets -D warnings (default + --no-default-features), wasm32-unknown-unknown, --help, --mode demo (real openai 59ms + @google/genai 38ms inside embedded V8), compliance_router_e2e all exit 0; zero sleeps.
