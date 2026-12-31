# Production Signers and Deployment

This guide explains how to manage `Ed25519ActorSigner` keys, deploy workers across cloud platforms, and isolate workloads with scopes at scale.

## Glossary

| Short Form | Full Term |
| --- | --- |
| API | Application Programming Interface |
| DO | Durable Object |
| HSM | Hardware Security Module |
| HTTP | Hypertext Transfer Protocol |
| KMS | Key Management Service |
| RPC | Remote Procedure Call |
| SQL | Structured Query Language |
| TLS | Transport Layer Security |
| VPC | Virtual Private Cloud |
| VPS | Virtual Private Server |
| Wasm | WebAssembly |

## 1. Production Signers and Key Management

Every mutating request to `PromiseServer` requires an Ed25519 cryptographic signature.
Each principal (human, agent, worker, or service) uses a distinct `Ed25519ActorSigner` key pair.
Never share private key material across roles, services, or environments.

### Where to Generate and Store Keys

Generate 32-byte random seeds inside a trusted secret store or Hardware Security Module (HSM).
Inject the secret bytes into each process at startup.
Never commit key bytes or signing secrets to source control.

| Environment | Recommended Secret Store | Startup Delivery |
| --- | --- | --- |
| Cloudflare Workers | Cloudflare Worker Secrets (`wrangler secret put`) | Read via `env.secret("SIGNER_SEED_B64")` |
| Google Cloud Run | Google Secret Manager | Mount as secret environment variable or file |
| VPS (DigitalOcean, Linode, Hetzner) | HashiCorp Vault, KMS, or `systemd` `LoadCredentialEncrypted` | Read from root-only credential file |

### Loading a Signer at Process Startup

Decode a 32-byte Ed25519 seed from your secret store and construct `Ed25519ActorSigner::from_seed`.
Use `Ed25519ActorSigner::from_name_with_secret` only when a single worker pool derives per-instance keys from a dedicated pool secret.

```rust
use std::sync::Arc;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use foundation_compact::crypto::Ed25519ActorSigner;

pub fn load_production_signer(env_var: &str) -> Result<Arc<Ed25519ActorSigner>, String> {
    let encoded = std::env::var(env_var)
        .map_err(|_| format!("missing signer secret environment variable {env_var}"))?;
    let raw = STANDARD
        .decode(encoded.trim())
        .map_err(|err| format!("invalid base64 signer seed: {err}"))?;
    let seed: [u8; 32] = raw
        .try_into()
        .map_err(|_| String::from("Ed25519 signer seed must contain exactly 32 bytes"))?;
    Ok(Arc::new(Ed25519ActorSigner::from_seed(seed)))
}
```

### Trust Boundaries, Rotation, and Revocation

Separate signing keys by trust boundary so one compromised process limits blast radius:

- **Control plane**: Holds only verification logic (`Ed25519SignatureVerifier`) and never stores worker private keys.
- **Scoped worker pool**: Uses one dedicated key pair per pool and scope (for example `billing` versus `project-a`).
- **Human approver**: Signs decisions with a personal identity boundary (`PrincipalKind::Human`) separate from agents.
- **Agent runtime**: Uses an agent-only key (`PrincipalKind::Agent`) that cannot approve its own requests.

To rotate a worker key without downtime:

1. Generate a new 32-byte seed in your secret store.
2. Deploy new worker instances with the new seed.
3. Drain and stop old worker instances after their active task leases finish.
4. Revoke the old key from your secret store and authorization policies.

## 2. Deploying Workers Across Environments

Choose the host platform that matches your latency, compliance, and workload duration needs.

| Platform | Best Fit | Storage Pairing | Key Scaling Lever |
| --- | --- | --- | --- |
| Cloudflare Workers + DO | Global edge latency, event-driven tasks, R2 tiering | DO SQLite + R2 (`R2BlockStore`) | Per-scope DO instances and worker pool size |
| Google Cloud Run | Stateless container workers, bursty HTTP or gRPC jobs | Cloud SQL PostgreSQL or remote `PromiseServer` | `min-instances`, `max-instances`, and `concurrency` |
| VPS (DigitalOcean, Linode, Hetzner) | Long-running compute, predictable cost, custom hardware | Private PostgreSQL or local `FileVfs` | Multiple `systemd` worker units behind private VPC |

### Cloudflare (Workers, Durable Objects, R2, and Secrets)

