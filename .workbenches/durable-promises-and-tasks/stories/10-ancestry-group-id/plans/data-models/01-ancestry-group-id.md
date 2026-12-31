# Data models for Flat ancestry group identifiers and ancestry snapshots

Feature: [01-ancestry-group-id.md](../../features/01-ancestry-group-id.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| `AncestrySnapshot` | Pair of `latest: Option<Promise>` and `latest_resolved: Option<Promise>` | `foundation_core::durable::promises::shared` | Snapshot presence and `latest_resolved` invariants |
| `CreateOutcome` (updated) | Struct variants `Created { promise, ancestry }` and `Existing { promise, ancestry }` | `foundation_core::durable::promises::shared` | Self-excluding create-time snapshots |
| `Promise` / `PromiseHandle` / `Schedule` (extended) | Adds `pub ancestry_group_id: Option<String>` | `PromiseStore` | Flat normalized group tagging |
| `PromiseConfig` (extended) | Adds `pub max_ancestry_group_id_bytes: usize` (default `256`) | Host / caller configuration | Configurable bounds |
| `PromiseStoreError::InvalidAncestryGroupId` | Typed error `{ reason: String }` for normalization or length failures | `foundation_core::durable::promises::shared` | Strict flat validation |

## Model definition for `AncestrySnapshot`

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `latest` | Latest promise in the group regardless of status | `Option<Promise>` | No | `None` | Ordered by `(created_at DESC, id DESC)` |
| `latest_resolved` | Latest `PromiseStatus::Resolved` promise in the group | `Option<Promise>` | No | `None` | Ordered by `(settled_at DESC [NULLS LAST in Postgres], created_at DESC, id DESC)` |

Helper methods:
- `pub const fn is_empty(&self) -> bool`
- `pub fn latest_resolved_result(&self) -> Option<&PromisePayload>`

## Model definition for `normalize_ancestry_group_id` and `PromiseConfig`

- `PromiseConfig::max_ancestry_group_id_bytes: usize` defaults to `256` bytes; builder `pub const fn with_max_ancestry_group_id_bytes(mut self, bytes: usize) -> Self`.
- `normalize_ancestry_group_id(raw: &str, max_bytes: usize) -> Result<String, PromiseStoreError>`:
  1. Trim leading and trailing whitespace (`raw.trim()`).
  2. Lowercase ASCII (`to_ascii_lowercase()`).
  3. Reject empty string with `InvalidAncestryGroupId`.
  4. Reject `utf8_len > max_bytes` or `max_bytes == 0` with `InvalidAncestryGroupId`.
  5. Reject any byte outside `b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_'` with `InvalidAncestryGroupId`.

Valid example: `"  Stream-Orders_01  "` -> `Ok("stream-orders_01")`.
Rejected example: `"a/b"`, `"a.b"`, `"a:b"`, `""`, or `> max_bytes` -> `Err(PromiseStoreError::InvalidAncestryGroupId { .. })`.

## Model definition for `CreateOutcome` and request updates

Add `pub ancestry_group_id: Option<String>` to `Promise`, `PromiseHandle`, `CreatePromiseRequest`, `CreateTaskRequest`, `CreateScheduleRequest`, and `Schedule`.
Include `push_opt_str(&mut out, self.ancestry_group_id.as_deref())` in `CanonicalSigningPayload` for `CreatePromiseRequest`, `CreateTaskRequest`, and `CreateScheduleRequest`.

`CreateOutcome` variants:
- `Created { promise: Promise, ancestry: Option<AncestrySnapshot> }`
- `Existing { promise: Promise, ancestry: Option<AncestrySnapshot> }`

New helper methods on `CreateOutcome` (keeping all existing helpers intact):
- `pub const fn created(promise: Promise, ancestry: Option<AncestrySnapshot>) -> Self`
- `pub const fn existing(promise: Promise, ancestry: Option<AncestrySnapshot>) -> Self`
- `pub const fn ancestry(&self) -> Option<&AncestrySnapshot>`
- `pub fn into_parts(self) -> (Promise, Option<AncestrySnapshot>)`

| Operation | `exclude_promise_id` | Returned `AncestrySnapshot` |
| --- | --- | --- |
| `create_promise` / `create_task` (`ancestry_group_id == None`) | Not applicable | `ancestry: None` |
| `create_promise` / `create_task` (`Created`, `Some(g)`) | `Some(new_promise.id)` | `Some(snapshot)` of latest prior promises in `g`, computed atomically in the same transaction |
| `create_promise` / `create_task` (`Existing`, `Some(g)`) | `Some(existing.id)` | `Some(snapshot)` of current group head in `g` excluding `existing.id` (not frozen at `created_at`) |
| `TaskContext::ancestry_latest()` | `Some(self.promise_id)` | `Ok(None)` if `None`, else `Ok(Some(snapshot))` of current group head excluding `self.promise_id` |
| `get_ancestry_latest(g, None)` | `None` | Current snapshot across all promises in `g` |
| `get_ancestry_latest(g, Some(id))` | `Some(id)` | Current snapshot across all promises in `g` except `id` |

## Relationships and model diagram

```mermaid
erDiagram
    AncestryGroup ||--o{ Promise : "groups 0..N by ancestry_group_id"
    Schedule }o--o| AncestryGroup : "propagates ancestry_group_id to spawned tasks"
```

## State transitions

`AncestrySnapshot` is a derived, read-only projection; it never mutates `Promise` state or expires `Pending` promises.
In `MemoryPromiseStore`, `MemoryState` adds `settled_at_by_id: BTreeMap<PromiseId, u64>` recorded on every terminal settlement (`settle_promise`, `settle_task`, `cancel`, `expire_deadline`) and in `create_inner` whenever `status.is_terminal()`.

## Compatibility requirements

- `get_by_id` and `get_by_name` continue returning `Option<Promise>` without breaking callers.
- `TaskContext::new` keeps its existing signature (defaulting `ancestry_group_id` to `None`); callers attach it via `.with_ancestry_group_id(...)`.

## Owner approval

- Status: Approved (migrated from Story 10 approved specification).
