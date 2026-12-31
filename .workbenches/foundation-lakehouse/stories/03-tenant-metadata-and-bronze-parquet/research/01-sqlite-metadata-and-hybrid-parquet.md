---
approved: true
approved-by: user
approval-quote: "Approved"
session-id: 083162e5-e621-4056-940b-adb1bcbfa587
content-sha256: 69ea13b7375a9352434565c566362f5b8f0fbfb0b644af6f24b68316c1d76d5b
---

# Research: SQLite metadata backends, replication, and Hybrid Bronze Parquet

## Question and scope

How should each tenant purpose store table metadata, evolve schemas safely, avoid small-file degradation, and replicate SQLite without consensus algorithms such as Raft or Paxos?
This note records our evaluation of custom object-storage manifests, Apache Iceberg, DuckLake, Graft, libSQL, and Hybrid Parquet schemas.

## Evidence and concrete example

The initial research document proposes one daily JavaScript Object Notation (JSON) manifest updated via `If-Match` compare-and-swap (CAS), then a custom 40-byte binary metadata file compressed with whole-file Zstandard (Zstd) and a 24-entry `min_time` header (Pages 14 to 16 of the compact PDF).
Analysis revealed three concrete defects in that custom metadata format:

1. **Whole-file Zstd breaks range reads:** Readers cannot slice byte ranges inside one continuous Zstd stream.
2. **40-byte fixed structs drop pruning stats:** Dropping event lists and column bounds forces queries to open every Parquet file in an hour.
3. **24-hour `min_time` headers break on late arrivals:** Late events inside today's `ingested_date` folder have yesterday's `min_time`, and files can span hour boundaries.

Moving per-purpose metadata into **SQLite** removes every custom commit protocol while keeping immutable Parquet on Amazon Simple Storage Service (S3) or Cloudflare R2.
Because SQLite stores one row per Parquet file (about 200 bytes) rather than per event, 1 million Parquet files take roughly 200 megabytes (MB).
A single Structured Query Language (SQL) transaction commits new files, monotonic `field_id` schema updates, and multi-year deletions in under 1 millisecond.

Live research confirmed two strong consensus-free SQLite replication families (discarding Litestream, Raft, and shared Postgres):
- **Graft (`orbitinghail/graft`):** Implements a native SQLite Virtual File System (VFS) (`vfs=graft`) mapping each database to content-addressed 4 kilobyte (KB) page segments on object storage with lazy partial page fetching and zero sidecars. Current trade-off: younger project still finishing remote compaction and multi-database directory ergonomics.
- **libSQL (`sqld` / Turso):** Runs multi-tenant SQLite databases inside one Rust server with embedded local read replicas and Bottomless S3 write-ahead log (WAL) backup. Current trade-off: Bottomless uploads asynchronously, cold restores replay full snapshots plus WAL, and old S3 generations need scheduled pruning via `bottomless-cli`.

For schema evolution, suppose a tenant sends `page_view` (`url`, `duration_ms`) and `purchase` (`amount`, `currency`, `plan`).
With the **Hybrid Envelope Schema**, fixed core columns plus `props` absorb arbitrary properties without ingestion failures, while promoted columns (`amount`, `plan`) gain native Parquet dictionary encoding, vectorized math, and min/max row-group pruning under a configurable `max_promoted_columns` cap.

## Doubts and misconceptions resolved

- **Why not store schema mappings only in Parquet footers?** Old Parquet files are immutable; after a rename (`user_id` to `account_id`) or column drop, old footers remain stale and concurrent writers can collide on `field_id` numbers. Write `field_id` and `schema_version` into every Parquet footer, and keep the authoritative `columns` table in SQLite.
- **Why was small-files compaction flagged as a weakness?** The original PDF sharded one tenant across 16 writers flushing every 5 to 15 minutes (1,536 tiny files per day) while calling compaction optional. Starting at one writer per tenant and running compaction into 32 MB to 128 MB files as a core stage eliminates the problem.
- **Can we replicate SQLite cleanly without Raft?** Yes. Under a single writer per purpose, page-delta VFS replication (Graft) or embedded read replicas (libSQL) replicate 4 KB pages with zero consensus protocols.

## Knowledge gaps and remaining uncertainty

- Benchmarks of Graft VFS versus a custom S3 page-delta VFS in `foundation_db` remain open for Story 3 technical exploration.
- Parquet Variant reader maturity across Apache DataFusion and DuckDB versions will decide whether `props` starts as JSON text or binary Variant.

## Agreed decision

1. Put per-purpose transactional SQLite metadata behind a `MetadataStore` trait supporting Graft or a custom S3 VFS, libSQL, Turso, Rusqlite, Cloudflare Durable Object (DO) SQLite, and Cloudflare D1.
2. Route all SQLite commits through one central logical writer per purpose while parallel workers write immutable Parquet files only.
3. Adopt the **Hybrid Schema (Option C)** with a required initial tenant schema, configurable `max_promoted_columns`, native Parquet `field_id` footers, and core compaction to 32 MB to 128 MB sorted files with column Bloom filters.

## Questions and answers (Q&A)

- **Question:** Can SQLite own metadata while object storage keeps immutable Parquet files?
- **Answer:** Yes. SQLite eliminates custom commit logs, gives atomic multi-day transactions, and uses only about 200 MB per million Parquet files.
- **Decision:** Use per-purpose SQLite metadata behind `MetadataStore`. The owner confirms full alignment.

- **Question:** Why not keep schema mappings only inside each Parquet footer?
- **Answer:** Immutable old footers go stale on column renames and drops, and concurrent writers can assign duplicate column numbers.
- **Decision:** Write native `field_id` and `schema_version` in every Parquet footer and keep the authoritative mapping in SQLite. The owner confirms this rule.

- **Question:** Which SQLite replication options do we keep?
- **Answer:** Keep Graft and libSQL (plus Cloudflare DO SQLite and D1) behind a VFS and `MetadataStore` trait, and discard Litestream, Raft, and shared Postgres.
- **Decision:** Standardize behind traits and combine lessons from Graft and libSQL. The owner confirms this choice.

- **Question:** Which event schema model should Bronze Parquet use?
- **Answer:** Option C (Hybrid) keeps core columns plus `props` while promoting declared or hot fields up to a configurable tenant cap.
- **Decision:** Adopt Hybrid schema with required initial tenant schema and configurable `max_promoted_columns`. The owner confirms this choice.
