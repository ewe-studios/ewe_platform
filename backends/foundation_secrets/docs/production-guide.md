# foundation_secrets Production Guide

## Glossary

| Term | Meaning |
| :--- | :--- |
| Associated Data (`AAD`) | Unencrypted context bytes authenticated together with a ciphertext blob |
| Authenticated Encryption with Associated Data (`AEAD`) | Cipher mode that protects confidentiality and integrity of payload and metadata |
| Command-Line Interface (`CLI`) | Terminal tool that runs commands for builds, secrets, and deployments |
| Continuous Integration (`CI`) | Automated build and test pipeline triggered on code changes |
| Data Encryption Key (`DEK`) | Per-record symmetric key wrapped by a remote key service |
| Durable Object (`DO`) | Stateful Cloudflare Workers runtime object with private storage |
| Hypertext Transfer Protocol (`HTTP`) | Request and response protocol used across internal Service Bindings |
| Hypertext Transfer Protocol Secure (`HTTPS`) | Encrypted HTTP transport used for remote CLI vault operations |
| JavaScript Object Notation (`JSON`) | Structured text format used for internal request and response bodies |
| JSON Web Token (`JWT`) | Signed assertion token passed in Cloudflare Access request headers |
| Key Encryption Key (`KEK`) | Master symmetric key that seals vault secrets or wraps record keys |
| Key Management Service (`KMS`) | External service that wraps and unwraps keys without exposing master keys |
| Secure Hash Algorithm 256-bit (`SHA-256`) | Cryptographic digest used to hash bearer tokens before storage |
| Structured Query Language (`SQL`) | Relational database language used by SQLite, Turso, and Cloudflare D1 |
| Tom's Obvious, Minimal Language (`TOML`) | Configuration file format used for secret-free manifests and `wrangler.toml` |
| WebAssembly (`Wasm`) | Portable binary target used by Cloudflare Workers |
| YAML Ain't Markup Language (`YAML`) | Indentation-based configuration file format used for secret-free manifests |

---

## Architecture

`foundation_secrets` isolates each environment inside its own named vault.
Every named vault has a separate `SQL` table and a separate `KEK` sealer set.

Workloads never read `.env` files from disk.
The private Worker sets `workers_dev = false` and exposes zero public routes outside `/healthz`.

```mermaid
flowchart LR
  Caller["Worker or Durable Object"] -->|"Service or External DO Binding"| Edge["SecretsEdgeRouter (workers_dev = false)"]
  Edge -->|"Vault Registry"| Registry["VaultRegistryDo (SQLite DO)"]
  Edge -->|"Isolated Per-Vault Route"| VaultDo["SecretsVaultDo (SQLite DO per VaultName)"]
  VaultDo -->|"SecretsServiceHandler"| Manager["SecretVaultManager + SqlAuditStream"]
  Cli["foundation-secrets CLI"] -->|"Authenticated HTTPS (--url)"| Edge
  Cli -->|"Parse TOML or YAML"| Manifest["SecretManifest"]
  Manifest -->|"to_wrangler_bulk_json()"| Wrangler["wrangler secret bulk (stdin)"]
  Manifest -->|"iter_secret_pairs()"| PutSecret["Cloudflare put_secret (secret_text)"]
  Manifest -->|"resolve_env_in_memory()"| Child["Child Process (apply_to_command + StreamingRedactor)"]
```

*Caption: Isolated per-vault SQLite Durable Objects over private bindings and deploy-time or local in-memory injection paths.*

### Per-project Durable Object (DO) isolation

**Do not share one account-wide secrets vault across multiple projects.**

The reusable Cloudflare `DO` and Worker types (`VaultRegistryDo`, `SecretsVaultDo`, and `SecretsEdgeRouter`) live directly in [`src/worker/mod.rs`](../src/worker/mod.rs) under the `worker` feature.
This structure matches [`foundation_promise::worker`](../../foundation_promise/src/worker/mod.rs).

Any project crate that depends on `foundation_secrets` with `features = ["worker"]` embeds its own per-project `DO` pair directly in its crate.
That deployment holds only that project's vaults (`<project>-dev`, `<project>-staging`, and `<project>-prod`) and its own `KEK` keys.

Even on the same Cloudflare account, Project A and Project B share zero `DO` namespaces, zero `KEK` keys, and zero Service Bindings.

