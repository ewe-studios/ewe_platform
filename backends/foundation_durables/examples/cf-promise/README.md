# Durable Promise Workers on Cloudflare

This example deploys an authoritative durable promise server and dynamic worker Durable Objects (DOs) on Cloudflare Workers.

The full sandbox operator guide lives at [Deploy durable promise workers on Cloudflare](../../../foundation_sandbox/docs/guides/cloudflare/how-to-deploy-promise-workers-cloudflare.md).

## Architecture

- `PromiseServerDo` delegates to `foundation_durables::promises::PromiseServerDo` and stores promises, tasks, documents, and audit events in SQLite DO storage.
- `PromiseWorkerDo` delegates to `foundation_durables::promises::PromiseWorkerDo` and registers its `ActionRegistry` handlers (`process_order`, `validate_inventory`, and `charge_payment`) dynamically via `RegisterWorker`.
- The Worker entry delegates to `foundation_durables::promises::PromiseEdgeRouter`, which routes `/healthz`, `/v1/*`, and `/ewe.promise.v1.PromiseService/*` to `PromiseServerDo`, and routes `/workers/:worker_id/register`, `/workers/:worker_id/tick`, and `/workers/:worker_id/healthz` to `PromiseWorkerDo`.
- `PromiseEdgeRouter::new().with_workers(3)` automatically registers `worker-1`, `worker-2`, and `worker-3` on the first request.
- The `/workers/:worker_id/register` route remains available when you want to add extra workers dynamically.

## Prerequisites

- Install Rust with the `wasm32-unknown-unknown` target and `worker-build`.
- Register a personal Cloudflare control plane with `ewe_sandbox` (for example `--host cf-promises`).
- Export `CLOUDFLARE_API_TOKEN` with permissions to manage Cloudflare Workers and Durable Objects.
- For the Wrangler pathway, install `wrangler` and match the exact version from `wrangler --version` in `Sandboxfile.wrangler`.

## Deploy with the Foundation Cloudflare Deployer (`ewe/Cloudflare:0.5.0`)

`Sandboxfile` selects `FROM ewe/Cloudflare:0.5.0` and declares its Worker configuration inline without `wrangler.toml`:

```dockerfile
FROM ewe/Cloudflare:0.5.0
COMPATIBILITY_DATE 2025-05-01
MAIN build/worker/shim.mjs
BIND DO PROMISE_SERVER PromiseServerDo
BIND DO PROMISE_WORKERS PromiseWorkerDo
MIGRATE v1 sqlite PromiseServerDo PromiseWorkerDo
```

You can also store the same configuration in a separate Tom's Obvious Minimal Language (TOML) file inside the build context with `CONFIG`:

```dockerfile
FROM ewe/Cloudflare:0.5.0
CONFIG cloudflare.toml
```

An equivalent `cloudflare.toml` defines `main`, `compatibility_date`, `bindings`, and `migrations`:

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

Do not mix `CONFIG` with inline directives (`COMPATIBILITY_DATE`, `MAIN`, `BIND`, `MIGRATE`) in the same `Sandboxfile`.

```sh
cd backends/foundation_durables/examples/cf-promise
ewe_sandbox deploy --host cf-promises --name cf-promise .
```

## Deploy with Wrangler (`Cloudflare/wrangler`)

`wrangler.toml` is used strictly by the Wrangler pathway (`Sandboxfile.wrangler`).
Update `Sandboxfile.wrangler` to match your installed `wrangler --version` output, then deploy using that recipe.

```sh
cd backends/foundation_durables/examples/cf-promise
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

## Run the Native Client

Run the native client against the live Cloudflare Worker address:

```sh
cargo run --manifest-path backends/foundation_durables/examples/cf-promise/Cargo.toml \
  --bin client -- --url https://<your-worker>.workers.dev --order-id order-100
```

The first request triggers automatic registration of `worker-1`, `worker-2`, and `worker-3`.
The client creates `order-100`, waits for settlement across the worker Durable Objects, and prints the SQLite audit trail.

### Showcase Subcommands

The native client exposes five subcommands for durable promise features from Stories 8 through 16:

1. Create a recurring cron schedule that skips United States federal holidays (`HolidayCalendar::us_federal()`):

```sh
cargo run --manifest-path backends/foundation_durables/examples/cf-promise/Cargo.toml \
  --bin client -- --url https://<your-worker>.workers.dev schedule \
  --name daily-order-sync --cron "0 9 * * *" --timezone UTC
```

2. Create two chained promises in one `ancestry_group_id` and inspect `AncestrySnapshot`:

```sh
cargo run --manifest-path backends/foundation_durables/examples/cf-promise/Cargo.toml \
  --bin client -- --url https://<your-worker>.workers.dev ancestry \
  --group-id order-ancestry-group --prefix ancestry-order
```

3. Park an `await_external_trigger` task and wake it with `trigger_promise`:

```sh
cargo run --manifest-path backends/foundation_durables/examples/cf-promise/Cargo.toml \
  --bin client -- --url https://<your-worker>.workers.dev trigger \
  --root-id order-trigger-100 --trigger-payload webhook-approved --idempotency-key trigger-key-100
```

4. Query operational Dead-Letter Queue (DLQ) metrics (`get_operational_metrics`) and dead-letter records (`list_dead_letters`):

```sh
cargo run --manifest-path backends/foundation_durables/examples/cf-promise/Cargo.toml \
  --bin client -- --url https://<your-worker>.workers.dev metrics --limit 20
```

5. Attach a Content-Addressed Storage (CAS) document reference (`PromiseDocument::Cas(CasDocumentRef)`) to a promise:

```sh
cargo run --manifest-path backends/foundation_durables/examples/cf-promise/Cargo.toml \
  --bin client -- --url https://<your-worker>.workers.dev cas \
  --root-id order-cas-100 --content-type application/pdf
```

## Live Verification Status

- Verified live on Cloudflare Edge (29 December 2026) from Apple Silicon macOS using `ewe_sandbox deploy --host promise-demo --name cf-promise backends/foundation_durables/examples/cf-promise` (`FROM ewe/Cloudflare:0.5.0`).
- `GET /healthz` returns Hypertext Transfer Protocol (HTTP) 200 with `{"status":"ok"}`.
- `GET /v1/workers` lists `worker-1`, `worker-2`, and `worker-3` with distinct Edwards-curve Digital Signature Algorithm (Ed25519) public keys and capabilities (`charge_payment`, `process_order`, `validate_inventory`).
- The native client settles `order-100` to `Resolved` (`order_settled:order-100(inventory_ok:order-100,charged:order-100)`, `document_version=1`) across all three worker Durable Objects and reads all 10 SQLite audit events.

## Cleanup

Remove the deployed Worker and its Durable Object bindings:

```sh
ewe_sandbox stop --host cf-promises --name cf-promise
```
