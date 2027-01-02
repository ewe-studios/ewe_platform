# foundation_secrets — Isolated Named Secret Vaults and Runtime Injection

## Overview

`foundation_secrets` is a portable encrypted secret vault crate.
It compiles on native operating systems and WebAssembly (`Wasm`) targets such as Cloudflare Workers.

Each environment uses its own isolated named vault, its own Structured Query Language (`SQL`) table, and its own Key Encryption Key (`KEK`).
You resolve secret-free manifests in memory without writing `.env` files to disk.

## Key capabilities

- **Isolated named vaults**: [`SecretVaultManager`](./src/vault.rs) creates a `secret_vault_<safe_name>` table and a separate `KEK` sealer set per [`VaultName`](./src/vault.rs).
- **Authenticated encryption**: [`SecretVault`](./src/vault.rs) binds Associated Data (`AAD`) to `foundation_secrets:v2:{vault}:{scope}:{name}:{version}` and enforces vault environment locks.
- **Informational secret tags**: [`SecretVault::put_secret_with_tags`](./src/vault.rs) attaches optional tags for filtering. Tags never replace separate environment vaults.
- **Key custody and envelope encryption**: [`KekSource`](./src/kek.rs) loads native or `WebCrypto` keys. [`EnvelopeSealer`](./src/kms.rs) wraps Data Encryption Keys (`DEK`) in a remote Key Management Service (`KMS`).
- **Independent key rotation**: [`VaultMigration`](./src/migration.rs) rotates one vault across `KEK` identifiers in checkpointed batches without touching sibling vaults.
- **Vault-scoped access control**: [`TokenPolicyStore`](./src/access.rs) binds each token to one vault, enforces `All` or `Selected` scopes, and revokes empty allowlists.
- **Owner-only audit stream**: [`SecretAuditStream`](./src/audit_stream.rs) logs every vault, secret, and token event with the vault name for owner-only reads.
- **Secret-free manifests and redaction**: [`SecretManifest`](./src/manifest.rs) parses YAML Ain't Markup Language (`YAML`) and Tom's Obvious, Minimal Language (`TOML`) files into [`ResolvedEnv`](./src/manifest.rs). [`StreamingRedactor`](./src/redactor.rs) scrubs output streams.
- **Private Service-Binding dispatcher**: [`SecretsServiceHandler`](./src/service.rs) serves `/internal/vaults*` JavaScript Object Notation (`JSON`) routes with zero public routes.
- **Reusable SQLite Durable Objects (`DO`s)**: [`worker`](./src/worker/mod.rs) provides `VaultRegistryDo`, `SecretsVaultDo`, and `SecretsEdgeRouter` under the `worker` feature.

## Per-project isolation and reusable Worker module

**Do not share one account-wide secrets vault across multiple projects.**

Each project embeds its own scoped `DO` pair (`VaultRegistryDo` and per-vault `SecretsVaultDo`) directly in its own Worker crate.
Declare `foundation_secrets = { ..., features = ["worker"] }` to embed those types, matching [`foundation_promise::worker`](../foundation_promise/src/worker/mod.rs).

Even on the same Cloudflare account, Project A and Project B share zero `DO` namespaces, zero `KEK` keys, and zero Service Bindings.

The [`worker/`](./worker/src/lib.rs) directory contains the thin deployable Worker crate for `foundation_secrets`.
It ships with [`Sandboxfile`](./worker/Sandboxfile) (`FROM ewe/Cloudflare:0.5.0`), [`Sandboxfile.wrangler`](./worker/Sandboxfile.wrangler), and [`wrangler.toml`](./worker/wrangler.toml) (`workers_dev = false`, zero D1 bindings, SQLite `DO` migrations).
Its entry point delegates straight to `foundation_secrets::worker`.

Deploying `backends/foundation_secrets/worker/` with `ewe_sandbox` creates the owner's personal secret vault (for example `ewe-studios-dev`), never a shared multi-project store.
`ewe_sandbox` protects deployments behind Cloudflare Access by default, and `workers_dev = false` keeps the Worker private on Cloudflare.

The crate forbids runtime multi-vault pull because cross-vault token access breaks isolation between shared and environment secrets.
Keep shared template secrets in one personal or template vault, then copy keys with `foundation-secrets vault copy --from-vault <source> --to-vault <target>`.

## `foundation-secrets` CLI workflow

Build the Command-Line Interface (`CLI`) binary with `cargo build -p foundation_secrets --features cli --bin foundation-secrets`.
The remote client (`--url`) connects over Hypertext Transfer Protocol Secure (`HTTPS`).

- Authenticate with bearer tokens (`--owner-token-env`, `--token-env`, `--owner-token`, `--token`).
- Pass Cloudflare Access headers with `--cf-access-client-id` (`CF_ACCESS_CLIENT_ID`), `--cf-access-client-secret` (`CF_ACCESS_CLIENT_SECRET`), and `--cf-access-jwt` (`CF_ACCESS_JWT`).
- Run `vault create`, `vault list`, `vault put`, `vault get`, `vault bulk-put`, `vault copy`, `vault delete`, `vault list-secrets`, and `vault audit`.
- Run `import-env`, `export`, `run`, and `manifest check`.

## Quick links

- Read the [Personal Cloudflare Vault Deployment Guide](./docs/deploy-personal-vault-cloudflare.md) for step-by-step operator setup, secret bindings, `ewe-studios-dev` creation, and `~/.userenv` import.
- Read the [Thinking and Deployment Guide](./docs/thinking-and-deployment-guide.md) for boundary-injection design, `CLI` workflows, platform playbooks, and incident runbooks.
- Read the [Production Guide](./docs/production-guide.md) for deployment modes, named vaults, manifests, key rotation, audit inspection, and security checks.
- Read the [Cloudflare Secrets Vault Sandbox Guide](../foundation_sandbox/docs/guides/cloudflare/how-to-deploy-secrets-vault-cloudflare.md) to deploy `backends/foundation_secrets/worker/` with `ewe_sandbox` and copy `~/.userenv` non-destructively.
- Inspect the thin Worker crate in [worker/src/lib.rs](./worker/src/lib.rs), [worker/Sandboxfile](./worker/Sandboxfile), [worker/wrangler.toml](./worker/wrangler.toml), and [test_do_vault.mjs](./worker/test_do_vault.mjs).
- Inspect the D1 Service-Binding example in [cf-private-secrets-worker/src/lib.rs](./examples/cf-private-secrets-worker/src/lib.rs), [wrangler.toml](./examples/cf-private-secrets-worker/wrangler.toml), and [test_service_binding.mjs](./examples/cf-private-secrets-worker/test_service_binding.mjs).

## Cargo features

| Feature | Purpose | Target |
| :--- | :--- | :--- |
| `default` | Enables core vault, manifest, policy, audit, and redactor modules | Native and `Wasm` |
| `cli` | Enables [`cli`](./src/cli.rs) and the `foundation-secrets` binary using `clap`, Turso, and `HTTPS` | Native only |
| `wasm` | Enables the WebAssembly portable build profile | `wasm32` |
| `wasm-kek` | Enables non-extractable `WebCrypto` Advanced Encryption Standard Galois/Counter Mode (`AES-GCM`) sealing | `wasm32` |
| `worker` | Enables reusable [`VaultRegistryDo`, `SecretsVaultDo`, and `SecretsEdgeRouter`](./src/worker/mod.rs) with SQLite `DO` storage | `wasm32` |
| `testing` | Enables `FixedKek` and `FakeKms` test helpers | Tests only |
