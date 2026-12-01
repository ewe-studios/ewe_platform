# Issuer runtime acceptance

**Mandatory release gate. UNVERIFIED.**

The current storage fixture and browser sealer test cover individual components. The release gate requires a complete issuer run with main D1, a D1 database for each company, and Durable Object SQLite for sessions and challenges. [Runtime and storage findings](04-runtime-and-storage.md) · [Existing storage results](../../completed/71-durable-streams-in-valtron/features/05-storage-backends/feature.md)

## Glossary

| Term | Meaning |
| --- | --- |
| Durable Object (DO) | A Cloudflare compute instance with its own persistent storage. |
| D1 | A managed Cloudflare database that uses SQLite. |
| WebAssembly (Wasm) | The compiled instruction format that runs in a Cloudflare Worker. |
| Bookmark | An opaque D1 value that identifies a database version seen by a session. |
| Cedar | The policy engine that decides whether an identity can perform an operation. |

## Required checks

| Check | Pass condition |
| --- | --- |
| Build and start the issuer | Build auth, Cedar and the storage adapters together for Worker Wasm. Start the real Worker with main D1, separate company databases, and a SQLite DO class. |
| Log in with a password | Submit a valid account password to the running issuer. Verify that the real password check creates a usable issuer session. Verify that an incorrect password creates no session. |
| Complete a callback after eviction | Start a provider login and persist its pending state. Evict the DO before the callback. Route the callback to the same object identifier and complete the issuer flow. |
| Race two callbacks | Send concurrent callbacks for the same state. Verify that only one reaches provider exchange and that a later replay fails. |
| Expire pending state | Use an injected clock to exercise both sides of the deadline and the exact boundary. Verify that expired state cannot authorize a callback. |
| Enforce company access | Allow an administrator session to perform a company administration operation. Deny the same operation for an ordinary member and for an administrator session from another company. |
| Read an invitation using a bookmark | Create an invitation in company D1 and capture its bookmark. Read the invitation in a separate request with that company's bookmark. Verify that the read sees the invitation. |
| Keep revocation authoritative | Capture a company bookmark before an independent administrator revocation. Retry a protected operation with the old bookmark. Verify that the fresh Cedar check reads from the primary and denies the operation. |

[Auth build features](../../../backends/foundation_auth/Cargo.toml) · [SQLite class fixture](../../../backends/foundation_db/integration/do_sql/wrangler.toml) · [D1 sessions](https://developers.cloudflare.com/d1/worker-api/d1-database/#withsession)

## Evidence to record

Record the commit, build features, runtime, storage bindings and result for each check. Use hosted D1 with read replication enabled for the bookmark and revocation checks. Keep secrets and session values out of the evidence.
