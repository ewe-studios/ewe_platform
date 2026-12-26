# Plan for Promise and task lifecycle

Feature: [01-promise-and-task-lifecycle.md](../../../features/01-promise-and-task-lifecycle.md).
Data model plan: [01-promise-and-task-lifecycle.md](../../data-models/01-promise-and-task-lifecycle.md).
Approved research: [01-architecture-and-dependencies.md](../../research/01-architecture-and-dependencies.md).

## Scope

This plan covers Story 1 (`01-core-durable-promises-and-tasks`), Feature 01 (`01-promise-and-task-lifecycle`).

Affected crates and hosts:

- `backends/foundation_compact`: prerequisite addition of lightweight crypto/hasher traits (`ActorSigner`, `SignatureVerifier`, `ActorPublicKey`, `RequestSignature`, `ByteHasher`), optional `crypto-blake3` and `crypto-sha2` features, and deterministic BLAKE3-seeded `UuidV8`.
- `backends/foundation_core`: new runtime-neutral module `durable::promises::shared` (under `std`) and Valtron layer `durable::promises::valtron` (under `#[cfg(feature = "valtron")]`), plus executable specification, unit, property/model-oracle, deterministic simulation testing (DST), and architecture guard tests.
- Verification hosts: Mac (macOS), Dark Tower (Linux and WebAssembly). Windows native tests on `foundation_core` remain opted out under issue #522 (`ci/packages.toml`); `foundation_compact` runs on Linux, macOS, Windows, and WebAssembly.

Out of scope for Feature 01:

- Intent-scoped naming parser (`root.child::sub_child` — Story 1 Feature 02, immediately following Feature 01).
- Attached documents (`document_blob` and `document_metadata` — Story 3).
- Client transport adapters, proc macros, and `TaskContext` helpers (Stories 4–6).
- Structured Query Language (SQL) persistence and migrations (implemented in `foundation_db` after Feature 01 verification passes).
- Moving concrete cryptographic implementations and JSON Web Tokens (JWT) out of `foundation_auth` into a future `foundation_crypto` crate.

## Outcomes

- Confirmed feature revision: `a09efde38f28207efb26e04c3f74eccdf6a48ab6` (2026-12-26).
- Owner confirmation quote: `"Once you've updated, consider this story feature approved, i am happy with it now"` (followed by `"Yes confirm"`).
- Fresh adversarial review (`spec-adversary`): all 18 findings resolved prior to confirmation.

Agreed observable outcomes:

- `Create promise` and `Create task` create deterministic, unique records idempotently when `(action_name, version, task_shape, data_hash)` match, and reject mismatches as `ParameterConflict` (`L1`).
- Past deadlines fail for new `Create task` requests and immediately resolve new `Create promise` requests with `result = None` (`L2`).
- Workers lock `Pending` or `Unlocked` tasks exclusively with positive lease durations, renew or release locks cleanly, and lose ownership immediately when `server_now >= lock_expires_at` (`L3`, `L4`).
- Creating non-detached pending children marks the parent `Blocked` while preserving the owning worker's active lock; settling the last non-detached child returns the parent to `Locked` (if unexpired lock remains) or `Pending` with incremented `fence` (`L9`).
- Detached children (`detached = true`) never block their parent (`L9`).
- `settle_promise` fails when `Promise.task.is_some()`; `settle_task` settles both `Task` and `Promise` atomically (`L6`).
- Terminal states are permanent and stay durable; later settle or cancel returns `AlreadySettled(Box<Promise>)` (`L5`, `I8`).
- Once `server_now >= deadline`, every mutating call triggers `Expired` / `RejectedTimeout` and fails (`L7`).
- Every mutating request verifies the actor's cryptographic signature; authorized cancel cascades downward to still-pending descendants only (`L8`).

## Models and database

