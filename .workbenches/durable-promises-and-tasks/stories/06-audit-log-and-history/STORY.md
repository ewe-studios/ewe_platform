# Audit log and history

## Glossary

| Term | Definition |
| --- | --- |
| Application Programming Interface (API) | A set of Rust traits, structs, and methods that callers use to interact with a subsystem. |
| Audit event | An immutable record that captures one real state change on a durable promise or task. |
| Coordinated Universal Time (UTC) | The global time standard used for all millisecond timestamps in the store. |
| Cursor pagination | Page-by-page retrieval that uses the last seen sequence number (`after_seq`) instead of row offsets. |
| JavaScript Object Notation (JSON) | A text format that stores structured transition metadata in the `details` field. |
| Monotonic sequence | A strictly increasing integer (`seq`) that orders audit events across the store. |
| Root scope | The normalized lowercase identifier of the root workflow that groups a root promise and its descendants. |
| Structured Query Language (SQL) | The relational database language used by the SQLite and PostgreSQL store backends. |
| Version eight universally unique identifier (UUIDv8) | A deterministic 128-bit identifier derived from a BLAKE3 seed without random number generators. |
| WebAssembly (Wasm) | A portable compilation target verified alongside macOS and Linux builds. |

## Product goals

- `../../GOAL.md`

## Context

Every durable promise and task moves through creation, locking, heartbeats, lock release, lease expiry, document updates, deadline expansion, settlement, cancellation, and deadline expiry.
Operators and workflow developers need a reliable chronological history for debugging, compliance, and post-mortem replay inspection.

Story 6 adds an append-only audit log table, `durable_promise_audit_events`, directly into `0001_setup_tables.sql` for both SQLite and PostgreSQL.
The in-memory backend (`MemoryPromiseStore`) maintains an equivalent append-only event log with a monotonic `u64` sequence starting at `1`.

Every real state transition writes its `PromiseAuditEvent` atomically inside the same store mutation or `execute_batch_statements` transaction.
Pure rejections and idempotent no-op replays write zero audit rows.
Lazy `LeaseExpired` or `Expired` transitions that mutate state write their audit row with `actor_identity: None` atomically before returning `Err(LeaseExpired)` or `Err(DeadlineExpired)`.
No Application Programming Interface (API) method updates or deletes audit events.

```mermaid
flowchart LR
    C["Caller or Worker"] --> T["PromiseTransport"]
    T --> S["PromiseStore Mutation"]
    S --> Tx["Atomic State Update + Audit Insert"]
    Tx --> DB["durable_promise_audit_events"]
    C --> Q["list_audit_events(AuditEventQuery)"]
    Q --> T
    T --> DB
```
*Caption: State mutations append audit events atomically, and callers read chronological pages through `list_audit_events`.*

## Rust runtime

Valtron (`#[valtron_test]`)

## Owner's outcome

As an application developer or operator, I want every real promise and task transition recorded atomically in an append-only audit log so I can query ordered history for one promise or an entire workflow scope.

## Start

A `PromiseStore` (`MemoryPromiseStore` or `SqlPromiseStore` on SQLite or PostgreSQL) and a `DurableTaskClient` backed by `LocalStoreTransport` run promise and task operations with an injected `Clock`.

## Behaviours

- B1: Every real promise and task transition appends one `PromiseAuditEvent` atomically inside the same store mutation or SQL transaction.
- B2: Pure rejections and idempotent no-op replays (`CreateOutcome::Existing` or repeated `expire_deadline` returning `Err(PromiseStoreError::AlreadySettled)`) write zero audit rows.
- B3: `PromiseConfig::audit_heartbeats` defaults to `false` to skip `Heartbeated` events, and records `Heartbeated` events when set to `true`.
- B4: System clock transitions (`LeaseExpired` and `Expired`, including lazy expiry during an authorized call) record `actor_identity: None`, while actor-signed transitions record `actor_identity: Some(signer)`.
- B5: Non-detached ancestor deadline expansion records bottom-up `DeadlineExpanded` events before child `Created` inside the child creation transaction.
- B6: `PromiseStore::list_audit_events`, `PromiseTransport::list_audit_events`, and `DurableTaskClient::list_audit_events` return ordered `AuditEventPage` results filtered by `promise_id`, normalized `root_scope`, or both combined with logical `AND`.
- B7: Cursor pagination (`after_seq`, `limit`, `next_after_seq`) respects `PromiseConfig::max_audit_page_size`, returns an empty page when `effective_limit == 0`, and returns complete non-overlapping pages in strict `seq` order.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | 01-audit-log-and-history | after-feature | Strict spec-by-example acceptance tests in `tests/promises/acceptance/audit.rs` and SQL driver tests pass. |
| 02 | 02-story-verification | after-story | Full verification passes on macOS, Kiri Linux, and WebAssembly (Wasm) targets. |

## Authority and boundaries

This story owns the `durable_promise_audit_events` schema in SQLite and PostgreSQL `0001_setup_tables.sql`, audit types and `PromiseConfig` options in `backends/foundation_core/src/durable/promises/shared/types.rs`, `PromiseStore::list_audit_events` in `store.rs`, `MemoryPromiseStore` recording and querying in `memory.rs`, `PromiseTransport::list_audit_events` and `DurableTaskClient::list_audit_events` in `client.rs`, `SqlPromiseStore` recording and querying in `backends/foundation_db/src/stores/durable_promises/`, acceptance tests in `backends/foundation_core/tests/promises/acceptance/audit.rs`, and SQL driver tests in `backends/foundation_db/tests/sql_promise_store_tests.rs`.
Network transport implementations, audit log archival, and retention pruning remain outside this story.
