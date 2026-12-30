# Technical Plan: Feature 02 — Intent-Scoped Naming, Compact IDs, and Benchmarks

## Goal

Implement Feature 02 ([02-intent-scoped-naming.md](../../../stories/01-core-durable-promises-and-tasks/features/02-intent-scoped-naming.md)) in `foundation_compact` and `foundation_core`, including:
1. Arbitrary-length BLAKE3 extendable-output function (XOF) hashing in `foundation_compact`.
2. Validated `NameLimits`, `CompactId`, `IntentKey`, `NameSegment`, `PromiseName`, and `TaskName` in `foundation_core::durable::promises::shared::naming`.
3. `CreateOutcome` (`Created` vs `Existing`), `PromiseStore::name_limits()`, and the exact 5-step validation order in `MemoryPromiseStore` and `DurablePromises`.
4. Feature 02 executable specification, unit/property tests, and a `criterion` benchmark suite.

## Module Layout

### 1. `backends/foundation_compact`

- `src/crypto/signing.rs`:
  - Add `Blake3Hasher::hash_xof(input: &[u8], out: &mut [u8])` using `blake3::Hasher::new().update(input).finalize_xof().fill(out)`.
- `tests/crypto_hashing_uuid_tests.rs`:
  - Add unit tests for `Blake3Hasher::hash_xof` (determinism, 32-byte prefix match with `hash_bytes`, 16-byte and 96-byte outputs).

### 2. `backends/foundation_core`

- `src/durable/promises/shared/naming.rs` (new module, zero `valtron`/`tokio`/`hyper` dependencies):
  - `NameLimits`: value struct (`Copy`, `Clone`, `Debug`, `PartialEq`, `Eq`) with plain public fields (`pub max_name_bytes: usize`, `pub max_segment_bytes: usize`, `pub max_nesting_depth: usize`), `NameLimits::new(...) -> Result<Self, PromiseStoreError>` (enforcing `max_segment_bytes >= 1` and `max_name_bytes >= max_segment_bytes`), `validate(&self) -> Result<(), PromiseStoreError>`, `max_task_name_bytes(&self) -> usize`, and `NameLimits::in_memory_default()` (`1_024`, `128`, `32`). Returned by value from `store.name_limits()`, with no store setter.
  - `CompactId`: deterministic BLAKE3 digest encoded via `base64::engine::general_purpose::URL_SAFE_NO_PAD` (already in `foundation_core/Cargo.toml`).
    - `CompactId::from_bytes(content: &[u8]) -> Self` (default 128-bit = 16 bytes -> 22 URL-safe Base64 chars).
    - `CompactId::from_bytes_with_len(content: &[u8], char_len: usize) -> Result<Self, PromiseStoreError>` (validates `1 <= char_len <= 128`, fills required bytes via `Blake3Hasher::hash_xof`, encodes via `URL_SAFE_NO_PAD`, slices exact `char_len` ASCII characters).
    - `CompactId::from_uuid(uuid: UuidV8) -> Self` and `CompactId::from_uuid_bytes(bytes: [u8; 16]) -> Self` (22-char `URL_SAFE_NO_PAD`).
  - `IntentKey` trait:
    - Required: `fn write_intent_bytes(&self, out: &mut Vec<u8>);`
    - Provided: `compact_id(&self) -> CompactId`, `compact_id_with_len(&self, char_len: usize) -> Result<CompactId, PromiseStoreError>`, `to_segment(&self, label: &str, limits: NameLimits) -> Result<NameSegment, PromiseStoreError>`.
  - `NameSegment`: private `String`, no unchecked constructors.
    - Validates nonempty, `<= limits.max_segment_bytes()`, and forbids `.`, `:`, whitespace (`char::is_whitespace`), and Unicode control/format characters (`char::is_control` and Unicode `Cf` format code points such as zero-width joiners/bidi marks).
    - Constructors: `parse(raw, limits)`, `from_label_and_compact_id(label, id, limits)`, `from_label_and_uuid(label, bytes, limits)`, `from_label_and_intent(label, key, limits)`.
  - `PromiseName`: private fields, no unchecked constructors.
    - `parse(raw, limits)`: checks `raw.starts_with("task::")` first (`ReservedTaskPrefix`), checks `raw.len() <= limits.max_name_bytes()`, splits root and child path on first `.`, rejects any second `.`, splits child path on `::`, enforces `depth <= limits.max_nesting_depth()`, validates every segment.
    - Builders: `root(NameSegment, NameLimits)`, `child(&self, NameSegment, NameLimits)`.
    - Accessors: `as_str()`, `root_name()`, `parent_name()`, `depth()`, `segments()`, `task_name() -> TaskName`, `promise_id() -> PromiseId`, `task_id() -> TaskId`.
  - `TaskName`: private `String` (`task::{promise_name}`), constructed only via `PromiseName::task_name()`.