- Data model plan: [01-promise-and-task-lifecycle.md](../../data-models/01-promise-and-task-lifecycle.md), approved at revision `eff47b2294f30e64fe935e68728dd3fbf1434766` (2026-12-26, owner quote: `"ok, approved"`).
- Database plan: omitted for Feature 01. Feature 01 defines the async `PromiseStore` trait and in-memory `MemoryPromiseStore` to prove all laws and invariants first; the SQL backend and migrations will be implemented in `foundation_db` after Feature 01 verification passes.

## Approved research

- [01-architecture-and-dependencies.md](../../research/01-architecture-and-dependencies.md) (approved by owner on 2026-12-26, commit `e0519528`).

## Agreed technical direction and governing rules

| Outcome | Decision and governing rule | Responsibility and dependency | Prohibited choice and reason | Evidence |
| --- | --- | --- | --- | --- |
| Runtime-neutral `std` core + Valtron runtime | Keep `durable::promises::shared` free of `valtron`/`tokio`/`hyper`; gate Valtron adapters under `#[cfg(feature = "valtron")]`; use `#[valtron_test]`. | `foundation_core` (`durable/promises/shared` and `durable/promises/valtron`) | Importing `crate::valtron` in `shared/` breaks `--no-default-features --features std` CI checks. | `01-architecture-and-dependencies.md` Decision 1 |
| Deterministic IDs and `data_hash` | Add `crypto-blake3` (`blake3 = "1.8.5"`, `default-features = false`), `crypto-sha2`, and BLAKE3-seeded `UuidV8` in `foundation_compact`. | `foundation_compact` (prerequisite) consumed by `foundation_core` | Hashing in clients or using non-canonical maps breaks `L1` replay matching. | `01-architecture-and-dependencies.md` Decision 2 |
| Cryptographic actor identity without cycles | Place `ActorSigner`, `SignatureVerifier`, `ActorPublicKey`, `RequestSignature`, and `ByteHasher` traits/types in `foundation_compact::crypto`. | `foundation_compact::crypto` consumed by `foundation_core` | Depending on `foundation_auth` from `foundation_core` creates a Cargo cycle. | `01-architecture-and-dependencies.md` Decision 3 |
| Atomic state transitions and testable storage | Define async `PromiseStore` trait and mutex-guarded `MemoryPromiseStore` in Feature 01; add SQL backend in `foundation_db` later. | `durable::promises::shared::store` and `memory` | Partial multi-step mutations violate `L10` atomicity. | `01-architecture-and-dependencies.md` Decision 4 |
| Deterministic time and configurable limits | Inject server clock via `foundation_context::Ctx` (`ctx.clock().wall_now()`); store defaults and caps on `PromiseConfig`. | `MemoryPromiseStore` and `PromiseService` | Direct `SystemTime::now()` or hard-coded constants violate Rules 8 and 11. | `01-architecture-and-dependencies.md` Decision 5 |
| Verification depth | Use `derive_more` errors, `ewe_specs` executable specs, `proptest` model oracle, DST (`SimulatedClock`), and `shared/` architecture guard; defer Lean/Bend. | `foundation_core/tests/` | Skipping model oracle or DST leaves concurrency and expiry edge cases unproven. | `01-architecture-and-dependencies.md` Decision 6 |

## Design

### Request flow and atomic transition guard

```mermaid
flowchart LR
    Req[SignedRequest] --> Sig{SignatureVerifier passes?}
    Sig -->|No| ErrSig[InvalidSignature]
    Sig -->|Yes| Lock[Acquire atomic store guard]
    Lock --> Clock[Read server_now from Ctx clock]
    Clock --> Exp{Pending and server_now >= deadline?}
    Exp -->|Yes| Timeout[Set Expired and RejectedTimeout, unblock parent]
    Timeout --> ErrExp[Return DeadlineExpired]
    Exp -->|No| Apply[Validate laws L1..L9 and apply atomic transition]
    Apply --> Done[Commit and return Promise or typed PromiseStoreError]
```

### Key interfaces

