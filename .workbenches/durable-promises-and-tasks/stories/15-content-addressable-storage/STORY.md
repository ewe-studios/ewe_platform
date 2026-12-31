# Content-Addressable Storage (CAS) and opt-in promise attachments

## Product goals

- `../../GOAL.md`

## Context

Durable promises and tasks store small inline documents inside one promise record.
External documents store only a location string without built-in chunking, deduplication, or integrity checks.
Applications also need a standalone Content-Addressable Storage (CAS) service that stores large binary objects without depending on durable promises.

In CAS, every stored chunk and manifest has an immutable cryptographic content digest.
The system splits incoming byte streams into chunks using either fixed-size splitting or content-defined splitting.
Identical chunks share one stored copy, so repeated or slightly edited files upload only their new chunks.
Each stored object has one manifest that lists its ordered chunks, total byte length, media type, and attributes.
The system writes all missing chunks before it writes the manifest, so an interrupted upload never creates a broken manifest.
On read, the system verifies each chunk digest and the full object digest before returning trusted bytes.

Callers keep objects alive by creating named pins that point to a manifest digest.
Garbage Collection (GC) removes unpinned manifests and unreferenced chunks only after a configured grace period expires.
When a caller wants to attach a CAS object to a durable promise, the caller stores the object in CAS independently and passes only a compact content-addressed reference to the promise store.
The promise store validates and stores that reference as metadata and never contacts the CAS system.

## Rust runtime

Valtron (`#[valtron_test]`)

## Owner's outcome

As an application developer, I want a standalone, streaming, deduplicating Content-Addressable Storage (CAS) system that verifies data integrity and supports retention pins and safe garbage collection, and I want to attach compact content-addressed references to durable promises without coupling the promise store to CAS.

## Start

The CAS store and pin registry are ready.
The durable promise store is ready.
No objects, pins, or promises exist yet for the caller's test data.

## Behaviours

- B1: A caller stores a byte stream with a media type and optional attributes using either fixed-size chunking or content-defined chunking and receives a compact content-addressed reference.
- B2: Storing a zero-byte stream succeeds with zero chunks, zero total bytes, and the cryptographic digest of empty bytes.
- B3: Storing a second stream that shares chunks with an earlier stream skips writing already-stored chunks and writes only the new chunks and new manifest.
- B4: Reading a stored object streams its bytes back in order and verifies manifest, chunk, and full-content integrity.
- B5: Reading an object whose manifest or chunk bytes were corrupted fails with an integrity mismatch error.
- B6: Writing or reading an object that exceeds configured size or chunk-count limits fails with a limit error.
- B7: A caller creates a named pin for a manifest digest; repeating the same pin and digest succeeds unchanged, while binding the same pin name to a different digest fails as a conflict.
- B8: Garbage Collection (GC) keeps pinned manifests and their chunks, keeps unpinned objects whose age is inside the grace period or whose creation time is unknown while the grace period is positive, and removes expired unpinned manifests and unreferenced chunks.
- B9: A caller attaches a content-addressed reference to a durable promise independently; the promise store verifies the signed request, stores and reloads the reference without contacting CAS, and exposes the reference's content digest as the promise document content hash.

## Examples

The examples extracted from the owner during the conversation, written in plain domain terms.

### Example: Store and read a large file with deduplication

I upload a large binary file through a streaming write using content-defined chunking.
The CAS service splits the stream into chunks, checks which chunks already exist, writes the missing chunks, and writes the manifest last.
Later, I insert a small header at the start of the same file and upload it again.
The CAS service detects the unchanged tail chunks, writes only the new leading chunk and new manifest, and streams back the exact edited bytes on read.

#### Narratives

1. I stream a binary file into the CAS store with a media type.
2. The CAS store splits the file into chunks, stores each missing chunk, and writes the manifest last.
3. I receive a compact content-addressed reference for the stored object.
4. I prepend a small change to the file and stream the updated file into the CAS store.
5. The CAS store skips the unchanged tail chunks and writes only the new chunk and new manifest.
6. I read the updated object as a stream and receive the exact bytes after integrity verification.

#### Activities

