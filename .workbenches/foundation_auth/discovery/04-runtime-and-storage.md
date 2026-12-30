# Issuer runtime and storage

## Glossary

| Term | Meaning |
| --- | --- |
| Durable Object (DO) | A Cloudflare compute instance with its own persistent storage. |
| D1 | A managed Cloudflare database that uses SQLite. |
| Bookmark | An opaque D1 value that identifies a database version seen by a session. |
| Structured Query Language (SQL) | The language used to query and update the database. |
| WebAssembly (Wasm) | The compiled instruction format that runs in a Cloudflare Worker. |
| Virtual file system (VFS) | An interface that lets callers use different file storage backends. |
| Time to live (TTL) | The time during which a pending record remains valid. |

## Confirmed in the repository

- The database crate has two DO SQLite paths. `WorkerDoSql` backs `DoSqlStore`, which implements `QueryStore` and `KeyValueStore`. `DoSqlExecutor` backs the SQL VFS and supports transactional batches. The local Worker fixture exercises the VFS path over DO SQLite and D1. The recorded run passes nine storage cases and a DO rollback case. The fixture does not run auth or Cedar. [Store](../../../backends/foundation_db/src/engines/sqlite/cf_do.rs) · [Executor](../../../backends/foundation_db/src/wasm/wasm_storage/do_sql_executor.rs) · [Recorded results](../../../specifications/completed/71-durable-streams-in-valtron/features/05-storage-backends/feature.md)
- The auth Wasm gate builds the base `wasm` feature. The browser gate exercises the key sealer with Web Crypto. The current `server` feature imports native HTTP serving types and unconditionally uses native Argon2. Its native passkey feature uses OpenSSL. The current full issuer cannot build for the Worker unchanged. [Build gates](../../../ci/packages.toml) · [Browser gate](../../../.github/workflows/check.yaml) · [Server](../../../backends/foundation_auth/src/server/idp_server.rs) · [Password service](../../../backends/foundation_auth/src/server/services/user_service.rs) · [Features](../../../backends/foundation_auth/Cargo.toml)
- Cedar accepts `QueryStore` through `SqlPolicyStore`. Its SQL tests use native Turso, and its build configuration has no Wasm gate. Its file policy store calls the native file system. Cedar with DO SQLite or D1 remains unverified. [Policy store](../../../backends/foundation_cedar/src/storage/sql_store.rs) · [SQL tests](../../../backends/foundation_cedar/tests/sql_store.rs) · [Build gates](../../../ci/packages.toml)
- `foundation_nativeapis` exposes the shared VFS contract and an in-memory file system on Wasm. Native operating system modules are gated. Its Worker VFS module provides an R2 block tier. Relational issuer state uses `foundation_db` directly. Host key sources supply secrets and key material through the auth interfaces. [Native API exports](../../../backends/foundation_nativeapis/src/lib.rs) · [Worker VFS](../../../backends/foundation_nativeapis/src/wasm/mod.rs) · [Auth key store](../../../backends/foundation_auth/src/keystore)

## Cloudflare storage behavior