- `src/durable/promises/shared/error.rs`:
  - Add typed variants: `InvalidNameLimits`, `ReservedTaskPrefix`, `InvalidPromiseName`, `InvalidSegment`, `SegmentTooLong`, `NameTooLong`, `NestingDepthExceeded`, `InvalidCompactIdLength`, `InvalidLineage`.
- `src/durable/promises/shared/types.rs`:
  - Add `PromiseHandle` (`Clone`, `Debug`, `PartialEq`, `Eq`) carrying the promise and task summary (`id`, `unique_name`, `root_scope`, `root`, `parent`, `action_name`, `version`, `detached`, `deadline`, `status`, `task_id`, `task_status`).
  - Add `CreateOutcome` (`Created(Promise)` | `Existing(Promise)`) with `is_created`, `is_existing`, `promise`, `into_promise`, `id`, `unique_name`, `status`, `task`, `task_id`, `handle`, `into_handle`, and `into_future(store: Arc<S>)`.
- `src/durable/promises/shared/store.rs`:
  - Add `fn name_limits(&self) -> NameLimits;` and `fn wait_settled(&self, id: PromiseId) -> PromiseFuture<'_, Promise>;` to `PromiseStore`.
  - Change `create_promise` and `create_task` return type to `PromiseFuture<'_, CreateOutcome>`.
- `src/durable/promises/shared/memory.rs`:
  - Store `name_limits: NameLimits` on `MemoryPromiseStore` (default `NameLimits::in_memory_default()`, optional `with_name_limits(NameLimits)` constructor, no setter).
  - Add `Waker`-based settlement waiters in `StoreState` (`HashMap<PromiseId, Vec<core::task::Waker>>`) woken on `settle_promise`, `settle_task`, `cancel`, and `expire_deadline` so `wait_settled` resolves immediately if settled or parks without busy-spinning (native + WASM safe).
  - Enforce the exact 5-step validation order in `create_promise` and `create_task`:
    1. Verify actor signature.
    2. Parse `unique_name` with `PromiseName::parse(..., self.name_limits)`.
    3. Verify lineage (`parsed.root_name() == root_scope`, supplied `parent` exists, `parsed.parent_name() == parent.unique_name` or `None` for roots).
    4. Run idempotent lookup on `unique_name` (check params + `data_hash`; return `CreateOutcome::Existing` unchanged on match).
    5. Verify owning task lock (for children), check deadline, persist, return `CreateOutcome::Created`.
  - Keep `get_by_name` and `get_by_id` free of `name_limits` checks (read compatibility).
- `src/durable/promises/valtron/mod.rs`:
  - Add `BoundCreateOutcome<S: PromiseStore>` wrapping `CreateOutcome` and `Arc<S>`, providing zero-argument `handle()`, `into_handle()`, `into_future()`, `is_created()`, `is_existing()`, `promise()`, `into_promise()`, `task()`, `task_id()`.
  - Expose `name_limits(&self) -> NameLimits` and return `Result<BoundCreateOutcome<S>, PromiseStoreError>` from `create_promise` and `create_task`.
- `backends/foundation_core/Cargo.toml` & `backends/foundation_core/benches/durable_promises.rs`:
  - Add `criterion = { workspace = true }` under `[target.'cfg(not(target_arch = "wasm32"))'.dev-dependencies]`.
  - Add `[[bench]] name = "durable_promises"` with `harness = false`.
  - Benchmark:
    1. `PromiseName::parse` at depths 0, 1, 4, 16, 32.
    2. `CompactId::from_bytes`, `NameSegment::from_label_and_intent`, and `PromiseId::from_unique_name`.
    3. `MemoryPromiseStore` `create_task` + `lock_task` + `settle_task` throughput.

## Verification & Execution Steps

1. **Step 1 (`foundation_compact` worker)**: Add `Blake3Hasher::hash_xof` and tests; verify on macOS.
2. **Step 2 (Spec worker)**: Add Feature 02 types/trait stubs, update `MemoryPromiseDriver` in `tests/acceptance/promise_lifecycle.rs` (driver only, 0 scenario edits), and write all Feature 02 scenarios in `tests/acceptance/promise_naming.rs` (frozen executable spec).
3. **Step 3 (Implementation worker)**: Implement `shared/naming.rs`, `CreateOutcome`, `NameLimits`, and 5-step validation in `MemoryPromiseStore` and `DurablePromises`; update `tests/units/promise_lifecycle_units.rs` and `tests/integration/promise_architecture.rs`; verify 44/44 Feature 01 + all Feature 02 scenarios pass.
4. **Step 4 (Tests & Benchmarks worker)**: Add `tests/units/promise_naming_units.rs` (units + `proptest` round-trip/invariants) and `benches/durable_promises.rs`; run `cargo bench --bench durable_promises -- --test` and collect baseline numbers.
5. **Step 5 (Fresh verification worker)**: Run `cargo fmt --check`, incomplete-code scan, `clippy -D warnings`, macOS 2x parallel determinism, Kiri Linux tests, and all 6 WebAssembly (`wasm32-unknown-unknown`) checks.
