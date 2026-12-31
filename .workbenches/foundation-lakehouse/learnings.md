# Learnings

## Index

| ID | Topic | Unit | Date |
| --- | --- | --- | --- |
| L1 | Version 7 universally unique identifier (UUIDv7) prefix slicing breaks deduplication and sharding | initial-research | 2026-12-29 |
| L2 | Converting a Cuckoo filter into an Exclusive-OR (XOR) filter increases size | initial-research | 2026-12-29 |
| L3 | Presigned Uniform Resource Locators (URLs) break immutable Hypertext Transfer Protocol (HTTP) caching | initial-research | 2026-12-29 |
| L4 | Per-entity encryption on analytical columns breaks Parquet pruning and compression | initial-research | 2026-12-29 |
| L5 | Whole-file Zstandard (Zstd) compression breaks byte-offset range reads | initial-research | 2026-12-29 |
| L6 | `foundation_promise` and `foundation_core::durable` already supply core orchestration primitives | initial-research | 2026-12-29 |

## L1

A UUIDv7 stores a 48-bit timestamp and 4 version bits in its first 52 bits → slicing the first 64 bits leaves only 12 random bits per millisecond and causes rapid collisions.
Always hash the full 128-bit universally unique identifier (UUID) before deriving shard keys, bucket indices, or 64-bit fingerprints.

Source: Initial Google AI Mode research PDF review (Page 7 vs. Page 31).

## L2

A 3-wise XOR filter uses 1.23 times the fingerprint size per key, while a Cuckoo filter at 85 to 95 percent load uses 1.05 to 1.18 times → converting Cuckoo to XOR makes frozen filters larger, not 20 to 30 percent smaller.
Default to a Quotient Filter (resizable and mergeable) and freeze cold segments into block-indexed Elias-Fano or Golomb-Rice sorted hashes for single-range reads.

Source: Initial research review (Pages 18, 20, 22, 27).

## L3

Short-lived presigned URLs change signature query strings every 15 minutes → standard HTTP caches miss every new signed URL despite `immutable` headers.
Cache closed historical Parquet objects by immutable logical object key in local disk or browser Origin Private File System (OPFS).

Source: Initial research review (Pages 46 and 63).

## L4

Encrypting filter or metric columns (`event_time`, `amount`, `event_name`) with per-entity keys destroys dictionary encoding, min/max row-group pruning, and aggregation speed → queries must load thousands of keys for simple sums.
Apply tenant-wide Parquet Modular Encryption for full-tenant erasure, and restrict per-entity encryption strictly to opt-in personally identifiable information (PII) columns.

Source: Architecture design discussion (2026-12-29).

## L5

Compressing an entire binary metadata file as one Zstd stream prevents byte-offset HTTP Range slicing → readers must download the whole file.
Use per-purpose SQLite metadata (Graft, libSQL, Cloudflare Durable Object (DO) SQLite, or D1) or independently framed Parquet checkpoints instead of custom binary metadata files.

Source: Initial research review (Pages 15 and 16 of compact PDF).

## L6

`foundation_promise`, `foundation_core::durable`, and `foundation_db` already implement deterministic `UuidV8` `PromiseId`, monotonic `fence` leases, `PromiseDocument::External` BLAKE3 hashes, cron `Schedule`, `QuarantinePolicy`, `StreamOffset` cursors, and multi-backend SQLite stores (`Turso`, `Libsql`, `Rusqlite`, `D1`, `CfDo`) → the lakehouse does not need a custom job orchestrator or lease manager.
Only Story 9 quarantine Remote Procedure Call (RPC) methods in `RemotePromiseTransport` remain unfinished in `foundation_promise`.

Source: Research inspection of `.worktrees/durable-promises-and-tasks/backends/foundation_promise`.
