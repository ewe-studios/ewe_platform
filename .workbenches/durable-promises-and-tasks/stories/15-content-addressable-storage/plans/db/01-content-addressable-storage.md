# Database plan for Content-Addressable Storage (CAS) and opt-in promise attachments

Feature: [01-content-addressable-storage.md](../../features/01-content-addressable-storage.md).
Data models: [01-content-addressable-storage.md](../data-models/01-content-addressable-storage.md).

## Glossary

| Term | Definition |
| --- | --- |
| Binary Large Object (BLOB) | An opaque sequence of raw bytes stored in a blob backend. |
| Content-Addressable Storage (CAS) | A storage system that identifies immutable chunks and manifests by their cryptographic content digest. |
| Data Definition Language (DDL) | Structured Query Language (SQL) statements that define tables and indexes. |
| Data Manipulation Language (DML) | SQL statements that insert, query, or delete rows. |
| Garbage Collection (GC) | A mark-and-sweep process that removes expired unpinned manifests and unreferenced blobs. |
| JavaScript Object Notation (JSON) | A text data format used for pin metadata and stored promise document metadata. |
| JavaScript Object Notation Binary (JSONB) | PostgreSQL's binary JSON column type. |

## Storage decision

Story 15 uses three storage integrations inside `backends/foundation_db`:

1. **SQLite pin store (`SqliteCasPinStore`)**:
   - Engine: SQLite via `foundation_db::QueryStore` (`sqlite` feature).
   - Reason: matches `SqliteDurablePromiseStore` for single-node and embedded deployments with separate SQLite SQL.
2. **PostgreSQL pin store (`PostgresCasPinStore`)**:
   - Engine: PostgreSQL via `foundation_db::QueryStore` (`postgres` feature).
   - Reason: matches `PostgresDurablePromiseStore` for multi-node deployments with separate PostgreSQL SQL (`$1, $2, ...` and `JSONB`).
3. **Database blob backend adapter (`BlobStoreCasBackend<B: BlobStore>`)**:
   - Adapts any `foundation_db::BlobStore` implementation to `CasBlobBackend`.
   - Trade-off: `BlobStore` does not expose per-blob creation timestamps or cheap metadata-only size reads, so `head` and `list_prefix` report `created_at_ms: None` and `byte_length: 0` without buffering full blobs into memory.
4. **Durable promise store (`durable_promises`)**:
   - Zero schema changes on `durable_promises` tables in SQLite and PostgreSQL.
   - `PromiseDocument::Cas(CasDocumentRef)` stores `document_blob = NULL` and canonical JSON with `"kind": "cas"` in existing `document_metadata`.

All SQLite SQL stays inside `backends/foundation_db/src/stores/cas/sqlite/store.rs`.
All PostgreSQL SQL stays inside `backends/foundation_db/src/stores/cas/postgres/store.rs`.
Shared helpers contain zero SQL strings.

## Storage and serialization

### `cas_pins` table

- Primary key: `pin_id` (`TEXT PRIMARY KEY`).
- Secondary index: `idx_cas_pins_manifest_digest` on `cas_pins(manifest_digest)` for fast `is_manifest_pinned` checks.
- Columns:
  - `pin_id`: non-empty unique pin identifier.
  - `manifest_digest`: canonical `"blake3:<64-lowercase-hex>"` string.
  - `created_at_ms`: `BIGINT NOT NULL` Unix milliseconds (`i64` on wire, validated `>= 0` on read).
  - `metadata`: `TEXT NOT NULL` (canonical JSON object) in SQLite; `JSONB NOT NULL` in PostgreSQL.
- Ordering: `list_pins` always returns rows ordered by `pin_id ASC`.

### `durable_promises.document_metadata` JSON decoding

`PromiseDocument::Cas(CasDocumentRef)` serializes into `document_metadata` with `"kind": "cas"` and `document_blob = NULL`:

```json
{"kind":"cas","manifest_digest":"blake3:af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262","content_digest":"blake3:af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262","total_bytes":0,"chunk_count":0,"content_type":"application/octet-stream","namespace":null,"attributes":{}}
```

Decoding rules in `decode_stored_document`:
- Inspect `value.get("kind")` explicitly.
- `"cas"` with `document_blob = NULL` -> `PromiseDocument::Cas(CasDocumentRef)`.
- `"cas"` with `document_blob != NULL` -> `PromiseStoreError::Storage`.
- Any other `Some(other)` kind -> `PromiseStoreError::Storage`.
- Absent `"kind"` -> legacy `CanonicalDocumentMetadata` (`External` or `Inline`).

`document_content_hash_hex` in `backends/foundation_db/src/stores/durable_promises/shared/helpers.rs` returns `Some(cas_ref.content_digest.to_hex())` for `PromiseDocument::Cas(cas_ref)`, keeping Memory, SQLite, and PostgreSQL promise stores identical.

## Schema evolution

- `cas_pins` is an additive table registered in its own migration directories:
  - SQLite: `backends/foundation_db/src/stores/cas/sqlite/migrations/cas_pins_sqlite/0001_setup_tables.sql`.
  - PostgreSQL: `backends/foundation_db/src/stores/cas/postgres/migrations/cas_pins_postgres/0001_setup_tables.sql`.
- `durable_promises` requires zero migrations; existing rows without `"kind"` remain readable by new code.
- Rollback: reverting the application keeps `cas_pins` additive and leaves existing `durable_promises` rows intact.

