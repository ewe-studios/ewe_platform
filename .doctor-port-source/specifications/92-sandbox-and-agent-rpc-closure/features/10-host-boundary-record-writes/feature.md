---
feature: "Record writes at the host boundary"
status: "complete"
priority: "high"
model: "sonnet"
phase: "1"
depends_on: ["00-live-proof"]
crates: ["foundation_sandbox"]
---

# Feature 10: The create task defers record writes to the host

_Written in ASD-STE100 Simplified Technical English (STE)._

**Abbreviations.** Durable Object (DO); input/output (I/O); WebAssembly (wasm).

**Terms.**

| Term | Meaning |
|---|---|
| valtron | The executor library in `foundation_core`. It polls streams, futures and tasks. |
| create task | The sandbox create logic, `DoControlPlane::create`. Valtron drives it. |
| host | The program that owns the event loop: a DO, a native program, or a test. |
| workerd | The Cloudflare runtime that runs the Worker and its DO. |
| record | The stored state of one sandbox, `StoredRecord`. |

## 1. Goal

A sandbox create succeeds on a native host and stalls on a live DO (issue #1283). The create
task writes the record with `DoRecordStore::put`. That call awaits a DO storage promise. The
promise settles in the event loop of workerd. The create task is a valtron task. It parks on a
queue wake. That wake does not cross from workerd into the valtron queue. The create task never
resumes.

The fix moves the write to the host boundary. The create task queues the record and awaits
nothing. The host writes the queue on its own async task. The host reports success only after
the write lands.

```mermaid
sequenceDiagram
    participant Worker as DO fetch
    participant Task as create task (valtron)
    participant Writer as RecordWriter
    participant Store as DO storage
    Worker->>Task: drive the create stream
    Task->>Writer: defer(record)
    Writer-->>Task: return at once
    Task-->>Worker: state created (queued)
    Worker->>Writer: flush()
    Writer->>Store: put(record)
    Store-->>Writer: promise settles (workerd loop)
    Writer-->>Worker: Ok
    Worker-->>Worker: respond
```

_Caption: the create task never awaits storage; the host flushes on its own event loop._

## 2. The seam

One trait in the shared layer:

```rust
/// One record operation that the host writes later.
pub enum DeferredRecord {
    /// Writes this record, or replaces the record with the same identifier.
    Put(StoredRecord),
    /// Removes the record with this identifier.
    Remove(SandboxId),
}

/// Queues record operations for the host to write.
pub trait RecordWriter: Send + Sync + 'static {
    /// Queues one write. Returns at once. Does no I/O.
    fn defer(&self, record: StoredRecord);
    /// Queues one removal. Returns at once. Does no I/O.
    fn defer_remove(&self, id: SandboxId);
    /// Writes the queue in order, on the caller's async task.
    fn flush(&self) -> BoxFuture<'_, SandboxResult<()>>;
}
```

- **The adapter** `StoreRecordWriter` holds an `Arc<dyn RecordStore>` and a queue. A flush
  writes each operation in order. A failed operation stays at the front of the queue.
- **The host** builds the writer. `CloudflareHost::from_state` builds it over `WorkerStorage`
  and `DoRecordStore`. A native host builds it over its own store.
- **The create task** takes `Arc<dyn RecordWriter>` from the host bundle. It calls `defer` and
  `defer_remove` only.
- **The host boundary** calls `flush` before it reports success. A failed flush returns the
  typed error and leaves no record.

Only the wasm adapter names the `worker` crate. Valtron gains no change.

## 3. Behaviour the tests must prove

| # | Scenario | Given | When | Then |
|---|---|---|---|---|
| B1 | The create task never awaits the store | a writer whose `flush` never completes | the create task runs | it reaches the `created` state and does not stall |
| B2 | The record lands before success | a writer that records every call | the host reports success | the writer holds the record first |
| B3 | A failed flush leaves no record | a store that fails once | the host flushes | a typed error returns; the store holds no record; the queue keeps the operation |
| B4 | Order holds | defer put, remove, put | the host flushes | the store sees the same three operations in the same order |
| B5 | A live DO creates a sandbox | a local Worker with a DO | a caller creates a sandbox | the create returns; a second `list` returns the sandbox |
| B6 | A native host does not change | a memory store | a caller creates and lists | the same observable result as before |

## 4. Tests, drivers and oracles

| Test | Kind | Driver | Oracle |
|---|---|---|---|
| B1 to B4, B6 | behaviour-driven development (BDD), one test per row | `FakeRecordWriter`, `FakeRecordStore` and a fake clock | expected outcome; conservation for B3 |
| B5 | live test | `wrangler dev --local` and the demo Worker | expected outcome: no stall, the record is readable |
| `queue_order_is_total` | property (proptest) | random sequences of put and remove | identity: the store sees the queue order; the queue is empty after a flush |
| `flush_failure_keeps_the_rest` | property (proptest) | random failure points | conservation: queue after failure equals the failed operation and its tail, in order |
| the existing `foundation_sandbox` suites | no regression | — | every test passes, native and wasm |

Proptests use a seed file in the repository, so a failure replays.

## 5. Verify

```bash
cargo test -p foundation_sandbox --features "testing cloudflare" --profile uat
cargo check -p foundation_sandbox --target wasm32-unknown-unknown --features cloudflare
cargo clippy -p foundation_sandbox --all-targets --features "testing cloudflare" \
  --profile uat --no-deps -- -D warnings
cargo fmt -p foundation_sandbox -- --check
```

The live test runs with `mise run test` in `examples/cf-sandbox-demo`.

## 6. Done when

- `RecordWriter` lives in the shared layer and `CloudflareHost` injects it.
- The create task calls `defer` and awaits no store call.
- The host flushes before it reports success; a failed flush returns a typed error and leaves
  no record.
- Only the wasm adapter names the `worker` crate.
- B1 to B6 pass, and #1283 closes with this change.
