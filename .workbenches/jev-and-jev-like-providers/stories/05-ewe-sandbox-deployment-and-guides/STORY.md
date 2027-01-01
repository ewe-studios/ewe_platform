---
status: completed
completed: 2027-01-01
---

# Deploy decision models across supported hosts with ewe_sandbox

## Product goals

- `../../GOAL.md#north-star`
- `../../GOAL.md#activities-across-the-stories`

## Context

`backends/foundation_sandbox/` (`ewe_sandbox`) validates `agent-serve.json` startup manifests via `PresetStartup` across Docker, Firecracker, Libkrun, CloudflareWorker, and CloudflareContainer.
`backends/foundation_ai_agentrpc/` parses `ServeManifest` in `src/cli/serve.rs` and builds Cloudflare Worker deployment plans in `src/cloudflare/plan.rs`.
Story 05 extends `PresetStartup`, `ServeManifest`, and `agent_rpc_plan` (`Binding::Ai`) for Jev, Cloudflare Clef (HTTP and binding), Qwen HTTP, and local Qwen `llamacpp` decision models, and adds the required sandbox user guide.

## Rust runtime

Valtron (confirmed by the owner on 2027-01-01).

## Owner's outcome

As an operator using `ewe_sandbox`, I want to declare and deploy Jev, Cloudflare Clef, Qwen HTTP, and local Qwen `llamacpp` decision models in `agent-serve.json` and Cloudflare Worker plans across all supported hosts, backed by a verified user guide.

## Start

An operator prepares an `agent-serve.json` manifest or Cloudflare `AgentRpcConfig` containing one or more decision models and deploys or starts the service via `ewe_sandbox`.

## Behaviours

- B1: `PresetStartup` accepts decision model kinds (`jev`, `workers-ai-clef`, `workers-ai-clef-binding`, `qwen-jev`, `llamacpp-decision`) alongside `api` and `gguf`, rejecting invalid kinds or missing required fields locally.
- B2: `ServeManifest` in `foundation_ai_agentrpc` parses decision model declarations strictly (`deny_unknown_fields`) without breaking existing `api` and `gguf` manifests.
- B3: `agent_rpc_plan` emits `Binding::Ai { name }` when `AgentRpcConfig.ai_binding` is set for Cloudflare Workers Clef deployments.
- B4: `backends/foundation_sandbox/docs/guides/how-to-deploy-decision-models.md` documents prerequisites, host matrix, commands, expected results, and cleanup and links from the sandbox guide index.

## End

Operators can configure and deploy decision models across Linux, macOS, Windows, and Cloudflare hosts via `ewe_sandbox` with passing acceptance tests, plan tests, and a verified user guide.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | decision-deployment-acceptance | after-feature | Executable `ewe_specs` acceptance tests pass for `PresetStartup`, `ServeManifest`, and Cloudflare `Binding::Ai` plan generation. |
| 02 | story-verification | after-story | Scenario parity, `fmt`, `clippy -D warnings`, live tests, and user guide link verification pass. |

## Authority and boundaries

- **Owned by Story 05**: `PresetStartup` manifest support, `ServeManifest` decision models, `agent_rpc_plan` `Binding::Ai`, acceptance/unit tests, and `how-to-deploy-decision-models.md`.
- **Outside Story 05**: Building or publishing remote container/Firecracker release artifacts to external registries.
