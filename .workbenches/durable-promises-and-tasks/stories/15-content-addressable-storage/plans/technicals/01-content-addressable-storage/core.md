# Plan for Content-Addressable Storage (CAS) and opt-in promise attachments

Feature: [01-content-addressable-storage.md](../../../features/01-content-addressable-storage.md).
Data model plan: [01-content-addressable-storage.md](../../data-models/01-content-addressable-storage.md).
Database plan: [01-content-addressable-storage.md](../../db/01-content-addressable-storage.md).

## Glossary

| Term | Definition |
| --- | --- |
| Application Programming Interface (API) | A set of Rust traits, structs, and methods that callers use to interact with a subsystem. |
| BLAKE3 | A cryptographic hash algorithm that produces a deterministic 32-byte digest. |
| Content-Addressable Storage (CAS) | A storage system that identifies immutable chunks and manifests by their cryptographic content digest. |
| Continuous Integration (CI) | The automated build, lint, and test pipeline configured in `ci/packages.toml`. |
| Fast Content-Defined Chunking (FastCDC) | A rolling-hash chunking algorithm that splits byte streams at content-defined boundaries. |
| Garbage Collection (GC) | A mark-and-sweep process that removes expired unpinned manifests and unreferenced chunks. |
| JavaScript Object Notation (JSON) | A text data format used for canonical manifests and stored promise document metadata. |
| Structured Query Language (SQL) | The relational database language used separately by SQLite and PostgreSQL stores. |
| Virtual File System (VFS) | The pluggable filesystem and object-store layer in `foundation_vfs` and `foundation_nativeapis`. |
| WebAssembly (Wasm) | A portable compilation target (`wasm32-unknown-unknown`) verified in CI and run by browsers and Cloudflare Workers. |

## Scope

This plan covers Story 15 (`15-content-addressable-storage`), Feature 01 (`01-content-addressable-storage`).

Affected crates and hosts:
- `backends/foundation_compact`: add streaming `Blake3StreamHasher` under `crypto-blake3`.
- `backends/foundation_vfs`: keep `foundation_compact` at `default-features = false` (or gate `foundation_vfs` in `foundation_storage`) so `foundation_core` Wasm runs remain minimal.
- `backends/foundation_storage`: add lightweight `cas` module (traits, types, config, errors) using workspace `futures-core` (`default-features = false`) and zero dev-dependency cycles.
- `backends/foundation_storage_cas`: new workspace crate owning `FixedChunker`, `FastCdcChunker`, `CasEngine`, `MemoryCasBackend`, `MemoryCasPinStore`, and optional backend builders.
- `backends/foundation_nativeapis`: add `NativeFsCasBackend`, `ObjectStoreCasBackend<O>`, and Wasm `R2CasBackend` behind `cas`.
- `backends/foundation_db`: add `R2Object::uploaded()` binding, `SqliteCasPinStore`, `PostgresCasPinStore`, `BlobStoreCasBackend<B>`, and `document_content_hash_hex` support for `PromiseDocument::Cas`.
- `backends/foundation_core`: add `PromiseDocument::Cas(CasDocumentRef)`, validation, decoding, `document_content_hash_hex`, and `CanonicalSigningPayload` tag `3`.
- `backends/foundation_durables`: add `CasDocumentRef` and `oneof kind { ... CasDocumentRef cas = 4; }` in `promise.proto` and `codec.rs`.
- Verification hosts: Mac (macOS), Kiri Linux container (or Dark Tower), and Wasm (`wasm32-unknown-unknown`).

Out of scope:
- Encryption-at-rest wrappers, remote HTTP CAS servers, and automatic background GC daemons.

## Outcomes

Agreed observable outcomes mapped to feature laws:
- Streaming Fixed and FastCDC writes persist missing chunks before the manifest and stream back verified bytes (`L1`, `L2`, `L5`).
- 0-byte payloads yield zero chunks, `total_bytes == 0`, `root_digest == blake3(b"")`, and skip `head_many` (`L3`).
- Batch deduplication via `head_many` skips already-stored chunks (`L4`).
- Configured size, chunk-count, manifest-size, and batch limits reject invalid inputs before partial writes or parsing (`L6`).
- Retention pins are idempotent for matching `(pin_id, manifest_digest)` and return `CasError::PinConflict` on mismatch (`L4`, `L7`).
- Mark-and-sweep GC protects pinned manifests, grace-window objects, and `created_at_ms == None` objects when `grace_period_ms > 0`, deleting `None`-timestamp unpinned objects only when `grace_period_ms == 0` (`L8`).
- `PromiseDocument::Cas(CasDocumentRef)` attaches, signs, persists, reloads, and exposes `document_content_hash_hex` across Memory, SQLite, PostgreSQL, and ConnectRPC with zero CAS dependency in `PromiseStore` (`L9`, `L10`).

