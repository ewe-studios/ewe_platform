---
id: task-02
status: complete
depends-on: [task-01, story-01]
blocks: []
checks: [import-default, archive-formats, containment, cancellation, native-image, guest-boot, comparison]
owner-approval: 2026-12-13 at revision 6a835841f268de7a876a30ca029164f596a55f27
---

# Integrate the disk image builder with sandbox imports

The owner approved implementation on 13 December 2026 at revision `6a835841f268de7a876a30ca029164f596a55f27`.
Implementation uses the existing `feature/sandbox-diskimage-integration` branch.

## Outcome

The sandbox import command prepares disks with `foundation_diskimage` by default for supported archives.
The resulting image keeps supported Linux metadata and passes an independent filesystem check before publication.
Sandboxfile `RUN` executes only inside an isolated guest.

```mermaid
flowchart LR
  A[Identify the image source] --> B{Existing verified image}
  B -->|Yes| C[Use the store entry]
  B -->|No| D[Read the archive layers]
  D --> E{Supported archive}
  E -->|Yes| M[Decode file metadata and sparse maps]
  M --> F[Compose a private disk with file attributes]
  E -->|No| G[Apply the documented compatibility result]
  F --> H[Verify and commit the disk]
  H --> I[Start an isolated guest for commands]
```

The importer prepares a disk before the execution driver starts a guest for commands.

## Offline file metadata

On 13 December 2026 the owner selects native file capability support in the offline builder.
The owner directs implementation of the metadata support discussed with Task 02.
An extended attribute stores a named byte value on a file.
Linux stores file privileges in the extended attribute `security.capability`.
A sparse file has ranges of zeros that need no data blocks.

- Decode binary attribute values from archive records without changing their bytes.
- Store Linux attributes inside the fourth extended filesystem (ext4) image only.
- Never apply archive privileges to a file on the host.
- Preserve fractional modification times to nanosecond precision within the filesystem range.
- Check sparse ranges against the logical size and expansion limit before allocating blocks.
- Reject malformed, conflicting, oversized or unsupported encodings before publication.
- Keep the existing guest route for its agreed uses. File capabilities alone must not require a guest.

The following scenarios extend the archive and containment checks.

```gherkin
Scenario: Import a program with Linux file capabilities
  Given an archive has a program with a binary security.capability value and a user attribute
  When the offline builder creates the image
  Then an independent reader finds both original values in the image
  And the builder leaves the host permissions unchanged

Scenario: Keep file identity and precision
  Given two hard links name one sparse file with a fractional modification time
  When the offline builder creates the image
  Then both links share the data, attributes and modification time
  And an independent reader finds the original data ranges and zero gaps

Scenario: Reject invalid metadata
  Given an archive contains conflicting attribute values or overlapping sparse ranges
  When the offline builder reads the archive
  Then the builder returns a specific error
  And the previous image remains unchanged
```

## Existing story

This task connects the [existing composition outcome](../../stories/01-build-image/STORY.md) to the sandbox importer.
The [composition feature](../../stories/01-build-image/features/01-compose.md) defines the accepted file tree and containment laws.

## Dependencies

- Use the merged crate and the [native prototype results](../../verification.md).
- Confirm the production route and compatibility cases before changing the importer.
- Use the existing Linux, Mac, and Windows test lanes.

## Steps

1. Map each importer source to its archive format, ordering, size, cache key, and publication path.
2. Connect supported source streams to the host builder at the existing import entry point.
3. Keep file paths, links, permissions, owners, times, device records, and layer changes faithful to the source.
4. Recognize extended attributes and sparse records. Preserve supported encodings and report unsupported encodings explicitly.
5. Keep guest extraction available for the agreed cases. Reject unsafe or corrupt data before publication.
6. Keep cancellation, capacity checks, image verification, and store publication at their existing boundaries.
7. Update the existing sandbox image guide and record tests, measurements, and remaining platform limits.

## Checks

| Check | Operation | Expected result |
| --- | --- | --- |
| import-default | Import a supported archive through the sandbox command and import it again. | The first call prepares a verified disk without a guest. The second call uses the existing cache. |
| archive-formats | Replay the supported tar and compressed layer cases, an extended attribute case, and sparse archive cases. | Supported metadata matches independent inspection. An unsupported encoding returns an explicit result. |
| containment | Replay the unsafe path, link, truncation, and expansion fixtures. | A typed error leaves the previous image and outside files intact. |
| cancellation | Cancel during source transfer and private image preparation. | The previous image stays usable. The import removes its private data. |
| native-image | Run the crate and sandbox import checks on Linux, macOS, and Windows. | The same source produces matching Linux file data and metadata. An independent Linux reader checks the Windows disk. |
| guest-boot | Boot the imported disk on Linux with Firecracker and on Apple Silicon with libkrun. | Each guest reads the expected payload and metadata. A Sandboxfile workload runs its command inside a guest. |
| comparison | Use the [143-mebibyte fixture and comparison procedure](../../RELEASE.md). | The record includes elapsed time, peak memory, and storage for both paths. |

## Done when

- The production import tests exercise the default route and the compatibility cases.
- The tested release candidate preserves data, confines writes, keeps memory bounded, and cancels safely.
- Real Linux and Mac boots and the Windows preparation check pass on the same candidate.
- The guide, progress, learnings, and verification record match the results.
- The integration owner receives the verified commit and test evidence.

## Risks and rollback

- A format can carry metadata that duplicate path or size fields obscure. Check archive extensions before their entries change the image.
- A failed build can leave a staged disk. Keep staging private until the store commits the verified result.
- Revert the integration commit to restore the previous default. The existing image store retains its data and keys.
