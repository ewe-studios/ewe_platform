---
id: story-02
status: draft
release: 01-core-lakehouse-foundations
depends-on: [story-01]
---

# 02 - Durable ingestion and deduplication

## Context

- **Write-Ahead Log (`IngestWal`):** A pluggable ingestion durability boundary that buffers incoming event batches before Parquet flushes.
- **Deduplication Filter (`DedupeFilter`):** A pluggable set-membership structure that rejects duplicate event identifiers inside a sliding time window.
- **Quarantine (`landing/quarantine/`):** A dead-letter location that captures corrupt or schema-invalid events with error details without blocking valid traffic.
- **Durable Stream:** The `foundation_core::durable::shared` stream primitive that absorbs traffic bursts with `StreamOffset` cursors and fenced producers.

## Rust runtime

Unconfirmed

## Outcome

Linked want in [GOAL.md](../../GOAL.md): ingest high-volume event streams with configurable durability, safe Coordinated Universal Time (UTC) timestamps, quarantine handling, and fast sliding-window deduplication.

- **Person:** Application Software Development Kit (SDK) client and ingestion service operator.
- **Situation:** Mobile, web, ad, and webhook producers send high-volume event streams with frequent network retries and skewed client clocks.
- **Desired outcome:** The pipeline persists batches according to the tenant's durability tier, drops duplicate events accurately, isolates malformed events, and applies clean backpressure during outages.

## Settled decisions

- Put ingestion durability behind an `IngestWal` trait with four modes:
  1. `MemoryWal`: volatile random access memory (RAM) buffer (< 1 millisecond acknowledgement, best-effort).
  2. `LocalFileWal`: local disk append log with `fsync` plus batch sync to object storage.
  3. `SharedVolumeWal`: shared network volume staging (such as Amazon Elastic File System (EFS)) with per-writer files, request-level batching, and prompt deletion after flush.
  4. `ObjectStoreWal`: group-commit micro write-ahead log (WAL) flushed to object storage before acknowledgement.
- Pair ingestion with `ewe_platform` Durable Streams so one per-tenant stream absorbs bursts and lets workers batch-process offsets at steady speed.
- Put deduplication behind a `DedupeFilter` trait:
  - Always hash the full 128-bit universally unique identifier (UUID) first (never slice raw version 7 universally unique identifier (UUIDv7) prefix bits).
  - Default to **Quotient Filter** (64-bit slots, auto-resize at 80 percent load, mergeable across hours).
  - Support **Cuckoo Filter** as an option (roll to overflow bucket at 90 percent load).
  - Support **Exact Sorted String Table (SSTable) Verification** wrapping either filter for zero-drop billing and sales workloads.
  - Tag every serialized filter segment with a 1-byte format identifier; freeze Quotient Filters into block-indexed Elias-Fano or Golomb-Rice sorted hashes (never convert Cuckoo to Exclusive-OR (XOR)).
- Sync clients to server UTC on every interaction, preserve client timezone metadata, and clamp or reject server `event_time` more than a configurable skew (such as 5 minutes) ahead of server UTC.
- Buffer events locally up to configurable count and byte caps when object storage is unavailable, then issue backpressure responses and critical alerts.

## Candidate features for refinement

1. `01-pluggable-ingest-wal`: Implement `IngestWal` modes (`MemoryWal`, `LocalFileWal`, `SharedVolumeWal`, `ObjectStoreWal`) and outage backpressure.
2. `02-clock-clamping-and-quarantine`: Enforce server UTC skew bounds, preserve timezone fields, and route invalid payloads to `landing/quarantine/`.
3. `03-sliding-window-dedupe-filters`: Implement `DedupeFilter` (`QuotientFilter` default, `CuckooFilter`, `ExactSstableFilter`) and frozen block-indexed sorted hash segments.

## Research

- [01 - Initial research review and deduplication structures](research/01-initial-pdf-review-and-dedupe-structures.md)

## Checks

| Check | Trigger | Status |
| --- | --- | --- |
| 02-docs | after-feature | pending |
| 03-scenario-parity | after-feature | pending |
| 06-spec-lock | after-feature | pending |
| 10-stack-rust | after-story | pending |