[`backends/foundation_secrets/worker/`](../worker/src/lib.rs) is the thin deployable Worker crate with [`Sandboxfile`](../worker/Sandboxfile) (`FROM ewe/Cloudflare:0.5.0`), [`Sandboxfile.wrangler`](../worker/Sandboxfile.wrangler), and [`wrangler.toml`](../worker/wrangler.toml).
It sets `workers_dev = false`, zero D1 bindings, and SQLite `DO` migrations, and delegates straight to `foundation_secrets::worker`.
Deploying `backends/foundation_secrets/worker/` with `ewe_sandbox` creates the owner's personal secret vault (for example `ewe-studios-dev`), never a shared multi-project store.
`ewe_sandbox` protects deployments behind Cloudflare Access by default, and `workers_dev = false` keeps the Worker private on Cloudflare.

---

## Isolated named vaults per environment

Use one named vault for each environment, such as `acme-dev` and `acme-prod`.

### Validation and separate SQL tables

- `VaultName::new` accepts 1 to 63 bytes.
- The first byte must be a lowercase letter (`[a-z]`).
- Remaining bytes must match `[a-z0-9_-]`.
- `VaultName::sql_table_name` maps `acme-prod` to `secret_vault_acme_prod`.
- `SqlSecretVaultStore::create_vault` registers the vault in `secret_vaults` and creates its dedicated `secret_vault_<safe_name>` table.
- Colliding table names (such as `acme-prod` and `acme_prod`) fail closed with `SecretsError::VaultAlreadyExists`.

### Cryptographic vault binding and environment locks

- `secret_aad` binds every ciphertext to `foundation_secrets:v2:{vault}:{scope}:{name}:{version}`.
- Copying a row between vault tables fails `AEAD` verification even if two vaults share a key.
- Set `environment` on each vault record (for example `"dev"` on `acme-dev` and `"prod"` on `acme-prod`).
- Resolving `--env dev` against a vault locked to `"prod"` fails closed with `SecretsError::EnvironmentMismatch` (`403 Forbidden`).

### Informational secret tags

You can pass optional `tags` when storing secrets and filter `GET /internal/vaults/:vault/secrets/:scope?tag=<tag>`.
Tags are organizational metadata only. Never use tags in place of separate named vaults for environment isolation.

---

## Choosing an injection mode

Select the injection mode that matches your runtime host and secret rotation requirement.

| Mode | When to use | API entry points | Disk exposure |
| :--- | :--- | :--- | :--- |
| Local or `CI` child process | Running local services or test runners | `resolve_env_in_memory`, `apply_to_command`, `spawn_command_with_injected_env`, `StreamingRedactor` | Zero `.env` files on disk |
| Deploy-time Cloudflare injection | Pushing static Worker environment secrets at deploy | `SecretManifest::parse_toml`, `SecretManifest::parse_yaml`, `ResolvedEnv::to_wrangler_bulk_json`, `ResolvedEnv::iter_secret_pairs` | Zero `.env` files on disk |
| Runtime Service or `DO` Binding | Dynamic secret fetch or live rotation in Workers or `DO`s | `resolve_route_path`, `build_resolve_request_json`, `parse_resolve_response_json`, `SecretsEdgeRouter`, `SecretsVaultDo` | Zero plaintext secrets in `wrangler.toml` |

### Mode 1: Local and CI process injection

1. Parse the secret-free manifest with `SecretManifest::parse_toml` or `SecretManifest::parse_yaml`.
2. Call `SecretManifest::resolve_for_env` to verify the target `VaultName` for the environment.
3. Call `resolve_env_in_memory` or `resolve_env_in_memory_as_owner` against the opened `SecretVault`.
4. Pass the returned zeroizing `ResolvedEnv` to `apply_to_command` or `spawn_command_with_injected_env`.
5. Register every resolved secret with `StreamingRedactor::register_secret` before streaming child output.
6. Push stdout and stderr chunks through `StreamingRedactor::push_chunk` and call `StreamingRedactor::finish` at end-of-stream.

`StreamingRedactor` defaults (`RedactorConfig::default()`) keep up to 256 overlap bytes across chunks.
It also scrubs unregistered tokens with Shannon entropy at or above 4.2 bits per byte and minimum length 24 bytes.

### Mode 2: Deploy-time Cloudflare secret injection