## Models and database

- Data model plan: [01-content-addressable-storage.md](../../data-models/01-content-addressable-storage.md) (defines `CasDigest`, `ChunkingStrategy`, `CasChunkMeta`, `CasManifest`, `CasDocumentRef`, `CasObjectMeta`, `CasConfig`, `CasError`, `CasPin`, `GcReport`, and `PromiseDocument::Cas`).
- Database plan: [01-content-addressable-storage.md](../../db/01-content-addressable-storage.md) (defines `SqliteCasPinStore`, `PostgresCasPinStore`, `BlobStoreCasBackend`, and zero-schema-change `durable_promises` JSON decoding).

## Agreed technical direction and governing rules

```mermaid
flowchart TD
    Core["foundation_compact + foundation_vfs"]
    Storage["foundation_storage (cas traits, types, config, errors)"]
    NativeApis["foundation_nativeapis (NativeFsCasBackend, ObjectStoreCasBackend, R2CasBackend)"]
    Db["foundation_db (SqliteCasPinStore, PostgresCasPinStore, BlobStoreCasBackend)"]
    CasEngine["foundation_storage_cas (CasEngine, FixedChunker, FastCdcChunker, GC, Memory)"]
    PromiseCore["foundation_core (PromiseDocument::Cas only)"]
    Durables["foundation_durables (promise.proto + codec.rs)"]

    Core --> Storage
    Storage --> NativeApis
    Storage --> Db
    Storage --> CasEngine
    Storage --> PromiseCore
    PromiseCore --> Db
    PromiseCore --> NativeApis
    PromiseCore --> Durables
    NativeApis -.->|"optional feature"| CasEngine
    Db -.->|"optional feature"| CasEngine
```
*Caption: Acyclic crate dependency graph with `foundation_storage` as the shared contract root and zero coupling from promises to `foundation_storage_cas`.*

| Outcome | Decision and governing rule | Responsibility and dependency | Prohibited choice and reason |
| --- | --- | --- | --- |
| Zero circular dependencies and minimal Wasm | Place shared CAS traits/types in `foundation_storage` with workspace `futures-core` (`default-features = false`); keep `foundation_compact` `default-features = false` in `foundation_vfs` (or gate `foundation_vfs`); remove dev-dep cycles. | `Cargo.toml`, `foundation_storage`, `foundation_vfs` | Depending on `foundation_storage_cas` from `foundation_core` or `foundation_db` creates a cycle or couples promises to CAS. |
| Workspace and CI registration | Root `[workspace.members]` already includes `"backends/foundation_*"`, so register `foundation_storage_cas` only in `[workspace.dependencies]` and `ci/packages.toml` (`wasm = "enforce"`). Add `cas` to `foundation_nativeapis` `runs`, `macos-runs`, `windows-runs`, and `wasm-runs` (`vfs-object-wasm,cas`), plus `[[test]]` in `foundation_nativeapis/Cargo.toml`. | Root `Cargo.toml`, `ci/packages.toml`, `backends/foundation_nativeapis/Cargo.toml` | Duplicate `[workspace.members]` entry fails Cargo; missing `ci/packages.toml` runs skips CI verification. |
| Streaming hashing and chunking | Add `Blake3StreamHasher` in `foundation_compact`; stream chunks in `FixedChunker` and `FastCdcChunker` without buffering full objects. | `foundation_compact`, `foundation_storage_cas` | Buffering whole streams violates Project Rule 4. |
| Safe GC with missing timestamps | Treat `created_at_ms == None` as grace-protected while `grace_period_ms > 0`; delete only when `grace_period_ms == 0`. | `foundation_storage_cas::engine` | Deleting `None`-timestamp objects under a positive grace period can race active writers. |
| Separate SQL per dialect | Keep SQLite SQL in `sqlite/store.rs` and PostgreSQL SQL in `postgres/store.rs` with zero SQL in shared helpers. | `foundation_db/src/stores/cas/` | Shared SQL strings break dialect separation and `$1` vs `?1` syntax. |
| Zero-schema-change promise CAS | Encode `"kind": "cas"` in `document_metadata`, inspect `value.get("kind")` explicitly in `decode_stored_document`, and update `document_content_hash_hex` across Memory, SQLite, and PostgreSQL. | `foundation_core`, `foundation_db`, `foundation_durables` | Calling CAS from `PromiseStore` violates `L9`; accepting unknown `"kind"` silently corrupts decoding. |

