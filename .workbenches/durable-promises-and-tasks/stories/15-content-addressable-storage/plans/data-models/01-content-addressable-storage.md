# Data models for Content-Addressable Storage (CAS) and opt-in promise attachments

Feature: [01-content-addressable-storage.md](../../features/01-content-addressable-storage.md).

## Glossary

| Term | Definition |
| --- | --- |
| BLAKE3 | A cryptographic hash algorithm that produces a deterministic 32-byte digest. |
| Content-Addressable Storage (CAS) | A storage system that identifies immutable chunks and manifests by their cryptographic content digest. |
| Fast Content-Defined Chunking (FastCDC) | A rolling-hash chunking algorithm that splits byte streams at content-defined boundaries. |
| Garbage Collection (GC) | A mark-and-sweep process that removes expired unpinned manifests and unreferenced chunks. |
| JavaScript Object Notation (JSON) | A text data format used for canonical manifest encoding and stored promise document metadata. |
| Multipurpose Internet Mail Extensions (MIME) | A standard label such as `application/octet-stream` describing stored media bytes. |

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| `CasDigest` | Canonical 32-byte BLAKE3 digest and sharded storage key generator | `foundation_storage::cas::digest` | `L1`, `L3`, `L5`, `I1` |
| `ChunkingStrategy` | Chunk-splitting algorithm choice (`Fixed` or `FastCdc`) | `foundation_storage::cas::types` | `L2`, `L6` |
| `CasChunkMeta` | Per-chunk digest, byte length, and logical offset inside a manifest | `foundation_storage::cas::types` | `L1`, `L5`, `I2` |
| `CasManifest` | Immutable directory of one chunked CAS object | `foundation_storage::cas::types` | `L1`, `L3`, `L5`, `I1`, `I2` |
| `CasDocumentRef` | Compact immutable pointer to one CAS object for callers and promises | `foundation_storage::cas::types` | `L3`, `L9`, `L10`, `I5` |
| `CasObjectMeta` | Backend metadata for one stored key (`key`, `byte_length`, `created_at_ms`) | `foundation_storage::cas::types` | `L8` |
| `CasConfig` | Configurable chunking, verification, grace period, and safety limits | `foundation_storage::cas::config` | `L6` |
| `CasError` | Typed error enum for backends, pin stores, and the CAS engine | `foundation_storage::cas::error` | `L5`, `L6`, `L7` |
| `CasPin` | Named retention record binding `pin_id` to `manifest_digest` | `foundation_storage::cas::types` | `L4`, `L7`, `L8`, `I3`, `I4` |
| `GcReport` | Counters returned by one mark-and-sweep GC run | `foundation_storage::cas::types` | `L8` |
| `PromiseDocument::Cas` | Opt-in promise document variant carrying `CasDocumentRef` with zero inline bytes | `foundation_core::durable::promises::shared::types` | `L9`, `L10`, `I5` |

## Model definition for `CasDigest`

