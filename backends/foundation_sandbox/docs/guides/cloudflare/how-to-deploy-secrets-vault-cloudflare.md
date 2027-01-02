# Deploy a secrets vault Worker on Cloudflare

Use this guide to deploy the `foundation_secrets` Worker (`VaultRegistryDo` and `SecretsVaultDo`) to a personal Cloudflare control plane with `ewe_sandbox`.

`ewe_sandbox` protects deployments behind Cloudflare Access by default, and `workers_dev = false` keeps the Worker private on Cloudflare.

The reusable Durable Object (`DO`) and Worker types (`VaultRegistryDo`, `SecretsVaultDo`, and `SecretsEdgeRouter`) live in `backends/foundation_secrets/src/worker/mod.rs` under the `worker` feature.
This layout matches `foundation_promise::worker`.
Any project crate that enables `foundation_secrets` with `features = ["worker"]` embeds its own per-project `DO` instances directly.

[backends/foundation_secrets/worker/](../../../../foundation_secrets/worker/src/lib.rs) is the thin deployable Worker crate that delegates straight to `foundation_secrets::worker`.
Deploying it directly creates your personal secret vault (for example `ewe-studios-dev`), never a shared multi-project secret store.

See the [Personal Cloudflare Vault Deployment Guide](../../../../foundation_secrets/docs/deploy-personal-vault-cloudflare.md) for the complete step-by-step operator walkthrough.
See the [Thinking and Deployment Guide](../../../../foundation_secrets/docs/thinking-and-deployment-guide.md) and the [foundation_secrets README](../../../../foundation_secrets/README.md) for per-project binding rules.

## Prerequisites

Run all commands on your local workstation (macOS or Linux) unless a step names Cloudflare Edge.