1. Parse the manifest and resolve `ResolvedEnv` in memory for the target environment.
2. Call `ResolvedEnv::to_wrangler_bulk_json()` for Wrangler `CLI` deployments.
3. Pipe the returned `Zeroizing<String>` `JSON` payload into `wrangler secret bulk` over standard input (`stdin`).
4. Iterate `ResolvedEnv::iter_secret_pairs()` for automated Cloudflare deployer pipelines.
5. Upload each `(name, value)` pair through `DeployHost::put_secret` in [host.rs](../../cloudflare/deployment/src/deploy/host.rs) without logging values.

### Mode 3: Runtime Worker or Durable Object Binding

Use a Service Binding or External `DO` Binding when Workers must receive rotated secrets without redeploying.

1. Keep the vault Worker private with `workers_dev = false` and zero public routes.
2. Bind the project's secrets Worker or `SecretsVaultDo` in the caller Worker `wrangler.toml` (Pattern A or Pattern B below).
3. Store one vault-scoped `ewesec_` bearer token in the caller Worker as a Cloudflare Worker secret.
4. Resolve the plan with `manifest.resolve_for_env("prod")` to obtain `plan.vault`.
5. Build the path with `resolve_route_path(&plan.vault)` and the body with `build_resolve_request_json(&manifest, "prod")`.
6. Send `POST https://internal` plus the route path with `Authorization: Bearer <token>`.
7. Parse the response body with `parse_resolve_response_json(&body)` into zeroizing memory.

### Binding Workers and DOs Inside One Project

Workers and `DO` instances inside one project obtain handles to that project's `SecretsVaultDo` through Pattern A or Pattern B.

```mermaid
flowchart LR
  subgraph ProjectA["Project A Scope (Zero Cross-Project Access)"]
    WorkerA1["Co-Located Worker (Pattern A)"] -->|"BIND DO SECRETS_VAULT"| VaultDoA["Project A SecretsVaultDo"]
    WorkerA2["Sibling Worker (Pattern B)"] -->|"Service Binding (env.SECRETS)"| SecretsWorkerA["Project A Secrets Worker"]
    SecretsWorkerA -->|"Internal DO Stub"| VaultDoA
    WorkerA2 -.->|"External DO Binding (script_name)"| VaultDoA
  end
  subgraph ProjectB["Project B Scope (Separate Namespace and KEK)"]
    WorkerB["Project B Worker"] -->|"Isolated Project B Binding"| VaultDoB["Project B SecretsVaultDo"]
  end
```

*Caption: Workers inside Project A reach Project A's SecretsVaultDo through co-located or cross-worker bindings while Project B stays isolated.*

#### Pattern A: Co-located DO Binding (same Worker)

1. Declare `VaultRegistryDo` and `SecretsVaultDo` bindings in `Sandboxfile` or `wrangler.toml` inside your project crate:

```dockerfile
BIND DO VAULT_REGISTRY VaultRegistryDo
BIND DO SECRETS_VAULT SecretsVaultDo
MIGRATE v1 sqlite VaultRegistryDo SecretsVaultDo
```

```toml
[[durable_objects.bindings]]
name = "SECRETS_VAULT"
class_name = "SecretsVaultDo"
```

2. Open the per-vault `DO` stub from the handler or sibling `DO`:

```rust
let stub = env
    .durable_object("SECRETS_VAULT")?
    .id_from_name("acme-prod")?
    .get_stub()?;
```

3. Send `POST https://internal/internal/vaults/acme-prod/secrets/resolve` with the caller's narrow `Selected`-scope token.

#### Pattern B: Cross-Worker Binding (separate private secrets Worker in the same project)

1. Bind the project's private secrets Worker with a **Service Binding** in `wrangler.toml`:

```toml
[[services]]
binding = "SECRETS"
service = "<project>-secrets"
```

```rust
let res = env
    .service("SECRETS")?
    .fetch(
        "https://internal/internal/vaults/acme-prod/secrets/resolve",
        init,
    )
    .await?;
```

2. Or bind directly to the project's `SecretsVaultDo` with an **External DO Binding**:

```toml
[[durable_objects.bindings]]
name = "SECRETS_VAULT"
class_name = "SecretsVaultDo"
script_name = "<project>-secrets"
```

```rust
let stub = env
    .durable_object("SECRETS_VAULT")?
    .id_from_name("acme-prod")?
    .get_stub()?;
```

Never bind Project B to Project A's `service` or `script_name`.

