# Prepare a guest disk without starting a guest

## Terms

A layer contains file changes. An overlay combines a read-only base with later changes.
The fourth extended filesystem (ext4) stores the final Linux file tree in a disk image.
A guest runs inside a virtual machine. The host runs the builder.

## North star

`foundation_diskimage` turns ordered layers into one verified Linux root filesystem.
A caller can build it without elevated privileges, a host mount or a running guest.

## Context

The builder must preserve Linux file names and ownership even when the host uses different filesystem rules.
The input may contain hostile paths. The host must never treat archive entries as host destinations.

## Outcome

The [crate story](stories/01-build-image/STORY.md) covers composition, safe output, memory limits, real boots and comparison with guest extraction.
The execution driver supplies the kernel and guest runtime separately. Commands such as Sandboxfile `RUN` still need an isolated guest.

```mermaid
flowchart LR
  A[Layer streams] --> B[Validate names and limits]
  B --> C[Rust overlay]
  C --> D[Private ext4 image]
  D --> E{Verification passes}
  E -->|Yes| F[Publish guest disk]
  E -->|No| G[Discard private output]
```

The builder publishes the disk only after verification.
