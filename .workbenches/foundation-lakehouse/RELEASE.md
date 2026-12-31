# Releases

Release grouping, estimates, and deadlines remain open for owner confirmation.

## 01 - Core lakehouse foundations

This release delivers tenant configuration, durable deduplicated ingestion, per-purpose SQLite metadata, and compacted Bronze Parquet storage.

| Story | Capability at launch |
| --- | --- |
| [01 - Tenant registry and lakehouse layout](stories/01-tenant-registry-and-lakehouse-layout/STORY.md) | Register tenants with schemas, quotas, retention settings, and global or regional Medallion prefixes. |
| [02 - Durable ingestion and deduplication](stories/02-durable-ingestion-and-deduplication/STORY.md) | Ingest streams with selectable write-ahead log (WAL) durability, UTC clamping, quarantine, and pluggable deduplication filters. |
| [03 - Tenant metadata and Bronze Parquet](stories/03-tenant-metadata-and-bronze-parquet/STORY.md) | Commit Hybrid-schema Bronze Parquet files and background compaction through a single per-purpose SQLite metadata writer. |

### Estimation

Pending owner review.

### Deadline

No date.

## 02 - Medallion pipeline, querying, and compliance

This release delivers generic Durable Promise transforms, Silver and Gold zones, Apache DataFusion serving, Apache Iceberg exports, and compliance deletions.

| Story | Capability at launch |
| --- | --- |
| [04 - Durable Promise pipeline and Medallion zones](stories/04-durable-promise-pipeline-and-medallion-zones/STORY.md) | Execute Bronze, Silver, Gold rollups, marts, and cleanup as exact-once Durable Promise offset-range jobs. |
| [05 - Query serving and Apache Iceberg export](stories/05-query-serving-and-iceberg-export/STORY.md) | Run cached commit-only Apache DataFusion queries and expose read-only Apache Iceberg tables over the same Parquet files. |
| [06 - Deletions and opt-in crypto-shredding](stories/06-deletions-and-opt-in-crypto-shredding/STORY.md) | Apply atomic multi-year deletions, Roaring Bitmap deletion vectors, targeted zone rebuilds, and opt-in crypto-shredding. |

### Estimation

Pending owner review.

### Deadline

No date.
