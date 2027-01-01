# The sandbox Cloudflare Worker

See the [operator how-to](../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md) for direct commands and expected results.

The Worker of the foundation sandbox platform (spec 77 feature 08) exports these Durable Object (DO) classes.

| Class | Purpose |
|---|---|
| `SandboxDo` | One sandbox. It holds the control plane and one container. |
| `AlternateSandboxDo` | An optional sandbox class with a separately configured image. |
| `SandboxIndexDo` | One DO named `index`. It holds the list of sandboxes. |
| `AgentDo` | One agent instance. It serves the agent remote procedure call (RPC) service. |

The Worker entry checks the bearer token, reads the request body under the
message cap, routes the call, and forwards it to the DO. The response streams,
so an `Exec` frame reaches the caller before the command ends.

The agent service uses the `AGENT_RUNTIME` binding. It accepts
`GetCapabilities`, `CreateInstance`, and `ChatStream` on the agent RPC paths.
The `SANDBOX_TOKEN` authorizes calls as the principal in
`AGENT_RPC_LOCAL_PRINCIPAL`.

**`List` is a view.** An entry is removed when its sandbox stops, and when a
call to that sandbox answers `NotFound`. An entry of a sandbox that ended while
nobody called it stays until the first call to it. `List` therefore means
"sandboxes that were not seen to end".

## Deploy

