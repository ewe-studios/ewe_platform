# foundation_secrets Thinking and Deployment Guide

This guide explains how to design, deploy, and operate secret workflows with `foundation_secrets` in production.

## Glossary

| Term | Meaning |
| :--- | :--- |
| Associated Data (`AAD`) | Unencrypted context bytes authenticated with a ciphertext record |
| Authenticated Encryption with Associated Data (`AEAD`) | Cipher mode that protects confidentiality and integrity of data and context |
| Application Programming Interface (`API`) | Programmatic Hypertext Transfer Protocol or library interface exposed by a service |
| Continuous Integration (`CI`) | Automated pipeline that validates, builds, and deploys code |
| Command-Line Interface (`CLI`) | Terminal binary that validates manifests, runs processes, and exports secrets |
| Durable Object (`DO`) | Stateful Cloudflare Workers object with isolated memory and storage |
| Denial of Service (`DoS`) | Attack that exhausts compute, storage, or request capacity |
| Google Cloud Platform (`GCP`) | Cloud hosting provider that operates Cloud Run and Cloud Key Management Service |
| Hypertext Transfer Protocol (`HTTP`) | Request and response protocol used across network and internal bindings |
| Hypertext Transfer Protocol Secure (`HTTPS`) | Encrypted Hypertext Transfer Protocol transport used for remote vault operations |
| JavaScript Object Notation (`JSON`) | Structured text format for request payloads, bulk exports, and responses |
| JSON Web Token (`JWT`) | Signed assertion token passed in Cloudflare Access request headers |
| Key Encryption Key (`KEK`) | Master symmetric key that seals vault entries or wraps record keys |
| Key Management Service (`KMS`) | External service that wraps and unwraps keys without exposing master bytes |
| Key-Value (`KV`) | Distributed key-value storage service on Cloudflare |
| Random Access Memory (`RAM`) | Volatile process memory that clears on restart or zeroization |
| Software Development Kit (`SDK`) | Client library package imported into application code |
| Secure Hash Algorithm 256-bit (`SHA-256`) | Cryptographic hash function used to digest bearer tokens before storage |
| Structured Query Language (`SQL`) | Relational query language used by SQLite, Turso, and Cloudflare D1 |
| Server-Side Request Forgery (`SSRF`) | Vulnerability where an attacker forces a server to make unauthorized requests |
| Standard Error (`stderr`) | Diagnostic output stream emitted by a child process |
| Standard Input (`stdin`) | Input stream piped into a child command without touching disk |
| Standard Output (`stdout`) | Normal output stream emitted by a child process |
| Tom's Obvious, Minimal Language (`TOML`) | Configuration format used for secret-free manifests and `wrangler.toml` |
| Time to Live (`TTL`) | Maximum duration before a cached in-memory secret snapshot expires |
| Virtual Machine (`VM`) | Virtualized server host running an operating system |
| YAML Ain't Markup Language (`YAML`) | Indentation-based configuration format used for secret-free manifests |

---

## 1. First Principles: How to Think About Secrets at Production Scale

Treat secret delivery as an infrastructure boundary task, not a runtime application task.

### The Boundary-Injection Principle

Services must never pull secrets directly from a vault inside business logic unless live per-tenant rotation requires it.

An operator or deployment pipeline resolves secrets at the start boundary or deploy boundary.

```mermaid
flowchart LR
  Manifest["Secret-Free Manifest"] -->|"Resolve at Boundary"| Vault["foundation_secrets Vault"]
  Vault -->|"Inject Startup Config"| Boundary["Deploy or Process Start Boundary"]
  Boundary -->|"Typed Config (Zeroizing)"| App["Application Business Logic (Zero Vault Tokens)"]
```

*Caption: Boundary injection delivers secrets at startup so business logic holds zero vault tokens.*

### Why boundary injection wins

- **Blast-radius reduction**: A compromised Hypertext Transfer Protocol (`HTTP`) handler cannot query other vault scopes when the application holds zero vault tokens.
- **Server-Side Request Forgery (`SSRF`) containment**: An attacker who exploits an `SSRF` bug finds zero vault credentials inside the application process.
- **Pure, testable services**: Application code reads a typed startup struct wrapped in `Zeroizing` and imports zero vault Software Development Kit (`SDK`) packages.
- **Availability decoupling**: Traffic spikes and vault maintenance cannot break running services because secrets enter once at startup.

