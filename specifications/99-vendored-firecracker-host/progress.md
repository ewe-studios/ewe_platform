# Specification 99 progress

## 2026-12-07

Status is under review. Issue 1598 schedules the work for later.
The draft records the current runtime and API pin mismatch.
It now requires one stable release commit for the installer runtime, vendored source, and driver API.
The draft requires joint upgrades, regeneration, and continuous integration (CI) rejection of drift.
[Current pin mismatch](https://github.com/ewe-studios/ewe_platform/issues/1602)
The existing installer and Firecracker demo remain the available delivery paths.
The owner must review the open decisions before implementation starts.
[Scheduled issue](https://github.com/ewe-studios/ewe_platform/issues/1598)

## 2026-12-10

The owner approves implementation.
The integration branch records the upstream submodule at `90f750c9a2cf77a1857f70b997de928da6e315e3`.
This commit identifies the source import.
The worker checks stable release `v1.18.0` before updating the shared revision.
The linked host still needs build and guest tests on Linux AMD64 and Arm64.

### Shared stable revision

The installer, source submodule and generated interface select Firecracker 1.18.0.
The stable tag resolves to `eaf83bb718a559d324613d566eaf776b31a62340`.
The earlier source import stays in Git history.
The tag, source interface and published release digests agree.
The linked host acceptance remains in progress.

The exact follow-up build checks the stand-alone Firecracker and operator profiles.
The 30 Firecracker driver tests pass on Dark Tower.
The interface conversion produces 48 schemas and 27 paths and matches the tracked file.

### Linked runtime

The Linux product builds one executable in a separate Cargo workspace.
The private monitor and network helper run as processes of `ewe_sandbox`.
The embedded guest uses only `cli,slave`. It has no Firecracker dependency.
The build task verifies the upstream lockfile, interface and syscall policy files.
It applies three ordered patches before Cargo resolves the product lockfile.

Dark Tower runs the AMD64 hardware virtualization check.
The stable official monitor and linked monitor pass the same two-guest lifecycle.
Each Python service returns its own guest identifier on a separate published port.
The second service stays available after the first clean stop.
Both monitor processes, published ports and run directories close after stop.
The disk keeps its original digest.
The kernel reports seccomp mode 2 and one active filter on every monitor thread.

The linked staged operator installs and checks Firecracker without downloading an external monitor.
The named kernel reports Linux 6.1.155.
The private role fails when the process starts without its inherited channel.
The linked build has no shared Firecracker library.

The Apple M5 starts a separate Arm64 Linux test host.
Linux 6.12.121 reports Kernel-based Virtual Machine (KVM) application programming interface version 12.
The test creates and closes an empty KVM virtual machine.
Tower cross-builds the Arm64 GNU operator with Rust 1.98.0 and the Debian GNU linker.
The linker preserves the Cortex-A53 mitigation.
The exact executable SHA-256 is `179956219eb534b863108ef2b9cb0649da018bbc5b98535720c8c6c2947e21a3`.
The M5 Linux host runs both guests. Each service returns its own identifier.
Both monitor processes use the expected production filter.
The second service remains available after the first clean stop.
Both ports and processes close. The Python image digest remains unchanged.

Public releases continue to use the existing package.
A manual sandbox-only workflow can build the staged linked package.
The production review must select an upstream jailer or equivalent process constraints.
[Linked monitor shutdown defect](https://github.com/ewe-studios/ewe_platform/issues/1791)

### AMD64 package measurements

The comparison uses Rust 1.98.0 and the full GNU operator features.
Both host builds use release optimization, abort on panic, and remove debug symbols.
Transfer sizes use `gzip -n` for each file.

| File | Bytes | Compressed bytes |
| --- | ---: | ---: |
| External-monitor operator | 53,437,792 | 18,303,522 |
| Official Firecracker 1.18.0 executable | 3,921,872 | 1,580,645 |
| Linked operator | 60,154,960 | 20,632,905 |
| Embedded guest | 4,229,896 | 1,769,308 |
| Existing separate guest | 5,118,408 | 2,119,950 |
| Python guest image | 134,217,728 | 17,630,688 |

The sparse Python guest image uses 54,480,896 bytes on disk.
Both monitor routes use the same unchanged image.
The linked host adds 748,738 compressed bytes and removes the separate monitor download.
Publication of a distinct guest stays a separate decision.

A private host test without `/dev/kvm` fails before the monitor starts.
A malformed kernel fails after monitor startup and leaves no transient run directory.
A broken-pipe signal leaves the guest running. A hangup ends the monitor and helper.
A controller killed during a live guest also ends its monitor and helper.
