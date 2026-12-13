# Learnings

## Index

- [Bounded overlay copy](#bounded-overlay-copy)

## Bounded overlay copy

The original [copy operation](https://github.com/ewe-studios/ewe_platform/blob/8f560ea09/backends/foundation_nativeapis/src/shared/vfs/overlay_fs.rs#L135-L149) reads a complete file before it writes the change.
One large file can exhaust memory. This observation does not establish a measured crash.
Check the storage backend as well as the overlay. A bounded caller cannot prove bounded storage use by itself.

## Archive overlay metadata

The archive overlay stores byte names and numeric Linux metadata before it writes extents.
It preserves case, hard links, and device numbers without using the host pathname rules.
Separate deletion processing makes an opaque directory independent of the position of its marker.

## Image and boot parity

Identical fixed-capacity input produces the same disk digest on macOS, Linux, and Windows.
Firecracker boots the native Linux and Windows results.
A read-only libkrun guest needs the working directory in its input image.

## Comparison boundaries

The Mac result measures validation, hashing, and publication on both paths.
The native builder writes a second copy of file data in its anonymous payload file.
The repaired Firecracker path needs more than 150 seconds to import the fixture on Linux.
Measure the Linux filesystem check after the timed import. The host builder checks its image before publication.
The [verification record](verification.md) identifies the staging build, timing limits, and memory measurements.

## Production format review

The guest extractor preserves the security capability attribute and ignores other extended attribute records.
It rejects old GNU sparse headers.
The prototype rejects unknown archive extensions. It currently drops fractional modification time.
Add explicit format checks before making the host builder the default.

## Production importer approval

The owner approved Task 02 revision `6a835841f268de7a876a30ca029164f596a55f27` on 13 December 2026.
The production route must preserve the current store, cache, cancellation, and verification boundaries.
The next check maps source formats and cache keys before source changes.