The native Rust command uses `FoundationCloudflareDeployer::deploy` with the generated Cloudflare client.
Its injected image publisher uses [foundation_deployment_docker](../../backends/foundation_deployment_docker).
It needs a reachable Docker Engine and access to the account's registry.
See the [operator guide](../../docs/sandbox.md#deploy-a-cloudflare-control-plane) for the credentials and command.

Prepare a Worker bundle and guest image on the build host.
Build this Worker with the version of `worker-build` in [ci/sandbox.toml](../../ci/sandbox.toml).
Stage a static Linux AMD64 guest as `agent_sandbox` next to this directory's Dockerfile.
Use the [guest build instructions](../../docs/sandbox.md#build-or-supply-the-linux-guest-command).

```bash
cd infrastructure/sandbox_worker
worker-build --release
docker build --platform linux/amd64 --tag ewe-sandbox-worker:local .
```

Keep all files that `build/index.js` imports next to the entry module.
Provide `build/index.js` and the Engine image tag to the deployment command.
The command publishes the image and verifies the running control plane.
This deploy path configures the sandbox service. Configure agent model bindings separately when you use the agent service.

### Deploy with Wrangler

From the repository root, install Node and the Wrangler and Worker build tool
versions pinned in [ci/sandbox.toml](../../ci/sandbox.toml). Use the installed
Wrangler executable for the following steps. Set `token_file` to the absolute
path of the protected bearer token file.

```bash
mise run sandbox:worker-image
wrangler deploy --config infrastructure/sandbox_worker/wrangler.toml
wrangler secret put SANDBOX_TOKEN --config infrastructure/sandbox_worker/wrangler.toml < "$token_file"
```

The secret file holds the sandbox service bearer token. See the
[operator guide](../../docs/sandbox.md#connect-to-cloudflare) for the protected
client file and the create, exec, and stop commands. The
[deployed deadline proof](../../specifications/completed/77-foundation-platform-sandbox/progress.md)
uses a temporary Wrangler deployment and verifies resource removal afterward.

`wrangler.toml` is a view of the deployment plan. The plan is the source of
truth.

## Local run

`wrangler dev` needs a `.dev.vars` file with the token and the model settings.
The file is in `.gitignore`.

```bash
SANDBOX_TOKEN=test
AGENT_RPC_PUBLIC_URL=http://127.0.0.1:8787
AGENT_RPC_LOCAL_PRINCIPAL=local-tests
AGENT_RPC_MODELS='[{"name":"fake","provider":"openrouter","model_id":"fake","base_url":"http://127.0.0.1:8799","api_key_secret":{"kind":"worker_secret","name":"MODEL_API_KEY"}}]'
MODEL_API_KEY=test
```

`test/run.sh` writes this file, starts `wrangler dev` and the local fake model
server, and runs the end-to-end tests. `--keep-running` leaves the Worker up.

On a deployed Worker, set `AGENT_RPC_PUBLIC_URL` to its public URL.
Set `AGENT_RPC_LOCAL_PRINCIPAL` to identify the user of its agent instance.
To serve Workers AI, set `AGENT_RPC_BINDING_MODEL` to the provider model name.
To serve OpenRouter, set `AGENT_RPC_MODELS` and add the named key as a secret.
See the [model secret migration guide](../../backends/foundation_ai_agentrpc/README.md#migrate-model-secret-references).

The v2 migration changes the class name and preserves its storage.
The agent service uses its own SQL tables in that storage.

The mixed demo previously stored agent rows in a sandbox object. At its first
agent call, the new object copies those rows over a private binding. The copy
includes the owner's instance records, session documents and memory. It
retains the source data. A failed copy can retry before the service starts.
The sandbox object runs one code version at a time. If it still runs the old
code, the first copy attempt can fail. The agent object retries on the next call.
See [Durable Object code updates](https://developers.cloudflare.com/durable-objects/deployments/durable-objects-code-updates/).

The local `test/run.sh` suite checks the copy and restarts the local Durable
Object storage. On the build machine, build the Worker with
`worker-build --release`. Set `EWE_WRANGLER_BIN` to the Wrangler JavaScript entry
file for the version in `ci/sandbox.toml`. Run the check from this directory.

```sh
node test/agent_migration.mjs
node test/agent_migration.mjs build --legacy-delivery-table
```

Both runs check that one delivery column exists before and after a restart.
The second run starts with an instance table that lacks the column.
Each run removes its temporary storage.

## Limits

`max_instances = 10` is the most sandboxes this Worker can have at one time. It
is a starting value: change it in `wrangler.toml` and in
`DeploymentPlan::sandbox_worker`. A `Create` above it fails in
`container.start`, and the caller gets `SubstrateApi`.

`instance_type = "lite"` sets the CPU and the memory of each sandbox.
The sandbox request must specify one virtual central processing unit (vCPU).
The instance type sets the machine resources.

## Verify that the stream deadline stops a command

Set `SANDBOX_STREAM_MAX_DURATION_SECONDS` under `[vars]` in the test Worker configuration.
The default is one hour. The maximum is the Worker's signed 32-bit millisecond timer limit.
For this check, choose eight seconds and deploy a temporary Worker with the standard sandbox image.
Set `EWE_SANDBOX_WORKER_TOKEN` to the temporary Worker's bearer token in your shell.

```bash
infrastructure/sandbox_worker/test/run.sh --stream-cap --url "$WORKER_URL"
```

The test checks the deadline error and that the guest removes the original process.
It runs a second command in the same guest and stops the guest if a check fails.
Delete the temporary Worker when the check finishes.

See the [operator guide](../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-the-command-deadline-and-sandbox-lifetime) for the sandbox lifetime and local result.


### Verify personal workload authority locally

Build the Worker with `worker-build --release --no-opt`.
Set `EWE_WRANGLER_BIN` to the JavaScript entry file of your pinned Wrangler installation.
Run `node test/access-workload.mjs` on the build machine.
The test checks token and Access bindings before it opens storage.
It rejects an incomplete identity and a fingerprint from a different Worker.
It then signs test assertions for two local applications.
Both Workers stage the same workload name. Cross-project activation and forged authority fail.
The fixture closes both local Workers when it exits.

[Named workload operator guide](../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md)

## Use two pinned container images

The Worker exports `AlternateSandboxDo` for projects that need a second image.
Keep the existing class and migration history. Bind `SANDBOX_ALTERNATE` to `AlternateSandboxDo`.
Add the alternate class in the next migration. Give its container application a unique name.
Set both container image references to their full registry references with digests.
Set `SANDBOX_PRIMARY_IMAGE` and `SANDBOX_ALTERNATE_IMAGE` to the same references you use in the container entries.
Use distinct digests for the two classes. The default configuration uses one image named `sandbox`.

Use the matching reference in Create. Keep both bindings and image variables while the corresponding sandboxes exist.
Scoped calls use the index to find the class of each alternate sandbox.
The index retains the class assignment after Stop so a retry reaches the same class.

See the [operator guide](../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-two-pinned-container-classes).
