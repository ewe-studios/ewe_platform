# Feature: Attached documents on promises

## Context

Every durable `Promise` carries a `document: PromiseDocument` field (default `PromiseDocument::None`) and a monotonic `document_version: u64` (starting at `0` on creation and incrementing by `1` on each `Update document`).
Storage backends persist `PromiseDocument` in `01-setup-tables.sql` (SQLite `BLOB`/`TEXT`/`BIGINT` and PostgreSQL `BYTEA`/`TEXT`/`BIGINT`) with columns `document_blob`, `document_metadata`, and `document_version`, enforced by `CHECK (document_blob IS NULL OR document_metadata IS NOT NULL)`.

`PromiseDocument` has three states:
1. `None`: no document is attached.
2. `External(DocumentMetadata)`: external pointer (such as future Content-Addressable Storage (CAS) or object storage); requires nonempty trimmed `storage_uri` and `content_type` (with no control characters); `document_blob` is absent.
3. `Inline { blob: Vec<u8>, metadata: DocumentMetadata }`: inline bytes (zero-byte blobs allowed) plus metadata; forbids `storage_uri`, requires nonempty trimmed `content_type` (with no control characters), validates `byte_length == blob.len() as u64`, auto-computes BLAKE3 `content_hash` when omitted, and rejects mismatched `content_hash` when supplied.

`PromiseConfig` bounds inline blobs and metadata with `max_document_blob_bytes` (default 1,048,576 bytes / 1 MiB) and `max_document_metadata_bytes` (default 16,384 bytes / 16 KiB).
Both `MemoryPromiseStore` and `SqlPromiseStore` serialize `DocumentMetadata` as canonical compact JavaScript Object Notation (JSON) (`content_hash` as a 64-character lowercase hex string, sorted `attributes` map) and enforce `max_document_metadata_bytes` after auto-computing `content_hash`.
Reading an already-stored promise succeeds even if `max_document_blob_bytes` or `max_document_metadata_bytes` is later tightened.

A requester may attach an initial `PromiseDocument` during `Create promise` or `Create task`.
Duplicate `Create promise` or `Create task` never compares `document`: when `unique_name`, parameters, and `data_hash` match an existing promise, the store returns `CreateOutcome::Existing` carrying the existing promise's current document unchanged (even if the replay request carried a different document).
When creating a new taskless promise with a past deadline (which starts directly in `Resolved`), a valid initial document is persisted with `document_version = 0`.

`Update document` accepts `SignedRequest<UpdateDocumentRequest>` (signature covers `promise_id`, `expected_fence`, `expected_document_version`, and canonical `document` bytes) and validates in this exact order:
1. Verify actor signature (`L8`).
2. Load promise by `promise_id` (`NotFound` if missing).
3. Check `status == Pending` (`AlreadySettled(existing_promise)` if already settled — checked BEFORE deadline).
4. Verify actor authority before any lazy expiry so unauthorized callers cannot trigger timeout or lease expiry:
   - Taskless promise: require `signer == requester_identity` and `expected_fence.is_none()`.
   - Task-backed promise: require `locked_by == Some(signer)` and `expected_fence.is_some()`.
5. Check deadline: if `server_now >= deadline`, transition to `RejectedTimeout` (and task `Expired`), wake waiters, unblock parent if needed, and reject the update.
6. For task-backed promises, check lease expiry (`server_now >= lock_expires_at` -> unlock if `Locked`, clear lock fields, increment `fence`, reject) and check `fence == expected_fence`.
7. Check `promise.document_version == expected_document_version` (rejecting stale replays with a conflict error).
8. Validate `document` (format, BLAKE3 `content_hash`, and `PromiseConfig` bounds).
9. Persist `document` and increment `document_version` atomically (guarded in SQL with `WHERE id = ? AND status = 'pending' AND document_version = ?` to prevent concurrent races).

## Scenarios

