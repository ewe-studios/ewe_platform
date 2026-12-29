---
approved: true
approved-by: user
approval-quote: "Approved"
session-id: 083162e5-e621-4056-940b-adb1bcbfa587
content-sha256: 79bc3af9478dc0a2cf5c48fd3f5e19e8e1f2603a31cf2376c35a7854df8a03fd
---

# Research: Lakehouse zones, purposes, and directory layout

## Question and scope

How should the lakehouse organize object-storage prefixes across tenants, regions, purposes, Medallion zones, rollups, SQLite metadata, and Apache Iceberg exports?
This layout governs tenant isolation, Amazon Simple Storage Service (S3) and Cloudflare R2 lifecycle rules, data residency compliance, and file sizing.

## Evidence and concrete example

Consider a tenant `acme` running app `shop` with purposes `analytics`, `ads`, and `sales`.
Each purpose has different retention rules: `ads` needs a 30-day deduplication window and 90-day raw retention, while `sales` needs 7-year raw retention.
Mixing `.parquet` files and `.sql` SQLite files inside `/{dates}/` breaks lifecycle expiration because deleting expired raw dates also deletes SQLite metadata.
Packing 365 tiny 10 kilobyte (KB) daily rollup files into separate date folders also reintroduces the small-files problem.

Separating control folders from date-partitioned Medallion zones resolves both problems:

```text
registry/
└── tenants/{tenant_id}.json

# Variant A root: tenants/{tenant_id}/apps/{app_id}/
# Variant B root: regions/{region}/tenants/{tenant_id}/apps/{app_id}/

{root}/
├── {purpose}/
│   ├── meta/                     # Per-purpose SQLite (outside date folders)
│   ├── iceberg/                  # Read-only Apache Iceberg exports (bronze, silver, gold)
│   ├── filters/                  # Sliding-window deduplication segments by hour
│   ├── landing/                  # Short-lived micro write-ahead log (WAL) and quarantine/
│   ├── bronze/                   # Immutable deduplicated sorted Parquet by ingested_date=YYYY-MM-DD/
│   ├── silver/                   # Curated, enriched, sensitive-data-free Parquet tables
│   └── gold/
│       ├── rollups/              # hourly/date=..., daily/year=.../month=..., monthly/year=...
│       └── marts/                # Domain serving marts by year=.../month=...
└── cross_domain/                 # Optional cross-purpose Gold rollups and marts
```

## Doubts and misconceptions resolved

- **Putting `.parquet` and `.sql` in the same date folder:** SQLite metadata spans all dates for a purpose. Keeping `meta/` at the `{purpose}` root prevents date retention rules from deleting metadata.
- **Putting `{zone}` above `{purpose}`:** Putting `{purpose}` above `{zone}` keeps each domain self-contained with its own SQLite catalog, deduplication window, encryption key, and retention policy.
- **Losing `rollups/` inside `gold/`:** Keeping `gold/rollups/{hourly,daily,monthly}/` beside `gold/marts/{mart_name}/` preserves explicit rollup organization under Gold's hot storage policy.
- **Region residency leaks:** Placing `regions/{region}/` above `tenants/{tenant_id}/` (and mapping regions to separate regional buckets when required) ensures metadata, filters, and quarantine logs never leave the assigned region.

## Knowledge gaps and remaining uncertainty

- Concrete bucket-policy templates for S3 and Cloudflare R2 remain open until implementation.
- Exact default values for `max_promoted_columns`, `raw_retention_days`, and `rollup_retention_days` remain configurable per tenant.

## Agreed decision

Adopt the two-variant Medallion directory layout (`Global` and `Regional`) with `{purpose}` above `{zone}`, explicit `gold/rollups/` and `gold/marts/`, separate `meta/`/`iceberg/`/`filters/` roots, `landing/quarantine/`, and Hive-style `ingested_date=YYYY-MM-DD/` partitions targeting 32 megabyte (MB) to 128 MB Parquet files.
Store tenant settings, initial schemas, limits, and retention rules in a Central Tenant Registry loaded by workers on startup.

## Questions and answers (Q&A)

- **Question:** Should `.parquet` and `.sql` files share `/{app}/{purpose}/{area}/{dates}/`?
- **Answer:** No. Per-purpose SQLite tracks all dates and must stay under `meta/` outside date folders.
- **Decision:** Separate `meta/`, `iceberg/`, `filters/`, `landing/`, `bronze/`, `silver/`, and `gold/` under `{purpose}/`. The owner confirms this layout.

- **Question:** Where do rollups sit in the Medallion architecture?
- **Answer:** Rollups belong inside `gold/rollups/{hourly,daily,monthly}/` beside `gold/marts/{mart_name}/`.
- **Decision:** Keep explicit `gold/rollups/` and `gold/marts/` directories with monthly and yearly grouping to avoid small files. The owner confirms this correction.

- **Question:** How should region-scoped tenant data be organized?
- **Answer:** Add Variant B (`regions/{region}/tenants/{tenant_id}/apps/{app_id}/{purpose}/...`) and optionally map each region to a dedicated regional bucket.
- **Decision:** Support both Global and Regional directory layouts in the Central Tenant Registry. The owner confirms this choice.