1. **`foundation_compact::crypto` and `foundation_compact::uuid`**:
   - `ActorPublicKey(Vec<u8>)`, `RequestSignature(Vec<u8>)`, `CryptoError`.
   - `trait ActorSigner: Send + Sync` (`public_key(&self) -> &ActorPublicKey`, `sign(&self, message: &[u8]) -> Result<RequestSignature, CryptoError>`).
   - `trait SignatureVerifier: Send + Sync` (`verify(&self, public_key: &ActorPublicKey, message: &[u8], signature: &RequestSignature) -> Result<(), CryptoError>`).
   - `trait ByteHasher` + `Blake3Hasher` (`#[cfg(feature = "crypto-blake3")]`) + `Sha256Hasher` (`#[cfg(feature = "crypto-sha2")]`).
   - `UuidV8::from_seed_bytes([u8; 16])` and `UuidV8::from_blake3_seed(seed: &[u8])` (`#[cfg(feature = "crypto-blake3")]`).
2. **`foundation_core::durable::promises::shared`**:
   - `Promise`, `Task`, `PromiseId`, `TaskId`, `PromiseStatus`, `TaskStatus`, `PromiseConfig`, `PromiseStoreError`, `SignedRequest<T>`.
   - Async `PromiseStore` trait exposing:
     - `create_promise`
     - `create_task`
     - `get_by_name`
     - `get_by_id`
     - `lock_task`
     - `renew_lease`
     - `release_lock`
     - `expire_lease`
     - `settle_promise`
     - `settle_task`
     - `cancel`
     - `expire_deadline`
   - `MemoryPromiseStore` holding a `Mutex<MemoryState>`, `Ctx` (`ctx.fork()`), `Arc<dyn SignatureVerifier>`, and `PromiseConfig`.
   - Every operation runs under one mutex lock acquisition for strict `L10` atomicity and instruments state transitions with `tracing::{info!, debug!, warn!, error!, instrument}`.
3. **`foundation_core::durable::promises::valtron`** (`#[cfg(feature = "valtron")]`):
   - Thin Valtron-facing async helpers and `Ctx` integration (`DurablePromises<S>`).

## Code layout

### Prerequisite (`backends/foundation_compact/`)

- `backends/foundation_compact/Cargo.toml`: add optional `blake3 = { version = "1.8.5", default-features = false, optional = true }`, `sha2 = { workspace = true, default-features = false, optional = true }`, and features `crypto-blake3`, `crypto-sha2`.
- `backends/foundation_compact/src/crypto/signing.rs`: `ActorPublicKey`, `RequestSignature`, `CryptoError`, `ActorSigner`, `SignatureVerifier`.
- `backends/foundation_compact/src/hash.rs` (or `src/crypto/hasher.rs`): `ByteHasher`, `Blake3Hasher`, `Sha256Hasher`.
- `backends/foundation_compact/src/uuid.rs`: `UuidV8` with `from_seed_bytes` and `from_blake3_seed`.
- `backends/foundation_compact/tests/crypto_hashing_uuid_tests.rs`: unit and determinism tests for `UuidV8`, `Blake3Hasher`, `Sha256Hasher`, and signer traits.

### Core (`backends/foundation_core/`)

- `backends/foundation_core/Cargo.toml`: enable `foundation_compact` feature `crypto-blake3`; add `ewe_specs = { workspace = true }` under `[dev-dependencies]`.
- `backends/foundation_core/src/durable/mod.rs`: export `pub mod promises;`.
- `backends/foundation_core/src/durable/promises/mod.rs`: export `pub mod shared;` and `#[cfg(feature = "valtron")] pub mod valtron;`.
- `backends/foundation_core/src/durable/promises/shared/mod.rs`: re-exports and canonical signing payload encoding.
- `backends/foundation_core/src/durable/promises/shared/types.rs`: `Promise`, `Task`, `PromiseId`, `TaskId`, `PromiseStatus`, `TaskStatus`, `PromiseConfig`, `SignedRequest<T>`, request structs.
- `backends/foundation_core/src/durable/promises/shared/error.rs`: `PromiseStoreError` (`derive_more`).
- `backends/foundation_core/src/durable/promises/shared/store.rs`: async `PromiseStore` trait.
- `backends/foundation_core/src/durable/promises/shared/memory.rs`: `MemoryPromiseStore` implementing `PromiseStore` with `tracing` instrumentation.
- `backends/foundation_core/src/durable/promises/valtron/mod.rs`: Valtron wrapper `DurablePromises<S>` (`#[cfg(feature = "valtron")]`).

