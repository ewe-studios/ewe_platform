---
approved: true
approved-by: user
approval-quote: "Approved"
session-id: 083162e5-e621-4056-940b-adb1bcbfa587
content-sha256: 689e9f3da9b6e1a1abd456f1cc8a5f836ed60bd4d47680002139d0e7239e89ad
---

# Research: Query serving, immutable caching, Apache Iceberg export, and competitive fit

## Question and scope

How should queries read immutable Parquet files with low latency, how do we keep external Apache Iceberg compatibility without duplicating data, and where does this lakehouse outperform existing warehouses?
This note consolidates our review of query engines, caching contradictions in the initial PDF, Apache Iceberg projection rules, and domain fit across ads, sales, and product analytics.

## Evidence and concrete example

Reviewing the initial research PDF (Pages 9 to 15) exposed two caching and browser-serving flaws:
1. **Presigned Uniform Resource Locators (URLs) break Hypertext Transfer Protocol (HTTP) caching:** Returning 15-minute presigned URLs while setting `Cache-Control: immutable` fails because changing signature query strings miss standard HTTP caches on every refresh. Key local caches (or browser Origin Private File System (OPFS)) by immutable logical object key instead.
2. **Overstated browser capacity:** Claiming browsers smoothly handle 1 gigabyte (GB) of compressed Parquet in DuckDB WebAssembly (WASM) ignores 3-to-10-times decompression expansion, which crashes browser tabs (especially on mobile). Limit browser reads to tens of megabytes (MB) of Gold rollups and route heavy queries to Apache DataFusion servers.

Comparing this lakehouse with standalone Apache Iceberg and Delta Lake across three target domains clarifies where it wins:
- **Advertising (impressions, clicks, conversions):** Iceberg and Delta lack built-in streaming deduplication and require Apache Flink or costly batch `MERGE INTO` jobs. Our built-in Quotient Filter and nightly Silver attribution joins avoid those extra clusters.
- **Sales events (orders, subscriptions, refunds):** Live checkout stays in PostgreSQL; our pipeline ingests webhook events with exact sorted string table (SSTable) deduplication and models refunds as append-only adjustment events.
- **Product success (funnels, retention, cohorts, split (A/B) experiments):** Ideal fit. Immutable daily Bronze files plus compact monthly Gold user-activity rollups cut 90-day cohort scans by 50 to 100 times without duplicating data into ClickHouse or Apache Pinot.

For external compatibility (Delta Lake UniForm and Apache XTable pattern), consolidation emits read-only Apache Iceberg metadata pointing directly to existing Parquet files:
- Every exported snapshot writes three small files: `vN.metadata.json`, one Avro manifest list, and one or more Avro manifest files.
- Native Parquet `field_id` integers written in every Parquet footer let ClickHouse, Trino, Spark, Snowflake, and DuckDB align renamed columns natively.
- A tiny stateless Representational State Transfer (REST) catalog HTTP endpoint serves the latest `metadata.json` pointer to strict engines with zero catalog database.

## Doubts and misconceptions resolved

- **Should queries read the unflushed write-ahead log (WAL)?** No. Keeping commit-only visibility decouples ingestion from query engines. Tenants wanting lower visibility latency simply configure shorter flush intervals while background compaction merges files.
- **Can the consolidator emit one single JSON file for Apache Iceberg?** No. Apache Iceberg requires `vN.metadata.json`, an Avro manifest list, and an Avro manifest file, plus native Parquet `field_id` footers and synced equality deletes when unpurged logical deletions exist.
- **Does this system beat every existing warehouse?** No. Apache Iceberg and Delta Lake still win for one giant internal company warehouse with frequent multi-table mutations; our architecture wins for multi-tenant Software as a Service (SaaS) analytics, embedded dashboards, and customer-owned buckets with zero always-on cluster bills.

## Knowledge gaps and remaining uncertainty

- Target cache eviction policy and size limits for DataFusion's local non-volatile memory express (NVMe) cache remain configurable during Story 5 technical design.
- Arrow FlightSQL serving endpoint priority relative to HTTP Structured Query Language (SQL) endpoints remains open for Story 5 feature ideation.

## Agreed decision

1. Use **Apache DataFusion** as the primary query engine with commit-only visibility, a SQLite-backed `TableProvider` (pruning by `(min_event_time, max_event_time)` bounds across `ingested_date` folders), and a two-tier random access memory (RAM) footer plus local NVMe object-key cache.
2. Allow direct DuckDB or browser reads only within safe memory limits, routing heavy queries through the backend server.
3. Export read-only three-file Apache Iceberg metadata projections (`iceberg/{bronze,silver,gold}/metadata/`) over native `field_id` Parquet files plus a thin stateless REST endpoint for external engines.

## Questions and answers (Q&A)

- **Question:** Why should queries skip the unflushed WAL?
- **Answer:** The WAL exists only for crash durability; commit-only visibility keeps ingestion and querying decoupled, just like Apache Iceberg.
- **Decision:** Enforce commit-only visibility in Apache DataFusion and control freshness through per-tenant flush intervals. The owner confirms this rule.

- **Question:** Can consolidation emit Apache Iceberg metadata so external tools read our Parquet files directly?
- **Answer:** Yes, provided we write native Parquet `field_id` values from day one, emit the three-file Iceberg metadata triplet, sync active deletes, and expose a thin stateless REST pointer for strict engines.
- **Decision:** Include read-only Apache Iceberg projection in consolidation alongside per-tenant SQLite metadata. The owner confirms this plan.

- **Question:** How should browser-based DuckDB reads fit into the design?
- **Answer:** Treat browser reading as an optional convenience within safe memory limits and route larger queries through the backend server.
- **Decision:** Prioritize Apache DataFusion server serving while supporting bounded direct DuckDB reads with standard caching and Cross-Origin Resource Sharing (CORS) headers. The owner confirms this scope.
