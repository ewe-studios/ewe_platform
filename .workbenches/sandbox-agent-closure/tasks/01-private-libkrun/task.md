---
id: task-01
status: in-progress
depends-on: []
blocks: ["#1828"]
checks: [install, doctor, boot, repair, isolation, windows-capabilities]
---

# Install libkrun in the private sandbox directory

## Outcome

`ewe_sandbox install` prepares the host's default tools without a driver flag.
On each supported libkrun host, the private libkrun installation lives under `~/.config/ewe_sandbox/infra/`.
The directory contains the runner, firmware, and the selected libkrun runtime for that host.
The runtime is static where supported. The verified shared-library fallback includes its private dependencies.
The runner is the program that checks libkrun and starts a guest.
Link each library statically when the supported platform allows it.
Open each remaining shared library by its verified absolute path.
Resolve every remaining dynamic dependency inside the private installation.
Open the private firmware before libkrun needs the bundled kernel.
The probe and runner use the same library paths.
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
Build the runner with static libkrun on each target that passes link and boot checks.
The macOS runner still uses system frameworks.
Keep a verified shared libkrun fallback for targets that cannot link it statically.
An eligible static bundle may omit the libkrun shared library.
Mark static mode in the runtime inventory. Always record the runner and firmware.
The fallback package supplies verified libkrun and all private dependencies.
Keep an explicit absolute library override for a compatible external library.

## Steps

The following paths start at `backends/foundation_sandbox/src/native/`.

1. Resolve the private directory once in `operator/package.rs`. Use the same resolver for installation, diagnosis, and launch.
2. In `install.rs`, stage the verified runtime for the detected platform. Remove the global Homebrew installation step for libkrun.
3. Check file digests, architecture, dependency paths, and platform signatures before activation.
4. In `libkrun/ffi.rs`, load the selected library by absolute path. Reject missing private dependencies with a specific error.
5. Link each supported dependency statically by default. Keep every remaining shared dependency inside the private installation.
6. Resolve each dynamic dependency from its owning file. Verify the dependency chain on Linux and macOS.
7. Open private firmware before libkrun loads its bundled kernel. Keep the external library override absolute and explicit.
8. In `libkrun/driver.rs`, remove loader path injection. Give the probe and guest runner the same verified paths.
9. Activate the complete installation atomically after a successful probe. Keep the previous installation usable if any step fails.
10. Reuse a valid installation. Repair missing or damaged files on the next install.
11. Update the [local sandbox guide](../../../../backends/foundation_sandbox/docs/guides/how-to-run-local-sandboxes.md) and its index with verified commands and cleanup.

## Checks

Use the public 0.0.9 release package and verify its published checksum before execution.
Use a disposable account on Dark Tower Linux and an Apple Silicon Mac M5.
Use the Windows Server 2022 guest harness for Windows capability checks.
Start Linux and macOS without a global libkrun installation. Use the verified Alpine guest from the local sandbox guide.
Record the actual loaded paths for the runner, firmware, and private dependencies on Linux and macOS.

| Check | Command | Expected result |
| --- | --- | --- |
| Default install | Linux and macOS: `ewe_sandbox install` | The command needs no driver flag. Record the selected platform default. Linux selects Firecracker. macOS selects libkrun. |
| Targeted install | Linux and macOS: `ewe_sandbox install --driver libkrun` twice | Both runs succeed. The second run reuses verified files under `~/.config/ewe_sandbox/infra/`. |
| Driver doctor | Linux and macOS: `ewe_sandbox doctor --driver libkrun` | Record the runner and firmware paths. In static mode, record that mode. In fallback mode, record libkrun and one dynamic dependency. Every dynamic path resolves inside `~/.config/ewe_sandbox/infra/`. |
| Boot | Linux and macOS: `ewe_sandbox run --driver libkrun --image ewe/alpine:3.22.8 -- /bin/echo ready` | The guest prints `ready` and exits. Verify the firmware path is inside the installation. A fresh process still boots after removal of the original unpacked archive. |
| Repair | Linux and macOS: remove one installed private dependency, then run `ewe_sandbox doctor --driver libkrun` and `ewe_sandbox install --driver libkrun` | Diagnosis identifies the missing file. Installation restores it. Repeat doctor and boot checks. |
| Isolation | Linux and macOS: start a fresh process with no loader variables after removing the original unpacked archive. Run doctor and boot. | All remaining shared dependencies resolve inside the installation. Neither the runner nor its child sets `LD_LIBRARY_PATH` or `DYLD_LIBRARY_PATH`. |
| Windows default install | Windows Server 2022: `agent_sandbox.exe install` from the verified 0.0.9 package | The command asks for a configured execution host. It does not install a local driver. |
| Windows default doctor | Windows Server 2022: `agent_sandbox.exe doctor` | Record the host capability report. Do not require local libkrun support on Windows. |
| Windows libkrun check | Windows Server 2022: `agent_sandbox.exe doctor --driver libkrun` and `agent_sandbox.exe install --driver libkrun` | Doctor reports that libkrun needs a Linux or macOS build. Install requests a configured execution host. Both checks leave local state unchanged. |

Interrupt an upgrade before activation. Repeat doctor and boot with the previous installation.
Check that an invalid signature or digest also preserves the working installation.

## Done when

- A fresh worker verifies Linux, macOS, and Windows checks and records package versions and results.
- Linux and macOS use private or static libraries without loader search variables.
- The Windows guide records its execution-host behavior and unsupported local libkrun capability.
- The guide includes prerequisites, commands, expected results, and cleanup for each supported host.
- The workbench progress and findings link the evidence.

## Risks and rollback

An incomplete upgrade can mix incompatible libraries. Stage and verify the entire set before switching versions.
On failure, keep the previous verified set active. Remove only the failed staging directory.
For a first installation failure, report the failing file and leave the command safe to retry.