| Property | DO SQLite | D1 |
| --- | --- | --- |
| Scope | A database belongs to one object. Use a stable object identifier to reach the same data after eviction. | A binding reaches a named database from a Worker. A single database processes queries one at a time. |
| Writes | SQLite statements and synchronous transactions run inside the object. A transaction does not include another object or D1. | Use one statement for a claim or a transactional batch for several writes. A session does not join writes into a transaction. |
| Reads | The object reads its local SQLite data. | Without the Sessions API, queries go to the primary. A session supplies sequential consistency when replicas serve reads. |
[DO SQLite API](https://developers.cloudflare.com/durable-objects/api/sqlite-storage-api/) · [D1 database API](https://developers.cloudflare.com/d1/worker-api/d1-database/)

### D1 sessions and bookmarks

- `withSession("first-primary")` sends the first query to the primary. Later queries may use replicas within the session guarantee.
- `withSession("first-unconstrained")` can start from any database instance. This default can start from an older version.
- `withSession(bookmark)` starts at or beyond the version represented by that bookmark. `getBookmark()` returns the latest version seen, or null before a query runs.
- A bookmark orders database reads. It carries no authority to redeem a code, consume a pending session, or authorize an administrator. A callback can reach another Worker without a bookmark.
- Require bookmarks for related reads across requests. Scope each bookmark to its database. Keep the main D1 bookmark separate from each company D1 bookmark.
- Start a fresh Cedar authorization check with a primary read. An earlier bookmark cannot establish that a later revocation took effect. Use unconstrained reads only where stale data is acceptable.
- The existing D1 adapter does not expose sessions. Add a session-aware adapter or a secondary D1 handle. Both options reuse the statement preparation, value binding, and result decoding code. Session creation and bookmark propagation stay at the storage boundary.

[D1 database API](https://developers.cloudflare.com/d1/worker-api/d1-database/) · [D1 Wasm adapter](../../../backends/foundation_db/src/wasm/wasm_storage/d1_wasm.rs)

### Repository boundary

The D1 adapter owns the raw bookmark and its database scope.
An internal `get_latest_bookmark()` may return an opaque value to the repository if needed.
The repository carries read continuity across related requests. It never inspects the value or branches on the provider.
Application callers request current permissions or a read that includes a prior write.
The public authentication interface exposes no D1 token.

Construct each repository or store with `foundation_context::Ctx`. Its methods use the stored context.
Consider an exclusive `&mut self` context replacement only when a caller needs it.
[Context type](../../../backends/foundation_context/src/lib.rs#L171)

## Issuer boundary and storage placement

Keep the async issuer logic independent of request transport and native serving. Use the existing handler core where it supports this split. Move native adapter and password or passkey dependencies behind host or feature boundaries. Bind clock, entropy, outbound transport, stores and key sources at the host entry point. Use the Worker fetch transport on Wasm and the native transport in a container. Keep authorization and signing decisions in the issuer. [Handler core](../../../backends/foundation_auth/src/server/handlers/core.rs) · [Native serve adapter](../../../backends/foundation_auth/src/server/handlers/serve_adapter.rs) · [Wasm fetch transport](../../../backends/foundation_netio/src/wasm/mod.rs)

The owner requires every trait operation in this specification that can wait to be async throughout its call chain. Use native Rust async functions or return a future or an async stream. Await work without blocking or polling in a loop. Use Valtron adapters to await its tasks and streams. Each operation has one async interface. A synchronous caller uses a Valtron bridge only at a host boundary that permits blocking. The host injects platform implementations through the typed context. A required implementation that is missing produces a typed error. [Project rules](../../../AGENTS.md) · [Valtron integration](../../../backends/foundation_core/src/valtron/README.md)

```mermaid
flowchart LR
    W[Worker routing] --> A[Issuer request adapter]
    N[Native container routing] --> A
    A --> I[Async issuer logic]
    I --> F[Provider transport]
    I --> P[Session and challenge store]
    I --> M[Issuer record store]
    I --> C[Company record store]
    P --> O[DO SQLite]
    M --> D[Main D1]
    C --> E[One D1 database per company]
```

Use main D1 for permanent issuer records and one D1 database for each company's permanent records. Store sessions and challenges in DO SQLite. Read company policy from the relevant company database when Cedar authorizes a company operation.

## Pending-session interface

The owner confirms that each `PendingSignInStore` implementation receives a `foundation_context::Ctx` at construction.
Its asynchronous `create`, `consume`, and `discard` operations have no context argument.
The store uses the injected wall clock from its stored context to determine expiry.
Reuse the existing pending record. Complete creation before redirect. Complete consumption before the provider exchange.
Keep D1, SQLite, libSQL, and Turso operations in `foundation_db`.
Implement the authentication trait once over those capabilities in `foundation_auth`.
Use a provider-specific implementation only when the shared operations cannot meet the contract.
[Current session types](../../../backends/foundation_auth/src/shared/auth_session.rs)

The existing `UpstreamAuthSessionStore::take` takes `&Ctx` per call, and `social_callback` supplies `&self.ctx`.
`RateLimiterStore` also takes `&Ctx` for its time-dependent operations.
`TursoStorage::open` shows constructor injection by passing its context to the connection gate for timing.
[Existing session trait](../../../backends/foundation_auth/src/shared/auth_session.rs#L154) · [Callback](../../../backends/foundation_auth/src/server/handlers/core.rs#L2190) · [Rate limiter trait](../../../backends/foundation_db/src/core/storage_provider.rs#L579) · [Turso constructor](../../../backends/foundation_db/src/engines/sqlite/turso_backend.rs#L114) · [Connection gate](../../../backends/foundation_db/src/engines/sqlite/conn_gate.rs#L62)

| Option | Mechanics |
| --- | --- |
| Generic key-value adapter | Store a typed record under a namespaced state key. Use atomic insert-if-absent and atomic take. Reject stores that cannot guarantee these operations. The memory adapter supplies both operations for tests. |
| Dedicated SQL adapter | Store an indexed deadline with each row. Use one guarded insert and one delete that returns the claimed row. Purge expired records with a deadline predicate. |

The existing DO key-value adapter inherits a read-then-delete fallback and lacks atomic insert-if-absent. It needs both operations before it can serve the generic adapter. The database itself can support the dedicated SQL option. Workers key-value storage lacks the atomic operations. [Key-value contract](../../../backends/foundation_db/src/core/storage_provider.rs) · [DO store](../../../backends/foundation_db/src/engines/sqlite/cf_do.rs) · [D1 implementation](../../../backends/foundation_db/src/wasm/wasm_storage/d1_wasm.rs)

- Only one caller claims a state. A duplicate insert cannot replace its payload.
- Configure the pending record lifetime. At creation, use the injected wall clock and the lifetime to calculate and store an overflow-safe deadline.
- Consume the record only when the injected clock is before the stored deadline. Deny consumption at or after the deadline, even before cleanup.
- Keep failure details internal. Missing, expired and replayed states can share one invalid-state response. Report datastore and decoding failures as internal failures.
- If a claim may have committed before failure, require a new login. Never recreate the claimed record after a failed provider exchange.
- Each backend chooses how to clean up expired records. Cleanup remains idempotent.

The owner selects a new asynchronous trait and five interchangeable implementations: memory, D1, Durable Object SQLite, libSQL, and Turso. Other interface details remain open for discovery. [Runtime acceptance](05-runtime-acceptance.md)

Use one shared test-first behavior suite across the five implementations. Cover creation without replacement, single-caller consumption, expiry, idempotent discard, account-boundary isolation, and persistence after restart. Native and Workers runners supply runtime-specific drivers. Keep assertions in the shared suite. For each backend, test immediately before, exactly at, and after the deadline with cleanup disabled.
