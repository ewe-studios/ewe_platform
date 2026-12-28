# Attached documents on promises

## Product goals

- `../../GOAL.md`

## Context

A durable promise can carry an attached document through `PromiseDocument`, backed by nullable `document_blob` and `document_metadata` fields in storage.
Three states are valid:
1. `None`: no document is attached (`document_blob` and `document_metadata` are both absent).
2. `External(DocumentMetadata)`: an external document reference (such as future Content-Addressable Storage (CAS) or object storage) where `document_blob` is absent and `document_metadata` carries a nonempty `storage_uri`.
3. `Inline { blob, metadata }`: inline document bytes stored with `DocumentMetadata` describing those bytes (`storage_uri` is absent).

A `document_blob` without `document_metadata` is invalid and unrepresentable in Rust.
`DocumentMetadata` carries:
- `content_type`: nonempty media type string (for example `application/json` or `application/octet-stream`).
- `byte_length`: exact byte length (for `Inline`, matches `blob.len()`; for `External`, records the remote size).
- `content_hash`: optional 32-byte BLAKE3 digest (auto-computed for `Inline` when omitted; verified against `blob` when supplied).
- `storage_uri`: required nonempty pointer for `External` (for example `cas://blake3/...` or `r2://...`); forbidden for `Inline`.
- `attributes`: sorted key-value map (`BTreeMap<String, String>`) for CAS or application metadata.

The document lives on the promise only, and its linked task reads or updates it.
At creation (`Create promise` or `Create task`), the requester may attach an initial document.
While the promise is `Pending`, only the owning locked worker (matching `locked_by` and `fence` before `lock_expires_at` and `deadline`) updates the document on a task-backed promise, and only the recorded requester updates it on a taskless promise.
Once the promise settles into any terminal state, the document becomes immutable and later updates fail with `AlreadySettled`.
Duplicate `Create promise` or `Create task` does not compare the attached document; matching parameters and `data_hash` return `CreateOutcome::Existing` with the promise's current document unchanged.
CAS stays decoupled in a separate future crate and integrates through `DocumentMetadata`.

## Rust runtime

Valtron (`#[valtron_test]`)

## Owner's outcome

As an application developer, I want to attach, read, and update inline or external documents on a durable promise so tasks can share structured artifacts and plug in Content-Addressable Storage later without schema changes.

## Start

A durable promise store (`MemoryPromiseStore` or `SqlPromiseStore`) is ready with Story 1 lifecycle and naming rules active.

## Behaviours

- B1: A requester creates a promise or task with `None`, `External`, or `Inline` `PromiseDocument`.
- B2: For `Inline`, the store verifies `byte_length`, auto-computes or verifies BLAKE3 `content_hash`, forbids `storage_uri`, and enforces `max_document_blob_bytes` and `max_document_metadata_bytes`.
- B3: For `External`, the store requires nonempty `storage_uri` and `content_type` and enforces `max_document_metadata_bytes`.
- B4: While `Pending`, the owning locked worker (for a task-backed promise) or the recorded requester (for a taskless promise) updates or clears (`None`) the promise's document with a signed request.
- B5: Unauthorized actors, stale fences, expired leases, or post-deadline calls fail without changing the stored document.
- B6: Once a promise reaches any terminal state, document updates fail with `AlreadySettled` and preserve the settled document.
- B7: Idempotent create replay ignores document differences and returns `CreateOutcome::Existing` with the current stored document unchanged.

## Entities and aggregates

- **PromiseDocument**: 3-state value (`None`, `External(DocumentMetadata)`, `Inline { blob, metadata }`) owned by `Promise`.
- **DocumentMetadata**: Structured descriptor (`content_type`, `byte_length`, `content_hash`, `storage_uri`, `attributes`).

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | 01-attached-documents | after-feature | Executable specification, unit tests, and SQL migrations pass for Story 2 Feature 01. |
| 02 | 02-story-verification | after-story | Full verification passes on macOS, Kiri Linux (including live PostgreSQL), and WebAssembly. |

## Authority and boundaries

This story owns `PromiseDocument`, `DocumentMetadata`, `UpdateDocumentRequest`, `PromiseStore::update_document`, `MemoryPromiseStore` support, and SQLite + PostgreSQL migrations and `SqlPromiseStore` support.
Content-Addressable Storage (CAS) blob upload/download implementations belong to a separate future crate.
