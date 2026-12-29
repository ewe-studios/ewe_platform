# Multi-tenant durable object-storage lakehouse

## North star

Applications on `ewe_platform` need a low-cost, multi-tenant data lakehouse that runs directly over durable object storage without always-on database clusters.
Each tenant gets isolated ingestion, strong sliding-window deduplication, transactional SQLite metadata, and immutable Parquet Medallion zones.
External warehouses and Business Intelligence (BI) engines read the same Parquet files through read-only Apache Iceberg projections without duplicating bytes.

## Context

- **Tenant:** An isolated customer account with its own configuration, quotas, retention rules, and storage prefix.
- **Application (`app`):** One product or service owned by a tenant.
- **Purpose:** One domain data product inside an application, such as `analytics`, `ads`, `sales`, or `traces`.
- **Medallion zones:** One-way data stages moving from `landing` (short-lived intake and quarantine) to `bronze` (immutable canonical raw Parquet) to `silver` (cleaned domain tables) to `gold` (`rollups` and `marts`).
- **Central Tenant Registry:** A read-mostly configuration store that holds each tenant's initial schema, layout mode, limits, durability tier, deduplication settings, retention policy, and encryption flags.
- **Watermark (`transform_watermarks`):** A SQLite progress bookmark that tracks which upstream commits already fed each downstream Silver or Gold partition.

## What we want

- As a platform operator, I want every tenant registered with an initial schema, configurable limits, retention rules, and global or region-scoped Medallion directories.
- As an ingestion service, I want pluggable write-ahead log (WAL) durability (`RAM`, local disk, shared network disk, or object-store micro-WAL) backed by Durable Streams and server Coordinated Universal Time (UTC) clamping.
- As an event pipeline, I want fast sliding-window deduplication behind a `DedupeFilter` trait that hashes the full 128-bit universally unique identifier (UUID) and defaults to Quotient Filter with optional Cuckoo Filter and optional exact sorted string table (SSTable) verification.
- As a metadata layer, I want one transactional SQLite database per purpose behind a `MetadataStore` trait (supporting Graft, libSQL, Cloudflare Durable Object (DO) SQLite, and Cloudflare D1) with a central metadata committer and parallel Parquet writers.
- As an analytics builder, I want Bronze Parquet files using a Hybrid schema (fixed core columns, `props` Variant or JavaScript Object Notation (JSON), and capped promoted `field_id` columns) plus core background compaction into 32 megabyte (MB) to 128 MB sorted files.
- As a pipeline operator, I want one generic Durable Promise offset-range job engine (`foundation_promise`) that runs flushes, compaction, Silver transforms, Gold rollups, physical deletion rewrites, Apache Iceberg exports, and retention cleanup with exact-once crash recovery.
- As a query user, I want commit-only Apache DataFusion queries with two-tier footer and local disk caching, bounded DuckDB reads, and read-only Apache Iceberg projections for external engines.
- As a compliance officer, I want atomic multi-year logical deletions, per-partition Roaring Bitmap deletion vectors, targeted Silver and Gold rebuilds, and opt-in tenant plus personally identifiable information (PII)-only per-entity crypto-shredding.

## Activities across the stories

1. [01 - Tenant registry and lakehouse layout](stories/01-tenant-registry-and-lakehouse-layout/STORY.md): Register tenants, schemas, limits, retention settings, and global or regional Medallion directory layouts.
2. [02 - Durable ingestion and deduplication](stories/02-durable-ingestion-and-deduplication/STORY.md): Buffer streams safely, enforce UTC bounds, route corrupt events to quarantine, and drop duplicate events with pluggable filters.
3. [03 - Tenant metadata and Bronze Parquet](stories/03-tenant-metadata-and-bronze-parquet/STORY.md): Commit Bronze Parquet files, `field_id` schemas, and compaction through one central SQLite metadata committer per purpose.
4. [04 - Durable Promise pipeline and Medallion zones](stories/04-durable-promise-pipeline-and-medallion-zones/STORY.md): Run all asynchronous lakehouse stages as deterministic Durable Promise offset-range jobs with `transform_watermarks` lineage.
5. [05 - Query serving and Apache Iceberg export](stories/05-query-serving-and-iceberg-export/STORY.md): Serve fast commit-only Apache DataFusion queries with local caching and export read-only Apache Iceberg metadata.
6. [06 - Deletions and opt-in crypto-shredding](stories/06-deletions-and-opt-in-crypto-shredding/STORY.md): Support instant logical hides, Roaring Bitmap deletion vectors, opt-in PII crypto-shredding, and lazy physical rewrites.

## Longer-term wants

- Multi-writer sharding inside a single huge tenant when metadata commits exceed one SQLite writer's capacity.
- Browser-side DuckDB WebAssembly (WASM) Origin Private File System (OPFS) caching for small single-tenant dashboards.
- Automatic Parquet Variant shredding once Apache Parquet and Apache Iceberg version 3 readers stabilize across target engines.