- Write streaming object: caller streams bytes; CAS chunks, deduplicates, writes missing chunks, and writes the manifest last.
- Read verified object: caller requests the object by manifest digest; CAS streams and verifies each chunk and the full digest.

### Example: Detect corrupted storage on read

An object is stored across multiple chunks.
Storage corruption alters bytes inside one chunk or inside the manifest.
When I read the object with integrity verification enabled, the CAS service detects the digest mismatch and rejects the read instead of returning corrupted bytes.

#### Narratives

1. I store a multi-chunk object and receive its content-addressed reference.
2. One stored chunk (or the stored manifest) is altered in the underlying storage.
3. I request the object from the CAS store.
4. The CAS store checks the digest, detects corruption, and fails the read.

#### Activities

- Verify integrity: CAS compares computed digests against expected manifest and chunk digests on every verified read.

### Example: Protect pinned and recent objects during garbage collection

I store several objects over time.
I pin object A under a named pin so it stays retained.
Object B is older than the grace period and has no pin.
Object C has no pin, but it was created inside the grace period.
Object D has no pin and no recorded creation time.
When Garbage Collection (GC) runs with a positive grace period, it deletes only object B and keeps objects A, C, and D.
When GC runs with a zero grace period, it also deletes object D while still keeping pinned object A.

#### Narratives

1. I store object A and pin it under a named pin.
2. I store unpinned object B before the grace window and unpinned object C inside the grace window.
3. I store unpinned object D in a backend that does not report creation times.
4. I run GC with a positive grace period.
5. GC keeps pinned object A, recent object C, and timestamp-less object D, and deletes object B.
6. I run GC with a zero grace period.
7. GC deletes unpinned object D and still keeps pinned object A.

#### Activities

- Pin object: caller binds a unique pin name to a manifest digest.
- Sweep unpinned objects: GC marks pinned and grace-protected manifests, marks their chunks, and deletes expired unreferenced manifests and chunks.

### Example: Attach a CAS reference to a durable promise without coupling

I store a large document in CAS and pin it.
I then create a signed durable promise carrying only the compact content-addressed reference.
The promise store validates the reference fields, records the reference metadata without calling CAS, and returns the exact reference when any caller reads the promise back.

#### Narratives

1. I store a document in CAS and receive its content-addressed reference.
2. I create a signed durable promise with that content-addressed reference attached.
3. The promise store validates the reference and stores only the metadata.
4. Any caller reads the promise back and receives the exact content-addressed reference and its content hash.

#### Activities

- Attach CAS reference: caller passes the content-addressed reference to the promise store.
- Read promise attachment: promise store returns the stored reference without contacting CAS.

## Entities and aggregates

- **Content digest**: Immutable cryptographic fingerprint identifying one chunk, one manifest, or one logical object.
- **Chunk**: Immutable byte slice identified by its content digest and shared across objects that contain the same bytes.
- **Manifest**: Immutable directory record listing the version, root content digest, total byte length, media type, chunking rule, ordered chunks, and attributes of one stored object.
- **Content-addressed reference**: Compact immutable pointer carrying the manifest digest, content digest, total byte length, chunk count, media type, optional namespace, and attributes.
- **Retention pin**: Named retention record binding one pin identifier to one manifest digest so GC preserves that manifest and all of its chunks.
- **Promise attachment**: Optional document slot on a durable promise that holds a content-addressed reference without inline payload bytes.

## End

The CAS system stores, deduplicates, verifies, pins, and garbage-collects content-addressed objects independently of durable promises.
Durable promises accept, sign, persist, and reload content-addressed references with zero coupling to the CAS engine.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | 01-content-addressable-storage | after-feature | Executable specification, chunking, deduplication, integrity, GC, backend, and promise-attachment tests pass. |
| 02 | 02-story-verification | after-story | Full native and WebAssembly verification passes across all required hosts with zero warnings. |

## Authority and boundaries

This story owns the standalone CAS contract, streaming chunking and verification engine, storage and pin adapters, and opt-in CAS document references on durable promises.
Encryption-at-rest wrappers, remote network CAS servers, and automatic background GC schedulers stay outside this story.
Callers trigger GC explicitly or through an existing server hook.