Identity: raw 32-byte BLAKE3 value `[u8; 32]`.
Uniqueness: value equality (`Copy`, `Clone`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash`).
Lifetime: immutable value type; formats as `"blake3:<64-lowercase-hex>"` and generates sharded storage keys.
Operations: `from_bytes`, `as_bytes`, `to_hex`, `parse`, `blob_key`, `manifest_key`, `Display`, `FromStr`, `Serialize`, `Deserialize`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `0` (tuple) | Raw 32-byte BLAKE3 digest | `[u8; 32]` | Yes | None | `parse` accepts `"blake3:"` followed by 64 hex digits (case-insensitive); returns `CasError::InvalidDigest` otherwise |

Key formatting rules:
- `blob_key(key_prefix)` returns `"cas/v1/blobs/<aa>/<bb>/<hex>"` (or `"<trimmed_prefix>/cas/v1/blobs/<aa>/<bb>/<hex>"` when `key_prefix` is non-empty).
- `manifest_key(key_prefix)` returns `"cas/v1/manifests/<aa>/<bb>/<hex>"` (or `"<trimmed_prefix>/cas/v1/manifests/<aa>/<bb>/<hex>"` when `key_prefix` is non-empty).
- `<aa>` and `<bb>` are the first two and next two lowercase hex characters of `to_hex()`.
- Leading and trailing `/` characters are trimmed from `key_prefix`.

Valid example: `"blake3:af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"` (empty-bytes digest).
Rejected example: `"sha256:abcd"` -> returns `CasError::InvalidDigest`.

## Model definition for `ChunkingStrategy`

Identity: tagged enum (`#[serde(tag = "kind", rename_all = "snake_case")]`).
Lifetime: immutable value stored inside `CasConfig` and recorded in every `CasManifest`.
Operations: validated by `CasConfig::validate`.

| Variant / Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `Fixed { chunk_size }` | Fixed-size chunking | `usize`, `1 <= chunk_size <= max_chunk_bytes` | Yes | None | Returns `CasError::InvalidConfig` when out of bounds |
| `FastCdc { min_size, avg_size, max_size }` | FastCDC rolling-hash chunking | `usize`, `64 <= min_size <= avg_size <= max_size <= max_chunk_bytes` | Yes | `16 KiB / 64 KiB / 256 KiB` in `CasConfig::default()` | Returns `CasError::InvalidConfig` when out of bounds |

Valid example: `ChunkingStrategy::FastCdc { min_size: 16_384, avg_size: 65_536, max_size: 262_144 }`.
Rejected example: `ChunkingStrategy::FastCdc { min_size: 32, avg_size: 64, max_size: 128 }` -> returns `CasError::InvalidConfig` (`min_size < 64`).

## Model definition for `CasChunkMeta`

Identity: positional entry inside `CasManifest::chunks`.
Lifetime: immutable after manifest creation.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `digest` | BLAKE3 digest of raw chunk bytes | `CasDigest` | Yes | None | Checked on read when `verify_on_read == true` |
| `byte_length` | Exact byte length of this chunk | `u64`, `1 <= byte_length <= max_chunk_bytes` | Yes | None | Reject `0` or `> max_chunk_bytes` with `CasError::InvalidManifest` or `CasError::LimitExceeded` |
| `offset` | Byte offset of this chunk in the logical object | `u64`, strictly contiguous starting from `0` | Yes | None | Reject gaps or overlaps with `CasError::InvalidManifest` |

## Model definition for `CasManifest`

Identity: addressed in storage by `manifest_digest = BLAKE3(canonical_manifest_json)`.
Lifetime: created once by `CasStore::put_bytes` or `put_stream` after all chunks are persisted; deleted only by `CasStore::sweep_unpinned` after unpinning and grace-period expiry.
Operations: created by `put_bytes`/`put_stream`, read by `get_manifest`, traversed by `get_stream` and `sweep_unpinned`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `version` | Manifest schema version | `u16`, must equal `1` | Yes | `1` | Reject unknown versions with `CasError::InvalidManifest` |
| `root_digest` | BLAKE3 digest of full logical stream | `CasDigest` | Yes | None | When `total_bytes == 0` and `verify_on_read == true`, must equal `BLAKE3(b"")` else `CasError::DigestMismatch` |
| `total_bytes` | Total logical byte length | `u64`, `<= config.max_object_bytes` | Yes | None | Must equal sum of `chunks[*].byte_length`; reject oversized with `CasError::LimitExceeded` |
| `content_type` | MIME media type | `String`, non-empty, no control chars | Yes | None | Reject empty or control chars with `CasError::InvalidConfig` / `CasError::InvalidManifest` |
| `chunking` | Strategy used to split this object | `ChunkingStrategy` | Yes | None | Must be a valid strategy variant |
| `chunks` | Ordered chunk metadata list | `Vec<CasChunkMeta>`, `len <= config.max_manifest_chunks` | Yes | Empty `Vec` for 0-byte objects | Reject `len > max_manifest_chunks` with `CasError::LimitExceeded`; reject non-contiguous offsets |
| `attributes` | Deterministic caller key-value attributes | `BTreeMap<String, String>` | No | Empty `BTreeMap` | `BTreeMap` guarantees canonical JSON key order |

0-byte payload rule: `chunks: vec![]`, `total_bytes: 0`, `root_digest: CasDigest::from_bytes(Blake3Hasher::hash_bytes(b""))`.

## Model definition for `CasDocumentRef`

Identity: compact value pointing to one immutable `CasManifest` and its logical content.
Lifetime: returned by `CasStore::put_bytes`/`put_stream` and optionally stored inside `PromiseDocument::Cas`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `manifest_digest` | BLAKE3 digest of canonical `CasManifest` JSON | `CasDigest` | Yes | None | Must be valid 32-byte digest |
| `content_digest` | BLAKE3 digest of full logical bytes (`root_digest`) | `CasDigest` | Yes | None | Exposed as `document_content_hash_hex` on promises |
| `total_bytes` | Total logical byte length | `u64` | Yes | None | Must be `0` iff `chunk_count == 0` |
| `chunk_count` | Number of chunks in manifest | `u32` | Yes | None | Reject `(total_bytes > 0 && chunk_count == 0)` and `(total_bytes == 0 && chunk_count > 0)` |
| `content_type` | MIME media type | `String`, non-empty, no control chars | Yes | None | Reject empty or control chars |
| `namespace` | Optional logical CAS namespace / key prefix | `Option<String>` | No | `None` | When `Some`, must be non-empty with no control chars |
| `attributes` | Deterministic key-value attributes | `BTreeMap<String, String>` | No | Empty `BTreeMap` | `BTreeMap` ensures canonical serialization |

Valid example: `total_bytes = 0, chunk_count = 0, content_digest = blake3(b""), content_type = "application/octet-stream"`.
Rejected example: `total_bytes = 0, chunk_count = 1` -> returns `PromiseStoreError::InvalidDocument` (and leaves the promise store unchanged).

## Model definition for `CasObjectMeta`

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `key` | Backend-relative storage key | `String` | Yes | None | Normalized `/` separators |
| `byte_length` | Stored object byte length | `u64` (`0` when backend cannot cheaply report size, e.g. `BlobStoreCasBackend`) | Yes | None | Used for `GcReport::reclaimed_bytes` |
| `created_at_ms` | Creation or modification timestamp in Unix milliseconds | `Option<u64>` | No | `None` | `None` keeps object alive when `grace_period_ms > 0`; `last_modified_ms <= 0` maps to `None` |

## Model definition for `CasConfig`

All limits live on `CasConfig` with builder methods (`with_*`) and documented defaults. Zero limits are hard-coded in code paths.

| Field | Meaning | Type | Required | Default | Validation |
| --- | --- | --- | --- | --- | --- |
| `chunking` | Chunking strategy for new writes | `ChunkingStrategy` | No | `FastCdc { min_size: 16 KiB, avg_size: 64 KiB, max_size: 256 KiB }` (matching Borg/Restic) | Validated against `max_chunk_bytes` |
| `verify_on_read` | Verify BLAKE3 digests on manifest, chunk, and stream reads | `bool` | No | `true` | Always valid |
| `gc_grace_period_ms` | Minimum object age in ms before GC may delete it | `u64` | No | `3_600_000` (1 hour) | `0` permits deleting `created_at_ms == None` |
| `max_chunk_bytes` | Max byte length of one chunk | `usize` | No | `8 * 1024 * 1024` (8 MiB, S3 multipart bound) | `>= 64` |
| `max_manifest_chunks` | Max chunks allowed in one manifest | `u32` | No | `100_000` | `>= 1` |
| `max_object_bytes` | Max total logical bytes of one object | `u64` | No | `10 * 1024 * 1024 * 1024` (10 GiB) | Always valid |
| `max_manifest_bytes` | Max serialized manifest JSON size | `usize` | No | `16 * 1024 * 1024` (16 MiB) | `>= 256` |
| `head_batch_size` | Max keys per `head_many` batch | `usize` | No | `128` | `>= 1` |
| `key_prefix` | Logical namespace prefix before `cas/v1/...` | `String` | No | `""` | Reject `..`, `\`, or control chars |

## Model definition for `CasError`

| Variant | Payload | Meaning |
| --- | --- | --- |
| `NotFound` | `{ key: String }` | Requested blob, manifest, or pin does not exist |
| `DigestMismatch` | `{ expected: CasDigest, actual: CasDigest }` | Computed BLAKE3 digest differs from expected digest |
| `InvalidDigest` | `{ reason: String }` | Digest text failed `CasDigest::parse` |
| `InvalidManifest` | `{ reason: String }` | Manifest JSON, version, chunk offsets, or totals are invalid |
| `InvalidConfig` | `{ reason: String }` | Config limit, strategy bound, key prefix, or content type is invalid |
| `PinConflict` | `{ pin_id: String }` | Active `pin_id` already points to a different `manifest_digest` |
| `LimitExceeded` | `{ reason: String }` | Object size, chunk size, chunk count, or manifest size exceeds `CasConfig` |
| `Backend` | `{ message: String }` | Underlying blob backend or pin store returned an error |

## Model definition for `CasPin` and `GcReport`

`CasPin`:
- Identity: unique `pin_id: String` (non-empty).
- Operations: `pin`, `unpin`, `get_pin`, `list_pins` (`pin_id ASC`), `is_manifest_pinned`.

| Field | Meaning | Type | Required | Default | Validation |
| --- | --- | --- | --- | --- | --- |
| `pin_id` | Caller-chosen unique pin identifier | `String` | Yes | None | Same `(pin_id, manifest_digest)` is idempotent; different `manifest_digest` returns `CasError::PinConflict` |
| `manifest_digest` | Digest of pinned `CasManifest` | `CasDigest` | Yes | None | Must be valid `CasDigest` |
| `created_at_ms` | Pin creation timestamp (Unix ms) | `u64` | Yes | None | Supplied by caller / injected clock |
| `metadata` | Optional caller pin metadata | `BTreeMap<String, String>` | No | Empty `BTreeMap` | Serialized as JSON / JSONB |

`GcReport` (`Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize`):
- `scanned_blobs: u64`, `scanned_manifests: u64`, `deleted_blobs: u64`, `deleted_manifests: u64`, `skipped_grace_period: u64` (includes both age-protected objects and `created_at_ms == None` objects when `grace_period_ms > 0`), `reclaimed_bytes: u64`.

## Model definition for `PromiseDocument::Cas`

Added to `PromiseDocument` in `foundation_core::durable::promises::shared::types`:
- `PromiseDocument::Cas(CasDocumentRef)`.
- Stored with `document_blob = None` and `document_metadata = Some(canonical_json)`.
- Canonical JSON form includes `"kind": "cas"`:
  ```json
  {
    "kind": "cas",
    "manifest_digest": "blake3:...",
    "content_digest": "blake3:...",
    "total_bytes": 524288,
    "chunk_count": 8,
    "content_type": "application/octet-stream",
    "namespace": "uploads",
    "attributes": {}
  }
  ```
- `validate_and_normalize_document`:
  - Rejects empty or control-char `content_type`.
  - Rejects `Some("")` or control-char `namespace`.
  - Rejects `(total_bytes > 0 && chunk_count == 0)` and `(total_bytes == 0 && chunk_count > 0)` with `PromiseStoreError::InvalidDocument`.
  - Enforces `json.len() <= config.max_document_metadata_bytes`.
- `decode_stored_document`:
  - Parses `metadata_json` as `serde_json::Value` and checks `value.get("kind")` explicitly.
  - `Some("cas")`: requires `blob.is_none()` (rejects `blob.is_some()` with `PromiseStoreError::Storage`), decodes `CasDocumentRef`.
  - Any other `Some(_)`: returns `PromiseStoreError::Storage`.
  - `None`: decodes legacy `CanonicalDocumentMetadata` (`External` or `Inline`).
- `document_content_hash_hex`: returns `Some(cas_ref.content_digest.to_hex())` across Memory, SQLite, and PostgreSQL promise stores.
- `CanonicalSigningPayload::push_promise_document`: assigns tag byte `3`, pushing `manifest_digest` (32 bytes), `content_digest` (32 bytes), `total_bytes` (`u64` big-endian), `chunk_count` (`u32` big-endian), `content_type`, optional `namespace`, and `attributes`.

## Relationships and model diagram

```mermaid
erDiagram
    CasPin }o--|| CasManifest : "retains by manifest_digest"
    CasManifest ||--o{ CasChunkMeta : "orders 0..N chunks"
    CasDocumentRef }o--|| CasManifest : "points to manifest_digest"
    Promise ||--o| CasDocumentRef : "optionally attaches via PromiseDocument::Cas"
