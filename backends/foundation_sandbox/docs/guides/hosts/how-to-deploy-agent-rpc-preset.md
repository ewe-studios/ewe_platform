# Deploy the versioned agent preset

Use a preview operator and a staged release catalog that includes the agent service.
The preset starts the packaged agent with the manifest in your project.
Install the same verified catalog on the client and the execution host.
Use the installation command for Docker or Firecracker.
See [Install staged release artifacts](../release/how-to-install-staged-release-artifacts.md).

## Authorize startup on the execution host

Ask the project administrator to authorize the workload name and its declared credential references.
The administrator uses the active sandbox state directory on the execution host.
For a new installation, it is `$HOME/config/ewe_sandbox/state`.

In that directory, use the owner-only directory `workload-presets`.
Put the policy in `grants.json` and each credential in its own file under `secrets`.
Only the account that runs the control plane may access these directories and files.

This policy authorizes `assistant` to use the `MODEL` reference for OpenRouter.
It also authorizes the independent `INGRESS` reference for the service route.

```json
[
  {
    "name": "assistant",
    "model": {"provider": "openrouter", "base_url": null, "reference": "MODEL"},
    "ingress_secret": "INGRESS"
  }
]
```

Put the model provider's credential in `secrets/MODEL`.
Put an independent service bearer in `secrets/INGRESS`.
Keep the values out of the client project and the manifest.

## Deploy from the client

Create `agent-serve.json` in your project directory.

```json
{
  "bind": "0.0.0.0:7443",
  "state_dir": "agent-state",
  "token_policy": "ingress_bearer",
  "ingress_token_secret": "INGRESS",
  "model": {
    "kind": "api",
    "name": "assistant",
    "model_id": "provider/model",
    "provider": "openrouter",
    "api_key_secret": {"kind":"worker_secret","name":"MODEL"}
  }
}
```

Use the typed object for `api_key_secret`. See the
[model secret migration guide](../../../../foundation_ai_agentrpc/README.md#migrate-model-secret-references).

Replace `provider/model` with an approved model identifier.
If you declare a provider address, use the exact address in the policy.
On a remote host, use a provider address that the selected guest can reach.

```sh
ewe_sandbox deploy --host linux-host --name assistant --preset agent_rpc
```

The command reports the selected version, sandbox identifier, and a service address.
The service address uses the registered control plane's authenticated workload route.
A client can make agent requests through the `NamedHostClient::workload_fetch` library method.
Use the named workload and its registered host for the request.

To select an exact catalog version, add this `Sandboxfile` beside the manifest.

```text
FROM ewe/agent-rpc:0.0.5
```

```sh
ewe_sandbox deploy --host linux-host --name assistant .
```

The host checks the requested credential references before it accepts the upload.
A missing or unauthorized reference leaves an existing service available.

## Stop the service

```sh
ewe_sandbox stop --host linux-host --name assistant
ewe_sandbox list --host linux-host
```

The stopped workload no longer appears in the list.

## Deploy the preset on a registered Cloudflare project

Use a registered Cloudflare project deployment.
See [Register project deployments](../../../../../docs/sandbox.md#register-project-deployments).
Install the release that holds the `cloudflareworker` preset.
The release assets include the Worker modules archive and the digest-pinned image.

Set the account token in the shell that runs the task.

```sh
export CLOUDFLARE_API_TOKEN="$(cat /path/to/cloudflare-api-token)"
```

Run the project deployment task with the preset selector and the modules archive.

```sh
cargo run -- tasks deploy preview \
  --preset agent_rpc \
  --preset-form worker \
  --preset-modules /path/to/agent-rpc-worker.tar.gz \
  --token-file /path/to/preview.token
```

The task reads the installed release catalog.
Use `--preset-catalog` to select another catalog file.
The task verifies the modules archive digest before it contacts Cloudflare.
A digest mismatch stops the command with no upload.
The task uses the pinned registry image from the catalog.
Do not pass `--guest-image` with a preset.

The task keeps the project plan bindings, migrations, routes, and secret references.
Declare each model credential as a Worker secret reference in `src/tasks/deploy.rs`.
Set the matching environment variable in the task shell, for example `MODEL_API_KEY`.
The task sends the value to the deployment secret store.
The value never enters the plan or the Worker modules archive.

For the `cloudflarecontainer` preset, select the container form.
The container image carries the program.
The project still supplies the Worker bundle with `--worker-main` or `--wrangler-output`.

```sh
cargo run -- tasks deploy preview \
  --preset agent_rpc \
  --preset-form container \
  --worker-main build/index.js \
  --token-file /path/to/preview.token
```

Read the confirmed address with `agent_sandbox deploy project address preview --project example`.
