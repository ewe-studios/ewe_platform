---
id: task-01
status: in-progress
depends-on: []
blocks: ["#1828"]
checks: [download, update, install, doctor, boot, repair, isolation, windows-capabilities]
---

# Install libkrun in the private sandbox directory

## Outcome

The owner requires exactly two executable types across all platforms.
The release build links Firecracker and libkrun into the host operator on supported targets.
The operator starts another instance of itself when a driver needs a separate process.
The guest executable contains only guest functions. The installer never provisions a separate driver executable.

```mermaid
flowchart LR
    Build[Release build] --> Host[ewe_sandbox]
    Build --> Guest[ewe_sandbox_slave]
    Host -->|Private process mode| Host
    Host -->|Install verified runtime files| Infra[Private infrastructure directory]
    Host -->|Boot guest| Guest
```

The host runs the drivers and starts the slim guest executable.
It publishes prebuilt packages for each supported operating system and processor.

`ewe_sandbox install` detects the host platform and selects the required packages without a driver flag.
It checks the latest compatible stable releases and downloads missing or outdated packages.
It verifies the packages before installation. Installation never invokes a compiler, linker, or source build.
An existing verified package can satisfy the selected version. A clean install requires only the operator and access to the releases.
On each supported libkrun host, the private libkrun installation lives under `~/.config/ewe_sandbox/infra/`.
The directory contains firmware and required private libraries for that host.
The runtime is static where supported. The verified shared-library fallback includes its private dependencies.
The operator checks libkrun and starts a guest.
Open each remaining shared library by its verified absolute path.
Resolve every remaining dynamic dependency inside the private installation.
Open the private firmware before libkrun needs the bundled kernel.
The probe and guest launch use the same library paths.
Neither operation reads or sets loader search variables to locate these files.

## Task scope

This task changes dependency installation and loading for existing commands.
It preserves existing guest data, registrations, and unrelated driver settings.
The implementation checks static linking first and keeps a verified dynamic fallback.

## Dependencies

