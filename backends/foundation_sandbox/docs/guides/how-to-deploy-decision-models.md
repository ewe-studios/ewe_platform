# Deploy decision models with ewe_sandbox

This guide shows how to declare and deploy System One decision models with `ewe_sandbox`.
It covers TypeSafe Jev, Cloudflare Workers Artificial Intelligence (AI) Clef, Qwen Hypertext Transfer Protocol (HTTP), and local Qwen `llama.cpp` models.

## Prerequisites

Install the `ewe_sandbox` operator on your control host.
Install a verified release catalog that includes the `agent_rpc` preset.
See [Install staged release artifacts](release/how-to-install-staged-release-artifacts.md) and
[Deploy the versioned agent preset](hosts/how-to-deploy-agent-rpc-preset.md).

Create the required provider credentials in the host secret store or Cloudflare secret store.
Keep secret values out of `agent-serve.json` and out of source control.

## Supported host matrix

| Target host | Driver or runtime | Supported decision model kinds |
| --- | --- | --- |
| Linux | Firecracker, Libkrun, Docker | `jev`, `workers-ai-clef`, `qwen-jev`, `llamacpp-decision` |
| macOS | Libkrun, Docker (Kiri) | `jev`, `workers-ai-clef`, `qwen-jev`, `llamacpp-decision` |
| Windows | Docker, Cloudflare remote deployment | `jev`, `workers-ai-clef`, `qwen-jev`, `llamacpp-decision` |
| Cloudflare | Cloudflare Workers, Cloudflare Containers | `jev`, `workers-ai-clef`, `workers-ai-clef-binding`, `qwen-jev` |

On macOS, use Kiri for local Docker containers.
Do not use OrbStack.

## Declare a decision model in agent-serve.json

Place `agent-serve.json` in your project directory on the control host.
Choose one model block below that matches your provider.

### TypeSafe Jev

```json
{
  "bind": "0.0.0.0:7443",
  "state_dir": "agent-state",
  "token_policy": "ingress_bearer",
  "ingress_token_secret": "INGRESS",
  "model": {
    "kind": "jev",
    "id": "jev-mini",
    "api_key_secret": "JEV_API_KEY"
  }
}
```

### Cloudflare Workers AI Clef over HTTP

```json
{
  "bind": "0.0.0.0:7443",
  "state_dir": "agent-state",
  "token_policy": "ingress_bearer",
  "ingress_token_secret": "INGRESS",
  "model": {
    "kind": "workers-ai-clef",
    "id": "@cf/cloudflare/clef-flash",
    "account_id_secret": "CF_ACCOUNT_ID",
    "api_token_secret": "CF_API_TOKEN"
  }
}
```

### Cloudflare Workers AI Clef through a Worker binding

Use `workers-ai-clef-binding` on Cloudflare Workers with an `AI` binding configured in the deployment plan.

```json
{
  "bind": "0.0.0.0:7443",
  "state_dir": "agent-state",
  "token_policy": "ingress_bearer",
  "ingress_token_secret": "INGRESS",
  "model": {
    "kind": "workers-ai-clef-binding",
    "id": "@cf/cloudflare/clef-flash",
    "binding": "AI"
  }
}
```

### Qwen Jev-compatible HTTP endpoint

```json
{
  "bind": "0.0.0.0:7443",
  "state_dir": "agent-state",
  "token_policy": "ingress_bearer",
  "ingress_token_secret": "INGRESS",
  "model": {
    "kind": "qwen-jev",
    "id": "qwen-decision-local",
    "base_url": "http://127.0.0.1:8081",
    "endpoint_path": "/v1/decisions",
    "api_key_secret": "QWEN_API_KEY"
  }
}
```

### Local Qwen llama.cpp decision model

```json
{
  "bind": "0.0.0.0:7443",
  "state_dir": "agent-state",
  "token_policy": "ingress_bearer",
  "ingress_token_secret": "INGRESS",
  "model": {
    "kind": "llamacpp-decision",
    "id": "qwen-decision-gguf",
    "path": "/models/qwen-decision.gguf",
    "vision_enabled": false
  }
}
```

## Deploy to a registered native host

Run the deployment command from your project directory on Linux, macOS, or Windows.

```sh
ewe_sandbox deploy --host linux-host --name decision-agent --preset agent_rpc
```

Expected result:

- `ewe_sandbox` validates `agent-serve.json` before upload.
- An unknown model kind or missing required secret or path fails locally with an invalid specification error.
- A valid manifest deploys the workload and prints the sandbox identifier and authenticated service address.

## Deploy to a registered Cloudflare project

Configure `AgentRpcConfig.ai_binding = Some("AI".to_string())` when the Worker uses `workers-ai-clef-binding`.
Set the Cloudflare API token in your shell on the control host.

```sh
export CLOUDFLARE_API_TOKEN="$(cat /path/to/cloudflare-api-token)"
ewe_sandbox deploy --host cf-host --name decision-agent --preset agent_rpc
```

Expected result:

- The Cloudflare deployment plan includes `Binding::Ai { name: "AI" }` alongside Durable Object, D1, and R2 bindings.
- When `ai_binding` is `None`, the deployment plan omits `Binding::Ai` and keeps all existing bindings.

## Clean up

Stop the deployed decision workload and confirm removal from the host list.

```sh
ewe_sandbox stop --host linux-host --name decision-agent
ewe_sandbox list --host linux-host
```

For a Cloudflare deployment, run the same stop and list commands against `cf-host`.

Expected result:

- `decision-agent` no longer appears in the host workload list.

## Verification record

- **Platform**: Apple Silicon macOS (host verification) for `PresetStartup`, `ServeManifest`, and Cloudflare `DeploymentPlan` checks.
- **Automated acceptance tests**: [decision_deployment_acceptance.rs](../../tests/decision_deployment_acceptance.rs) and [decision_deploy_plan_tests.rs](../../../foundation_ai_agentrpc/tests/decision_deploy_plan_tests.rs).
- **Result**: `PresetStartup` accepts all five decision model kinds, rejects unknown kinds and missing required fields, `ServeManifest` parses all five decision model kinds with strict unknown-field rejection, and `agent_rpc_plan` emits or omits `Binding::Ai` according to `ai_binding`.
- **Remaining live evidence**: Live remote Cloudflare Worker publication and multi-host container release artifact rollout require staged release credentials.
