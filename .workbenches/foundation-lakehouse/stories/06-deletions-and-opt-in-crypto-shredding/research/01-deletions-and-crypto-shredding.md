---
approved: true
approved-by: user
approval-quote: "Approved"
session-id: 083162e5-e621-4056-940b-adb1bcbfa587
content-sha256: ad36f8b6e786d824e6ef9560422f9dcca91e49480416cd91d7e80aae096a9ba0
---

# Research: Atomic multi-year deletions, Roaring Bitmaps, and opt-in crypto-shredding

## Question and scope

How can the lakehouse support atomic multi-year user deletions, frequent known-date row deletes, and instant legal erasure without breaking immutable Parquet caching or destroying columnar query speed?
This note records our analysis of deletion vectors, Medallion deletion cascades, and per-tenant versus per-entity encryption in Parquet.

## Evidence and concrete example

Suppose tenant `acme` holds 5 years of Bronze Parquet files and receives an erasure request for `user_id = 'u_123'` on `2026-12-29`.
Rewriting 5 years of Parquet files synchronously takes minutes and risks partial visibility if separate daily manifests update one by one.
Storing deletions in the tenant's per-purpose SQLite database solves atomicity immediately: one Structured Query Language (SQL) transaction records `(user_id = 'u_123', effective_before_time = '2026-12-29T11:00:00Z')` and marks only matching `transform_watermarks` partitions `dirty`.

For frequent known-date deletes (such as deleting an event by version 7 universally unique identifier (UUIDv7)), per-partition **Roaring Bitmap deletion vectors** (`dv-{seq}.roaring`) compress millions of `(file_id, row_offset)` positions into a few kilobytes (KB) and check row membership in nanoseconds without rewriting 64 megabyte (MB) Parquet files.

For instant compliance erasure, **crypto-shredding** removes all urgency from physical Parquet rewrites:
- **Per-tenant data encryption key (DEK):** Encrypting Parquet files with native Parquet Modular Encryption lets offboarding destroy one DEK and render all 5 years of files, backups, and caches unreadable in 1 millisecond.
- **Per-entity keys restricted to personally identifiable information (PII):** Encrypting `email`, `name`, `ip_address`, or a `pii` blob column with per-entity keys renders `u_123`'s sensitive data unreadable immediately upon key destruction, while analytical columns (`event_time`, `event_name`, `amount`, `campaign_id`, pseudonymous `entity_id`) remain fast, dictionary-encoded, and prunable.

## Doubts and misconceptions resolved

- **Does Apache Iceberg cap deletions at 90 days?** No. Ninety days was only an example; Apache Iceberg deletes across any retention span using equality delete files or deletion vectors in one snapshot commit.
- **Why not encrypt entire Parquet rows with per-entity keys?** Per-entity encryption on analytical columns destroys Parquet dictionary and run-length compression, destroys min/max row-group pruning, and forces queries to fetch thousands of entity keys for a simple revenue sum.
- **Why keep per-entity keys in a separate table and off by default?** At 10 million end users, an entity key table takes roughly 640 MB. Keeping crypto-shredding opt-in (off by default) and minting keys only for identified entities with PII avoids overhead for anonymous analytics tenants.
- **Why does every logical deletion need `effective_before_time`?** Without a cutoff timestamp, deleting `u_123` hides future events if the same identifier re-registers later.

## Knowledge gaps and remaining uncertainty

- Concrete key-wrapping integration with cloud Key Management Services (KMS) or local hardware security modules remains open for Story 6 technical design.
- Thresholds deciding when background compaction triggers physical rewrites (for example, deleted-row ratio above 5 percent or compliance age above 30 days) remain configurable per tenant.

## Agreed decision

1. Commit cross-history logical deletions atomically in per-purpose SQLite with `effective_before_time` cutoffs, and use per-partition Roaring Bitmap deletion vectors for frequent known-date row deletes.
2. Run lazy physical Parquet rewrites via Durable Promise `delete_rewrite` jobs targeting only Bloom-filter-matched files, mark dependent Silver and Gold partitions `dirty` via `transform_watermarks`, and sync active deletes to Apache Iceberg exports.
3. Provide **opt-in crypto-shredding (off by default)**: per-tenant DEKs via Parquet Modular Encryption plus per-entity keys strictly limited to PII columns in a separate key store.

## Questions and answers (Q&A)

- **Question:** Does per-tenant or per-entity encryption in Parquet improve deletion latency?
- **Answer:** Yes. Destroying a tenant DEK or an entity PII key makes sensitive data permanently unreadable in 1 millisecond and lets physical Parquet rewrites run lazily later, provided analytical columns stay outside per-entity encryption.
- **Decision:** Add opt-in crypto-shredding (off by default) covering tenant DEKs and PII-only per-entity keys. The owner confirms this choice.

- **Question:** How do we make frequent deletions less painful?
- **Answer:** Use per-partition Roaring Bitmap deletion vectors for known-date deletes and transactional SQLite delete logs plus background pushdown for cross-history deletes.
- **Decision:** Support both SQLite logical deletion rules and per-partition Roaring Bitmap deletion vectors. The owner confirms this design.
