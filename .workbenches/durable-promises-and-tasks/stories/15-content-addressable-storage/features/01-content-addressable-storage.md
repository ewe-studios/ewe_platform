# Feature: Content-Addressable Storage (CAS) and opt-in promise attachments

## Context

Content-Addressable Storage (CAS) stores immutable binary objects identified by their cryptographic content digest.
Each stored object consists of zero or more immutable chunks plus one immutable manifest.
A chunk holds a slice of raw bytes and is addressed by its own content digest.
A manifest lists the manifest format version, the full logical content digest, the total byte length, the Multipurpose Internet Mail Extensions (MIME) media type, the chunking rule, the ordered chunk list, and caller attributes.
The manifest itself is addressed by the content digest of its canonical encoded form.

A caller can split streams using either fixed-size chunking or content-defined chunking.
Content-defined chunking finds cut points from byte content so small edits preserve most downstream chunk boundaries.
Before writing chunks, the CAS engine checks which chunk digests already exist in storage and uploads only missing chunks.
The CAS engine writes every missing chunk before it writes the manifest.
After a successful write, the caller receives a compact content-addressed reference containing the manifest digest, content digest, total byte length, chunk count, media type, optional namespace, and attributes.

A retention pin binds a unique pin name to one manifest digest.
Garbage Collection (GC) marks every pinned manifest and every unpinned manifest protected by the grace period, marks all chunks referenced by those live manifests, and deletes only expired unpinned manifests and unreferenced chunks.
When a backend cannot report an object's creation time, GC treats that object as grace-protected whenever the grace period is positive, and deletes it only when the grace period is zero.

Durable promises support an optional content-addressed attachment.
A caller stores a document in CAS independently and attaches only the compact content-addressed reference to a signed promise request.
The promise store validates the reference fields, includes the reference in canonical request signing, persists the reference metadata without inline bytes, and exposes the reference content digest as the promise document content hash.
The promise store never calls the CAS engine or storage backends.

## Scenarios

