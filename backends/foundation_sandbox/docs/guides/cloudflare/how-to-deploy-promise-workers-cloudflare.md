# Deploy durable promise workers on Cloudflare

Use this guide to deploy the `cf-promise` durable promise server and dynamic worker Durable Objects (DOs) to a personal Cloudflare control plane.

The example source lives in [cf-promise](../../../../foundation_durables/examples/cf-promise/README.md).

## Prerequisites

Run all commands on your local workstation (macOS or Linux) unless a step names Cloudflare Edge.

- Build or install the preview `ewe_sandbox` operator.
- Install Rust with the `wasm32-unknown-unknown` target and `worker-build`.
- Register a personal Cloudflare control plane (see [Run a Cloudflare sandbox](how-to-run-a-cloudflare-sandbox.md#reopen-a-personal-deployment)).
- Export `CLOUDFLARE_API_TOKEN` with permissions to read the Workers subdomain and publish or delete Workers and Durable Objects.
- For the Wrangler pathway only, install `wrangler` and check its exact version with `wrangler --version`.

## Pathway A: Deploy with the Foundation Cloudflare Deployer

This pathway uses `Sandboxfile` (`FROM ewe/Cloudflare:0.5.0`) and builds the Rust Worker locally with `worker-build`.
The default `Sandboxfile` declares the Worker settings inline and does not require `wrangler.toml`:

```dockerfile
FROM ewe/Cloudflare:0.5.0
COMPATIBILITY_DATE 2025-05-01
MAIN build/worker/shim.mjs
BIND DO PROMISE_SERVER PromiseServerDo
BIND DO PROMISE_WORKERS PromiseWorkerDo
MIGRATE v1 sqlite PromiseServerDo PromiseWorkerDo
```

Alternatively, replace the inline directives with `CONFIG cloudflare.toml` to load the same settings from a Tom's Obvious Minimal Language (TOML) file inside the project directory:

```toml
main = "build/worker/shim.mjs"
compatibility_date = "2025-05-01"

[[bindings]]
durable_object = { name = "PROMISE_SERVER", class_name = "PromiseServerDo" }

[[bindings]]
durable_object = { name = "PROMISE_WORKERS", class_name = "PromiseWorkerDo" }

[[migrations]]
tag = "v1"
new_sqlite_classes = ["PromiseServerDo", "PromiseWorkerDo"]
```

Do not combine `CONFIG` with inline directives (`COMPATIBILITY_DATE`, `MAIN`, `BIND`, `MIGRATE`) in one `Sandboxfile`.

1. On your local workstation, enter the example directory and deploy:

```sh
cd backends/foundation_durables/examples/cf-promise
ewe_sandbox deploy --host cf-promises --name cf-promise .
```

2. Confirm `ewe_sandbox` publishes both `PromiseServerDo` and `PromiseWorkerDo` with SQLite migration `v1`.

## Pathway B: Deploy with Wrangler

This pathway uses `Sandboxfile.wrangler` (`FROM Cloudflare/wrangler:4.170.0`) together with `wrangler.toml`.

1. On your local workstation, verify that the version in `Sandboxfile.wrangler` matches `wrangler --version`.
2. Activate the Wrangler recipe and deploy:

```sh
cd backends/foundation_durables/examples/cf-promise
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

- Verified on Apple Silicon macOS (29 December 2026): `foundation_durables` (`worker` and `wasm-client` features) and `cf-promise` compile cleanly for `wasm32-unknown-unknown`.
- Verified on Apple Silicon macOS (29 December 2026): `ewe_sandbox` (`--features deploy-cloudflare-cli,native-lan`) deploys a personal Cloudflare control plane (`example-cf`) and registers the local alias `promise-demo`.
- Verified live on Cloudflare Edge (29 December 2026): `ewe_sandbox deploy --host promise-demo --name cf-promise backends/foundation_durables/examples/cf-promise` builds the 4.7 MB WebAssembly bundle via `FROM ewe/Cloudflare:0.5.0`, publishes `PromiseServerDo` and `PromiseWorkerDo` with SQLite migration `v1`, and returns the live `workers.dev` endpoint.
- Verified live on Cloudflare Edge (29 December 2026): `GET /healthz` returns Hypertext Transfer Protocol (HTTP) 200 with `{"status":"ok"}`.
- Verified live on Cloudflare Edge (29 December 2026): the native `cf-promise` client (`cargo run --offline --manifest-path backends/foundation_durables/examples/cf-promise/Cargo.toml --bin client -- --url <live-url> --order-id order-100`) executes `process_order` across three distinct worker Durable Objects (`worker-1`, `worker-2`, `worker-3`), settles to `Resolved` with `order_settled:order-100(inventory_ok:order-100,charged:order-100)` and `document_version=1`, and returns a 10-event SQLite audit trail.
- Verified live on Cloudflare Edge (29 December 2026): `GET /v1/workers` lists all three automatically registered worker Durable Objects (`worker-1`, `worker-2`, `worker-3`) with distinct Edwards-curve Digital Signature Algorithm (Ed25519) public keys and capabilities (`charge_payment`, `process_order`, `validate_inventory`).
- Verified on Apple Silicon macOS: `foundation_sandbox` test `project_snapshot_forwards_durable_object_bindings_and_migrations` confirms `wrangler.toml` Durable Object bindings and `new_sqlite_classes` migrations forward into `PreparedWorkloadModules` and pass `DeploymentPlan` validation.
