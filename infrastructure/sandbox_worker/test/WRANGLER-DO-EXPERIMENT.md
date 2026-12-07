# Wrangler container DO isolation experiment

_Date: 2026-12-02. Host: macOS on arm64, Docker on Linux arm64. Branch:
`experiment/wrangler-processes`, from master `7275757e7`._

## Definition

A container Durable Object (DO) is a Durable Object that starts a Docker
container. The local `wrangler dev` runtime has a limit: one DO may not perform
input/output for another DO in the same isolate. Issue #1409 tracks the limit.

## Setup

1. Build the static arm64 slave, because the local Docker is arm64:

   ```sh
   RUSTFLAGS="-C linker=rust-lld -C link-self-contained=yes" \
     cargo build -p foundation_sandbox --bin agent_sandbox --profile agent \
     --no-default-features --features slave,cli,control,firecracker \
     --target aarch64-unknown-linux-musl
   cp /Volumes/Outside/cargo-target/aarch64-unknown-linux-musl/agent/agent_sandbox \
     infrastructure/sandbox_worker/agent_sandbox
   ```

2. Build the Worker module:

   ```sh
   cd infrastructure/sandbox_worker
   worker-build --release
   ```

3. Write `.dev.vars` with `SANDBOX_TOKEN=test` and the `MODEL_*` keys.

4. Start one Worker:

   ```sh
   npx --yes wrangler@<version> dev --local --port <port> \
     --persist-to <state-dir> [--name <worker-name>]
   ```

5. Run the multi-DO test with the `dual-container` feature:

   ```sh
   EWE_SANDBOX_WORKER_URL=http://127.0.0.1:<port> \
   EWE_SANDBOX_WORKER_TOKEN=test \
   cargo test -p foundation_sandbox --features "testing cloudflare dual-container" \
     --profile uat e2e_cloudflare::e2e_cloudflare_two_sandboxes -- --nocapture
   ```

## Experiment A: a newer runtime

| Version | Second container DO | Cross-DO errors in the Worker log |
|---|---|---|
| 4.144.0 (pin) | fails | `ActorCacheInterface` |
| 4.168.0 | fails | 2 `ActorCacheInterface`, 1 `Monitor` |
| 4.170.0 | starts its own container | 0 |

On 4.168.0 the second create fails with `Cannot perform I/O on behalf of a
different Durable Object ... (I/O type: ActorCacheInterface)`. On 4.170.0, in a
fresh Worker with exactly two container DOs, that error does not appear and
both container DOs start a Docker container at the same time. The two-container
test then fails on the separate typed port rule: `the local Cloudflare container
runtime refused a port that another Durable Object made; the TCP port belongs
to the object that made it (issue #1221)`.

The full `sandbox-cloudflare` suite (`test/run.sh`) on 4.170.0 shows the limit
is not gone. The suite passes 17 tests with skips, but the same eight scenarios
skip on the cross-Durable-Object text, and the Worker log holds 28 cross-DO
errors (18 `ActorCacheInterface`, 10 `Monitor`). The first container test
(`e2e_cloudflare_acceptance`) passes; the next container test skips on the
storage delete of the earlier DO. The restart create also skips.

Result: 4.170.0 removes the limit for a fresh two-DO process. It does not remove
the storage-delete and monitor paths across the suite. #1409 is partly
improved, not fixed. The #1221 port rule remains.

## Experiment B: two concurrent processes

```sh
npx --yes wrangler@4.170.0 dev --local --port 8801 \
  --persist-to /tmp/exp-b1 --name exp-one
npx --yes wrangler@4.170.0 dev --local --port 8802 \
  --persist-to /tmp/exp-b2 --name exp-two
```

Both Workers answered the Probe with 200. The single-container route test
passed on both at the same time (1 passed each, 0.95 s). The Docker container
names carried the distinct Worker names:

- `workerd-62e607ee380268be-exp-one-SandboxDo-fa46...`
- `workerd-a82227192005a129-exp-two-SandboxDo-df5b...`

The container application name stays `ewe-sandbox` in both configurations, but
the runtime prefixes the Worker name, so the container names do not collide.
Each `--persist-to` directory holds its own `v3` state tree.

Two processes are two deployments. They cannot share DO routing or service
bindings. They run container scenarios in parallel; they do not test multi-DO
isolation in one Worker.

## Product suite on this host

`test/product.sh` cannot run on this arm64 host. Docker cannot resolve the
pinned donor and base image digests:

```
docker.io/library/ubuntu:24.04@sha256:5621...: not found
docker.io/cloudflare/sandbox:1.0.3@sha256:fc17...: not found
```

Docker also reports that the donor image is `linux/amd64`, not the host
`linux/arm64/v8`. The continuous integration `sandbox-cloudflare` job runs this
suite on an amd64 runner.

## The bump

`ci/sandbox.toml`, the root `package.json`, the example packages and the demo
docs now pin `wrangler` 4.170.0. `pnpm-lock.yaml` resolves `wrangler@4.170.0`.
That closes #1481 (one version for the workspace and the live proof).

## Recommendation for #1409

1. Keep the bump: 4.170.0 is the latest stable version and one version covers
   the workspace (rule 17).
2. Keep the skip rule for #1409. The full suite still hits the cross-DO
   storage-delete and monitor limit, even on 4.170.0.
3. Keep the #1221 port limit open. A two-container functional scenario still
   fails on 4.170.0.
4. A fresh process per scenario is valid only as a separate deployment. It is
   not a workaround for one Worker with two container DOs.
