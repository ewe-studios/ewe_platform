# Issuer runtime acceptance

**Mandatory release gate. UNVERIFIED.**

The current storage fixture and browser sealer test cover individual components. The release gate requires a complete issuer run with main D1, a D1 database for each company, and Durable Object SQLite for sessions and challenges. [Runtime and storage findings](04-runtime-and-storage.md) · [Existing storage results](../../../specifications/completed/71-durable-streams-in-valtron/features/05-storage-backends/feature.md)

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
| Repeat a controlled sign-in | Use a controlled provider and the public login interface in the running Worker. Run the flow again with the same inputs and verify that each run creates a session for the same company user and produces the expected Cedar decision. |
| Verify each live provider | Start from the public login interface and sign in with Google, Facebook and X in separate live runs. Complete the actual provider exchange for each run. |
| Verify email delivery and redemption | Start each email flow from the public login interface. Receive and redeem an actual magic link. In a separate run, receive and redeem an actual email token. |
| Log in with a password | Submit a valid account password from the public login interface. Verify that the issuer checks the password. Verify that an incorrect password creates no session. |
| Complete a callback after eviction | Start a provider login and persist its pending state. Evict the DO before the callback. Route the callback to the same object identifier and complete the issuer flow. |
| Race two callbacks | Send concurrent callbacks for the same state. Verify that only one reaches provider exchange and that a later replay fails. |
| Expire pending state | Run the same expiry cases against memory, D1, DO SQLite, libSQL, and Turso. Use an injected clock and separate records with the same configured lifetime. With cleanup disabled, verify consumption just before the stored deadline and denial at and after it. |
| Enforce company access | Allow an administrator session to perform a company administration operation. Deny the same operation for a Member and for an administrator session from another company. |
| Read an invitation using a bookmark | Create an invitation through the company repository. Read it in a related request through the public interface without passing a D1 bookmark. Verify that the read sees the invitation. |
| Keep revocation authoritative | Start a company session before an independent administrator revokes access. Retry the protected operation through that session. Verify that the fresh Cedar check reads from the primary and denies the operation. |

[Auth build features](../../../backends/foundation_auth/Cargo.toml) · [SQLite class fixture](../../../backends/foundation_db/integration/do_sql/wrangler.toml) · [D1 sessions](https://developers.cloudflare.com/d1/worker-api/d1-database/#withsession)

For every successful sign-in method, verify that the public login flow creates a company session. Use that session for a protected company operation and verify the Cedar decision and the operation result.

## Evidence to record

Record the commit, build features, runtime, storage bindings and result for each check. Use hosted D1 with read replication enabled for the bookmark and revocation checks. Keep secrets and session values out of the evidence.

Record whether each sign-in uses a controlled provider or a live service. Keep separate results for Google, Facebook, X, email magic link, email token and password. Record email delivery and redemption, company session creation, and the protected operation result. The gate remains **UNVERIFIED** until each required check passes in the applicable runtime.
