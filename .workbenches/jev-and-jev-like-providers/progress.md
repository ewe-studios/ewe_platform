# Progress

Updated: 2027-01-01

## Active unit

All planned stories (01 through 05) are complete and verified.

## Current step

Story 05 (`05-ewe-sandbox-deployment-and-guides`) is complete and verified.
Committing and pushing Story 05, verifying remote state, and reporting the full delivery to the owner.

## Done

- Story 01 (`834b6cf8`): `DecisionProvider`, `DecisionModel`, `DecisionRouter`, `JevDecisionProvider`.
- Story 02 (`b47d097f`): Cloudflare Workers AI Clef (HTTP and typed `AiBinding`), `QwenJevProvider`, `MockDecisionProvider`.
- Story 03 (`aedb3063`): Local Qwen `llamacpp` decision provider + `#[path]` removal.
- Wire parity + live TypeSafe SystemOne API verification (`058e4ca0`): `jev-1.14.0` text + 320x320 PNG image live tests passed.
- Live Qwen2.5-1.5B-Instruct GGUF verification + 3 native `llamacpp.rs` bug fixes (`332ed903`).
- Story 04 (`91c95791`): `agentic_v2` decision support, `foundation_ai_agentrpc` `Decide` RPC + catalogs, and `foundation_ai_agentrpc_dst` DST tests (0 warnings, 5 acceptance + 7 DST tests passed).
- Story 05: `foundation_sandbox` `PresetStartup` decision manifest validation, `foundation_ai_agentrpc` `ServeModel` and Cloudflare `Binding::Ai` plan wiring, `decision_deployment_acceptance` (4 tests), `decision_deploy_plan_tests` (6 tests), and `how-to-deploy-decision-models.md` user guide.

## Next

- Ask the owner whether to close the stories and workbench with `letsagent story close` and `letsagent close`.

## Blockers

- None.

## Last check report

- Check: story05-sandbox-deploy-impl
- Result: pass
- Evidence: `03-scenario-parity` across all 5 feature files (`0 problems`), `fmt` (0), `clippy -D warnings` (0 on `foundation_sandbox` and `foundation_ai_agentrpc`), 4 `foundation_sandbox` acceptance tests + 6 `foundation_ai_agentrpc` deployment plan tests passed.
