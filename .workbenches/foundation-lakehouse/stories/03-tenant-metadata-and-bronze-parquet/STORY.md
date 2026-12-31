---
id: story-03
status: draft
release: 01-core-lakehouse-foundations
depends-on: [story-02]
---

# 03 - Tenant metadata and Bronze Parquet

## Context

- **Metadata Store (`MetadataStore`):** A trait providing per-purpose transactional SQLite metadata over pluggable storage backends.
- **Central Committer:** The single logical writer per purpose that executes SQLite transactions while parallel workers write immutable Parquet files only.
- **Hybrid Event Schema:** Fixed typed core columns, a `props` semi-structured column (Parquet Variant or JavaScript Object Notation (JSON)), and capped promoted typed columns with permanent integer `field_id` values.
- **Bronze Compaction:** A core pipeline stage that merges small ingest Parquet files into sorted 32 megabyte (MB) to 128 MB Parquet files with column Bloom filters.

## Rust runtime

Unconfirmed

## Outcome

Linked want in [GOAL.md](../../GOAL.md): commit Bronze Parquet files, permanent `field_id` schemas, and background compaction atomically through one per-purpose SQLite metadata store without custom object-storage commit protocols.

- **Person:** Ingestion committer, compaction worker, and schema administrator.
- **Situation:** Parallel workers sort and upload immutable Bronze Parquet files while tenants evolve schemas safely over years of retention.
- **Desired outcome:** One central SQLite committer records every Parquet file, schema `field_id` mapping, and compaction swap atomically across self-hosted or Cloudflare backends.

## Settled decisions

- Use **per-purpose SQLite metadata** behind a `MetadataStore` trait instead of custom binary or compare-and-swap (CAS) object-storage metadata protocols.
- Narrow self-hosted SQLite replication backends to **Graft** (lazy 4 kilobyte (KB) page-segment Virtual File System (VFS) over object storage) and **libSQL** (multi-tenant `sqld` with embedded replicas and Bottomless S3 replication), alongside existing `foundation_db` adapters (`Turso`, `Rusqlite`, `Cloudflare Durable Object (DO) SQLite`, and `Cloudflare D1`).
- Start with a **single writer per purpose** (central SQLite committer) while parallel workers write only immutable Parquet files.
- Never overwrite raw `.db` SQLite files directly on Amazon Simple Storage Service (S3) or Cloudflare R2.
- Use the **Hybrid Event Schema** (Option C):
  - Fixed core envelope (`event_id`, `event_time`, `ingested_time`, `timezone`, `event_name`, `entity_id`, optional `pii`) plus `props` (Parquet Variant or JSON).
  - Declare initial schema at tenant onboarding and promote selected high-value fields up to configurable `max_promoted_columns`.
  - Write permanent monotonic integer `field_id` and `schema_version` into every Parquet file footer and keep the authoritative `columns` mapping table in SQLite.
- Make background compaction into sorted 32 MB to 128 MB Parquet files (with 1 MB to 10 MB row groups and column Bloom filters) a core stage, never optional.

## Candidate features for refinement

1. `01-metadata-store-trait-and-sqlite-schema`: Define `MetadataStore` trait, SQLite tables (`data_files`, `columns`, `deletions`, `deletion_vectors`, `transform_watermarks`, `filter_segments`), and central committer serialization.
2. `02-pluggable-sqlite-backends`: Wire `foundation_db` adapters (`Libsql`, `Turso`, `Rusqlite`, `CfDo`, `D1`) and design the Graft-inspired page-segment VFS adapter over object storage.
3. `03-hybrid-bronze-parquet-and-compaction`: Write sorted Bronze Parquet files with native `field_id` footers, column Bloom filters, and core compaction to 32 MB to 128 MB targets.

## Research

- [01 - SQLite metadata backends and Hybrid Bronze Parquet](research/01-sqlite-metadata-and-hybrid-parquet.md)

## Checks

| Check | Trigger | Status |
| --- | --- | --- |
| 02-docs | after-feature | pending |
| 03-scenario-parity | after-feature | pending |
| 06-spec-lock | after-feature | pending |
| 10-stack-rust | after-story | pending |