### Tests (`backends/foundation_core/tests/`)

- `backends/foundation_core/tests/infra/helpers/promise_signer.rs`: deterministic BLAKE3 test `ActorSigner` / `SignatureVerifier`.
- `backends/foundation_core/tests/infra/fixtures/promise_fixture.rs`: isolated per-scenario fixture owning `SimulatedClock`, `Ctx`, `MemoryPromiseStore`, and signers.
- `backends/foundation_core/tests/acceptance/promise_lifecycle.rs`: executable specification (`ewe_specs` + `#[valtron_test]`) with protocol trait, DSL, and `MemoryPromiseStore` driver covering all 43 scenarios.
- `backends/foundation_core/tests/units/promise_lifecycle_units.rs`: 100%-coverage unit tests + `proptest` reference model oracle verifying `L1`–`L10` and `I1`–`I8` + DST clock-advance tests.
- `backends/foundation_core/tests/integration/promise_architecture.rs`: architecture guard proving `durable/promises/shared/` imports no `valtron`, `tokio`, `hyper`, or `foundation_http`, plus `std`-only compilation check.

## Implementation steps

1. Implement and verify the `foundation_compact` prerequisite (`crypto-blake3`, `crypto-sha2`, `UuidV8`, `ActorSigner`, `SignatureVerifier`, `ByteHasher`) on Mac and Dark Tower (including WebAssembly).
2. Write the executable specification (`tests/acceptance/promise_lifecycle.rs`) and protocol driver for all 44 Feature 01 scenarios; confirm scenario parity and lock `features/01-promise-and-task-lifecycle.md`, `plans/data-models/01-promise-and-task-lifecycle.md`, `plans/technicals/01-promise-and-task-lifecycle/core.md`, and `tests/acceptance/promise_lifecycle.rs` together.
3. Implement `durable::promises::shared` (`types.rs`, `error.rs`, `store.rs`, `memory.rs`) and `durable::promises::valtron` until all 44 acceptance scenarios pass.
4. Write unit tests, `proptest` model oracle, DST clock-advance tests (`tests/units/promise_lifecycle_units.rs`), and the architecture guard (`tests/integration/promise_architecture.rs`) to reach 100% coverage of Feature 01 production code.
5. Run fresh verification agents for format, lint (`clippy -D warnings`), tests, `cargo hack --feature-powerset`, WebAssembly checks, mutation check, determinism check, and releasability check.

## Executable specification

```text
acceptance-source: backends/foundation_core/tests/acceptance/promise_lifecycle.rs
acceptance-package: foundation_core
acceptance-target: promise_lifecycle
```

