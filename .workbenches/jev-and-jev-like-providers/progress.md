# Progress

Updated: 2027-01-01

## Active unit

story-03 (`03-local-qwen-llamacpp-decision-provider`)

## Current step

Story 03 is implemented and verified with real `llama.cpp` compilation and live tests (`03-scenario-parity` 0 problems, `fmt`/`clippy -D warnings`/`testing-mock` exit 0, 13 live tests passed).
Committing Story 03 + `#[path]` removal, then applying upstream TypeSafe wire-parity fixes and running live `TYPESAFE_API_TOKEN` integration tests before Stories 04 and 05.

## Done

- Story 01 (`01-jev-decision-provider`): delivered (`834b6cf843c9e5bf5510030246d7cb20c0dc545f`).
- Story 02 (`02-cloudflare-clef-and-qwen-http-providers`): delivered (`b47d097f40b4b9fe1e7a9a2ad9b6b8dfef793823`).
- Story 03 (`03-local-qwen-llamacpp-decision-provider`): implemented `LlamaCppDecisionProvider`, `LlamaCppEngineExecutor`, Qwen/Clef GGUF presets, 6 acceptance tests, and 7 unit tests with real `--features llamacpp`.
- Removed `#[path = "../infra/fixtures/jev_decision.rs"]` by adding top-level `tests/jev_provider_integration.rs`.
- Audited `/Volumes/MacSSD/GitSources/src.typesafe` (`typesafe-sdk-python` v0.7.6).

## Next

- Commit, push, and verify Story 03 remote checkpoint.
- Apply upstream TypeSafe wire-parity fixes (`Noul` `criteria`, `NoulAnswer.noul`, `BoxAnswer.box` + nullable `confidence`, `Asset` `type`/`data_base64`, default model `jev-latest`, nullable `usage`) and run live `TYPESAFE_API_TOKEN` integration tests.
- Execute Story 04 (`agentic_v2`, `foundation_ai_agentrpc`, `_dst`) and Story 05 (`ewe_sandbox` deployment + guides).

## Blockers

- None.

## Last check report

- Check: story03-llamacpp-qwen-impl
- Result: pass
- Evidence: `03-scenario-parity` (0 problems), `fmt` (0), `clippy --features multi,llamacpp -- -D warnings` (0), `testing-mock` check (0), 13 live tests passed (6 acceptance, 7 unit).