## Design

### Bottom-up write and promise attachment flow

```mermaid
sequenceDiagram
    participant Caller as Application Caller
    participant Engine as CasEngine (foundation_storage_cas)
    participant Chunker as Fixed or FastCDC Chunker
    participant Backend as CasBlobBackend
    participant Pins as CasPinStore
    participant Promise as PromiseStore (foundation_core)

    Caller->>Engine: put_stream(content_type, byte_stream, attributes)
    Engine->>Chunker: feed incoming byte slices
    Chunker-->>Engine: yield chunk slices + BLAKE3 digests
    Engine->>Backend: head_many(chunk_keys)
    Backend-->>Engine: existing chunk flags
    Engine->>Backend: put(missing_chunk_key, chunk_bytes)
    Engine->>Backend: put(manifest_key, canonical_manifest_json)
    Engine-->>Caller: CasDocumentRef
    Caller->>Pins: pin(pin_id, manifest_digest, now_ms)
    Caller->>Promise: create_promise(..., PromiseDocument::Cas(cas_ref))
    Promise-->>Caller: Promise (stores CasDocumentRef metadata only)
```
*Caption: Bottom-up streaming CAS write uploads missing chunks before the manifest, pins the manifest, and attaches `CasDocumentRef` to a promise.*

### 1. Shared CAS traits (`backends/foundation_storage/src/cas/traits.rs`)

- `CasFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, CasError>> + Send + 'a>>`.
- `CasByteStream<'a> = Pin<Box<dyn futures_core::Stream<Item = Result<Vec<u8>, CasError>> + Send + 'a>>`.
- `CasBlobBackend: Send + Sync`: `put`, `get`, `head`, `head_many`, `delete`, `list_prefix`.
- `CasPinStore: Send + Sync`: `pin`, `unpin`, `get_pin`, `list_pins`, `is_manifest_pinned`.
- `CasStore: Send + Sync`: `put_bytes`, `put_stream`, `get_manifest`, `get_bytes`, `get_stream`, `pin`, `unpin`, `sweep_unpinned`.

### 2. Streaming BLAKE3 helper (`backends/foundation_compact/src/crypto/signing.rs`)

- Under `#[cfg(feature = "crypto-blake3")]`, expose `Blake3StreamHasher { inner: blake3::Hasher }` with `new()`, `update(&mut self, input: &[u8])`, and `finalize(&self) -> [u8; 32]`, re-exported from `foundation_compact::crypto`.

### 3. Chunkers, engine, and GC (`backends/foundation_storage_cas`)

- **`FixedChunker`**: buffers up to `chunk_size`, emits exact `chunk_size` slices until `finish`, emits zero chunks for 0-byte streams.
- **`FastCdcChunker`**:
  - Uses a deterministic 256-entry `u64` Gear table.
  - Derives mask bit-width with `bits = avg_size.next_power_of_two().trailing_zeros().clamp(6, 62)`.
  - Applies stricter `mask_s` on `[min_size, avg_size)` and looser `mask_l` on `[avg_size, max_size)`.
  - Enforces `min_size` (except final chunk), `max_size`, zero chunks for 0-byte streams, and split invariance across arbitrary stream slice boundaries.
- **`CasEngine::put_stream`**:
  1. Validate `config.validate()?` and `content_type`.
  2. Feed slices into the chunker and `Blake3StreamHasher`, enforcing `max_object_bytes`, `max_chunk_bytes`, and `max_manifest_chunks` incrementally.
  3. For 0-byte streams: produce `chunks: vec![]`, `total_bytes: 0`, `chunk_count: 0`, `root_digest = blake3(b"")`, and skip `head_many`.
  4. For non-empty streams: batch up to `config.head_batch_size` chunks, deduplicate within the batch, call `head_many`, and `put` only missing chunks.
  5. Serialize canonical `CasManifest` JSON (`version: 1`), enforce `manifest_bytes.len() <= config.max_manifest_bytes`, hash to `manifest_digest`, and write the manifest LAST.
  6. Return `CasDocumentRef`.
