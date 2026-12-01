# Pending sign-in store

Status: Proposed for owner approval before implementation.

## Glossary

| Term | Meaning |
| --- | --- |
| Pending sign-in | A record that preserves provider login details until the callback arrives. |
| State | An opaque value that identifies one pending sign-in within its account boundary. |
| Consume | Claim a valid record once and return its stored value. |
| Behavior-driven development (BDD) | A method that expresses each test as a starting condition, action, and expected result. |
| Durable Object (DO) | A Cloudflare instance with private persistent storage. |
| Driver | Test code that opens a store for one scenario and supplies its clock and account boundary. |

## Public interface

Add a new asynchronous trait named `PendingSignInStore` in `foundation_auth`.
Reuse the existing `UpstreamAuthSession` payload. Inject a store for the selected company or main application.
The host supplies the clock through the existing context. Each operation returns a typed result.
The proposed signatures below show the public behavior. Use the repository's async trait convention for dynamic dispatch.

```rust
#[async_trait]
pub trait PendingSignInStore: Send + Sync {
    async fn create(&self, session: &UpstreamAuthSession) -> Result<(), PendingSignInError>;
    async fn consume(&self, state: &str) -> Result<UpstreamAuthSession, PendingSignInError>;
    async fn discard(&self, state: &str) -> Result<(), PendingSignInError>;
}
```

Creation rejects an occupied state without replacing its payload. Consumption returns a live record to at most one caller.
At the expiry deadline, consumption refuses the record. Discard succeeds if the record is already absent.
Keep a storage failure distinct from an unavailable sign-in. An uncertain claim requires a new login.
Review existing callers and the previous public trait before migration. Preserve compatibility where callers depend on it.

## Storage and integration

```mermaid
flowchart LR
    Issuer[Issuer handlers] --> Store[PendingSignInStore]
    Suite[Shared BDD scenarios] --> Store
    Store --> Memory[Memory]
    Store --> Repository[Injected database adapter]
    Repository --> D1[D1]
    Repository --> Object[Durable Object SQLite]
    Repository --> Libsql[libSQL]
    Repository --> Turso[Turso]
```

The issuer and the executable specification call the same asynchronous interface.

Use the existing database adapters for all four persistent stores. Share record encoding, expiry checks, and error handling.
Use an atomic conditional insert and an atomic claim for each adapter.
Add the missing atomic operations to the DO adapter if the implementation uses the common key-value interface.
Update issuer registration, request handlers, and context lookup to accept the new trait.
Await creation before redirect. Await consumption before exchanging the provider code.

## Executable specification

Write one shared suite under the crate's tests directory. Register it in the existing test structure.
Each driver supplies a fresh boundary and independent handles that share that boundary.
Iterate over native drivers in a native runner. Call the same scenarios for D1 and DO SQLite in the Workers runtime.
Use drivers only for setup, teardown, and runtime differences. Keep assertions in the shared suite.

| Given | When | Then |
| --- | --- | --- |
| A live record | A callback consumes its state | It receives the original provider data. A second callback receives no record. |
| Two different records with one state | Two callers create them concurrently | Exactly one create succeeds. Consumption returns the winning payload. |
| One live record | Two callers consume it concurrently | Exactly one receives the record. |
| A configured expiry | The clock reaches the deadline | Consumption succeeds just before the deadline and fails at or after it. Use a fresh record per case. |
| A live record | A caller discards it twice | Both discards succeed. Consumption finds no record. |
| Two account boundaries with the same state | One boundary consumes its record | The other boundary retains its own record. |
| A persistent store with a pending record | The driver reopens that store | A callback can claim the original record once. |

Run the restart scenario on each persistent driver. Memory has process lifetime.
Use the existing provider fixture to check that a refused claim prevents provider exchange.
The store suite verifies the public storage contract. The issuer check verifies its use at the callback boundary.

## Delivery steps

1. Write each shared behavior test before implementing its behavior. Record the first failure.
2. Implement the new trait for memory and the four database providers. Run the shared scenarios for every applicable driver.
3. Inject the trait into the issuer and run the callback integration checks.
4. Record runtime, driver, result, and persistence coverage. Run applicable crate checks with the shared Cargo target.
5. Keep the full authentication release gate separate. Passing store tests supplies evidence for its storage dependency.

[Existing session record](../../../../backends/foundation_auth/src/shared/auth_session.rs) · [Atomic consumption tests](../../../../backends/foundation_db/tests/kv_take_tests.rs) · [Conditional creation tests](../../../../backends/foundation_db/tests/insert_if_absent_tests.rs) · [Workers fixture](../../../../backends/foundation_db/integration/do_sql/src/lib.rs) · [Release gate](../../discovery/05-runtime-acceptance.md)