---

## `foundation-secrets` CLI remote and local commands

Build the `CLI` binary with `cargo build -p foundation_secrets --features cli --bin foundation-secrets`.
Every database or vault command targets either a local SQLite/Turso file (`--db`) or a deployed Worker (`--url` over `HTTPS`).

- Authenticate remote `--url` requests with `--owner-token-env`, `--token-env`, `--owner-token`, or `--token`.
- Supply Cloudflare Access headers for `ewe_sandbox` deployments via `--cf-access-client-id` (`CF_ACCESS_CLIENT_ID`), `--cf-access-client-secret` (`CF_ACCESS_CLIENT_SECRET`), and `--cf-access-jwt` (`CF_ACCESS_JWT`).
- Manage vaults and secrets with `vault create`, `vault list`, `vault put`, `vault get`, `vault bulk-put`, `vault copy`, `vault delete`, `vault list-secrets`, and `vault audit`.
- Copy shell `.env` or `JSON` files read-only with `import-env`, validate manifests with `manifest check`, emit payloads with `export`, and run child commands with `run`.

---

## Secret-free manifest examples

Manifests map environment variable names to `<scope>/<name>` paths and never hold secret values.
Every environment must resolve to a valid `VaultName`.

Declare `vault` inside each environment section or as a top-level default.
Shared keys in `shared` always resolve from the selected environment's vault.

Missing vault names fail closed with `SecretsError::MissingVaultName`.
Missing secrets fail closed with `SecretsError::MissingMappedSecret` and leak zero partial values.

### `secrets.toml`

Copy this structure from [secrets.toml](../examples/cf-private-secrets-worker/secrets.toml):

```toml
[shared]
API_URL = "shared/api_url"
SIGNING_KEY = "shared/signing_key"

[dev]
vault = "acme-dev"
DATABASE_URL = "dev/database_url"
SIGNING_KEY = "dev/signing_key"

[prod]
vault = "acme-prod"
DATABASE_URL = "prod/database_url"
SIGNING_KEY = "prod/signing_key"
```

### `secrets.yaml`

Copy this structure from [secrets.yaml](../examples/cf-private-secrets-worker/secrets.yaml):

```yaml
shared:
  API_URL: "shared/api_url"
  SIGNING_KEY: "shared/signing_key"
dev:
  vault: "acme-dev"
  DATABASE_URL: "dev/database_url"
  SIGNING_KEY: "dev/signing_key"
prod:
  vault: "acme-prod"
  DATABASE_URL: "prod/database_url"
  SIGNING_KEY: "prod/signing_key"
```

Resolving `env = "prod"` reads `shared/api_url`, `prod/database_url`, and `prod/signing_key` from `acme-prod` only.
It never reads `acme-dev`.

---

## Multi-vault internal routes

Every `/internal/*` route requires a valid `Authorization: Bearer <token>` header.
`SecretsEdgeRouter` also exposes `GET /healthz` returning `{"status":"ok","mode":"durable_object_sqlite"}`.
Any other path outside `/internal/` returns `404 Not Found`.

| Method and path | Allowed principal | Purpose |
| :--- | :--- | :--- |
| `POST /internal/vaults` | Platform owner only | Provision a named vault and initialize its `SecretsVaultDo` |
| `GET /internal/vaults` | Platform owner only | List registered vaults and their active `KEK` identifiers |
| `PUT /internal/vaults/:vault/secrets/:scope/:name` | Owner or authorized `:vault` token | Store or update a secret with optional `tags` |
| `POST /internal/vaults/:vault/secrets/bulk` | Owner or authorized `:vault` token | Store multiple secrets in `:vault` inside one batch request |
| `GET /internal/vaults/:vault/secrets/:scope/:name` | Owner or authorized `:vault` token | Decrypt and return one secret |
| `DELETE /internal/vaults/:vault/secrets/:scope/:name` | Owner or authorized `:vault` token | Delete one secret |
| `GET /internal/vaults/:vault/secrets/:scope` | Owner or authorized `:vault` token | List secret metadata with optional `?tag=<tag>` filter |
| `POST /internal/vaults/:vault/secrets/resolve` | Owner or authorized `:vault` token | Resolve manifest variables in memory with environment-lock enforcement |
| `POST /internal/vaults/:vault/secrets/pull` | Owner or authorized `:vault` token | Alias to `POST /internal/vaults/:vault/secrets/resolve` |
| `POST /internal/vaults/:vault/tokens` | Platform owner only | Mint a bearer token strictly bound to `:vault` |
| `DELETE /internal/vaults/:vault/scopes/:scope` | Platform owner only | Delete all secrets in `:scope` and trigger empty-allowlist revocation in `:vault` |
| `POST /internal/vaults/:vault/migrate` | Platform owner only | Run crash-resumable `VaultMigration` strictly for `:vault` |
| `GET /internal/vaults/:vault/audit` | Platform owner only | Read vault-tagged Durable Stream audit events (`403` for service callers) |