- **`CasEngine::get_manifest` and `get_stream`**:
  1. Check `manifest_bytes.len() <= config.max_manifest_bytes` before JSON parsing (`CasError::LimitExceeded`).
  2. Verify BLAKE3 digest of raw manifest bytes when `verify_on_read == true` (`CasError::DigestMismatch`).
  3. Verify `version == 1`, `chunks.len() <= max_manifest_chunks`, `total_bytes <= max_object_bytes`, `1 <= chunk.byte_length <= max_chunk_bytes`, contiguous offsets from `0`, and sum equals `total_bytes`.
  4. When `total_bytes == 0` and `verify_on_read == true`, verify `manifest.root_digest == blake3(b"")`.
  5. `get_stream` yields chunks lazily one at a time, checks exact length and chunk digest, and verifies `root_digest` after the final chunk without buffering the full object.
- **`CasEngine::sweep_unpinned(now_ms, grace_period_ms)`**:
  1. Seed `live_manifests` from `pin_store.list_pins()`.
  2. Scan `<prefix>/cas/v1/manifests/`: keep manifests in `live_manifests` if pinned, if `grace_period_ms > 0 && created_at_ms.is_none()`, or if `now_ms.saturating_sub(ts) < grace_period_ms` (incrementing `skipped_grace_period`).
  3. Load every live manifest and collect all referenced chunk digests into `live_blobs`.
  4. Delete non-live manifests, updating `deleted_manifests` and `reclaimed_bytes`.
  5. Scan `<prefix>/cas/v1/blobs/`: skip if in `live_blobs`, if `grace_period_ms > 0 && created_at_ms.is_none()`, or if `now_ms.saturating_sub(ts) < grace_period_ms` (incrementing `skipped_grace_period`). Delete remaining blobs and update `deleted_blobs` and `reclaimed_bytes`.
- **`MemoryCasBackend` and `MemoryCasPinStore`**: `RwLock<BTreeMap<...>>` with injectable `now_ms` clock callback and operation counters (`puts`, `gets`, `heads`, `deletes`).

### 4. Storage backends (`backends/foundation_nativeapis` and `backends/foundation_db`)

- **`NativeFsCasBackend`** (`#[cfg(all(not(target_family = "wasm"), feature = "cas"))]`): rejects `..`, leading `/`, and NUL; writes temp file in shard dir + flush + atomic rename; maps `NotFound` to `CasError::NotFound`; walks prefix tree for `list_prefix`.
- **`ObjectStoreCasBackend<O: ObjectStore>`** (`#[cfg(all(feature = "vfs-object", feature = "cas"))]`): delegates `list_prefix` to `ObjectStore::list(prefix)`; maps `last_modified_ms <= 0` to `created_at_ms: None` and `> 0` to `Some(ts as u64)`.
- **`R2CasBackend`** (`#[cfg(all(target_family = "wasm", feature = "vfs-object-wasm", feature = "cas"))]`):
  - Add `uploaded(&self) -> js_sys::Date` on `R2Object` in `backends/foundation_db/src/wasm/bindgen/cf/r2.rs`.
  - Streams reads via `R2WasmStorage::bounded_body_stream` respecting `max_chunk_bytes` (default `CasConfig::default().max_chunk_bytes`).
  - Paginates `R2Bucket::list` via `R2Objects::{objects, truncated, cursor}` and reads `created_at_ms` from `R2Object::uploaded()`.
- **`SqliteCasPinStore`, `PostgresCasPinStore`, `BlobStoreCasBackend<B>`**: see [Database plan](../../db/01-content-addressable-storage.md).

### 5. Opt-in promise integration (`foundation_core`, `foundation_db`, `foundation_durables`)

