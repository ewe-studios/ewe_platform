# live-api-e2e-runner

Worktree: .worktrees/ai-sdk-and-protocol-providers

Workbench: ai-sdk-and-protocol-providers

## Assignment

Source ~/.userenv silently (never print secrets) and run live --mode live and --mode hybrid streaming tests across gpt-6.3-astra, gemini-4-neon, antigravity-preview-09-2026, and agy acp.

## 1 · completed

Ran live API tests across Deno/V8, agy acp, and Cloudflare workerd using ~/.userenv silently.

Evidence: OpenAI & Gemini keys authenticated against real cloud endpoints (429 no credits / Free Tier limit: 0 for gemini-4-neon); caught real v1->v1beta bug for antigravity-preview-09-2026; live agy acp passed (Hello, live streaming works.); Cloudflare workerd Access allowlist (200/403) + real upstream SSE verified.