| Scenario | Rust test |
| --- | --- |
| Creating a new taskless promise with a future deadline succeeds | `memory::creating_a_new_taskless_promise_with_a_future_deadline_succeeds` |
| Creating a new task with a future deadline creates both promise and task atomically | `memory::creating_a_new_task_with_a_future_deadline_creates_both_promise_and_task_atomically` |
| Creating a promise or task with an existing unique name and matching parameters is idempotent | `memory::creating_a_promise_or_task_with_an_existing_unique_name_and_matching_parameters_is_idempotent` |
| Creating a promise or task with an existing unique name and different parameters fails | `memory::creating_a_promise_or_task_with_an_existing_unique_name_and_different_parameters_fails` |
| Creating a promise or task with an existing settled unique name and matching parameters returns the settled record | `memory::creating_a_promise_or_task_with_an_existing_settled_unique_name_and_matching_parameters_returns_the_settled_record` |
| Creating a taskless promise with a past deadline resolves immediately | `memory::creating_a_taskless_promise_with_a_past_deadline_resolves_immediately` |
| Creating a task with a past deadline fails | `memory::creating_a_task_with_a_past_deadline_fails` |
| Worker locks a pending task and renews its lease | `memory::worker_locks_a_pending_task_and_renews_its_lease` |
| Locking or renewing a task with a zero lease duration fails unchanged | `memory::locking_or_renewing_a_task_with_a_zero_lease_duration_fails_unchanged` |
| Owning worker explicitly releases a locked task back to unlocked | `memory::owning_worker_explicitly_releases_a_locked_task_back_to_unlocked` |
| Concurrent lock attempts allow only one worker to win | `memory::concurrent_lock_attempts_allow_only_one_worker_to_win` |
| Worker locks an unlocked task after a previous lease expired | `memory::worker_locks_an_unlocked_task_after_a_previous_lease_expired` |
| Worker cannot lock a blocked task | `memory::worker_cannot_lock_a_blocked_task` |
| Server unlocks a locked task and increments fence when lock_expires_at passes | `memory::server_unlocks_a_locked_task_and_increments_fence_when_lock_expires_at_passes` |
| Stale worker renew fails immediately once lock_expires_at passes | `memory::stale_worker_renew_fails_immediately_once_lock_expires_at_passes` |
| Stale worker settle fails after another worker locks the task | `memory::stale_worker_settle_fails_after_another_worker_locks_the_task` |
| Worker cannot settle a pending or unlocked task without locking it first | `memory::worker_cannot_settle_a_pending_or_unlocked_task_without_locking_it_first` |
| Another worker cannot spoof a locked task using the current fence | `memory::another_worker_cannot_spoof_a_locked_task_using_the_current_fence` |
| Forged or invalidly signed request claiming another actor's public key fails | `memory::forged_or_invalidly_signed_request_claiming_another_actors_public_key_fails` |
| Creating one or more pending children marks the parent blocked while keeping the owning worker's lock | `memory::creating_one_or_more_pending_children_marks_the_parent_blocked_while_keeping_the_owning_workers_lock` |
| Blocked parent cannot settle while any child remains pending | `memory::blocked_parent_cannot_settle_while_any_child_remains_pending` |
| Lease expiry while blocked clears worker ownership and keeps the parent blocked | `memory::lease_expiry_while_blocked_clears_worker_ownership_and_keeps_the_parent_blocked` |
| Settling the last pending child returns a live-locked parent to locked | `memory::settling_the_last_pending_child_returns_a_live_locked_parent_to_locked` |
| Settling the last pending child moves an unlocked blocked parent to pending | `memory::settling_the_last_pending_child_moves_an_unlocked_blocked_parent_to_pending` |
| Settling one of two pending children keeps the parent blocked until both settle | `memory::settling_one_of_two_pending_children_keeps_the_parent_blocked_until_both_settle` |
| Creating an already-settled child does not block the parent | `memory::creating_an_already_settled_child_does_not_block_the_parent` |
| Creating a detached child does not block the parent | `memory::creating_a_detached_child_does_not_block_the_parent` |
| Stale worker cannot create a child under a parent task | `memory::stale_worker_cannot_create_a_child_under_a_parent_task` |
| Parent task cannot create a child under a different root or create a parent cycle | `memory::parent_task_cannot_create_a_child_under_a_different_root_or_create_a_parent_cycle` |
| Caller settles a taskless promise into resolved with matching version | `memory::caller_settles_a_taskless_promise_into_resolved_with_matching_version` |
| Caller settles a taskless promise into rejected_failed with failure details | `memory::caller_settles_a_taskless_promise_into_rejected_failed_with_failure_details` |
| Taskless promise rejects settlement with a mismatched version | `memory::taskless_promise_rejects_settlement_with_a_mismatched_version` |
| Task-backed promise rejects direct taskless settlement | `memory::task_backed_promise_rejects_direct_taskless_settlement` |
| Owning worker fulfills a locked task | `memory::owning_worker_fulfills_a_locked_task` |
| Owning worker fails a locked task | `memory::owning_worker_fails_a_locked_task` |
| Settling an already settled promise returns AlreadySettled without modifying state | `memory::settling_an_already_settled_promise_returns_already_settled_without_modifying_state` |
| Client cannot directly set rejected_timeout | `memory::client_cannot_directly_set_rejected_timeout` |
| Overdue promise times out and rejects any late mutation | `memory::overdue_promise_times_out_and_rejects_any_late_mutation` |
| Pending, unlocked, or blocked overdue task expires when deadline passes | `memory::pending_unlocked_or_blocked_overdue_task_expires_when_deadline_passes` |
| Requester cancels a parent promise and cascades downward to pending descendants only | `memory::requester_cancels_a_parent_promise_and_cascades_downward_to_pending_descendants_only` |
| Cancelling a child leaves its parent and siblings intact and helps unblock the parent | `memory::cancelling_a_child_leaves_its_parent_and_siblings_intact_and_helps_unblock_the_parent` |
| Owning worker cancels its own locked or blocked task | `memory::owning_worker_cancels_its_own_locked_or_blocked_task` |
| Unauthorized caller cannot cancel another requester's promise | `memory::unauthorized_caller_cannot_cancel_another_requesters_promise` |
| Cancelling an already settled promise returns AlreadySettled | `memory::cancelling_an_already_settled_promise_returns_already_settled` |

