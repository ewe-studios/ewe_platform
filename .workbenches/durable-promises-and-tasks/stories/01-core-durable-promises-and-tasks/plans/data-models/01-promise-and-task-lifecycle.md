# Data models for Promise and task lifecycle

Feature: [01-promise-and-task-lifecycle.md](../../features/01-promise-and-task-lifecycle.md) (confirmed at commit `a09efde38f28207efb26e04c3f74eccdf6a48ab6`).
Approved research: [01-architecture-and-dependencies.md](../../research/01-architecture-and-dependencies.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| `Promise` | Durable aggregate root for an asynchronous operation | `PromiseStore` (`MemoryPromiseStore` in Feature 01) | `L1`, `L2`, `L5`, `L6`, `L7`, `L8`, `L9`, `I1`–`I8` |
| `Task` | Optional executable face linked 1-to-1 via `Promise.task: Option<Task>` | `PromiseStore` | `L2`, `L3`, `L4`, `L6`, `L7`, `L8`, `L9`, `I1`, `I3`–`I6` |
| `PromiseId` / `TaskId` | Deterministic 128-bit universally unique identifier (UUID) v8 seeded from `unique_name` / `task::{promise_name}` via BLAKE3 | `foundation_compact::uuid::UuidV8` | `I1`, Create promise / Create task scenarios |
| `ActorPublicKey` / `RequestSignature` | Opaque cryptographic identity and request signature verified via `SignatureVerifier` | `foundation_compact::crypto` (shared trait types) | `L4`, `L8`, forged-signature scenario |
| `SignedRequest<T>` | Envelope carrying actor public key, payload `T`, and `RequestSignature` | `durable/promises/shared` | `L8`, `L10` |
| `PromiseConfig` | Configurable defaults and size limits (`default_deadline`, max sizes) | Host / caller configuration | Project Rule 8 (no hard-coded limits) |
| `PromiseStoreError` | Typed error enum for every rejection and conflict | `durable/promises/shared` | `L1`–`L10`, all failure scenarios |

## Model definition for `Promise`

Identity: unique `unique_name` (nonempty string) and deterministic `id: PromiseId` (`UuidV8` seeded from `unique_name` alone, never from `version`).
Lifetime: created once ever (`Create promise` or `Create task`), settles at most once from `Pending` to a terminal `PromiseStatus`, never deleted on settlement (`I8`).
Operations: `create_promise`, `create_task`, `get_by_name`, `get_by_id`, `settle_promise` (fails when `Promise.task.is_some()`), `cancel`, `expire_deadline` (plus task operations that settle the linked promise atomically).

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `id` | Deterministic promise identifier | `PromiseId` (`UuidV8` from `BLAKE3(unique_name)`) | Derived | Derived from `unique_name` | Always matches `unique_name` (`I1`) |
| `unique_name` | Intent-scoped unique key | `String` (nonempty, `<= max_name_bytes`) | Yes | None | Reject empty or over-limit; duplicate checks `L1` |
| `root_scope` | Root workflow scope name | `String` (nonempty, no `.`, `<= max_name_bytes`) | Yes | None | Reject empty, dot in root, or mismatch with parent's `root_scope` |
| `root` | Optional root promise identifier of the chain | `Option<PromiseId>` | Derived | `None` for roots; `Some(root_id)` for descendants | `None` iff `parent` is `None`; equals `Some(parent.root.unwrap_or(parent.id))` for all descendants |
| `parent` | Optional direct parent promise | `Option<PromiseId>` | No | `None` | Must exist in same `root_scope` and `root`, non-self, acyclic (`I7`) |
| `detached` | Whether child skips blocking parent | `bool` | No | `false` | Detached children never block parent (`L9`) |
| `action_name` | Action / function name | `String` (nonempty, `<= max_name_bytes`) | Yes | None | Reject empty or over-limit |
| `version` | Immutable action version | `String` (nonempty, `<= max_name_bytes`) | No (taskless), Yes (task) | `"0.0.1"` for local taskless | Reject empty; checked on settle and worker match |
| `data` | Opaque serialized input arguments | `Vec<u8>` (`<= max_data_bytes`) | Yes | Empty bytes | Reject over-limit |
| `data_hash` | Server-computed BLAKE3 digest of `data` | `[u8; 32]` | Derived | `BLAKE3(data)` | Compared on duplicate create (`L1`) |
| `metadata` | Opaque structured key-value metadata | `BTreeMap<String, String>` (`<= max_metadata_bytes`) | No | Empty map | Reject over-limit |
| `requester_identity` | Verified public key of creator | `ActorPublicKey` | Yes | None | Must pass `SignatureVerifier` on create (`L8`) |
| `result` | Nullable outcome payload for any terminal state | `Option<Vec<u8>>` (`<= max_result_bytes`) | No | `None` | `None` while `Pending`; set once on terminal transition |
| `deadline` | Server-clock expiration instant (UTC unix milliseconds) | `u64` (unix ms) | No | `server_now + default_deadline` (24h) | `Create task` rejects `<= server_now`; `Create promise` born `Resolved(None)` if `<= server_now` (`L2`) |
| `status` | Promise lifecycle state | `PromiseStatus` (`Pending`, `Resolved`, `RejectedFailed`, `RejectedTimeout`, `RejectedCancelled`) | Derived | `Pending` (or `Resolved` on past-deadline taskless) | Terminal states are final (`L5`); client cannot set `RejectedTimeout` (`L7`) |
| `task` | Optional linked task record | `Option<Task>` | Derived | `None` (`Create promise`) / `Some(Task)` (`Create task`) | `Some` iff created by `Create task` (`I3`) |

Valid example: `Create promise` for `unique_name = "order_101.fetch_user"`, `root_scope = "order_101"`, `action_name = "fetch_user"`, `version = "0.0.1"`, future `deadline`, valid signature -> stored as `Pending` with `data_hash = BLAKE3(data)` and `task = None`.
Rejected example: Duplicate `Create promise` for `"order_101.fetch_user"` with different `data` bytes -> returns `PromiseStoreError::ParameterConflict` and leaves the existing record unchanged.

## Model definition for `Task`

Identity: `id: TaskId` (`UuidV8` seeded from `task::{promise_name}` alone, never from `version`) and `task_name: String` (`format!("task::{unique_name}")`).
Lifetime: exists only inside `Promise.task: Option<Task>` (`I3`), created atomically by `Create task`, settles atomically with its `Promise` (`L6`).
Operations: `create_task`, `lock_task`, `renew_lease`, `release_lock`, `expire_lease`, `unblock_parent`, `settle_task`, `cancel`, `expire_deadline`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `id` | Deterministic task identifier | `TaskId` (`UuidV8` from `BLAKE3("task::{promise_name}")`) | Derived | Derived from `task::{promise_name}` | Always matches `task::{promise_name}` (`I1`) |
| `task_name` | Linked task name | `String` (`"task::{promise_name}"`) | Derived | Derived from `unique_name` | Immutable |
| `status` | Task lifecycle state | `TaskStatus` (`Pending`, `Locked`, `Unlocked`, `Blocked`, `Fulfilled`, `Failed`, `Expired`, `Cancelled`) | Derived | `Pending` | Terminal iff promise terminal (`I4`, `L6`) |
| `fence` | Monotonic concurrency token | `u64` | Derived | `0` (becomes `1` on first lock) | Strictly increments on lock, release, lease expiry, `Blocked -> Pending` unblock, cancel, deadline expiry (`L3`) |
| `locked_by` | Owning worker verified public key | `Option<ActorPublicKey>` | Derived | `None` | Non-null always in `Locked`, optional in `Blocked`, always `None` in `Pending`, `Unlocked`, and terminal states (`I5`) |
| `lock_expires_at` | Lease expiration instant (UTC unix ms) | `Option<u64>` | Derived | `None` | Present iff `locked_by.is_some()`; always `<= promise.deadline` (`I5`) |

Valid example: Worker A locks `Pending` task with positive `lease_duration` -> `status = Locked`, `fence = 1`, `locked_by = Some(worker_a_pk)`, `lock_expires_at = Some(min(now + lease, deadline))`.
Rejected example: Worker A calls `lock_task` or `renew_lease` with `lease_duration = 0` -> returns `PromiseStoreError::InvalidLeaseDuration` and changes no state or fence.

## Model definition for `PromiseConfig`

| Field | Meaning | Type | Required | Default | Validation |
| --- | --- | --- | --- | --- | --- |
| `default_deadline` | Default lifetime when caller omits deadline | `Duration` | No | `86_400s` (24 hours, matching Resonate TypeScript SDK) | Must be `> 0` |
| `max_name_bytes` | Maximum length of `unique_name`, `root_scope`, `action_name`, `version` | `usize` | No | `1024` bytes | Must be `> 0` |
| `max_data_bytes` | Maximum opaque `data` payload size | `usize` | No | `1_048_576` bytes (1 MiB, nginx default body limit) | Must be `> 0` |
| `max_result_bytes` | Maximum opaque `result` payload size | `usize` | No | `1_048_576` bytes (1 MiB) | Must be `> 0` |
| `max_metadata_bytes` | Maximum combined metadata size | `usize` | No | `65_536` bytes (64 KiB) | Must be `> 0` |
| `max_lease_duration` | Upper cap on a single lock or renew lease duration | `Duration` | No | `3_600s` (1 hour) | Must be `> 0` |

## Relationships and model diagram

```mermaid
erDiagram
    Promise ||--o| Task : "owns 0 or 1 via Option<Task>"
    Promise ||--o{ Promise : "parent of 0..N same-root children"
```

- Each `Task` belongs to exactly one `Promise` via `Promise.task: Option<Task>` (`I3`).
- A `Promise` has zero or one `parent` `Promise` in the same `root_scope`, forming an acyclic tree (`I7`).
- Non-detached (`detached = false`) pending children keep their parent's `Task` in `Blocked` (`L9`).
- Detached (`detached = true`) children keep their `parent` link for traceability but never block their parent.

## State transitions

### Promise lifecycle

```mermaid
stateDiagram-v2
    [*] --> Pending : Create promise (future) or Create task (future)
    [*] --> Resolved : Create promise (deadline <= now, result = None)
    Pending --> Resolved : settle_promise or Task -> Fulfilled
    Pending --> RejectedFailed : settle_promise or Task -> Failed
    Pending --> RejectedCancelled : Cancel promise (requester or locked worker)
    Pending --> RejectedTimeout : Expire deadline (server clock >= deadline)
```

### Task lifecycle

```mermaid
stateDiagram-v2
    [*] --> Pending : Create task (future deadline)
    Pending --> Locked : Lock task (fence + 1)
    Unlocked --> Locked : Lock task (fence + 1)
    Locked --> Locked : Renew lease (same fence)
    Locked --> Unlocked : Release lock or Expire lease (fence + 1, clear lock)
    Locked --> Blocked : Non-detached pending child created (keep active lock)
    Blocked --> Blocked : More children created, Renew lease, or Release/Expire lease (clear lock, fence + 1)
    Blocked --> Locked : Last non-detached child settles while unexpired lock remains
    Blocked --> Pending : Last non-detached child settles with locked_by == None (fence + 1)
    Locked --> Fulfilled : Settle task success (clear lock, promise -> Resolved)
    Locked --> Failed : Settle task failure (clear lock, promise -> RejectedFailed)
    Pending --> Cancelled : Cancel (fence + 1, promise -> RejectedCancelled)
    Locked --> Cancelled : Cancel (clear lock, fence + 1, promise -> RejectedCancelled)
    Unlocked --> Cancelled : Cancel (fence + 1, promise -> RejectedCancelled)
    Blocked --> Cancelled : Cancel (clear lock, fence + 1, promise -> RejectedCancelled)
    Pending --> Expired : Server deadline (fence + 1, promise -> RejectedTimeout)
    Locked --> Expired : Server deadline (clear lock, fence + 1, promise -> RejectedTimeout)
    Unlocked --> Expired : Server deadline (clear lock, fence + 1, promise -> RejectedTimeout)
    Blocked --> Expired : Server deadline (clear lock, fence + 1, promise -> RejectedTimeout)
```

- Every mutating call checks `server_now >= deadline` first and triggers `Expired` / `RejectedTimeout` before rejecting the call (`L7`).
- Settling or cancelling any terminal promise writes nothing and returns `PromiseStoreError::AlreadySettled(Box<Promise>)` (`L5`).
- Serialization uses `serde` with deterministic field ordering and `BTreeMap` for `metadata` so identical payloads produce identical `data_hash` digests.

## Compatibility requirements

- Adding optional `document_blob` and `document_metadata` (Story 3) extends `Promise` additively without changing existing fields, ID seeding, or state transitions.
- Adding intent-scoped naming validation (Story 2) enforces stricter `unique_name` / `root_scope` syntax without changing `PromiseId` / `TaskId` seeding (`UuidV8` over `unique_name` and `task::{promise_name}`).
- Adding the `foundation_db` SQL backend implements the same `PromiseStore` trait and preserves every invariant (`I1`–`I8`) and error variant.

## Owner approval

- Status: Approved.
- Reviewed revision: `eff47b2294f30e64fe935e68728dd3fbf1434766`.
- Approval quote and date: `"ok, approved"` (2026-12-26).