```gherkin
Feature: Content-Addressable Storage (CAS) and opt-in promise attachments

  Rule: Streaming writes produce contiguous manifests and verified reads return the exact original bytes

    Scenario: Fixed-size streaming write and verified read round-trip
      Given the CAS store is ready with fixed-size chunking
      When I stream a multi-chunk binary payload with a valid media type
      And I read the stored object back as a stream
      Then the returned bytes match the original payload byte for byte
      And the manifest lists contiguous chunks whose lengths sum to the total byte length

    Scenario: Content-defined chunking is invariant to input stream framing
      Given the CAS store is ready with content-defined chunking
      When I stream the same binary payload as one slice and again as irregular slices
      Then both writes produce the exact same manifest digest and chunk boundaries

    Scenario: Storing an empty zero-byte stream succeeds without chunk lookups
      Given the CAS store is ready
      When I stream a zero-byte payload with a valid media type
      Then the CAS store skips chunk existence checks
      And the returned reference has zero total bytes, zero chunks, and the empty-content digest
      And reading the object back returns zero bytes after integrity verification

  Rule: Deduplication skips writing chunks that already exist in storage

    Scenario: Prepending bytes to an existing payload uploads only the changed leading chunk
      Given the CAS store is ready with content-defined chunking
      And I have stored a multi-chunk binary payload
      When I prepend a short prefix to the same payload and store it again
      Then the CAS store detects the unchanged tail chunks as already stored
      And the storage backend receives writes only for the new leading chunk and the new manifest

  Rule: Read-time integrity verification rejects corrupted manifests or chunks

    Scenario: Reading an object with a corrupted chunk fails with a digest mismatch
      Given the CAS store is ready with read verification enabled
      And I have stored a multi-chunk object
      When one stored chunk is altered in the storage backend
      Then reading the object stream fails with a digest mismatch error

    Scenario: Loading a corrupted manifest fails with a digest mismatch
      Given the CAS store is ready with read verification enabled
      And I have stored an object
      When the stored manifest is altered in the storage backend
      Then loading the manifest fails with a digest mismatch error

  Rule: Configured size and chunk limits reject oversized objects and invalid configurations

    Scenario: Streaming a payload larger than the configured object size limit fails
      Given the CAS store is ready with a small maximum object size
      When I stream a payload larger than that limit
      Then the CAS store rejects the write with a limit exceeded error

    Scenario: Loading an oversized manifest fails before parsing
      Given the CAS store is ready with a small maximum manifest size
      When a stored manifest exceeds that size limit
      Then loading the manifest fails with a limit exceeded error

    Scenario: Invalid chunking bounds or unsafe key prefixes are rejected
      Given a CAS configuration with invalid chunk sizes or a path-traversal prefix
      When I validate the configuration
      Then the CAS store rejects the configuration as invalid

  Rule: Retention pins are idempotent for the same manifest and reject conflicting manifests

    Scenario: Re-pinning the same pin identifier to the same manifest succeeds unchanged
      Given an active pin binds a pin identifier to a manifest digest
      When I pin the same pin identifier to the same manifest digest again
      Then the pin operation succeeds and preserves the pin

    Scenario: Re-pinning an existing pin identifier to a different manifest fails as a conflict
      Given an active pin binds a pin identifier to manifest A
      When I attempt to pin the same pin identifier to manifest B
      Then the pin store rejects the request as a pin conflict
      And the pin still points to manifest A

    Scenario: Unpinning an absent pin identifier succeeds without error
      Given no pin exists for a pin identifier
      When I unpin that pin identifier
      Then the unpin operation succeeds without error

  Rule: Garbage collection preserves pinned and grace-protected objects and deletes expired unreferenced objects

    Scenario: Sweep preserves pinned objects, recent objects, and unknown-age objects under a positive grace period
      Given the CAS store has a positive grace period
      And object A is old and pinned
      And object B is old and unpinned
      And object C is inside the grace period and unpinned
      And object D has no creation timestamp and is unpinned
      When I run garbage collection at the current clock time
      Then object A, object C, and object D remain readable
      And object B and its unreferenced chunks are deleted with positive reclaimed bytes
      And the sweep report counts object C and object D as grace-period skips

    Scenario: Sweep with a zero grace period deletes unpinned objects without creation timestamps
      Given object A is pinned and object D is unpinned with no creation timestamp
      When I run garbage collection with a zero grace period
      Then object D is deleted while pinned object A remains readable

  Rule: Durable promises validate, sign, store, and reload content-addressed references without contacting CAS

    Scenario: Attaching a valid content-addressed reference to a durable promise succeeds
      Given the durable promise store is ready
      And I hold a valid content-addressed reference from CAS
      When I create a signed durable promise with that content-addressed reference attached
      Then the promise store verifies the signature and stores the reference without contacting CAS
      And reading the promise back returns the exact content-addressed reference
      And the promise document content hash equals the reference content digest

    Scenario: Attaching an inconsistent content-addressed reference to a durable promise fails
      Given the durable promise store is ready
      When I attempt to create a promise with a reference that has positive total bytes and zero chunks, or zero total bytes and positive chunks
      Then the promise store rejects the request as an invalid document

    Scenario: Decoding stored promise metadata with an unknown document kind fails
      Given a promise record contains stored document metadata with an unrecognized document kind
      When the promise store decodes the stored document
      Then the promise store rejects the record with a storage error
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Put stream | Behaviour | A caller streams bytes with a media type and optional attributes into CAS. | Splits the stream into chunks, skips existing chunks, writes missing chunks, writes the canonical manifest last, and returns a content-addressed reference. |
| Get manifest | Entity | A caller requests a manifest by manifest digest. | Loads the manifest, checks size limits, verifies the manifest digest when enabled, checks chunk contiguity and totals, and returns the manifest. |
| Get stream | Behaviour | A caller requests object bytes by manifest digest. | Loads the manifest, streams chunks one by one without buffering the whole object, verifies each chunk digest and the full content digest when enabled, and yields the bytes. |
| Pin manifest | Entity | A caller binds a pin identifier to a manifest digest with a creation timestamp and optional metadata. | Creates the pin; succeeds unchanged if the same pin and digest already exist; fails as a conflict if the pin identifier points to a different digest. |
| Unpin manifest | Entity | A caller removes a pin identifier. | Deletes the pin if present; succeeds without error if absent. |
| Sweep unpinned | Behaviour | A caller or hook runs garbage collection with a current timestamp and grace period. | Marks all pinned and grace-protected manifests and their chunks, deletes expired unpinned manifests and unreferenced chunks, and returns a sweep report. |
| Attach CAS reference | Behaviour | A signed caller creates a durable promise with a content-addressed reference. | Validates the reference, signs it canonically, stores its metadata with no inline bytes, and exposes its content digest as the promise document content hash without contacting CAS. |

## Scope

### Inside scope

- Standalone content-addressed storage for immutable chunks and manifests.
- Fixed-size and content-defined streaming chunking with split invariance.
- Batch chunk existence checks and bottom-up atomic writes.
- Read-time integrity verification for manifests, chunks, and full logical content.
- Configurable size, chunk-count, batch-size, and grace-period limits.
- Named retention pins and mark-and-sweep garbage collection with grace-period protection.
- Opt-in content-addressed document attachment on durable promises with zero coupling from the promise store to CAS.

### Outside scope

- Encryption-at-rest wrappers over stored chunks.
- Remote network CAS servers or peer-to-peer chunk replication.
- Automatic background garbage collection daemons or schedulers.
- Fetching or validating CAS blobs from inside the durable promise store.

### One writer per fact

| Fact | Sole writer |
| --- | --- |
| Stored chunk bytes and manifest bytes | CAS engine through the storage backend |
| Active retention pins | Pin store |
| Garbage collection deletions | CAS engine sweep operation |
| Promise-attached content-addressed reference metadata | Durable promise store |

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Content digest | Canonical 32-byte cryptographic fingerprint formatted with a canonical algorithm prefix and 64 lowercase hexadecimal characters. Identifies one chunk, manifest, or logical object. | CAS contract |
| Chunking strategy | Choice of fixed-size chunking or content-defined chunking with validated minimum, average, and maximum bounds. | CAS configuration |
| Chunk record | Immutable entry pairing a chunk content digest, exact positive byte length, and logical byte offset. | CAS engine |
| Manifest | Immutable versioned directory listing root content digest, total byte length, media type, chunking strategy, contiguous ordered chunk records, and sorted attributes. | CAS engine |
| Content-addressed reference | Compact pointer carrying manifest digest, content digest, total byte length, chunk count, media type, optional namespace, and sorted attributes. | CAS engine / Promise caller |
| Object metadata | Backend summary carrying storage key, byte length, and optional creation timestamp. | Storage backend |
| Retention pin | Named record binding one unique pin identifier to one manifest digest, creation timestamp, and sorted metadata. | Pin store |
| Garbage collection report | Counters for scanned, deleted, grace-skipped objects, and reclaimed bytes from one sweep. | CAS engine |
| Promise CAS attachment | Optional promise document variant carrying one validated content-addressed reference and zero inline bytes. | Durable promise store |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Ordering | The CAS engine writes all missing chunks before it writes the manifest that references them. |
| L2 | Determinism | Content-defined chunking produces identical chunk boundaries and manifest digest regardless of how input bytes are framed into stream slices. |
| L3 | Bound | A zero-byte payload produces zero chunks, zero total bytes, the empty-content root digest, and performs zero chunk existence lookups. |
| L4 | Idempotence | Writing an existing chunk digest skips re-uploading its bytes; re-pinning the same pin identifier to the same manifest digest succeeds unchanged; unpinning an absent pin succeeds. |
| L5 | Integrity | When read verification is enabled, any mismatch in manifest digest, chunk length, chunk digest, or full-object root digest fails the read immediately. |
| L6 | Bound | Every object size, chunk size, chunk count, manifest size, and batch size obeys the active configuration limits; violations fail without partial writes. |
| L7 | Uniqueness | One pin identifier maps to at most one manifest digest; binding an active pin identifier to a different digest fails as a pin conflict and changes nothing. |
| L8 | Safety | Garbage collection never deletes a pinned manifest or any chunk referenced by a live manifest; under a positive grace period, it preserves unpinned objects younger than the grace period and objects with unknown creation time. |
| L9 | Decoupling | The durable promise store validates, signs, stores, and reloads content-addressed references using metadata alone and never calls CAS. |
| L10 | Consistency | A promise content-addressed reference has zero chunks if and only if its total byte length is zero, carries no inline bytes, and rejects unrecognized stored document kinds. |

### Must have

- Every limit and timeout is a configurable field with a documented default.
- Every side effect (clock and storage) is injected, never read from global state.
- Streaming writes and reads never buffer full objects in memory.

### Must do

- Verify manifest size before parsing manifest data.
- Verify contiguous chunk offsets starting from zero and summing to total byte length.
- Delete unpinned objects without creation timestamps only when the grace period is zero.

### Must not

- Couple the durable promise store to the CAS engine or storage backends.
- Write a manifest before all of its referenced chunks succeed.
- Silently accept unrecognized stored document kinds or mismatched digests.

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Every stored manifest in CAS references only chunks that were already persisted before the manifest was written. |
| I2 | The sum of chunk byte lengths in any valid manifest equals the total byte length, and chunk offsets are strictly contiguous from zero. |
| I3 | No active pin identifier points to two different manifest digests at the same time. |
| I4 | After any garbage collection sweep, every pinned manifest and every chunk it references remains readable. |
| I5 | A promise with a content-addressed attachment stores zero inline document bytes and exposes the attachment's content digest as its document content hash. |