- `foundation_core`: add `PromiseDocument::Cas(CasDocumentRef)`, update `validate_and_normalize_document`, `decode_stored_document` (`value.get("kind")`), `document_content_hash_hex`, and `CanonicalSigningPayload` tag `3`.
- `foundation_db`: update `document_content_hash_hex` in `durable_promises/shared/helpers.rs`.
- `foundation_durables`: add `message CasDocumentRef` and `CasDocumentRef cas = 4;` in `backends/foundation_durables/proto/ewe/promise/v1/promise.proto`; update `encode_document` and `decode_document` in `backends/foundation_durables/src/promises/core/codec.rs` rejecting non-32-byte digests with `PromiseServerError::InvalidRequest`.

## Trait Shapes and Public Signatures

This section defines the public interface shapes for `foundation_storage::cas` and opt-in `PromiseDocument::Cas` usage.

### Data types and configuration (`foundation_storage::cas`)

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CasDigest([u8; 32]);

impl CasDigest {
    pub const fn from_bytes(bytes: [u8; 32]) -> Self;
    pub const fn as_bytes(&self) -> &[u8; 32];
    pub fn to_hex(&self) -> String;
    pub fn parse(raw: &str) -> Result<Self, CasError>;
    pub fn blob_key(&self, key_prefix: &str) -> Result<String, CasError>;
    pub fn manifest_key(&self, key_prefix: &str) -> Result<String, CasError>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ChunkingStrategy {
    Fixed { chunk_size: usize },
    FastCdc { min_size: usize, avg_size: usize, max_size: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CasChunkMeta {
    pub digest: CasDigest,
    pub byte_length: u64,
    pub offset: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CasManifest {
    pub version: u16,
    pub root_digest: CasDigest,
    pub total_bytes: u64,
    pub content_type: String,
    pub chunking: ChunkingStrategy,
    pub chunks: Vec<CasChunkMeta>,
    pub attributes: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CasDocumentRef {
    pub manifest_digest: CasDigest,
    pub content_digest: CasDigest,
    pub total_bytes: u64,
    pub chunk_count: u32,
    pub content_type: String,
    pub namespace: Option<String>,
    pub attributes: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CasObjectMeta {
    pub key: String,
    pub byte_length: u64,
    pub created_at_ms: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CasConfig {
    pub chunking: ChunkingStrategy,
    pub verify_on_read: bool,
    pub gc_grace_period_ms: u64,
    pub max_chunk_bytes: usize,
    pub max_manifest_chunks: u32,
    pub max_object_bytes: u64,
    pub max_manifest_bytes: usize,
    pub head_batch_size: usize,
    pub key_prefix: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CasPin {
    pub pin_id: String,
    pub manifest_digest: CasDigest,
    pub created_at_ms: u64,
    pub metadata: BTreeMap<String, String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GcReport {
    pub scanned_blobs: u64,
    pub scanned_manifests: u64,
    pub deleted_blobs: u64,
    pub deleted_manifests: u64,
    pub skipped_grace_period: u64,
    pub reclaimed_bytes: u64,
}
```

### Traits (`foundation_storage::cas::traits`)

```rust
pub type CasFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, CasError>> + Send + 'a>>;
pub type CasByteStream<'a> = Pin<Box<dyn Stream<Item = Result<Vec<u8>, CasError>> + Send + 'a>>;

pub trait CasBlobBackend: Send + Sync {
    fn put<'a>(&'a self, key: &'a str, bytes: Vec<u8>) -> CasFuture<'a, ()>;
    fn get<'a>(&'a self, key: &'a str) -> CasFuture<'a, Vec<u8>>;
    fn head<'a>(&'a self, key: &'a str) -> CasFuture<'a, Option<CasObjectMeta>>;
    fn head_many<'a>(&'a self, keys: &'a [String]) -> CasFuture<'a, Vec<bool>>;
    fn delete<'a>(&'a self, key: &'a str) -> CasFuture<'a, ()>;
    fn list_prefix<'a>(&'a self, prefix: &'a str) -> CasFuture<'a, Vec<CasObjectMeta>>;
}

pub trait CasPinStore: Send + Sync {
    fn pin<'a>(
        &'a self,
        pin_id: &'a str,
        manifest_digest: CasDigest,
        created_at_ms: u64,
        metadata: BTreeMap<String, String>,
    ) -> CasFuture<'a, ()>;
    fn unpin<'a>(&'a self, pin_id: &'a str) -> CasFuture<'a, ()>;
    fn get_pin<'a>(&'a self, pin_id: &'a str) -> CasFuture<'a, Option<CasPin>>;
    fn list_pins(&self) -> CasFuture<'_, Vec<CasPin>>;
    fn is_manifest_pinned(&self, manifest_digest: CasDigest) -> CasFuture<'_, bool>;
}

pub trait CasStore: Send + Sync {
    fn put_bytes<'a>(
        &'a self,
        content_type: &'a str,
        bytes: &'a [u8],
        attributes: BTreeMap<String, String>,
    ) -> CasFuture<'a, CasDocumentRef>;
    fn put_stream<'a>(
        &'a self,
        content_type: &'a str,
        stream: CasByteStream<'a>,
        attributes: BTreeMap<String, String>,
    ) -> CasFuture<'a, CasDocumentRef>;
    fn get_manifest(&self, manifest_digest: CasDigest) -> CasFuture<'_, CasManifest>;
    fn get_bytes(&self, manifest_digest: CasDigest) -> CasFuture<'_, Vec<u8>>;
    fn get_stream(&self, manifest_digest: CasDigest) -> CasFuture<'_, CasByteStream<'_>>;
    fn pin<'a>(
        &'a self,
        pin_id: &'a str,
        manifest_digest: CasDigest,
        created_at_ms: u64,
        metadata: BTreeMap<String, String>,
    ) -> CasFuture<'a, ()>;
    fn unpin<'a>(&'a self, pin_id: &'a str) -> CasFuture<'a, ()>;
    fn sweep_unpinned(&self, now_ms: u64, grace_period_ms: u64) -> CasFuture<'_, GcReport>;
}
```

### Opt-in `PromiseDocument::Cas` usage

Callers can use `CasStore` directly without promises, or attach a `CasDocumentRef` to a promise through `PromiseDocument::Cas(CasDocumentRef)`:

```rust
pub enum PromiseDocument {
    None,
    External(DocumentMetadata),
    Inline { blob: Vec<u8>, metadata: DocumentMetadata },
    Cas(CasDocumentRef),
}

// 1. Write and pin bytes in CAS independently of any promise store.
let cas_ref = cas.put_bytes("application/octet-stream", payload, BTreeMap::new()).await?;
cas.pin("pin-report-1", cas_ref.manifest_digest, now_ms, BTreeMap::new()).await?;

// 2. Optionally attach only the compact pointer to a promise.
let document = PromiseDocument::Cas(cas_ref);
// Store or sign `document` on a promise; `PromiseStore` never calls CAS.

// 3. Read bytes later directly from CAS using `manifest_digest`.
if let PromiseDocument::Cas(stored_ref) = promise.document {
    let mut stream = cas.get_stream(stored_ref.manifest_digest).await?;
    // Consume `stream` chunks without buffering the full object.
}
```

## Code layout

- `Cargo.toml`: add `futures-core = { version = "0.3", default-features = false }` and `foundation_storage_cas` to `[workspace.dependencies]`.
- `ci/packages.toml`: add `[packages.foundation_storage_cas]` (`clippy-deny-warnings = true`, `wasm = "enforce"`); add `cas` to `foundation_nativeapis` `runs`, `macos-runs`, `windows-runs`, and `wasm-runs` (`--no-default-features --features vfs-object-wasm,cas`).
- `backends/foundation_compact/src/crypto/signing.rs`: `Blake3StreamHasher`.
- `backends/foundation_vfs/Cargo.toml`: `foundation_compact` `default-features = false` (or optional `foundation_vfs` feature in `foundation_storage`).
- `backends/foundation_storage/Cargo.toml` and `src/cas/{mod,digest,types,config,error,traits}.rs`.
- `backends/foundation_storage_cas/`:
  - `Cargo.toml`, `src/{lib,engine,memory,builders}.rs`, `src/chunker/mod.rs`.
  - `tests/acceptance/cas_storage.rs`, `tests/units/chunker_and_gc_units.rs`, `tests/integration/backend_contracts.rs`.
- `backends/foundation_nativeapis/`:
  - `Cargo.toml` (`cas` feature + `[[test]]` registration), `src/native/cas/native_fs.rs`, `src/shared/cas/object_store.rs`, `src/wasm/cas/r2.rs`.
  - `tests/cas/mod.rs`.
- `backends/foundation_db/`:
  - `Cargo.toml`, `src/wasm/bindgen/cf/r2.rs` (`R2Object::uploaded()`).
  - `src/stores/cas/{mod,blob_backend}.rs`, `src/stores/cas/sqlite/{mod,store}.rs`, `src/stores/cas/sqlite/migrations/cas_pins_sqlite/0001_setup_tables.sql`, `src/stores/cas/postgres/{mod,store}.rs`, `src/stores/cas/postgres/migrations/cas_pins_postgres/0001_setup_tables.sql`.
  - `src/stores/durable_promises/shared/helpers.rs` (`document_content_hash_hex`).
  - `tests/cas_pin_and_blob_tests.rs`.
- `backends/foundation_core/`:
  - `Cargo.toml`, `src/durable/promises/shared/{types,memory}.rs`.
  - `tests/units/promise_cas_document_units.rs`.
- `backends/foundation_durables/`:
  - `Cargo.toml`, `proto/ewe/promise/v1/promise.proto`, `src/promises/core/codec.rs`.
  - `tests/units/promise_cas_codec_units.rs`.

All tests live under `tests/` with zero inline `#[cfg(test)]` modules.

## Implementation steps

| Task | Crate(s) | Action and observable result |
| --- | --- | --- |
| T1 | `foundation_compact`, `foundation_storage`, `foundation_vfs`, `Cargo.toml` | Add `Blake3StreamHasher`; add workspace `futures-core`; eliminate feature leakage and dev-dep cycle; add `foundation_storage::cas` types, config, errors, and traits. Native and Wasm checks pass. |
| T2 | `foundation_storage_cas`, `Cargo.toml`, `ci/packages.toml` | Create `foundation_storage_cas` with `FixedChunker`, `FastCdcChunker` (`clamp(6, 62)`), 0-byte handling, bounded `get_manifest`/`get_stream`, `CasEngine`, `MemoryCasBackend`, `MemoryCasPinStore`, and GC (`created_at_ms == None` policy); register in `[workspace.dependencies]` and `ci/packages.toml`. Acceptance and unit suites pass on native and Wasm. |
| T3 | `foundation_nativeapis`, `foundation_db`, `ci/packages.toml` | Implement `NativeFsCasBackend`, `ObjectStoreCasBackend` (`ObjectStore::list`, `last_modified_ms <= 0` -> `None`), `R2CasBackend` (`bounded_body_stream`, paginated `R2Bucket::list`, `R2Object::uploaded()`); register CAS `[[test]]` and CI runs. Native and Wasm checks pass. |
| T4 | `foundation_db` | Implement `SqliteCasPinStore`, `PostgresCasPinStore`, and `BlobStoreCasBackend` (`created_at_ms: None`, `byte_length: 0`, paginated `list_blobs_after`). Contract tests pass. |
| T5 | `foundation_core`, `foundation_db`, `foundation_durables` | Add `PromiseDocument::Cas(CasDocumentRef)`, validation (`total_bytes == 0 && chunk_count > 0` rejected), `decode_stored_document` (`value.get("kind")`), `document_content_hash_hex` across all three stores, `CanonicalSigningPayload` tag `3`, `promise.proto` tag `4`, and `codec.rs`. Promise and codec tests pass with clean `foundation_core` Wasm runs. |
| T6 | Workspace | Run full verification on macOS, Kiri Linux, and Wasm targets with `clippy --all-targets -- -D warnings` and zero inline `#[cfg(test)]` modules. |

## Executable specification

```text
acceptance-source: backends/foundation_storage_cas/tests/acceptance/cas_storage.rs
acceptance-package: foundation_storage_cas
acceptance-target: cas_storage
```

| Scenario | Rust test |
| --- | --- |
| Fixed-size streaming write and verified read round-trip | `memory::fixed_size_streaming_write_and_verified_read_round_trip` |
| Content-defined chunking is invariant to input stream framing | `memory::content_defined_chunking_is_invariant_to_input_stream_framing` |
| Storing an empty zero-byte stream succeeds without chunk lookups | `memory::storing_an_empty_zero_byte_stream_succeeds_without_chunk_lookups` |
| Prepending bytes to an existing payload uploads only the changed leading chunk | `memory::prepending_bytes_to_an_existing_payload_uploads_only_the_changed_leading_chunk` |
| Reading an object with a corrupted chunk fails with a digest mismatch | `memory::reading_an_object_with_a_corrupted_chunk_fails_with_a_digest_mismatch` |
| Loading a corrupted manifest fails with a digest mismatch | `memory::loading_a_corrupted_manifest_fails_with_a_digest_mismatch` |
| Streaming a payload larger than the configured object size limit fails | `memory::streaming_a_payload_larger_than_the_configured_object_size_limit_fails` |
| Loading an oversized manifest fails before parsing | `memory::loading_an_oversized_manifest_fails_before_parsing` |
| Invalid chunking bounds or unsafe key prefixes are rejected | `memory::invalid_chunking_bounds_or_unsafe_key_prefixes_are_rejected` |
| Re-pinning the same pin identifier to the same manifest succeeds unchanged | `memory::re_pinning_the_same_pin_identifier_to_the_same_manifest_succeeds_unchanged` |
| Re-pinning an existing pin identifier to a different manifest fails as a conflict | `memory::re_pinning_an_existing_pin_identifier_to_a_different_manifest_fails_as_a_conflict` |
| Unpinning an absent pin identifier succeeds without error | `memory::unpinning_an_absent_pin_identifier_succeeds_without_error` |
| Sweep preserves pinned objects, recent objects, and unknown-age objects under a positive grace period | `memory::sweep_preserves_pinned_objects_recent_objects_and_unknown_age_objects_under_a_positive_grace_period` |
| Sweep with a zero grace period deletes unpinned objects without creation timestamps | `memory::sweep_with_a_zero_grace_period_deletes_unpinned_objects_without_creation_timestamps` |
| Attaching a valid content-addressed reference to a durable promise succeeds | `promise_cas::attaching_a_valid_content_addressed_reference_to_a_durable_promise_succeeds` |
| Attaching an inconsistent content-addressed reference to a durable promise fails | `promise_cas::attaching_an_inconsistent_content_addressed_reference_to_a_durable_promise_fails` |
| Decoding stored promise metadata with an unknown document kind fails | `promise_cas::decoding_stored_promise_metadata_with_an_unknown_document_kind_fails` |

## Tests and evidence

| Check or risk | Host and command | Expected result | Evidence |
| --- | --- | --- | --- |
| CAS engine native + Wasm | Mac & Kiri Linux: `cargo run --locked --profile uat -p foundation_ci -- run foundation_storage_cas` | Exit 0; acceptance, unit, integration, clippy, and Wasm pass | Recorded in `progress.md` |
| Shared contract + compact | Mac & Kiri Linux: `cargo run --locked --profile uat -p foundation_ci -- run foundation_storage` and `foundation_compact` | Exit 0 on native and Wasm | Recorded in `progress.md` |
| NativeApis CAS + R2 Wasm | Mac & Kiri Linux: `cargo run --locked --profile uat -p foundation_ci -- run foundation_nativeapis` | Exit 0 including `cas` and `vfs-object-wasm,cas` | Recorded in `progress.md` |
| DB pin stores + promise core + durables | Mac & Kiri Linux: `cargo run --locked --profile uat -p foundation_ci -- run foundation_db`, `foundation_core`, `foundation_durables` | Exit 0 including minimal `foundation_core` Wasm runs | Recorded in `progress.md` |
| Strict lint | Mac & Kiri Linux: `cargo clippy --workspace --all-targets -- -D warnings` | Exit 0 with zero warnings | Recorded in `progress.md` |

## Risks and rollback

- **Risk: `foundation_vfs` leaks `std`/`wasm-bindgen` into `foundation_core` Wasm**: mitigate by keeping `foundation_compact` `default-features = false` in `foundation_vfs` (or gating `foundation_vfs` in `foundation_storage`) and running `foundation_core --step wasm`.
- **Risk: GC deletes active uploads on backends without timestamps**: mitigate by keeping `created_at_ms == None` objects whenever `grace_period_ms > 0` and deleting them only when `grace_period_ms == 0`.
- **Rollback**: all changes stay on branch `feat/story-15-content-addressable-storage` in `.worktrees/durable-promises-and-tasks`; reverting commits restores prior crates with zero schema changes to `durable_promises`.

## Owner approval

- Status: Pending owner review of the refactored `letsbegin` plan set.
- Revision: Story 15 refactor on branch `feat/story-15-content-addressable-storage`.