1. Store your worker signing secret with `wrangler secret put PROMISE_SIGNING_SECRET`.
2. Bind `PromiseServerDo` and `PromiseWorkerDo` with SQLite Durable Object (DO) migrations in `wrangler.toml`.
3. Attach an R2 bucket binding for cold-tier stream blocks (`R2BlockStore`) or Content-Addressable Storage (CAS) blobs (`R2CasBackend`).
4. Route edge traffic through `PromiseEdgeRouter` so the control plane stays behind authenticated Worker routes.

### Google Cloud Run

1. Package your `DurableWorker` binary in a minimal Linux container.
2. Bind secrets from Google Secret Manager as environment variables (`WORKER_SIGNER_SEED_B64`).
3. Connect over a Serverless VPC Access connector to Cloud SQL PostgreSQL or your `PromiseServer` URL.
4. Set `min-instances >= 1` for background polling workers so Cloud Run keeps the worker loop alive.
5. Match `WorkerConfig::max_concurrent_tasks` to the container CPU and memory budget.

### DigitalOcean, Linode (Akamai), and Hetzner VPS

1. Place the `PromiseServer` and PostgreSQL database on a private VPC or WireGuard mesh network.
2. Terminate public Transport Layer Security (TLS) at a reverse proxy (for example Caddy or nginx) for external RPC endpoints.
3. Run each scoped worker pool as a dedicated `systemd` service with `LoadCredentialEncrypted=` for its Ed25519 seed.
4. Enable `Restart=on-failure` and graceful `SIGTERM` handling so `RunningWorker::stop()` finishes in-flight tasks cleanly.

```ini
[Unit]
Description=Ewe Scoped Durable Worker (billing)
After=network-online.target

[Service]
Type=simple
User=ewe-worker
Environment=PROMISE_SERVER_URL=https://promises.internal:8443
Environment=WORKER_SCOPE=billing
LoadCredentialEncrypted=signer_seed:/etc/credstore.encrypted/billing-worker.seed
ExecStart=/usr/local/bin/billing-worker
Restart=on-failure
RestartSec=5s
TimeoutStopSec=45s

[Install]
WantedBy=multi-user.target
```

## 3. Architecture at Scale with Scope Segregation

Use dot-delimited scopes (`[a-z0-9_-]` separated by `.`) to partition tasks by project, tenant, or security tier.
Combine `ActionRoutingTable` (`routing()`) on clients with scoped `DurableWorker` pools on hosts:

- `ActionRoutingTable` decides whether an action runs locally (`ExecutionTarget::Local`) or dispatches to remote workers (`ExecutionTarget::Remote`).
- `WorkerConfig::with_scope("billing")` restricts a worker pool so it sees only `"billing"` and narrower sub-scopes such as `"billing.invoices"`.
- Unscoped workers (`scope == None`) see only unscoped tasks.

```mermaid
flowchart LR
    Clients["Clients and Agents (DurableTaskClient + ActionRoutingTable)"] -->|"Signed ConnectRPC / HTTP"| Server["Central PromiseServer (Cloudflare DO or Regional Host)"]
    Server -->|"scope: billing.*"| Billing["Billing Workers (Cloud Run, KMS Secrets)"]
    Server -->|"scope: project-a.*"| ProjA["Project A Workers (Hetzner VPS, Private VPC)"]
    Server -->|"scope: project-b.*"| ProjB["Project B Workers (Cloudflare Worker DO Pool)"]
    Server -->|"scope: None (unscoped)"| General["General Workers (DigitalOcean / Linode VPS)"]
```

*Scope-segregated worker pools pulling isolated workloads from one central `PromiseServer` across heterogeneous cloud hosts.*

## 4. How to Reason About Production Deployments

Use this operational checklist before you launch a production worker fleet:

1. **Lease duration versus task runtime**: Set `WorkerConfig::default_lease_duration_ms` above the normal step time.
   Renew leases with heartbeats inside long-running tasks so the server never expires an active worker.
2. **Concurrency versus downstream limits**: Cap `WorkerConfig::max_concurrent_tasks` to protect databases and third-party APIs from overload.
3. **Retries and adaptive quarantine**: Classify transient failures as `RetryableError::Retryable` and invalid inputs as `RetryableError::Permanent`.
   Quarantine isolates failing `(action_name, version, root_scope)` keys without stalling healthy scopes.
4. **Independent scaling**: Scale worker pools horizontally by scope without resizing the `PromiseServer`.
5. **Continuous observability**: Subscribe `StreamEventHook` consumers to `"audit"` and `"quarantine"` streams, and poll `get_operational_metrics` and `list_dead_letters` for alerting.
