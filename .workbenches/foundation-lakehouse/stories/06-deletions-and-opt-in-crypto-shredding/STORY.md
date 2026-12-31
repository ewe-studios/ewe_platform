---
id: story-06
status: draft
release: 02-medallion-pipeline-querying-and-compliance
depends-on: [story-05]
---

# 06 - Deletions and opt-in crypto-shredding

## Context

- **Logical Deletion:** An immediate SQLite deletion rule or Roaring Bitmap deletion vector that hides matching rows across all days without waiting for Parquet rewrites.
- **Roaring Bitmap Deletion Vector:** A compact per-partition bitmap recording exact `(file_id, row_offset)` positions to skip during reads.
- **Crypto-Shredding:** An opt-in encryption pattern (off by default) that renders sensitive data permanently unreadable in 1 millisecond by destroying its encryption key.
- **Data Encryption Key (DEK):** A tenant-level or entity-level cryptographic key wrapped by a master key management service.

## Rust runtime

Unconfirmed

## Outcome

Linked want in [GOAL.md](../../GOAL.md): execute atomic multi-year deletions, efficient known-date deletion vectors, targeted Medallion rebuilds, and opt-in cryptographic erasure without slowing regular analytics.

- **Person:** Tenant administrator and data compliance officer.
- **Situation:** An end user requests data erasure across years of history, or an entire tenant offboards and requires immediate legal erasure across backups and caches.
- **Desired outcome:** Matching rows disappear atomically from queries immediately, opt-in encrypted personally identifiable information (PII) becomes permanently unreadable in milliseconds, and background jobs trim physical Parquet files safely later.

## Settled decisions

- Record cross-history deletions atomically in per-purpose SQLite with an `effective_before_time` cutoff so deletions never hide future events for a reused identifier.
- Support **per-partition Roaring Bitmap deletion vectors** (`dv-{seq}.roaring`) for frequent known-date row deletes without rewriting 32 megabyte (MB) to 128 MB Parquet files immediately.
- Cascade deletions cleanly across Medallion zones: hide Bronze immediately, mark only affected Silver and (when required) Gold rows `dirty` in `transform_watermarks`, and recompute only those partitions.
- Run lazy physical Parquet rewrites via Durable Promise `delete_rewrite` jobs targeting only files whose Bloom filters and min/max statistics match the deleted key, then remove old object versions.
- Support **opt-in crypto-shredding** (**off by default**, enabled per tenant in the Central Tenant Registry):
  - **Per-tenant DEK:** Native Parquet Modular Encryption so destroying one tenant DEK erases all years of files and backups instantly.
  - **Per-entity keys (PII columns ONLY):** Encrypt only sensitive PII columns (`email`, `ip_address`, `name`, or a `pii` binary column) in a separate entity key table; never apply per-entity encryption to analytical filter or metric columns (`event_time`, `event_name`, `amount`, `campaign_id`).
- Sync active logical deletions into exported Apache Iceberg equality delete files (or delay export until rewrite) so external warehouses never read deleted rows.

## Candidate features for refinement

1. `01-atomic-deletions-and-roaring-vectors`: Implement SQLite logical deletion rules with `effective_before_time` cutoffs and per-partition Roaring Bitmap deletion vectors.
2. `02-physical-rewrite-and-medallion-cascade`: Implement targeted Bloom-filter physical Parquet rewrites, `transform_watermarks` dirty cascades, old object version deletion, and Iceberg equality delete sync.
3. `03-opt-in-crypto-shredding`: Implement opt-in tenant DEK Parquet Modular Encryption and PII-only per-entity key minting and instant key destruction.

## Research

- [01 - Deletions, Roaring Bitmaps, and opt-in crypto-shredding](research/01-deletions-and-crypto-shredding.md)

## Checks

| Check | Trigger | Status |
| --- | --- | --- |
| 02-docs | after-feature | pending |
| 03-scenario-parity | after-feature | pending |
| 06-spec-lock | after-feature | pending |
| 10-stack-rust | after-story | pending |
