# Feature: Deploy decision models across supported hosts with ewe_sandbox

## Context

`ewe_sandbox` starts `ai_agentrpc` presets using `agent-serve.json` across native hosts (Linux Firecracker, Libkrun, Docker; macOS Libkrun, Docker Kiri; Windows Docker) and Cloudflare hosts (Cloudflare Workers and Cloudflare Containers).
Decision models require manifest declarations for TypeSafe Jev, Cloudflare Clef HTTP, Cloudflare Clef Workers AI binding, Qwen Jev HTTP, and local Qwen `llamacpp` models, plus a Cloudflare `AI` binding in the Worker deployment plan and a sandbox user guide.

## Scenarios

```gherkin
Feature: Deploy decision models across supported hosts with ewe_sandbox

  Rule: PresetStartup validates decision model declarations across all supported hosts

    Scenario: PresetStartup accepts Jev, Cloudflare Clef, Qwen HTTP, and local Qwen llamacpp decision models
      Given an agent-serve manifest declaring Jev, Cloudflare Clef HTTP, Cloudflare Clef binding, Qwen HTTP, and local Qwen llamacpp decision models
      When PresetStartup reads and validates the manifest
      Then PresetStartup succeeds and preserves every declared decision model and required secret binding

    Scenario: PresetStartup rejects unsupported model kinds or missing required decision fields
      Given an agent-serve manifest with an unknown model kind or missing required path or secret for a decision model
      When PresetStartup reads and validates the manifest
      Then PresetStartup fails with a typed validation error

  Rule: Cloudflare deployment plans emit the Workers AI binding for Clef decision models

    Scenario: Cloudflare AgentRpc deployment plan includes the AI binding when configured
      Given a Cloudflare AgentRpc deployment configuration with an AI binding name enabled
      When the deployment planner generates the Cloudflare Worker plan
      Then the plan includes the configured AI binding alongside existing bindings

    Scenario: Cloudflare AgentRpc deployment plan omits the AI binding when not configured
      Given a Cloudflare AgentRpc deployment configuration with no AI binding configured
      When the deployment planner generates the Cloudflare Worker plan
      Then the plan contains no AI binding and preserves existing bindings
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Validate preset startup manifest | Entity verb | `PresetStartup::read` parses `agent-serve.json`. | Accepts valid decision model kinds and rejects unknown kinds or missing fields. |
| Parse serve manifest | Entity verb | `ai_agentrpc serve` loads `ServeManifest`. | Deserializes decision models strictly (`deny_unknown_fields`). |
| Build Cloudflare deployment plan | Behaviour verb | `agent_rpc_plan` builds a Worker `DeploymentPlan`. | Emits `Binding::Ai { name }` when `ai_binding` is configured. |

## Scope

### Inside

- `backends/foundation_sandbox/src/shared/preset_startup.rs`.
- `backends/foundation_ai_agentrpc/src/cli/serve.rs` and `src/cloudflare/plan.rs`.
- `backends/foundation_sandbox/docs/guides/how-to-deploy-decision-models.md` and guide index link.
- Acceptance and unit tests in `backends/foundation_sandbox/tests/` and `backends/foundation_ai_agentrpc/tests/`.

### Outside

- Pushing container images or Firecracker root filesystems to remote registries.

## Laws

| ID | Kind | Law |
| --- | --- | --- |
| L1 | Linkage | Every decision model kind accepted by `PresetStartup` is accepted by `ServeManifest` with matching field names. |
| L2 | Ordering | Invalid model kinds or missing required fields fail during manifest read before guest startup. |
| L3 | Conservation | Existing `api` and `gguf` manifests and Cloudflare plans without `ai_binding` behave identically. |

## Invariants

- I1: The sandbox executable boundary (`ewe_sandbox` and `ewe_sandbox_slave` only) remains unchanged.
- I2: Every documented workflow has a matching user guide at `backends/foundation_sandbox/docs/guides/how-to-deploy-decision-models.md` linked from the guide index.