- Build or install the preview `ewe_sandbox` operator.
- Install Rust with the `wasm32-unknown-unknown` target and `worker-build`.
- Build the `foundation-secrets` Command-Line Interface (`CLI`) binary (`cargo build -p foundation_secrets --features cli --bin foundation-secrets`).
- Register a personal Cloudflare control plane (see [Run a Cloudflare sandbox](how-to-run-a-cloudflare-sandbox.md#reopen-a-personal-deployment)).
- Export `CLOUDFLARE_API_TOKEN` with permissions to read the Workers subdomain and manage Workers, `DO` instances, and Access apps.
- For the Wrangler pathway only, install `wrangler` and check its exact version with `wrangler --version`.

## Pathway A: Deploy with the Foundation Cloudflare Deployer

This pathway uses [Sandboxfile](../../../../foundation_secrets/worker/Sandboxfile) (`FROM ewe/Cloudflare:0.5.0`) and builds the Rust Worker locally with `worker-build`.
The default `Sandboxfile` declares the Worker settings inline and requires no `wrangler.toml`:

```dockerfile
FROM ewe/Cloudflare:0.5.0
COMPATIBILITY_DATE 2026-05-12
MAIN build/worker/shim.mjs
BIND DO VAULT_REGISTRY VaultRegistryDo
BIND DO SECRETS_VAULT SecretsVaultDo
MIGRATE v1 sqlite VaultRegistryDo SecretsVaultDo
```

Alternatively, replace the inline directives with `CONFIG cloudflare.toml` to load the same settings from a Tom's Obvious, Minimal Language (`TOML`) file.
Do not combine `CONFIG` with inline directives (`COMPATIBILITY_DATE`, `MAIN`, `BIND`, `MIGRATE`) in one `Sandboxfile`.

1. Enter `backends/foundation_secrets/worker` and deploy with `ewe_sandbox`:

```sh
cd backends/foundation_secrets/worker
ewe_sandbox deploy --host cf-secrets --name cf-secrets .
```

2. Confirm `ewe_sandbox` publishes `VaultRegistryDo` and `SecretsVaultDo` with SQLite migration `v1`.

## Configure Encrypted Worker Secrets

The deployed Worker reads these encrypted Worker secret bindings at runtime:

- `VAULT_OWNER_TOKEN`: Owner bearer token that authorizes vault creation, token minting, and audit reads.
- `VAULT_DEFAULT_KEK_HEX`: 32 random bytes (64 hexadecimal characters). The Worker derives one key per vault with Secure Hash Algorithm 256-bit (`SHA-256`).
- `VAULT_KEKS_JSON`: Optional JavaScript Object Notation (`JSON`) map of explicit `active` and `previous` Key Encryption Key (`KEK`) entries per vault.
- `VAULT_DEFAULT_KEK_ID`: Optional `KEK` identifier for keys derived from `VAULT_DEFAULT_KEK_HEX` (defaults to `"kek-default-v1"`).

Generate random values and upload them to the deployed Worker via standard input (`wrangler secret put <NAME> --name "<deployed-worker-name>"`).
Read the [Personal Cloudflare Vault Deployment Guide](../../../../foundation_secrets/docs/deploy-personal-vault-cloudflare.md#step-4-generate-and-set-encrypted-worker-secrets) for exact copyable commands.

## Pathway B: Deploy with Wrangler

This pathway uses [Sandboxfile.wrangler](../../../../foundation_secrets/worker/Sandboxfile.wrangler) (`FROM Cloudflare/wrangler:4.170.0`) together with [wrangler.toml](../../../../foundation_secrets/worker/wrangler.toml).
`wrangler.toml` sets `workers_dev = false`, zero D1 bindings, and SQLite `DO` migrations (`new_sqlite_classes = ["VaultRegistryDo", "SecretsVaultDo"]`).

1. Verify that the version in `Sandboxfile.wrangler` matches `wrangler --version`.
2. Copy `Sandboxfile.wrangler` over `Sandboxfile` and deploy:

```sh
cd backends/foundation_secrets/worker
cp Sandboxfile.wrangler Sandboxfile
ewe_sandbox deploy --host cf-secrets --name cf-secrets .
```

## Verify Health, Create `ewe-studios-dev`, and Copy `~/.userenv`

The `foundation-secrets` `CLI` connects over authenticated Hypertext Transfer Protocol Secure (`HTTPS`) with `--url`.
Export `VAULT_OWNER_TOKEN` (and `CF_ACCESS_CLIENT_ID`, `CF_ACCESS_CLIENT_SECRET`, or `CF_ACCESS_JWT` for Cloudflare Access-protected deployments) before running commands.

1. Check the vault Worker health endpoint on Cloudflare Edge:

```sh
ewe_sandbox deploy fetch --host cf-secrets --name cf-secrets /healthz
```

Expected output:

```json
{"status":"ok","mode":"durable_object_sqlite"}
```

2. Create your personal `ewe-studios-dev` vault with `--owner-token-env`:

```sh
foundation-secrets vault create \
  --url "https://<your-worker-host>" \
  --vault ewe-studios-dev \
  --environment dev \
  --kek-id kek-dev-v1 \
  --owner-token-env VAULT_OWNER_TOKEN \
  --cf-access-client-id "$CF_ACCESS_CLIENT_ID" \
  --cf-access-client-secret "$CF_ACCESS_CLIENT_SECRET"
```

3. Copy secrets from `~/.userenv` into `ewe-studios-dev` non-destructively:

```sh
foundation-secrets import-env \
  --file ~/.userenv \
  --vault ewe-studios-dev \
  --scope env \
  --emit-manifest secrets.toml \
  --url "https://<your-worker-host>" \
  --owner-token-env VAULT_OWNER_TOKEN \
  --cf-access-client-id "$CF_ACCESS_CLIENT_ID" \
  --cf-access-client-secret "$CF_ACCESS_CLIENT_SECRET"
```

4. Confirm `~/.userenv` stays intact on disk because `import-env` opens it read-only.
5. Run remote vault and manifest commands against `--url` as needed:

- Manage vaults with `vault list`, `vault copy`, and `vault audit`. Manage secrets with `vault put`, `vault get`, `vault bulk-put`, `vault delete`, and `vault list-secrets`.
- Pass `--token-env` for scoped service tokens or `--owner-token-env` for owner operations, plus `--cf-access-jwt` when using a JSON Web Token (`JWT`).
- Run local processes in memory with `foundation-secrets run` or emit deploy payloads with `foundation-secrets export`.

## Cleanup

On your local workstation, remove the deployed Worker:

```sh
ewe_sandbox stop --host cf-secrets --name cf-secrets
```

## Verification status

- Verified locally in Miniflare: [test_do_vault.mjs](../../../../foundation_secrets/worker/test_do_vault.mjs) passed `9 of 9` SQLite `DO` tests. It verifies Service Binding, External `DO` Binding, cross-vault denial, environment locks, owner audit, revocation, and independent `KEK` rotation.
- Verified locally in Rust: `cargo test -p foundation_secrets --features cli` passed `29 of 29` tests. The suite covers `CLI`, manifest, vault, redactor, and service checks.
- Verified locally in Miniflare: [test_service_binding.mjs](../../../../foundation_secrets/examples/cf-private-secrets-worker/test_service_binding.mjs) verifies the separate D1 Service-Binding example.
- Live `ewe_sandbox` deployment to Cloudflare Edge remains pending Wave 7 operator verification.
