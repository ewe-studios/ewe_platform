---
id: story-05
status: draft
release: 02-medallion-pipeline-querying-and-compliance
depends-on: [story-04]
---

# 05 - Query serving and Apache Iceberg export

## Context

- **Commit-Only Visibility:** Queries read only committed Parquet files tracked in SQLite plus active deletions, and never read unflushed write-ahead log (WAL) buffers.
- **Apache DataFusion `TableProvider`:** The primary Rust query adapter that consults per-purpose SQLite metadata to prune files, map `field_id` names, and filter active deletions.
- **Apache Iceberg Projection:** Read-only Apache Iceberg metadata (`vN.metadata.json`, Avro manifest list, and Avro manifest file) emitted over existing Parquet files with zero data copying.

## Rust runtime

Unconfirmed

## Outcome

Linked want in [GOAL.md](../../GOAL.md): serve fast commit-only Apache DataFusion queries with immutable local caching, allow bounded DuckDB reads, and expose read-only Apache Iceberg tables to external engines.

- **Person:** Application dashboard user, backend service, and external Business Intelligence (BI) analyst.
- **Situation:** Tenants run interactive product, ad, and sales queries while enterprise teams connect DuckDB, ClickHouse, Trino, Spark, or Snowflake to the same data.
- **Desired outcome:** Repeat queries hit local footer and non-volatile memory express (NVMe) caches without hitting object storage, while external warehouses read zero-copy Apache Iceberg exports cleanly.

## Settled decisions

- Enforce **commit-only visibility** (ignore unflushed WAL during queries) so ingestion and querying stay decoupled; shorten per-tenant flush intervals when lower visibility latency is needed.
- Use **Apache DataFusion** as the primary embedded Rust query engine with a custom `TableProvider` backed by tenant SQLite metadata.
- Wrap DataFusion's `ObjectStore` with a **two-tier immutable cache**:
  1. Parquet footers cached in random access memory (RAM).
  2. Immutable Parquet byte ranges cached on local NVMe disk keyed by immutable object key (never by short-lived presigned Uniform Resource Locators (URLs)).
- Support bounded direct browser or DuckDB reads within memory limits (tens of megabytes (MB) via Gold rollups), routing larger queries through the backend DataFusion server.
- Configure Hypertext Transfer Protocol (HTTP) Cross-Origin Resource Sharing (CORS) range headers (`Accept-Ranges`, `Content-Range`, `Content-Length`, `ETag`) where direct client reads apply.
- Emit **read-only Apache Iceberg exports** at `iceberg/{bronze,silver,gold}/metadata/` during consolidation:
  - Generate all three required Iceberg metadata files (`vN.metadata.json`, Avro manifest list, Avro manifest file).
  - Rely on native Parquet `field_id` values written from day one so external engines read the exact same Parquet files.
  - Provide a tiny stateless Representational State Transfer (REST) catalog HTTP endpoint returning the latest exported `metadata.json` pointer for strict engines (Snowflake, Trino, Spark).
  - Sync active logical deletions as Iceberg equality delete files (or export after physical rewrite) so deleted rows never leak to external engines.

## Candidate features for refinement

1. `01-datafusion-table-provider-and-cache`: Implement SQLite-backed `TableProvider` (`min_event_time`/`max_event_time` pruning, `field_id` view mapping, deletion filtering) and two-tier RAM/NVMe object cache.
2. `02-iceberg-metadata-exporter`: Generate zero-copy Apache Iceberg v2/v3 metadata triplets (`vN.metadata.json`, manifest list, manifest file) plus equality delete sync for Bronze, Silver, and Gold.
3. `03-stateless-iceberg-rest-and-bounded-client-reads`: Expose a stateless read-only Iceberg REST endpoint and scoped object access with immutable caching and CORS range headers.

## Research

- [01 - Query serving, caching, Apache Iceberg export, and domain fit](research/01-datafusion-caching-and-iceberg-projection.md)

## Checks

| Check | Trigger | Status |
| --- | --- | --- |
| 02-docs | after-feature | pending |
| 03-scenario-parity | after-feature | pending |
| 06-spec-lock | after-feature | pending |
| 10-stack-rust | after-story | pending |
