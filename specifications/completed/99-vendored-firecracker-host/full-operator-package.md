# Install the versioned sandbox operator

The release has two executable types. The host command is `ewe_sandbox`.
The Linux guest command is `ewe_sandbox_slave`.
The host starts another instance of itself when a driver needs a separate process.

## Package and host contract

| Component | Source and verification |
|---|---|
| Linux operator | Build the locked Firecracker product for AMD64 and Arm64. Link Firecracker and libkrun into `bin/ewe_sandbox`. |
| macOS operator | Build `bin/ewe_sandbox` for Apple Silicon. Link libkrun and the system Hypervisor framework. |
| Windows operator | Build `bin/ewe_sandbox.exe` as a client for a separate execution host. |
| Firecracker jailer | Verify the upstream 1.18.0 release digest and the architecture-specific executable digest. |
| Linux libkrun | Build 1.19.4 at revision `728df8125077d0db44265f6e997c72b81b65c015` with block and network support. |
| macOS libkrun | Build 1.19.8 at revision `c4d283c233bc0ae1993c289ec2a1b4da2242f1f8` with block and network support. |
| Guest | Verify the processor, static linkage, and dependency graph before embedding and packaging `ewe_sandbox_slave`. |

Linux and macOS packages include an inventory at `lib/ewe-sandbox/runtime.toml`.
It specifies static linkage and firmware application binary interface (ABI) version 5.
The Secure Hash Algorithm 256 (SHA-256) inventory covers all package files except the inventory itself.
The Linux archive includes Debian firmware 5.5.0. The macOS archive includes firmware 5.6.4 and both firmware license files.
The package does not depend on a system libkrun installation.

## Installation and update

1. Select the asset for the expected tag and processor.
2. Verify the signed release manifest and archive digest before extraction.
3. Check the regular files and directories against the package inventory.
4. Verify each installed file before activation.
5. Activate the operator and its verified private runtime files.
6. Retain earlier versions for processes that still use their files.

The user runs `ewe_sandbox install` to verify and activate supported dependencies.
The private runtime data lives under `~/.config/ewe_sandbox/infra/`.
The operator uses its existing executable path to diagnose and run libkrun.
The private runtime directory contains firmware and any required shared dependencies.
It does not contain a copy of the operator.

Privileged Firecracker startup requires a protected installation.
It verifies administrator ownership and safe directory and file modes before it trusts package files.
A failed download or verification preserves the prior installation.

## Acceptance

Run the [Apple Silicon installation check](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#apple-silicon-execution-host).
Verify fresh installation, upgrade, a corrupt download, and an unsafe protected package.
Run default jailed Firecracker and native libkrun through the same installed Linux operator.
Run a Sandboxfile `ADD` step, then execute the resulting program.
Verify both Linux processors with the static operator and guest.
Verify the platform package matrix and separate guest assets before publication.

## Static libkrun and shared firmware

The operator links a static libkrun archive on Linux and macOS.
Disable link-time optimization (LTO) for libkrun and the operator.
This prevents both inputs from defining the same Rust runtime symbols.

The pinned libkrun source opens the firmware by its shared library name.
It resolves the kernel entry point from the opened library.
A static object with the same entry point cannot satisfy that lookup.
The upstream firmware build supplies a shared library. Static firmware needs a change to that build and the libkrun loader.
The operator opens the verified firmware by absolute path before it starts libkrun.
The macOS firmware install name matches the name that libkrun opens.
[libkrun loader](https://github.com/libkrun/libkrun/blob/v1.19.8/src/libkrun/src/lib.rs) · [Firmware build](https://github.com/libkrun/libkrunfw/blob/v5.6.4/Makefile)

A fully static musl process on Dark Tower returns `Dynamic loading not supported` when it opens the pinned firmware.
The Firecracker jail starts the same operator after it changes the root directory.
The Linux operator links the GNU C library statically to start in that root.
Static GNU C library code can open the Linux firmware because the firmware has no shared library dependencies.
The package check rejects a dynamic interpreter or a required shared library in either file.
The guest remains a static musl program.

The macOS builder verifies the pinned Zig archive before it runs the compiler.
Zig compiles the Linux Arm64 initialization program into the static libkrun archive.
The release excludes Zig and its cache.
The builder also verifies the firmware bottle digest before it changes the install name.
It signs the resulting firmware and checks its system dependencies.
The pinned Arm64 firmware requires macOS 15.0 or later.