Use the existing verified release inventory for each supported operating system and processor.
Identify missing runtime assets before implementation. Record the required package changes with this task.
Host virtualization support and operating system libraries remain platform prerequisites.
This task blocks closure of [issue 1828](https://github.com/ewe-studios/ewe_platform/issues/1828).

The owner approves implementation. Link private dependencies statically where the platform supports it.
Build the operator with static libkrun on each target that passes link and boot checks.
The macOS operator still uses system frameworks.
Keep a verified shared libkrun fallback for targets that cannot link it statically.
An eligible static bundle may omit the libkrun shared library.
Mark static mode in the runtime inventory. Record the operator and firmware.
The fallback package supplies verified libkrun and all private dependencies.
Keep an explicit absolute library override for a compatible external library.

## Executable inventory

1. Use the existing internal Firecracker process pattern for libkrun diagnosis and guest startup.
2. Remove the standalone libkrun program from builds, package manifests, installation, and repair.
3. Verify the operator path during both diagnosis and boot. Check that both use the same executable file.
4. Check the guest dependency graph for host drivers. Reject any guest build that includes them.
5. Verify both host platforms again. Earlier separate runner checks cover the previous design only.

## Steps

The following paths start at `backends/foundation_sandbox/src/native/`.

1. Resolve the private directory once in `operator/package.rs`. Use the same resolver for installation, diagnosis, and launch.
2. In `install.rs`, stage the verified runtime for the detected platform. Remove the global Homebrew installation step for libkrun.
3. Check file digests, architecture, dependency paths, and platform signatures before activation.
4. In `libkrun/ffi.rs`, load the selected library by absolute path. Reject missing private dependencies with a specific error.
5. Check the prebuilt inventory for the selected platform. Keep required private shared dependencies inside the installation.
6. Resolve each dynamic dependency from its owning file. Verify the dependency chain on Linux and macOS.
7. Open private firmware before libkrun loads its bundled kernel. Keep the external library override absolute and explicit.
8. In `libkrun/driver.rs`, remove loader path injection. Give the probe and operator process the same verified paths.
9. Activate the complete installation atomically after a successful probe. Keep the previous installation usable if any step fails.
10. Reuse a valid installation. Repair missing or damaged files on the next install.
11. Update the [local sandbox guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-local-sandboxes.md) and its index with verified commands and cleanup.

## Checks

### Download and update

Start with only the operator in a clean account on each supported execution host.
Keep compilers, source trees, package archives, and cached runtime copies out of the fixture.
Run `ewe_sandbox install`. Verify the selected release, processor, downloaded files, signatures, and installed versions.
Repeat with an older installed version and a newer compatible release. Check that the installer activates the newer package.
Repeat with a newer incompatible package. Check that the installer uses the latest compatible version.
Check the child process list for any compiler or linker invocation. Fail the check if either runs.
Interrupt a download and verify that the previous runtime still boots.

### Platform checks

Use the public 0.0.9 release package and verify its published checksum before execution.
Use a disposable account on Dark Tower Linux and an Apple Silicon Mac M5.
Use the Windows Server 2022 guest harness for Windows capability checks.
Start Linux and macOS without a global libkrun installation. Use the verified Alpine guest from the local sandbox guide.
Record the actual loaded paths for the operator, firmware, and private dependencies on Linux and macOS.

| Check | Command | Expected result |
| --- | --- | --- |
| Default install | Linux and macOS: `ewe_sandbox install` | The command needs no driver flag. Record the selected platform default. Linux selects Firecracker. macOS selects libkrun. |
| Targeted install | Linux and macOS: `ewe_sandbox install --driver libkrun` twice | Both runs succeed. The second run reuses verified files under `~/.config/ewe_sandbox/infra/`. |
| Driver doctor | Linux and macOS: `ewe_sandbox doctor --driver libkrun` | Record the operator and firmware paths. In static mode, record that mode. In fallback mode, record libkrun and one dynamic dependency. Every dynamic path resolves inside `~/.config/ewe_sandbox/infra/`. |
| Boot | Linux and macOS: `ewe_sandbox run --driver libkrun --image ewe/alpine:3.22.8 -- /bin/echo ready` | The guest prints `ready` and exits. Verify the firmware path is inside the installation. A fresh process still boots after removal of the original unpacked archive. |
| Repair | Linux and macOS: remove one installed private dependency, then run `ewe_sandbox doctor --driver libkrun` and `ewe_sandbox install --driver libkrun` | Diagnosis identifies the missing file. Installation restores it. Repeat doctor and boot checks. |
| Isolation | Linux and macOS: start a fresh process with no loader variables after removing the original unpacked archive. Run doctor and boot. | All remaining shared dependencies resolve inside the installation. The operator and its child omit `LD_LIBRARY_PATH` or `DYLD_LIBRARY_PATH`. |
| Windows default install | Windows Server 2022: `agent_sandbox.exe install` from the verified 0.0.9 package | The command asks for a configured execution host. It does not install a local driver. |
| Windows default doctor | Windows Server 2022: `agent_sandbox.exe doctor` | Record the host capability report. Do not require local libkrun support on Windows. |
| Windows libkrun check | Windows Server 2022: `agent_sandbox.exe doctor --driver libkrun` and `agent_sandbox.exe install --driver libkrun` | Doctor reports that libkrun needs a Linux or macOS build. Install requests a configured execution host. Both checks leave local state unchanged. |

Interrupt an upgrade before activation. Repeat doctor and boot with the previous installation.
Check that an invalid signature or digest also preserves the working installation.

## Dark Tower shared runtime verification

On 15 December 2026, Linux AMD64 passes at master revision `ff0e58a2b`.
The first pass uses the approved topic revision `33ded755b`.
The operator uses the shared runtime loader for libkrun.

The signed loopback fixture installs a test library that needs a private sibling.
Diagnosis opens the sibling from the active private generation and reports nine virtual processors.
Remove the sibling. Diagnosis rejects the exact missing path. Offline installation restores it.

A second signed fixture installs the real 0.0.9 shared libkrun and firmware.
The tagged installer verifies the archive and its internal checksums.
The proof moves the extracted input before it runs diagnosis and guest launch.
Both commands load the same private runtime files through the operator. The guest prints `ready` and stops.
Both traces show absolute paths under the active private generation.
The commands start with no loader search variables.
The real library uses the Linux system runtimes. The signed test library verifies the private transitive dependency.

| Verified file | SHA-256 digest |
| --- | --- |
| Master operator | `00c2488bd820097d2b53b60dc6d629b82d12d90a7eef3fd35bce32378629b106` |
| 0.0.9 shared libkrun | `7eb2f00d3afd760235ab267a8ab6df13ab717f07be194d3e2cdfbb1aa3eb9275` |
| 0.0.9 firmware | `6942d3ed31c2ed75ab95158bbb289eaf0db9efd97838bb84c4c78a5d2be82b0e` |
| Master proof log | `b87434183ce0fb5801b201ac137c446e4072603c10ef359c88fbb90e9c3974c5` |
| Filtered trace from both revisions | `9db70cdc7a780567b8b1944c39386a6c799866dab0fed0d66a0368522b916e81` |

The loader, diagnostic command, boot command, and package sources match integration revision `23031952f`.
The workspace dependency graph changes on that revision. The Linux runtime result covers the exact master build.
See the [private runtime guide](../../../../backends/foundation_sandbox/docs/guides/release/how-to-install-private-libkrun.md#linux-shared-runtime-verification).

## Done when

- A fresh worker verifies Linux, macOS, and Windows checks and records package versions and results.
- A clean install downloads a compatible signed package and never invokes a compiler or linker.
- An upgrade selects the latest compatible stable package and preserves the active runtime if download or verification fails.
- Linux and macOS use private or static libraries without loader search variables.
- The Windows guide records its execution-host behavior and unsupported local libkrun capability.
- The guide includes prerequisites, commands, expected results, and cleanup for each supported host.
- The workbench progress and findings link the evidence.

## Risks and rollback

An incomplete upgrade can mix incompatible libraries. Stage and verify the entire set before switching versions.
On failure, keep the previous verified set active. Remove only the failed staging directory.
For a first installation failure, report the failing file and leave the command safe to retry.
