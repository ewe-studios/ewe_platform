# example-env-inspector

Worktree: .worktrees/ai-sdk-and-protocol-providers

Workbench: ai-sdk-and-protocol-providers

## Assignment

Inspect local gemini/codex/claude CLI flags, env key presence (no secret reads), and example conventions

## 1 · completed

Inspected PATH harnesses (codex 0.180.0, claude 2.1.358, gemini absent), confirmed OPENAI_API_KEY/GEMINI_API_KEY unset in shell, and checked hello_openai.rs example conventions.

Evidence: Read-only inspection with zero credential reads; hello_openai.rs uses #[valtron] async fn main().