### The Vault-per-Environment Rule

Separate `dev`, `staging`, and `prod` environments into isolated named vaults such as `acme-dev`, `acme-staging`, and `acme-prod`.

- [`SecretVaultManager`](../src/vault.rs) creates one dedicated Structured Query Language (`SQL`) table (`secret_vault_<safe_name>`) for each vault.
- Each vault uses its own Key Encryption Key (`KEK`), its own vault-scoped tokens, and its own `environment` lock.
- Authenticated Encryption with Associated Data (`AEAD`) binds Associated Data (`AAD`) to `foundation_secrets:v2:{vault}:{scope}:{name}:{version}`.
- Never use informational secret tags to isolate `prod` from `dev`.

### The Per-Project Vault Principle

**Do not share one account-wide secrets vault across multiple projects.**

The reusable Cloudflare Durable Object (`DO`) and Worker types (`VaultRegistryDo`, `SecretsVaultDo`, and `SecretsEdgeRouter`) live directly in [`src/worker/mod.rs`](../src/worker/mod.rs) under the `worker` feature.
This crate-embedded design matches [`foundation_promise::worker`](../../foundation_promise/src/worker/mod.rs).

Any project crate that declares `foundation_secrets = { ..., features = ["worker"] }` embeds its own per-project `DO` pair directly in its crate.
That deployment holds only that project's vaults (`<project>-dev`, `<project>-staging`, and `<project>-prod`) and its own `KEK` keys.

Even on the same Cloudflare account, Project A and Project B share zero `DO` namespaces, zero `KEK` keys, and zero Service Bindings.
A bug or leak in Project A cannot reach Project B's `DO` namespace, `KEK` keys, or service tokens.

[`backends/foundation_secrets/worker/`](../worker/src/lib.rs) is the thin deployable Worker crate with [`Sandboxfile`](../worker/Sandboxfile) (`FROM ewe/Cloudflare:0.5.0`), [`Sandboxfile.wrangler`](../worker/Sandboxfile.wrangler), and [`wrangler.toml`](../worker/wrangler.toml).
It sets `workers_dev = false`, zero D1 bindings, and SQLite `DO` migrations, and delegates straight to `foundation_secrets::worker`.
Deploying `backends/foundation_secrets/worker/` with `ewe_sandbox` creates the owner's **personal secret vault** (for example `ewe-studios-dev`), never a shared multi-project store.

### Why Runtime Multi-Vault Pull Breaks Isolation

`foundation_secrets` forbids runtime multi-vault pull.
Allowing one service token to pull secrets across multiple vaults breaks failure isolation between shared secrets and environment-specific secrets.

Each service token binds strictly to one named vault and its allowed scopes.
Keep shared template secrets in one personal or template vault, then run `foundation-secrets vault copy --from-vault <source> --to-vault <target>`.

---

## 2. Project Setup Blueprint (Day 0 to Production)

Follow these four steps to move a new service from local setup to production.

### Step 1: Design vault names and scopes

1. Name each vault with `<tenant>-<env>`, such as `acme-dev`, `acme-staging`, and `acme-prod`.
2. Group secrets into narrow scopes inside each vault, such as `db`, `auth`, and `billing`.
3. Lock each vault `environment` field to its exact environment string (`dev`, `staging`, or `prod`).
4. Provision one isolated `KEK` per vault so rotation in `acme-dev` never touches `acme-prod`.

### Step 2: Author one secret-free manifest per service

Commit one `secrets.toml` (Tom's Obvious, Minimal Language) or `secrets.yaml` (YAML Ain't Markup Language) manifest per service to Git.
Store zero plaintext secret values inside any committed manifest file.

Map each environment variable name to a `<scope>/<name>` reference and set `vault = "..."` for every environment.

