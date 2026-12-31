---
approved: true
approved-by: user
approval-quote: "Approved"
session-id: 083162e5-e621-4056-940b-adb1bcbfa587
content-sha256: a94b8ee17c27644d8974e24bf4fdab40abca2b7e51ac19c067a11c404206e88a
---

# Research: `foundation_promise`, Durable Streams, and `transform_watermarks` lineage

## Question and scope

Which orchestration, fencing, checkpointing, and stream-cursor primitives already exist in `ewe_platform`, and how do they combine with `transform_watermarks` to power all Medallion stages?
This note records direct inspection of `.worktrees/durable-promises-and-tasks/backends/foundation_promise`, `foundation_core::durable`, and `foundation_db`.

## Evidence and concrete example

Codebase inspection confirmed that `ewe_platform` already implements the core primitives required by the lakehouse pipeline:

- **Deterministic promise identity:** `PromiseId::from_unique_name` (`backends/foundation_core/src/durable/promises/shared/types.rs`) hashes lowercase `unique_name` with BLAKE3 into a Version 8 universally unique identifier (UUID) (`UuidV8`). `PromiseName` and `IntentKey` (`naming.rs`) enforce strict idempotency and reject conflicting replays with `PromiseStoreError::ParameterConflict`.
- **Exclusive worker leases and fencing:** `DurableWorker` (`worker.rs`) implements `lock_task`, `renew_lease`, `expire_lease`, `SignedRequest<T>`, and monotonic `fence: u64` tokens rejecting stale writers (`NotOwner`, `LeaseExpired`, `FenceMismatch`).
- **Checkpoints and external object hashes:** `PromiseDocument` supports `External(DocumentMetadata)` (storing `storage_uri` and BLAKE3 `content_hash`) and `Inline { blob, metadata }` guarded by `update_document(expected_fence, expected_document_version)`.
- **Schedules, chains, quarantine, and binary payloads:** `foundation_promise` provides `TaskStatus::Blocked` parent-child chains, cron `Schedule` (`OverlapPolicy`, `MisfirePolicy`), `RetryPolicy` (Fixed or Exponential with deterministic jitter), `QuarantinePolicy`, `PromiseAuditEvent`, and raw binary `PromisePayload::Arrow`.
- **Multi-backend SQLite stores:** `SqlitePromiseStore<Q>` (`backends/foundation_db/src/stores/durable_promises/sqlite/store.rs`) already ships `TursoPromiseStore`, `LibsqlPromiseStore`, `RusqlitePromiseStore`, `D1PromiseStore`, and `CfDoPromiseStore` (Cloudflare Durable Object (DO) SQLite), plus `PostgresPromiseStore` and `MemoryPromiseStore`.
- **Durable Streams integration:** `foundation_core::durable::shared` already ships `StreamOffset`, `ResumeCursor`, fenced `Producer` deduplication, and `SqlVfs` hot/cold `BlockStore` batching (`sql/vfs.rs`).

For example, consider a Silver job `ads_attribution` transforming Bronze commits `1` to `50`:
1. The scheduler creates a Durable Promise named `{purpose}:silver_ads_attribution:seq_1_50`.
2. The worker writes `silver/ads_attribution/ingested_date=2026-12-29/part-{promise_id}.parquet` and stores its Uniform Resource Identifier (URI) and BLAKE3 hash in `PromiseDocument::External`.
3. In one Structured Query Language (SQL) transaction, the central committer inserts `data_files` (with unique `promise_id`) and updates `transform_watermarks.last_commit_seq = 50`.
4. The worker settles the promise with `{ last_committed_seq: 50 }`. If a crash happens after step 3 and before step 4, the retry sees `promise_id` in SQLite, skips recomputation, and immediately settles the promise.

```sql
CREATE TABLE transform_watermarks (
    job_name           TEXT    NOT NULL,
    target_partition   TEXT    NOT NULL,
    source_zone        TEXT    NOT NULL,
    last_commit_seq    INTEGER NOT NULL,
    state              TEXT    NOT NULL,  -- 'clean' or 'dirty'
    updated_at_utc     INTEGER NOT NULL,  -- Coordinated Universal Time (UTC) epoch seconds
    PRIMARY KEY (job_name, target_partition)
);
```

## Doubts and misconceptions resolved

- **Do we need separate orchestration logic for flush, compaction, Silver, Gold, deletion rewrites, Iceberg export, and retention cleanup?** No. Every stage follows the exact same generic offset-range Durable Promise loop.
- **Can crashes between object upload, SQLite commit, and promise settlement create orphan files or duplicate rows?** No. Deterministic `part-{promise_id}.parquet` object keys prevent orphans on retry, and a unique `promise_id` check in SQLite prevents duplicate commits.
- **What happens when a deletion touches one historical Bronze day?** SQLite marks only the dependent Silver and Gold rows in `transform_watermarks` as `dirty`, so jobs recompute only affected partitions instead of an entire year.

## Knowledge gaps and remaining uncertainty

- `RemotePromiseTransport` in `backends/foundation_promise/src/client/mod.rs` (lines 718 to 740) still contains `todo!("Story 9 Step 2")` for `get_quarantine`, `list_quarantines`, and `clear_quarantine`, and `promise.proto` lacks those Remote Procedure Call (RPC) definitions.
- Exact Valtron versus alternate Rust runtime confirmation remains open until Story 1 technical exploration.

## Agreed decision

Build one generic Durable Promise offset-range job runner over `foundation_promise` and `foundation_core::durable::shared` to drive all seven lakehouse stages across Landing, Bronze, Silver, and Gold.
Enforce deterministic `part-{promise_id}.parquet` naming, `PromiseDocument::External` hash tracking, SQLite `promise_id` idempotency guards, and `transform_watermarks` lineage with `dirty` partition invalidation.

## Questions and answers (Q&A)

- **Question:** What does `transform_watermarks` track?
- **Answer:** It stores a SQLite progress bookmark (`last_commit_seq` and `clean`/`dirty` state) per downstream job and target partition so runs stay incremental and rebuild only affected partitions.
- **Decision:** Keep `transform_watermarks` inside each per-purpose SQLite database alongside `data_files`. The owner confirms this model.

- **Question:** Can Durable Promises represent these offset-range jobs generically across every stage?
- **Answer:** Yes. One generic promise loop with deterministic `part-{promise_id}.parquet` output keys and SQLite `promise_id` idempotency handles flush, compaction, Silver, Gold, deletions, Iceberg export, and cleanup.
- **Decision:** Standardize all seven lakehouse stages on `foundation_promise` Durable Tasks and Durable Streams. The owner confirms this design.