## Tests and evidence

| Check or risk | Host and command | Expected result | Evidence |
| --- | --- | --- | --- |
| `foundation_compact` tests + wasm | Mac & local Linux (Kiri): `cargo run --locked --profile uat -p foundation_ci -- run foundation_compact` | Exit 0 on native and both wasm runs | Recorded in `progress.md` |
| `foundation_core` macOS tests | Mac: `cargo run --locked --profile uat -p foundation_ci -- run foundation_core --step test` | Exit 0; all 44 acceptance tests, unit/property/DST, and architecture guard pass | Recorded in `progress.md` |
| `foundation_core` Linux full CI | Local Linux (Kiri, or Dark Tower when available): `cargo run --locked --profile uat -p foundation_ci -- run foundation_core` | Exit 0 across all feature sets | Recorded in `progress.md` |
| `foundation_core` WebAssembly checks | Mac or local Linux (Kiri): `cargo run --locked --profile uat -p foundation_ci -- run foundation_core --step wasm` | Exit 0 for `std`, `std,multi`, `std,js-foundation-wasm`, `std,js-wasmbindgen` | Recorded in `progress.md` |
| Feature powerset | Mac or local Linux (Kiri): `cargo hack check -p foundation_core --feature-powerset` (excluding mutually exclusive JS backends) | Exit 0 | Recorded in `progress.md` |

## Risks and rollback

- **Risk: `blake3` C build script on WebAssembly**: `blake3` enables C/assembly SIMD on native targets by default; mitigate by enabling `blake3/pure` on `wasm32` targets and verifying both wasm runs in CI.
- **Risk: `std`-only build break**: Importing `crate::valtron` or `ewe_specs` inside `durable/promises/shared/` breaks `--no-default-features --features std`; mitigate with `tests/integration/promise_architecture.rs` and `foundation_ci --step wasm`.
- **Rollback**: All changes stay on branch `durable-promises-and-tasks` in `.worktrees/durable-promises-and-tasks`; reverting the feature commits restores `foundation_compact` and `foundation_core` cleanly without touching `master` or any locked specification.

## Owner approval

- Status: Approved.
- Reviewed revision: `a6bd57a0b866964ba816d2225aa187ace9094e95`.
- Approval quote and date: `"Ok A"` (2026-12-26).