```

- Multiple `CasPin` records can retain the same `CasManifest`.
- Multiple `CasManifest` records can share the same underlying chunk blob digests (deduplication).
- A `Promise` optionally embeds a `CasDocumentRef` value in `document_metadata` without a foreign key to CAS.

## State transitions

### CAS object lifecycle

```mermaid
stateDiagram-v2
    [*] --> ChunksWritten : put_stream writes missing chunks
    ChunksWritten --> StoredUnpinned : put_stream writes manifest last
    StoredUnpinned --> Pinned : pin(pin_id, manifest_digest)
    Pinned --> Pinned : pin same (pin_id, manifest_digest) or add second pin
    Pinned --> StoredUnpinned : last pin removed via unpin
    StoredUnpinned --> StoredUnpinned : sweep_unpinned within grace period or created_at_ms == None with grace > 0
    StoredUnpinned --> Deleted : sweep_unpinned after grace period (or grace == 0)
```

- Failing during `ChunksWritten` leaves no manifest; orphaned chunks are reclaimed by a later `sweep_unpinned` after the grace period.
- A `PinConflict` leaves existing pins unchanged.

## Compatibility requirements

- Existing `PromiseDocument::{None, External, Inline}` records omit `"kind"` in `document_metadata` and continue to decode unchanged with zero SQL migration on `durable_promises`.
- Existing `CanonicalSigningPayload` tags (`0`, `1`, `2`) remain unchanged; `PromiseDocument::Cas` adds tag `3`.
- Existing `ewe.promise.v1.PromiseDocument` protobuf fields (`1`, `2`, `3`) remain unchanged; `CasDocumentRef cas = 4` is additive.
- Adding future manifest versions (`version > 1`) is rejected cleanly with `CasError::InvalidManifest` by version-1 readers.

## Owner approval

- Status: Pending owner review of the refactored `letsbegin` plan set.
- Revision: Story 15 refactor on branch `feat/story-15-content-addressable-storage`.
