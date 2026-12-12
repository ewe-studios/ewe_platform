# Install a versioned Linux operator package

The owner approved this migration after the two clean Debian 13 runs in the progress record.
The package brings a static operator, a private libkrun runner, and the runner's verified firmware.
The standalone slave is a separate lightweight artifact under the same release tag.

## Package and host contract

| Component | Source and verification |
|---|---|
| Linux operator | Locked linked Firecracker product for AMD64 and Arm64, with the full operator command set |
| Firecracker jailer | Verify the upstream 1.18.0 release digest and the architecture-specific executable digest |
| Private libkrun runner | Build for the GNU C library on Debian 13. Resolve its libraries in the installed version directory |
| libkrun | Build 1.19.4 at revision `728df8125077d0db44265f6e997c72b81b65c015` with block and network support |
| libkrun firmware | Verify Debian firmware 5.5.0 using the signed Debian sid index for each architecture |
| Standalone slave | Verify the Linux architecture, static linkage, and lean feature graph before embedding and packaging |

The operating system supplies the GNU C library 2.41 and its loader and compiler runtime.
The release check verifies the dependencies and does not require a globally installed libkrun library.
The macOS archive uses the same versioned layout with its platform files. Windows keeps its client archive.

## Installation and update

1. Select the asset for the expected tag and architecture.
2. Verify the signed release manifest, then the archive digest before extraction.
3. Check the exact regular files and directory names. Refuse links and unexpected entries.
4. Verify every installed file against the manifest before publication.
5. Stage files on the same filesystem as the version directory.
6. Publish that directory, then replace the command link atomically.
7. Use the running executable location to find its private runner and libraries.
8. Retain earlier installed versions for processes that still use their paths.

An ordinary user install keeps the local command available for client and approved direct operation.
Privileged jailed startup requires a protected installation.
It verifies administrator ownership and safe directory and file modes before trusting package files.
A failed download, unpack, or verification preserves the prior installation.
The linked launch protocol keeps the upstream jailer and the same running operator identity.

## Acceptance

Run the downloader against unpublished release fixtures before publication.
Verify fresh installation, upgrade, a corrupt download, and an unsafe protected package.
Run default jailed Firecracker and normal libkrun from the same installed operator.
Run a real Sandboxfile ADD step, then execute the resulting program.
Verify both Linux architectures on clean Debian 13 hosts.
Run the existing platform package matrix and verify the separate slave assets.
Publish one tag only after the exact candidate passes and the release coordinator confirms it.

## Private libkrun linkage

The private runner links a static libkrun archive on Linux and macOS.
The Linux operator still uses its static Firecracker build.
The macOS runner links the system Hypervisor framework.
The archive and runner disable link-time optimization (LTO).
This prevents both inputs from defining the same Rust runtime symbols.

The pinned libkrun source opens the firmware by its shared library name at run time.
The upstream firmware build supplies a shared library with this name.
A static libkrun archive keeps this firmware lookup.
Static firmware would require a change to the upstream loader and firmware build.
The release keeps the verified firmware shared and opens it by absolute path before use.
The macOS firmware install name matches the name that libkrun opens.
The package includes both firmware license files.
[libkrun loader](https://github.com/libkrun/libkrun/blob/v1.19.8/src/libkrun/src/lib.rs) · [Firmware build](https://github.com/libkrun/libkrunfw/blob/v5.6.4/Makefile)

The macOS release builder verifies the pinned Zig archive before it runs the compiler.
Zig compiles the Linux Arm64 initialization program into the static libkrun archive.
The release includes neither Zig nor its cache.
The build also verifies the firmware bottle digest before it changes the install name.
It signs the resulting firmware file and checks its system library dependencies.
The verified Arm64 Sequoia firmware reports macOS 15.0 as its minimum system.