```gherkin
Feature: Attached documents on promises

  Rule: Promises default to no document and support Inline and External documents at creation

    Scenario: Creating a promise without a document stores PromiseDocument::None at document_version zero
      Given the durable store is ready
      When a requester creates a promise or task with PromiseDocument::None
      Then creation succeeds with document equal to None and document_version equal to 0

    Scenario: Creating a promise with an Inline document auto-computes BLAKE3 content_hash
      Given the durable store is ready
      When a requester creates a promise with Inline bytes, nonempty content_type, matching byte_length, and omitted content_hash
      Then creation succeeds with document_version equal to 0 and populates content_hash with the BLAKE3 digest of the blob

    Scenario: Creating a promise with a zero-byte Inline document succeeds
      Given the durable store is ready
      When a requester creates a promise with an empty Inline blob and byte_length equal to 0
      Then creation succeeds and populates content_hash with the BLAKE3 digest of empty bytes

    Scenario: Creating a promise with an Inline document verifies caller-supplied content_hash
      Given the durable store is ready
      When a requester creates a promise with an Inline document carrying a mismatched content_hash
      Then creation fails with an invalid-document error and stores nothing

    Scenario: Creating a promise with an External document requires nonempty storage_uri and stores no blob
      Given the durable store is ready
      When a requester creates a promise with External metadata carrying content_type and storage_uri
      Then creation succeeds with document equal to External and no inline blob

    Scenario: Invalid Inline or External metadata fails atomically at creation
      Given the durable store is ready
      When a requester submits an Inline document with storage_uri set, wrong byte_length, empty or whitespace content_type, control characters, or blob exceeding max_document_blob_bytes
      Or submits an External document with empty or whitespace storage_uri or canonical metadata exceeding max_document_metadata_bytes
      Then creation fails with a typed document error and stores no promise or task

    Scenario: Creating a past-deadline taskless promise with a valid document persists it in Resolved state
      Given the durable store is ready
      When a requester creates a taskless promise with a past deadline and a valid Inline document
      Then creation succeeds in state Resolved with the validated Inline document persisted and immutable

    Scenario: Duplicate create ignores document differences and returns Existing with current document unchanged
      Given a stored promise created with an initial Inline document
      When another caller replays Create promise with the same unique_name, parameters, and data_hash but a different document
      Then the store returns CreateOutcome::Existing with the current stored document unchanged

  Rule: Document updates enforce actor authority, task lock fencing, replay protection, deadline, and immutability

    Scenario: Recorded requester updates and clears the document on a pending taskless promise
      Given a pending taskless promise created by Requester A with document_version 0
      When Requester A calls Update document with expected_document_version 0 (Inline), then 1 (External), then 2 (None)
      Then each signed update succeeds and increments document_version to 1, 2, and 3

    Scenario: Replaying an older signed Update document request fails on document_version mismatch
      Given a pending taskless promise updated to document_version 1
      When a caller replays the earlier signed Update document request with expected_document_version 0
      Then the store rejects the replay and preserves the document at document_version 1

    Scenario: Non-requester cannot update the document on a taskless promise or trigger deadline expiry
      Given a pending taskless promise created by Requester A whose deadline has passed
      When Actor B submits a signed Update document request
      Then the store rejects the update as unauthorized and leaves the promise Pending and document unchanged

    Scenario: Owning locked worker updates the document on a task-backed promise without changing task fence
      Given a pending task-backed promise locked by Worker A with fence 1 and document_version 0
      When Worker A calls Update document with expected_fence 1 and expected_document_version 0 before lock_expires_at and deadline
      Then the store persists the updated document, increments document_version to 1, and leaves task status Locked and fence 1 unchanged

    Scenario: Owning worker can update the document while the parent task is Blocked with an unexpired lock
      Given Worker A holds an unexpired lock on Blocked parent task P with fence 1
      When Worker A calls Update document on P with expected_fence 1 and matching expected_document_version
      Then the store persists the updated document and keeps P Blocked with fence 1

    Scenario: Stale fence, wrong worker, missing expected_fence, expired lease, or requester cannot update a task-backed promise document
      Given a task-backed promise locked by Worker A with fence 2
      When Worker B, a stale Worker A with fence 1, Worker A with expected_fence None, an expired-lease Worker A, or the original Requester calls Update document
      Then the store rejects each update and leaves the stored document unchanged

    Scenario: Updating a document after deadline by an authorized actor triggers timeout and rejects the update
      Given a pending promise whose deadline has passed on the server clock
      When the authorized actor calls Update document
      Then the store transitions the promise to RejectedTimeout (and any task to Expired) and rejects the update

    Scenario: Settled promise past deadline returns AlreadySettled with existing promise instead of timing out
      Given a promise settled into Resolved whose deadline has now passed on the server clock
      When the requester or previous worker calls Update document
      Then the store rejects the update with AlreadySettled carrying the settled promise and preserves its status and document unchanged

    Scenario: Invalid signature on Update document fails before any state check
      Given a pending promise
      When a caller submits Update document with an invalid signature
      Then the store rejects the request with a signature error and changes nothing
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Validate document | Entity | Caller creates a new promise/task or calls `Update document`. | Verifies `Inline`/`External` invariants, trimmed nonempty `content_type`/`storage_uri` with no control characters, `byte_length`, auto-computes or checks BLAKE3 `content_hash`, and enforces `max_document_blob_bytes` and canonical JSON `max_document_metadata_bytes`. |
| Update document | Behaviour | Authorized actor sends `SignedRequest<UpdateDocumentRequest>`. | Runs exact 9-step order: signature, load, `AlreadySettled`, authority + `expected_fence` presence, deadline, lease + `expected_fence`, `expected_document_version`, validate document, and atomic guarded persist with `document_version + 1`. |

## Scope

This feature owns `PromiseDocument`, `DocumentMetadata`, `PromiseConfig` document limits, `UpdateDocumentRequest`, `Promise.document`, `Promise.document_version`, `PromiseStore::update_document`, `DurablePromises::update_document`, `MemoryPromiseStore`, and updated `01-setup-tables.sql` (SQLite + PostgreSQL) and `SqlPromiseStore` support.
Content-Addressable Storage (CAS) upload/download adapters remain outside this feature.

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| `PromiseDocument` | `None`, `External(DocumentMetadata)`, or `Inline { blob: Vec<u8>, metadata: DocumentMetadata }`. | `foundation_core::durable::promises` |
| `DocumentMetadata` | `content_type: String`, `byte_length: u64`, `content_hash: Option<[u8; 32]>`, `storage_uri: Option<String>`, `attributes: BTreeMap<String, String>`. | `foundation_core::durable::promises` |
| `UpdateDocumentRequest` | `promise_id: PromiseId`, `expected_fence: Option<u64>`, `expected_document_version: u64`, `document: PromiseDocument`. | `foundation_core::durable::promises` |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Validity | A `document_blob` never exists without `document_metadata` (enforced in Rust and by SQL `CHECK (document_blob IS NULL OR document_metadata IS NOT NULL)`). |
| L2 | Integrity | Every stored `Inline` document has `byte_length == blob.len() as u64`, `storage_uri == None`, nonempty trimmed `content_type`, and valid BLAKE3 `content_hash`. |
| L3 | Integrity | Every stored `External` document has nonempty trimmed `storage_uri` and `content_type` (no control characters) and no inline `document_blob`. |
| L4 | Bound | Inline blobs respect `max_document_blob_bytes` (default 1 MiB) and canonical JSON metadata (after auto-computing `content_hash`) respects `max_document_metadata_bytes` (default 16 KiB). |
| L5 | Authority | Authority is verified before lazy deadline or lease expiry; taskless updates require `signer == requester_identity` and `expected_fence == None`; task-backed updates require `locked_by == Some(signer)` and `expected_fence == Some(fence)`. |
| L6 | Immutability | `AlreadySettled(existing_promise)` is checked before deadline; settled promises never change their `document` or `document_version`. |
| L7 | Replay | `Update document` requires `expected_document_version == promise.document_version` and increments `document_version` by `1`; duplicate `Create promise` / `Create task` never compares `document` and returns `CreateOutcome::Existing` unchanged. |
| L8 | Atomicity | SQL updates guard with `WHERE id = ? AND status = 'pending' AND document_version = ?`; rejected calls write nothing (except authorized lazy deadline or lease expiry). |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Reading back any stored promise yields a valid `PromiseDocument` even if `PromiseConfig` size limits were later tightened. |
| I2 | Every stored `Inline` document has a populated BLAKE3 `content_hash` matching its stored `blob`. |
| I3 | Settled promises never change their stored `document` or `document_version`. |
| I4 | `Update document` never changes task `status`, `locked_by`, `lock_expires_at`, or `fence` on a valid active lock. |
| I5 | `document_version` is strictly monotonic (starts at `0` and increments by `1` on each successful `Update document`). |