```toml
[shared]
API_URL = "shared/api_url"
SIGNING_KEY = "auth/signing_key"

[dev]
vault = "acme-dev"
DATABASE_URL = "db/dev_database_url"

[staging]
vault = "acme-staging"
DATABASE_URL = "db/staging_database_url"

[prod]
vault = "acme-prod"
DATABASE_URL = "db/prod_database_url"
```

[`SecretManifest::resolve_for_env`](../src/manifest.rs) always reads `[shared]` entries from the target environment's vault.
Resolution fails closed with `SecretsError::MissingVaultName` or `SecretsError::MissingMappedSecret` if a vault or secret does not exist.

### Step 3: Local development without `.env` files on disk

Never write `.env` files to developer disks or build agent disks.
Use the `clap`-based `foundation-secrets` Command-Line Interface (`CLI`) or the native functions in [`src/manifest.rs`](../src/manifest.rs).

1. Manage local or remote vaults with `foundation-secrets vault create`, `list`, `put`, `get`, `bulk-put`, `copy`, `delete`, `list-secrets`, and `audit`.
2. Validate manifest syntax, variable names, and vault bindings with `foundation-secrets manifest check --manifest secrets.toml --env dev`.
3. Run local services in memory with `foundation-secrets run --manifest secrets.toml --env dev -- <command>`.
4. Write production JavaScript Object Notation (`JSON`) to Standard Output (`stdout`) with `foundation-secrets export --manifest secrets.toml --env prod --format wrangler-bulk`.

Under the hood, `foundation-secrets run` calls [`resolve_env_in_memory`](../src/manifest.rs) and [`spawn_command_with_injected_env`](../src/manifest.rs).
It wraps child `stdout` and Standard Error (`stderr`) with [`StreamingRedactor`](../src/redactor.rs) so secrets never appear in terminal logs.
`RedactorConfig::default()` retains 256 overlap bytes across chunks and masks unregistered high-entropy tokens (4.2 bits per byte, 24 bytes minimum) with `[REDACTED]`.

### Step 4: Copy `~/.userenv` non-destructively and manage deployed vaults

All Cloudflare secret vault deployments use `ewe_sandbox`.
`ewe_sandbox` protects deployments behind Cloudflare Access by default, and `workers_dev = false` keeps the Worker private on Cloudflare.

Once deployed, the `foundation-secrets` `CLI` connects over authenticated Hypertext Transfer Protocol Secure (`HTTPS`) with `--url`.
Pass bearer tokens via `--owner-token-env` or `--token-env`, and pass Cloudflare Access headers via `--cf-access-client-id`, `--cf-access-client-secret`, or `--cf-access-jwt`.

1. Create a remote vault with `foundation-secrets vault create`.
2. Add or read secrets with `foundation-secrets vault put`, `vault get`, and `vault list-secrets`.
3. Upload multiple secrets non-destructively with `foundation-secrets import-env` or `foundation-secrets vault bulk-put`.
4. Copy shared keys between vaults with `foundation-secrets vault copy --from-vault <source> --to-vault <target>`.

Use `foundation-secrets import-env` to copy `~/.userenv` into `ewe-studios-dev` without changing files on disk:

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

`foundation-secrets import-env` opens `~/.userenv` read-only and keeps `~/.userenv` intact on disk.

---

## 3. Platform-by-Platform Production Deployment Playbook

Choose the boundary pattern that fits your hosting platform and secret rotation rate.

```mermaid
flowchart LR
  CI["Continuous Integration (CI) or Operator"] -->|"wrangler secret bulk (Standard Input) or put_secret"| CF["Cloudflare Worker (Static env)"]
  CI -->|"DigitalOcean Secret Update"| DOApp["DigitalOcean App Platform"]
  CI -->|"Secret Manager Revision"| GCR["Google Cloud Platform (GCP) Cloud Run Revision"]
  Host["systemd or CLI Wrapper"] -->|"LoadCredential or Command::env"| VM["Droplet or Hetzner Virtual Machine (VM)"]
```

*Caption: Every supported host receives resolved secrets at its deploy or process start boundary.*

### 3.1 Cloudflare Workers and Durable Objects (DOs)

#### Default Pattern: Deploy-Time Boundary Push (Zero Vault Token in App)

