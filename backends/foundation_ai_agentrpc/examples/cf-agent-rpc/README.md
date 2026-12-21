# cf-agent-rpc

`agent-rpc` on Cloudflare Workers. One Worker serves the Connect surface; one
Durable Object (DO) holds each instance; D1 holds the trust store and the
instance index; R2 holds the history archive of a destroyed instance.

The crate is the thin platform glue of spec 83 feature 05, task T21. The logic
lives in `foundation_ai_agentrpc::host::worker`; this crate builds the host once
per isolate and forwards each DO call to `AgentInstanceObject`.

## Build and run

The crate is its own workspace root, like the other Cloudflare examples.

```bash
cargo install worker-build
worker-build --release
npx wrangler dev --local
```

`worker-build` runs the `build.command` in `wrangler.toml`. A plain
`cargo check --target wasm32-unknown-unknown` proves the crate compiles; it
does not run the Worker.

## Configuration

Every setting is a Worker var or binding:

| Name | Kind | Meaning |
|---|---|---|
| `AGENT_RPC_PUBLIC_URL` | var | The public base URL; the audience of a bearer secret |
| `AGENT_RPC_MODELS` | var | JSON list of remote models with [typed secret references](../../README.md#migrate-model-secret-references) |
| `AGENT_RPC_SECRET_PUBLIC_KEYS` | var | JSON list of the public keys that verify bearer secrets |
| `AGENT_RPC_CORS_ORIGINS` | var | The exact origins that a browser may call from |
| `AGENT_RPC_DB` | D1 binding | The trust store and the instance index |
| `AGENT_INSTANCES` | DO binding | One `AgentInstance` for each instance |
| `AGENT_RPC_ARCHIVE` | R2 binding | The history archive of a destroyed instance |

A model provider key is a Worker secret, never a var:
`npx wrangler secret put WORKERS_AI_API_TOKEN`.

## Routes

The Worker serves the Connect path `/ewe.agent_rpc.v1.AgentService/<Method>` and
answers a Cross-Origin Resource Sharing (CORS) preflight for a configured
origin. It removes every incoming `ewe-forwarded-*` header before it checks the
caller, so a forged header has no effect.

`DestroyInstance` uploads the session history to R2 as gzip JSON lines, then
deletes the DO storage. A failed upload keeps the storage and reports
`UNAVAILABLE`.

## Verify two owners with the same instance name

Build the example with `worker-build --release` from this directory.
Use a private directory for three fixture files.

| File | Contents |
| --- | --- |
| `public.json` | Public keys for the local Worker's signed-secret verifier. |
| `owner-a` | A signed Agent RPC access secret for the first test owner. |
| `owner-b` | A signed Agent RPC access secret for the second test owner. |

Set the audience of both fixture secrets to `https://agents.fixture.invalid`.
Use separate test identities. Use keys that belong to the fixture.
Set `CF_AGENT_RPC_FIXTURE_DIR` to that directory and `EWE_WRANGLER_BIN` to the Wrangler executable.
Run this command from the workspace root.

```sh
node backends/foundation_ai_agentrpc/examples/cf-agent-rpc/test/owner-isolation.mjs
```

The fixture starts a local Worker with a model stub. Both creates must succeed.
The model stub checks each owner's prompt history, and the fixture checks that both records are removed.
The command fails if either fixture identity is missing.

The local reset regression also creates the same instance name for separate signed fixture owners.
The reset hook accepts `x-ewe-instance-scope` when the name belongs to more than one owner.
An unscoped request still works when exactly one owner holds the name.
The hook requires the `AGENT_RPC_TEST_RESET` variable.

Run the regression on a machine with Wrangler and `worker-build` on its path.

```sh
cargo test --locked -p foundation_toolings --features cf-worker-tests --test cf_examples cf_agent_rpc_serves_connect
```

The fixture gives each run separate local database and object storage state.
It checks each owner's instance after reset, destroys both instances, and removes the local state.

## Upgrade the instance index

Keep the existing D1 and Durable Object bindings when deploying a Worker that migrates the index.
Back up the existing database and prevent the older Worker revision from writing during the upgrade.
The new Worker applies the index migration on its first request. A later restart verifies the same version.
Each migrated record keeps its original object address. A new record uses a scoped address.

The oldest Worker held some session settings in memory.
Its index and stored object data remain available after migration.
A cold object can restore sessions only from data that the older Worker persisted.

Build the Worker on the test machine. Set `EWE_WRANGLER_BIN` to the pinned Wrangler JavaScript entry file.
Run the local regression from this directory.

```sh
worker-build --release --no-opt
node test/worker-persistence.mjs
```

The test checks the composite and scoped index layouts and a fresh database.
It also verifies the additive claim token migration and injects failures in reservation cleanup and metadata updates.
Both failures reach the caller. The test checks that the original reservation or accepted instance stays available.
It restarts the Worker with the same local storage. A registered client remains valid and a revoked credential stays rejected.
The fixture removes the local database and object storage on exit.

## Verify model continuation after disconnect

Run this check from the example directory on the local test machine.
Set `EWE_WRANGLER_BIN` to the pinned Wrangler JavaScript entry file.

```sh
worker-build --release --no-opt -- --locked
node test/model-continuation.mjs
```

To use an existing Worker build, set `EWE_AGENT_WORKER_BUILD` to its directory.
The fixture enables continuation and uses a local model response and a generated test credential.
It disconnects after the first text and checks that the next turn receives one complete answer in its history.
The fixture destroys the instance and removes its local storage.

## Verify Workers AI over Connect and gRPC-Web

Use a disposable Worker with a Workers AI model and its own instance store.
Use a signed fixture access credential for that Worker's public URL.
Supply these settings through the environment. Keep the credential out of the repository.

| Setting | Value |
| --- | --- |
| `CF_AGENT_RPC_URL` | The fixture Worker's base URL. |
| `CF_AGENT_RPC_TOKEN` | The fixture owner's access credential. |
| `CF_AGENT_RPC_MODEL` | The declared Workers AI model name. |
| `CF_AGENT_RPC_EXPECTED_TEXT` | Optional exact text from a deterministic model fixture. |

Run from the workspace root.

```sh
cargo test --locked --profile uat -p foundation_ai_agentrpc --features testing --test mod \
  workers_ai_streams_over_connect_and_grpc_web -- --ignored --nocapture
```

The test checks nonempty text, one Done event, and the terminal status for each protocol.
It destroys each instance after the turn. Remove the disposable Worker and its resources after the check.