---

## Private Worker deployment checklist

Use [`worker/src/lib.rs`](../worker/src/lib.rs), [`worker/Sandboxfile`](../worker/Sandboxfile), and [`worker/wrangler.toml`](../worker/wrangler.toml) as the reference SQLite `DO` Worker layout.
See [`examples/cf-private-secrets-worker/`](../examples/cf-private-secrets-worker/src/lib.rs) if you require an alternative D1 `SecretsServiceHandler` setup.

1. Set `workers_dev = false` in `wrangler.toml` and deploy behind Cloudflare Access with `ewe_sandbox`.
2. Omit all `routes`, `route`, and `custom_domains` entries from `wrangler.toml`.
3. Declare `VaultRegistryDo` and `SecretsVaultDo` bindings and `new_sqlite_classes` migration `v1` with zero D1 bindings.
4. Upload `VAULT_OWNER_TOKEN` and `VAULT_KEKS_JSON` (or `VAULT_DEFAULT_KEK_HEX`) as encrypted Cloudflare Worker secrets.
5. Provision one isolated vault per environment through `foundation-secrets vault create` or `POST /internal/vaults` with `environment` locked.
6. Mint separate vault-scoped `Selected` tokens (`POST /internal/vaults/:vault/tokens`) for each caller Worker.

### Vault-scoped tokens and empty-allowlist revocation

Every service token stores `vault_name` in `secret_tokens`.
A token minted for `acme-dev` always receives `403 Forbidden` when calling `acme-prod`.

When the owner deletes a scope via `DELETE /internal/vaults/:vault/scopes/:scope`, `SecretsServiceHandler` calls `on_scope_deleted_with_audit` for `:vault` only.
If removing that scope empties a `Selected` token's allowlist, `SqlTokenPolicyStore` marks the token `revoked = 1` with `revoked_reason = "empty_allowlist"`.
Tokens in sibling vaults remain active.

---

## Key custody and independent per-vault KEK rotation

### Key custody sources

| Platform | Custody option | Notes |
| :--- | :--- | :--- |
| Native Linux / macOS | `SystemdCredentialKek`, `SecretFileKek`, `PassphrasePromptKek`, `EnvironmentVariableKek` | `EnvironmentVariableKek` requires explicit opt-in and clears the variable via `take_kek_variable` |
| Native remote `KMS` | `AwsKmsBackend`, `GcpKmsBackend`, `VaultTransitBackend` via `EnvelopeSealer` | Master key stays outside process memory; supports `IMDSv2` and workload identity |
| Cloudflare Workers (`Wasm`) | `WebCryptoSealer`, `SecretsStoreKek`, `WorkerSecretKek` (`wasm-kek` feature) | Imports 32 bytes into a non-extractable `CryptoKey` and drops the Rust buffer |

### Per-vault VaultMigration rotation runbook

Each named vault holds its own `active` and `previous` `KEK` entries in `VAULT_KEKS_JSON`.
Rotating `acme-prod` never touches `acme-dev`.

```mermaid
sequenceDiagram
  participant Owner as "Platform Owner"
  participant Edge as "SecretsEdgeRouter"
  participant ProdDo as "SecretsVaultDo (acme-prod)"
  participant Registry as "VaultRegistryDo"
  Owner->>Edge: "Update VAULT_KEKS_JSON for acme-prod (active=kek-prod-v2, previous=[kek-prod-v1])"
  Owner->>Edge: "POST /internal/vaults/acme-prod/migrate (migration_id, batch_size)"
  Edge->>ProdDo: "Forward migrate to SecretsVaultDo(acme-prod)"
  ProdDo->>ProdDo: "Save MigrationState for acme-prod (status=in_progress)"
  loop "Until batch smaller than batch_size"
    ProdDo->>ProdDo: "Read next batch from secret_vault_acme_prod after cursor_after"
    ProdDo->>ProdDo: "Skip kek-prod-v2 rows; open kek-prod-v1 and seal with kek-prod-v2"
    ProdDo->>ProdDo: "Write re-sealed row and update cursor_after"
  end
  ProdDo->>Registry: "Sync updated active_kek_id in VaultRegistryDo"
  ProdDo-->>Owner: "Return MigrationState JSON (200)"
  Owner->>Edge: "Remove kek-prod-v1 from acme-prod previous list"
```