1. Resolve the service manifest inside Continuous Integration (`CI`) for the target environment.
2. Pipe `foundation-secrets export --manifest secrets.toml --env prod --format wrangler-bulk | npx wrangler secret bulk` over Standard Input (`stdin`).
3. Alternatively, call `DeploymentApi::put_secret` on [`FoundationCloudflareDeployer`](../../cloudflare/deployment/src/deploy/foundation.rs) with [`ResolvedEnv::iter_secret_pairs`](../src/manifest.rs).
4. Cloudflare uploads `secret_text` bindings and performs an atomic zero-downtime version rollover in seconds.

Business Workers and `DO` instances hold zero vault tokens in this default mode.

#### Live-Refresh Pattern: Boundary Secret Broker DO + Explicit Refresh Signal

Can a live Cloudflare Worker mutate its static `env` secret binding? **No.**
Static `secret_text` updates always trigger an atomic Worker version rollover.

Use a **Secret Broker DO** only when secrets rotate fast and full Worker redeploys take too long.
Typical cases include short-lived partner tokens, per-tenant webhook keys, and emergency signing key cutovers.
The broker keeps decrypted secrets in Random Access Memory (`RAM`) only.

```mermaid
sequenceDiagram
  participant Op as "Operator or Deploy Pipeline"
  participant Edge as "SecretsEdgeRouter (workers_dev = false)"
  participant VaultDo as "SecretsVaultDo (Isolated SQLite DO)"
  participant Broker as "Secret Broker DO (RAM Zeroizing Cache)"
  participant App as "Business Worker (Zero Vault Tokens)"

  Op->>Edge: "PUT /internal/vaults/acme-prod/secrets/auth/signing_key"
  Edge->>VaultDo: "Forward to SecretsVaultDo(acme-prod)"
  VaultDo->>VaultDo: "Seal and write secret with AAD binding"
  Op->>Broker: "POST /internal/refresh (Authenticated Signal)"
  Broker->>VaultDo: "POST /internal/vaults/acme-prod/secrets/resolve (Service or External DO Binding)"
  VaultDo->>VaultDo: "Verify Selected token and decrypt scoped secrets"
  VaultDo-->>Broker: "Return scoped JSON snapshot"
  Broker->>Broker: "Store secrets in RAM Zeroizing fields only"
  App->>Broker: "Fetch scoped snapshot at request or startup boundary"
  Broker-->>App: "Return current and previous keys"
```

*Caption: The Secret Broker DO holds one narrow token and caches decrypted secrets in RAM only.*

Enforce these six rules when operating a Secret Broker DO:

1. **Isolate vault custody**: Give only the Secret Broker DO one narrow `Selected`-scope vault token. It calls the project's `SecretsVaultDo` over a Service Binding or External `DO` Binding using [`resolve_route_path`](../src/manifest.rs) and [`build_resolve_request_json`](../src/manifest.rs).
2. **Keep zero vault tokens in business code**: Keep vault tokens out of business Workers and business `DO`s. Fetch only the scoped snapshot from the broker.
3. **Store secrets in RAM only**: Keep decrypted secrets in `RAM` `Zeroizing` fields inside the Secret Broker DO. Never persist secrets to `DO` SQLite or Cloudflare Key-Value (`KV`).
4. **Authenticate refresh triggers**: Send an authenticated `POST /internal/refresh` signal to the broker after rotation. Never expose an unauthenticated refresh route, because attackers can trigger a Denial of Service (`DoS`) refresh storm. Pair push signals with a bounded Time to Live (`TTL`).
5. **Use a dual-key grace window**: Rotate signing keys in two phases (`current` and `previous` keys active together). Zero in-flight requests fail while isolates refresh.
6. **Enforce empty-allowlist revocation**: Delete a scope with `DELETE /internal/vaults/:vault/scopes/:scope` to call [`on_scope_deleted_with_audit`](../src/access.rs). Removing a broker token's last allowed scope revokes that token immediately (`empty_allowlist`).

