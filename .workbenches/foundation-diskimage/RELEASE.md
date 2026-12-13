# Prototype decision

## Evidence

Run the [acceptance checks](stories/01-build-image/features/01-compose.md) on the same crate revision on macOS, Linux and Windows.
The Mac runs macOS. Dark Tower runs Linux and Windows.
Create the images without mounting them. Inspect each with an independent Linux filesystem reader and consistency checker.
Boot compatible images with Firecracker on Dark Tower Linux and libkrun on Apple Silicon.
Use a matching guest runtime and architecture for each boot. Verify file contents and ownership inside the guest.

## Performance comparison

Use the synthetic 143-mebibyte archive from [issue 1637](https://github.com/ewe-studios/ewe_platform/issues/1637). It contains 143 files and 150,026,240 archive bytes.
Its Secure Hash Algorithm 256-bit digest is `7548bbdd3d2760890416eb4e0d8d3b0e339656424628ae2a9d975c56158e996d`.
Compare the two paths on the same machine with fresh stores and equal 256-mebibyte guest disks.
Run automatic sizing separately. Never compare a smaller output against a larger baseline without reporting the difference.
Record three runs per path. Report individual times, median elapsed time, peak resident memory, temporary storage and bytes written.
Include validation, hashing and publication. Report boot time separately. Report the first run separately from warm runs.
Use one large file and many small files to measure payload buffering and metadata growth independently.
Compare Windows output with Linux output. Windows has no native guest baseline in this project.

## Decision

Report correctness, containment and cost separately. Explain regressions on each platform before recommending a default.
Keep guest extraction when evidence is incomplete or the builder fails a required check.
This prototype does not change the default importer, publish a package or add an installed executable.

## Observed results

See [verification](verification.md) for native tests, guest boots, and the exact-capacity comparison.
