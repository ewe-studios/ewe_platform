# Preliminary Conformance and Edge-Case Matrix (Story 1)

## Purpose

This document defines the Resonate-inspired property catalogue and edge-case test matrix for Story 1 (`PromiseStore`, `MemoryPromiseStore`, and `DurablePromises`).
It adapts the formal state and transition checks from `resonatehq/resonate-specification` (`properties.lean` and `liveness.lean`) to our simpler parent-child model so we verify our design meets and exceeds those guarantees.

## Deliberate Differences from Resonate

| Area | Resonate Model | Our Model |
| --- | --- | --- |
| Blocking and resume | Separate callbacks table and `task.suspect` | Parent-child tree drives `Blocked` and unblocking directly; `detached = true` opts out |
| Duplicate create with changed payload | Idempotency key returns existing promise without hashing data | Server computes BLAKE3 `data_hash` and rejects parameter or payload mismatch immediately |
| Create response indicator | HTTP status code only | Typed `CreateOutcome` (`Created(Promise)` vs `Existing(Promise)`) with `handle()` and `into_future()` |
| Naming bounds | Unbounded or server-specific strings | Backend-owned `NameLimits` value struct; strict `PromiseName` grammar; zero silent truncation |
| Actor identity | Caller-supplied worker ID | Cryptographic `ActorPublicKey` with signed requests (`ActorSigner` / `SignatureVerifier`) |

## Property Catalogue

Every property runs across deterministic simulation testing (DST) traces and `proptest` state-machine runs.

### 1. Single-Object State Predicates (`well_formed_*`)

| ID | Predicate | Rule |
| --- | --- | --- |
| `WF1` | `well_formed_task_lock_pair` | A `Locked` task has both `locked_by.is_some()` and `lock_expires_at.is_some()`. A `Pending`, `Unlocked`, or terminal task has both `None`. |
| `WF2` | `well_formed_blocked_lock_pair` | A `Blocked` task has either both `locked_by` and `lock_expires_at` set, or both `None`. |
| `WF3` | `well_formed_lease_cap` | Whenever `lock_expires_at` is `Some(ts)`, `ts <= promise.deadline`. |
| `WF4` | `well_formed_promise_task_coupling` | `Pending` promise pairs only with non-terminal task (`Pending`, `Locked`, `Unlocked`, `Blocked`). `Resolved` pairs with `Fulfilled`; `RejectedFailed` with `Failed`; `RejectedTimeout` with `Expired`; `RejectedCancelled` with `Cancelled`. |
| `WF5` | `well_formed_promise_name` | Every stored `unique_name` parses under `PromiseName::parse` (ignoring later tightened limits on read), and its deterministic `PromiseId` and `TaskId` match stored IDs. |
| `WF6` | `well_formed_root_and_parent` | A root promise has `root == None`, `parent == None`, and `depth == 0`. A child promise has `root == Some(root_id)`, `parent == Some(parent_id)`, and `depth >= 1`. |

### 2. Cross-Object Consistency Predicates (`consistent_*`)

| ID | Predicate | Rule |
| --- | --- | --- |
| `CS1` | `consistent_parent_blocking` | A task is `Blocked` if and only if it has at least one direct non-detached (`detached == false`) child promise in state `Pending`. |
| `CS2` | `consistent_detached_children` | A `detached == true` child never causes its parent to enter `Blocked` and never prevents its parent from unblocking or settling. |
| `CS3` | `consistent_root_lineage` | Every child's `root` equals its parent's `root` (or `parent.id` when parent is a root), and `parsed.root_name == root_scope`. |
| `CS4` | `consistent_cancel_cascade` | After cancelling a promise `P`, every descendant of `P` that was `Pending` is `RejectedCancelled` (with task `Cancelled` and cleared lock), while already-settled descendants keep their prior terminal state and result. |

### 3. Transition & Monotonicity Predicates (`preserved_*` / `monotone_*`)

| ID | Predicate | Rule |
| --- | --- | --- |
| `MT1` | `monotone_promise_set` | Once created, a promise never disappears from storage. |
| `MT2` | `preserved_immutable_fields` | `id`, `unique_name`, `root_scope`, `root`, `parent`, `action_name`, `version`, `data`, `data_hash`, `requester_identity`, `detached`, and `deadline` never change after creation. |
| `MT3` | `preserved_terminal_settlement` | Once a promise enters any terminal state, its `status`, `result`, and linked task's terminal `status` never change. |
| `MT4` | `monotone_task_fence` | For every task, `next.fence >= prev.fence`, and `next.fence > prev.fence` on every lock, release, lease expiry, unlock-on-unblock, and cancel. |
| `MT5` | `preserved_state_on_error` | Any rejected signature, naming, lineage, lock, fence, or conflict error leaves all stored promises, tasks, and fences unchanged. |

## Edge-Case Test Matrix (Step 4)

1. **Exact boundary ticks**:
   - `server_now == deadline - 1` succeeds; `server_now == deadline` triggers `RejectedTimeout` / `Expired` and rejects mutation.
   - `server_now == lock_expires_at - 1` allows renew/settle; `server_now == lock_expires_at` expires lease and increments `fence`.
2. **Blocked lease expiry and dual unblock paths**:
   - Parent `P` spawns Child 1 (`Blocked` with Worker A's lock).
   - Path A: Child 1 settles before `lock_expires_at` -> `P` returns to `Locked` for Worker A with unchanged `fence`.
   - Path B: Worker A's lease expires while `Blocked` -> `P` stays `Blocked` with `locked_by = None` and `fence + 1`; when Child 1 settles, `P` moves to `Pending` with `fence + 2`.
3. **Stale worker fencing race**:
   - Worker A loses lease -> Worker B locks with newer `fence` -> Worker A attempts `create_promise` (child), `create_task` (child), `renew_lease`, `release_lock`, `settle_task`, and `cancel` with old `fence`; every call fails and preserves Worker B's state.
4. **Idempotent replay after settlement**:
   - Replaying `create_promise` / `create_task` after settlement with identical parameters and `data_hash` returns `CreateOutcome::Existing(settled_promise)` unchanged.
   - Replaying with different `data_hash`, `action_name`, `version`, or task shape fails with conflict.
5. **Mixed cancel cascade**:
   - Deep tree (`R -> c1 -> c1::c2 -> c1::c2::c3`, plus already-resolved sibling `c1::done` and detached branch `c1::detached`).
   - Cancelling `c1` cancels `c1`, `c1::c2`, `c1::c2::c3`, and still-pending `c1::detached`, leaves `c1::done` `Resolved`, and leaves `R` unblocked (not cancelled).
6. **Future wakeups on every terminal state**:
   - `BoundCreateOutcome::into_future()` and `CreateOutcome::into_future(store)` resolve immediately on already-settled promises and wake via `Waker` when settled by `settle_promise`, `settle_task`, `cancel`, or `expire_deadline`.
7. **Naming and Unicode boundaries**:
   - Single colon `:`, triple colon `:::`, second dot, leading `task::`, bare `"task"`, zero-width joiner (`\u{200D}`), bidi override (`\u{202E}`), exact `max_segment_bytes`, `max_name_bytes`, `max_nesting_depth`, and read compatibility after tightened `NameLimits`.