| Criterion | Deploy-Time Boundary Push | Secret Broker DO |
| :--- | :--- | :--- |
| Vault tokens in runtime Workers | Zero | One narrow `Selected` token in Broker DO only |
| Secret update mechanism | Atomic Worker version rollover | Authenticated `POST /internal/refresh` plus `TTL` fallback |
| Latency on secret rotation | Seconds (new deployment version) | Sub-second across active isolates |
| Best fit | Database passwords, Application Programming Interface (`API`) keys, static signing keys | Short-lived partner tokens, per-tenant webhook secrets |

#### How Workers and DOs Inside One Project Bind to Their Secrets DO

Workers and `DO` instances inside one project connect to that project's `SecretsVaultDo` through Pattern A or Pattern B.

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

*Caption: Project A Workers reach Project A's SecretsVaultDo through co-located or cross-worker bindings while Project B stays isolated.*

**Pattern A — Co-located DO Binding (same Worker):**

1. Bind `VaultRegistryDo` and `SecretsVaultDo` in `Sandboxfile` (or `wrangler.toml`) inside your project's Worker crate:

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

2. Open the per-vault `DO` stub in your handler or sibling `DO`:

```rust
let stub = env
    .durable_object("SECRETS_VAULT")?
    .id_from_name("acme-prod")?
    .get_stub()?;
```

3. Send `POST https://internal/internal/vaults/acme-prod/secrets/resolve` to that stub with a narrow `Selected`-scope token.

**Pattern B — Cross-Worker Binding (separate private secrets Worker inside the same project):**

1. Bind the project's private secrets Worker in the caller's `wrangler.toml` with a **Service Binding**:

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

2. Or open a direct stub handle to that project's `SecretsVaultDo` with an **External DO Binding**:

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

**Security rule:** Never bind Project B to Project A's `service` or `script_name`.

### 3.2 DigitalOcean (App Platform and Droplets)

#### App Platform

1. Resolve the manifest for `--env prod` inside `CI` in memory without writing files to disk.
2. Push each `(name, value)` pair to the DigitalOcean `API` as an encrypted `type: SECRET` variable.
3. Never commit plaintext secrets inside the App Platform `YAML` specification.

#### Droplets

1. Provision each Droplet service with `systemd` encrypted credentials (`LoadCredential` and [`SystemdCredentialKek`](../src/kek.rs)).
2. Alternatively, inject secrets into an ephemeral `tmpfs` credential directory in `RAM` with `0400` file permissions.
3. Never write secrets into `/etc/environment` or `.env` files on disk.
4. Trigger an atomic service restart or reload when secrets rotate.

### 3.3 Hetzner Cloud (Baremetal, Virtual Machines, and Containers)

1. Inject secrets at the `systemd` or container start boundary rather than reading vault APIs inside request handlers.
2. On `systemd` hosts, use `LoadCredentialEncrypted` with `SystemdCredentialKek` for root `KEK` custody.
3. For bare processes or containers, run `foundation-secrets run --manifest secrets.toml --env prod -- /usr/local/bin/my-service`.
4. `foundation-secrets run` injects secrets via `Command::env` in memory and scrubs `stdout` and `stderr` with `StreamingRedactor`.
5. Keep the root `KEK` separate from the encrypted database disk using [`SecretFileKek`](../src/kek.rs) (`0400` mount) or [`RemoteKmsKek`](../src/kms.rs).

### 3.4 Google Cloud Platform (GCP) Cloud Run

1. Resolve environment secrets at deploy time and push new versions to Google Cloud Platform (`GCP`) Secret Manager.
2. Mount those secret versions at the Cloud Run revision boundary with `gcloud run services update --update-secrets`.
3. Use [`GcpKmsBackend`](../src/kms.rs) with `GcpKmsCredentialSource::WorkloadIdentity` (`EnvelopeSealer`) so the root `KEK` stays inside Cloud `KMS`.
4. Cloud Run creates a new immutable revision on every secret update for zero-downtime rollover.
5. Application containers run with zero vault admin tokens.

---

## 4. How to Reason About Environment Variable Injection Safely

Environment variables stay safe when they enter once at process startup and never touch persistent disk.

Follow these five safety rules across every runtime host:

