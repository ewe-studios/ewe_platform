# Deploy durable promise workers on Cloudflare

Use this guide to deploy the `cf-promise` durable promise server and dynamic worker Durable Objects (DOs) to a personal Cloudflare control plane.

The example source lives in [cf-promise](../../../foundation_promise/examples/cf-promise/README.md).

## Prerequisites

Run all commands on your local workstation (macOS or Linux) unless a step names Cloudflare Edge.

- Build or install the preview `ewe_sandbox` operator.
- Install Rust with the `wasm32-unknown-unknown` target and `worker-build`.
- Register a personal Cloudflare control plane (see [Run a Cloudflare sandbox](how-to-run-a-cloudflare-sandbox.md#reopen-a-personal-deployment)).
- Export `CLOUDFLARE_API_TOKEN` with permissions to read the Workers subdomain and publish or delete Workers and Durable Objects.
- For the Wrangler pathway only, install `wrangler` and check its exact version with `wrangler --version`.

## Pathway A: Deploy with the Foundation Cloudflare Deployer

This pathway uses `Sandboxfile` (`FROM ewe/Cloudflare:0.5.0`) and builds the Rust Worker locally with `worker-build`.

1. On your local workstation, enter the example directory and deploy:

```sh
cd backends/foundation_promise/examples/cf-promise
ewe_sandbox deploy --host cf-promises --name cf-promise .
```

2. Confirm `ewe_sandbox` publishes both `PromiseServerDo` and `PromiseWorkerDo` with SQLite migration `v1`.

## Pathway B: Deploy with Wrangler

This pathway uses `Sandboxfile.wrangler` (`FROM Cloudflare/wrangler:4.170.0`).

1. On your local workstation, verify that the version in `Sandboxfile.wrangler` matches `wrangler --version`.
2. Activate the Wrangler recipe and deploy:

```sh
cd backends/foundation_promise/examples/cf-promise
cp Sandboxfile.wrangler Sandboxfile
ewe_sandbox deploy --host cf-promises --name cf-promise .
```

## Verify Promise Server and Dynamic Workers

1. Check the promise server health endpoint on Cloudflare Edge:

```sh
ewe_sandbox deploy fetch --host cf-promises --name cf-promise /healthz
```

Expected output:

```json
{"status":"ok"}
```

2. Register worker Durable Objects (`worker-1` through `worker-4`) dynamically with the promise server on Cloudflare Edge:

```sh
ewe_sandbox deploy fetch --host cf-promises --name cf-promise /workers/worker-1/register
ewe_sandbox deploy fetch --host cf-promises --name cf-promise /workers/worker-2/register
ewe_sandbox deploy fetch --host cf-promises --name cf-promise /workers/worker-3/register
ewe_sandbox deploy fetch --host cf-promises --name cf-promise /workers/worker-4/register
```

Expected output for each worker: JSON containing `"worker_id"` and `"registration"` with `process_order`, `validate_inventory`, and `charge_payment`.

3. List active worker capabilities recorded by the promise server on Cloudflare Edge:

```sh
ewe_sandbox deploy fetch --host cf-promises --name cf-promise /v1/workers
```

Expected output: JSON listing the active worker registrations.

4. Tick a worker Durable Object to poll and run a pending task, then inspect the audit log on Cloudflare Edge:

```sh
ewe_sandbox deploy fetch --host cf-promises --name cf-promise /workers/worker-1/tick
ewe_sandbox deploy fetch --host cf-promises --name cf-promise /v1/audit
```

Expected output: JSON showing whether a task executed and the recorded promise and task audit events.

## Cleanup

On your local workstation, remove the deployed Worker:

```sh
ewe_sandbox stop --host cf-promises --name cf-promise
```

## Verification status

- Verified on Apple Silicon macOS: `foundation_promise` (`worker` and `wasm-client` features) and `cf-promise` compile cleanly for `wasm32-unknown-unknown`.
- Verified on Apple Silicon macOS: `worker-build` `0.8.7` builds the release bundle (`build/index.js`, `build/index_bg.wasm`, and `build/worker/shim.mjs`) cleanly in offline mode.
- Verified on Apple Silicon macOS: `foundation_sandbox` test `project_snapshot_forwards_durable_object_bindings_and_migrations` confirms `wrangler.toml` Durable Object bindings and `new_sqlite_classes` migrations forward into `PreparedWorkloadModules` and pass `DeploymentPlan` validation.
- Verified on Apple Silicon macOS: `ewe_sandbox` compiles with `--features deploy-cloudflare-cli` and `foundation_ci check-lockfiles` passes across all 46 tracked manifests.
- Pending live hosted verification: this Mac has no registered personal Cloudflare control plane (`ewe_sandbox hosts` lists only `dark-tower`), `wrangler` is not installed locally, and the unsandboxed live Cloudflare publish prompt timed out waiting for approval.