*Caption: Zero-downtime, crash-resumable KEK rotation for `acme-prod` leaving `acme-dev` untouched.*

1. Generate a new 32-byte `KEK` (`kek-prod-v2`) for `acme-prod`.
2. Update `VAULT_KEKS_JSON` so `acme-prod` sets `active = kek-prod-v2` and `previous = [kek-prod-v1]`.
3. Keep `acme-dev` unchanged on `kek-dev-v1`.
4. Call `POST /internal/vaults/acme-prod/migrate` as owner with `{ "migration_id": "rot-prod-v1-to-v2", "batch_size": 100 }`.
5. Send the exact same `migration_id` again if a crash interrupts the call.
6. Confirm the response reports `status = "completed"`.
7. Remove `kek-prod-v1` from `acme-prod.previous`, redeploy, and verify both `acme-prod` and `acme-dev` resolve cleanly.

---

## Owner-only Durable Stream audit inspection

Every vault creation, secret mutation, secret read, scope deletion, token event, resolve call, and migration appends a monotonic `SecretAuditEvent` tagged with `vault`.

- Service callers calling `GET /internal/vaults/:vault/audit` always receive `403 Forbidden`.
- Only `VAULT_OWNER_TOKEN` (`AuditReaderRole::PlatformOwner`) can read audit pages.

```sh
foundation-secrets vault audit \
  --url "https://<your-worker-host>" \
  --vault acme-prod \
  --since-seq 0 \
  --limit 100 \
  --owner-token-env VAULT_OWNER_TOKEN \
  --cf-access-client-id "$CF_ACCESS_CLIENT_ID" \
  --cf-access-client-secret "$CF_ACCESS_CLIENT_SECRET"
```

`AuditStreamConfig` defaults to `default_read_limit = 100` and `max_read_limit = 1_000`.
Save the last observed `seq` value and pass it as `--since-seq` on the next poll.

---

## Troubleshooting and security checklist

### Troubleshooting

| Status | Error source | Cause and action |
| :--- | :--- | :--- |
| `400 Bad Request` | `InvalidVaultName`, `MissingVaultName`, or `Manifest` | Vault name missing or invalid, manifest malformed, or manifest vault disagrees with route `:vault`. |
| `401 Unauthorized` | `Unauthorized` | Bearer token missing, unknown, or revoked (`empty_allowlist`). Mint a fresh token for the vault. |
| `403 Forbidden` | `Forbidden` or `EnvironmentMismatch` | Token belongs to another vault, scope is unlisted, environment lock mismatched, or caller hit an owner route. |
| `404 Not Found` | `VaultNotFound`, `NotFound`, or `MissingMappedSecret` | Vault not provisioned, secret missing, or path outside `/internal/`. |
| `409 Conflict` | `VaultAlreadyExists` | Vault name or normalized `secret_vault_<safe_name>` table already exists. |
| `500 Internal Server Error` | `Seal` or `Migration` | Missing `KEK` sealer in `VAULT_KEKS_JSON`, wrong key bytes, or modified `AAD`. |

### Security checklist

- Confirm `wrangler.toml` sets `workers_dev = false` and defines zero `routes` or `custom_domains`.
- Confirm each environment uses a separate named vault with `environment` locked and its own `KEK`.
- Confirm caller Workers receive vault-scoped `Selected` tokens limited to required scopes.
- Confirm `VAULT_OWNER_TOKEN` and `VAULT_KEKS_JSON` live in encrypted Worker secrets, never in committed files.
- Confirm `StreamingRedactor` wraps child-process stdout and stderr in local or `CI` runs.
- Confirm [`worker/test_do_vault.mjs`](../worker/test_do_vault.mjs) (`9 of 9`) and `cargo test -p foundation_secrets --features cli` (`29 of 29`) pass after vault or Worker changes.