1. **Never write `.env` files**: Pass secrets through `apply_to_command`, `stdin` pipes (`to_wrangler_bulk_json`), or `RAM`-backed `tmpfs` files.
2. **Scrub child output streams**: Wrap `stdout` and `stderr` with `StreamingRedactor` so stack traces mask registered secrets.
3. **Strip bootstrap secrets**: Call [`take_kek_variable`](../src/kek.rs) in `main` before spawning threads so child processes cannot read `/proc/self/environ`.
4. **Never dump `std::env::vars()`**: Keep full environment dumps out of telemetry, panic hooks, crash reports, and health responses.
5. **Enforce narrow manifests**: Give each service its own `secrets.toml` listing only the exact keys it requires.

---

## 5. Production Readiness and Incident Response Checklist

### Pre-deploy verification checklist

- Confirm every environment (`dev`, `staging`, `prod`) targets a distinct named vault with `environment` locked.
- Confirm `foundation-secrets manifest check --manifest secrets.toml --env prod` passes with zero missing vault names or malformed references.
- Confirm zero `.env` files or plaintext secret values exist in Git or container images.
- Confirm the vault Worker sets `workers_dev = false` and defines zero public routes in [`worker/wrangler.toml`](../worker/wrangler.toml).
- Confirm `StreamingRedactor` wraps child `stdout` and `stderr` in local and `CI` runners.
- Confirm [`worker/test_do_vault.mjs`](../worker/test_do_vault.mjs) (`9 of 9`) and `cargo test -p foundation_secrets --features cli` (`29 of 29`) pass after vault or Worker changes.

### Zero-downtime rotation runbook

#### Rotating a vault KEK

1. Generate a fresh 32-byte `KEK` for the target vault only and leave sibling environment vaults unchanged.
2. Add the new key as `active` and keep the old key in `previous` inside `VAULT_KEKS_JSON`.
3. Run [`VaultMigration`](../src/migration.rs) through `POST /internal/vaults/:vault/migrate` using a stable `migration_id`.
4. Re-send the exact same `migration_id` if a transient failure interrupts a batch.
5. Remove the old key from `previous` after `MigrationStatus` reports `completed` and verify resolution.

#### Rotating a runtime application secret

1. Write the new secret under a dual-key slot (`SIGNING_KEY` and `SIGNING_KEY_PREVIOUS`) to avoid dropped tokens.
2. Push the updated manifest via deploy-time rollover or send an authenticated `POST /internal/refresh` to the Secret Broker DO.
3. Verify all active revisions or isolates accept the new secret.
4. Remove the `previous` key after the grace window expires and roll forward again.

### Compromised-token revocation runbook

1. Identify the leaked bearer token subject and vault from the owner-only audit stream (`foundation-secrets vault audit` or `GET /internal/vaults/:vault/audit`).
2. Delete the compromised scope with `DELETE /internal/vaults/:vault/scopes/:scope` to trigger immediate `empty_allowlist` revocation.
3. Rotate every secret inside the affected scopes in that vault.
4. Trigger a fresh deploy rollover or authenticated `POST /internal/refresh` on the Secret Broker DO.
5. Mint a new `Selected`-scope token and verify Secure Hash Algorithm 256-bit (`SHA-256`) rotation in the audit log.

---

## Related guides

- [Production Guide](./production-guide.md) — API routes, storage schema, `KEK` custody options, and error codes.
- [Cloudflare Secrets Vault Sandbox Guide](../../foundation_sandbox/docs/guides/cloudflare/how-to-deploy-secrets-vault-cloudflare.md) — Deploy `backends/foundation_secrets/worker/` with `ewe_sandbox` and copy `~/.userenv` non-destructively.
- [Deployable SQLite DO Worker](../worker/src/lib.rs) — Thin crate delegating to `foundation_secrets::worker` with [Sandboxfile](../worker/Sandboxfile) and [wrangler.toml](../worker/wrangler.toml).
- [Private D1 Worker Example](../examples/cf-private-secrets-worker/src/lib.rs) — Alternative D1 Service-Binding example (`test_service_binding.mjs`).
- [README](../README.md) — Crate overview, Cargo features, and module index.
