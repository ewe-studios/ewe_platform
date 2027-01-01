# Progress

Updated: 2027-01-01

## Active unit

story-05 (`05-ewe-sandbox-deployment-and-guides`)

## Current step

Story 04 (`agentic_v2`, `foundation_ai_agentrpc`, `foundation_ai_agentrpc_dst`) is complete and verified.
Committing and pushing Story 04, then executing Story 05 (`ewe_sandbox` deployment manifests, Cloudflare `Binding::Ai` plan wiring, and user guide).

## Done

- Story 01 (`834b6cf8`): `DecisionProvider`, `DecisionModel`, `DecisionRouter`, `JevDecisionProvider`.
- Story 02 (`b47d097f`): Cloudflare Workers AI Clef (HTTP and typed `AiBinding`), `QwenJevProvider`, `MockDecisionProvider`.
- Story 03 (`aedb3063`): Local Qwen `llamacpp` decision provider + `#[path]` removal.
- Wire parity + live TypeSafe SystemOne API verification (`058e4ca0`): `jev-1.14.0` text + 320x320 PNG image live tests passed.
- Live Qwen2.5-1.5B-Instruct GGUF verification + 3 native `llamacpp.rs` bug fixes (`332ed903`).
- Story 04: `agentic_v2` decision support, `foundation_ai_agentrpc` `Decide` RPC + catalogs, and `foundation_ai_agentrpc_dst` DST tests (0 warnings, 5 acceptance + 7 DST tests passed).

## Next

- Commit, push, and verify Story 04 remote checkpoint.
- Implement and verify Story 05 (`ewe_sandbox` manifests, `ServeManifest`, Cloudflare `Binding::Ai` plan, and `how-to-deploy-decision-models.md`).

## Blockers

- None.

## Last check report

- Check: story04-agentic-agentrpc-impl
- Result: pass
- Evidence: `03-scenario-parity` (0 problems), `fmt` (0), `clippy -D warnings` (0 on `foundation_ai` and `foundation_ai_agentrpc_dst`), 5 acceptance tests + 7 DST tests passed.