## Executable definitions and queries

### SQLite `SqliteCasPinStore`

Source: `backends/foundation_db/src/stores/cas/sqlite/migrations/cas_pins_sqlite/0001_setup_tables.sql` and `backends/foundation_db/src/stores/cas/sqlite/store.rs`.

DDL:

```sql
CREATE TABLE IF NOT EXISTS cas_pins (
    pin_id TEXT PRIMARY KEY NOT NULL CHECK (length(pin_id) > 0),
    manifest_digest TEXT NOT NULL,
    created_at_ms BIGINT NOT NULL,
    metadata TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_cas_pins_manifest_digest
    ON cas_pins(manifest_digest);
```

DML (`pin` — atomic insert-or-check for idempotence vs `CasError::PinConflict`):

```sql
INSERT INTO cas_pins (pin_id, manifest_digest, created_at_ms, metadata)
VALUES (?1, ?2, ?3, ?4)
ON CONFLICT(pin_id) DO NOTHING;

SELECT manifest_digest
FROM cas_pins
WHERE pin_id = ?1;
```

- If the returned `manifest_digest` equals the requested `manifest_digest`, return `Ok(())`.
- If the returned `manifest_digest` differs, return `Err(CasError::PinConflict { pin_id })`.

DML (`unpin`, `get_pin`, `list_pins`, `is_manifest_pinned`):

```sql
DELETE FROM cas_pins WHERE pin_id = ?1;

SELECT pin_id, manifest_digest, created_at_ms, metadata
FROM cas_pins
WHERE pin_id = ?1;

SELECT pin_id, manifest_digest, created_at_ms, metadata
FROM cas_pins
ORDER BY pin_id ASC;

SELECT EXISTS(
    SELECT 1 FROM cas_pins WHERE manifest_digest = ?1
) AS is_pinned;
```

### PostgreSQL `PostgresCasPinStore`

Source: `backends/foundation_db/src/stores/cas/postgres/migrations/cas_pins_postgres/0001_setup_tables.sql` and `backends/foundation_db/src/stores/cas/postgres/store.rs`.

DDL:

```sql
CREATE TABLE IF NOT EXISTS cas_pins (
    pin_id TEXT PRIMARY KEY NOT NULL CHECK (length(pin_id) > 0),
    manifest_digest TEXT NOT NULL,
    created_at_ms BIGINT NOT NULL,
    metadata JSONB NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_cas_pins_manifest_digest
    ON cas_pins(manifest_digest);
```

DML (`pin` — atomic insert-or-check for idempotence vs `CasError::PinConflict`):

```sql
INSERT INTO cas_pins (pin_id, manifest_digest, created_at_ms, metadata)
VALUES ($1, $2, $3, $4::jsonb)
ON CONFLICT (pin_id) DO NOTHING;

SELECT manifest_digest
FROM cas_pins
WHERE pin_id = $1;
```

- If the returned `manifest_digest` equals the requested `manifest_digest`, return `Ok(())`.
- If the returned `manifest_digest` differs, return `Err(CasError::PinConflict { pin_id })`.

DML (`unpin`, `get_pin`, `list_pins`, `is_manifest_pinned`):

```sql
DELETE FROM cas_pins WHERE pin_id = $1;

SELECT pin_id, manifest_digest, created_at_ms, metadata::text
FROM cas_pins
WHERE pin_id = $1;

SELECT pin_id, manifest_digest, created_at_ms, metadata::text
FROM cas_pins
ORDER BY pin_id ASC;

SELECT EXISTS(
    SELECT 1 FROM cas_pins WHERE manifest_digest = $1
) AS is_pinned;
```

### `BlobStoreCasBackend<B: BlobStore>` contract

Source: `backends/foundation_db/src/stores/cas/blob_backend.rs`.

| `CasBlobBackend` operation | `BlobStore` delegation | Notes |
| --- | --- | --- |
| `put(key, bytes)` | `blob_store.put_blob(key, &bytes)` | Idempotent overwrite of immutable content-addressed keys |
| `get(key)` | `blob_store.get_blob(key)` | Maps absent blob (`None` / not-found) to `CasError::NotFound` |
| `head(key)` | `blob_store.blob_exists(key)` | Returns `Some(CasObjectMeta { key, byte_length: 0, created_at_ms: None })` when present without buffering blob bytes |
| `head_many(keys)` | Calls `blob_exists` per key in input order | Returns `Vec<bool>` matching input order |
| `delete(key)` | `blob_store.delete_blob(key)` | Ignores absent key |
| `list_prefix(prefix)` | Paginates `blob_store.list_blobs_after(prefix, start_after, page_limit)` | Uses last returned key as `start_after`; returns `byte_length: 0` and `created_at_ms: None` |

GC requirements for `BlobStoreCasBackend`:
- GC requires a `BlobStore` implementation that overrides `list_blobs_after` (the default trait method returns unsupported).
- Because `created_at_ms` is `None`, GC skips unpinned entries when `grace_period_ms > 0`; callers sweep unpinned blobs on `BlobStoreCasBackend` with `grace_period_ms == 0`.

## Owner approval

- Status: Pending owner review of the refactored `letsbegin` plan set.
- Revision: Story 15 refactor on branch `feat/story-15-content-addressable-storage`.
