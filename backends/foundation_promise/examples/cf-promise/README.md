# Durable Promise Workers on Cloudflare

This example deploys an authoritative durable promise server and dynamic worker Durable Objects (DOs) on Cloudflare Workers.

The full sandbox operator guide lives at [Deploy durable promise workers on Cloudflare](../../../foundation_sandbox/docs/guides/how-to-deploy-promise-workers-cloudflare.md).

## Architecture

- `PromiseServerDo` delegates to `foundation_promise::PromiseServerDo` and stores promises, tasks, documents, and audit events in SQLite DO storage.
- `PromiseWorkerDo` delegates to `foundation_promise::PromiseWorkerDo` and registers its `ActionRegistry` handlers (`process_order`, `validate_inventory`, and `charge_payment`) dynamically via `RegisterWorker`.
- The Worker entry delegates to `foundation_promise::PromiseEdgeRouter`, which routes `/healthz`, `/v1/*`, and `/ewe.promise.v1.PromiseService/*` to `PromiseServerDo`, and routes `/workers/:worker_id/register`, `/workers/:worker_id/tick`, and `/workers/:worker_id/healthz` to `PromiseWorkerDo`.
- `PromiseEdgeRouter::new().with_workers(3)` automatically registers `worker-1`, `worker-2`, and `worker-3` on the first request.
- The `/workers/:worker_id/register` route remains available when you want to add extra workers dynamically.

## Prerequisites

- Install Rust with the `wasm32-unknown-unknown` target and `worker-build`.
- Register a personal Cloudflare control plane with `ewe_sandbox` (for example `--host cf-promises`).
- Export `CLOUDFLARE_API_TOKEN` with permissions to manage Cloudflare Workers and Durable Objects.
- For the Wrangler pathway, install `wrangler` and match the exact version from `wrangler --version` in `Sandboxfile.wrangler`.

## Deploy with the Foundation Cloudflare Deployer (`ewe/Cloudflare:0.5.0`)

`Sandboxfile` selects `FROM ewe/Cloudflare:0.5.0`.

```sh
cd backends/foundation_promise/examples/cf-promise
ewe_sandbox deploy --host cf-promises --name cf-promise .
```

## Deploy with Wrangler (`Cloudflare/wrangler`)

Update `Sandboxfile.wrangler` to match your installed `wrangler --version` output, then deploy using that recipe.

```sh
cd backends/foundation_promise/examples/cf-promise
cp Sandboxfile.wrangler Sandboxfile
ewe_sandbox deploy --host cf-promises --name cf-promise .
```

## Verify Dynamic Worker Registration and Execution

1. Check server health:

```sh
ewe_sandbox deploy fetch --host cf-promises --name cf-promise /healthz
```

2. Register any number of worker Durable Objects (for example `worker-1` through `worker-4`):

```sh
ewe_sandbox deploy fetch --host cf-promises --name cf-promise /workers/worker-1/register
ewe_sandbox deploy fetch --host cf-promises --name cf-promise /workers/worker-2/register
ewe_sandbox deploy fetch --host cf-promises --name cf-promise /workers/worker-3/register
ewe_sandbox deploy fetch --host cf-promises --name cf-promise /workers/worker-4/register
```

3. Verify registered capabilities on the promise server:

```sh
ewe_sandbox deploy fetch --host cf-promises --name cf-promise /v1/workers
```

4. Tick workers to poll and execute pending tasks, then inspect the audit trail:

```sh
ewe_sandbox deploy fetch --host cf-promises --name cf-promise /workers/worker-1/tick
ewe_sandbox deploy fetch --host cf-promises --name cf-promise /v1/audit
```

## Cleanup

Remove the deployed Worker and its Durable Object bindings:

```sh
ewe_sandbox stop --host cf-promises --name cf-promise
```
