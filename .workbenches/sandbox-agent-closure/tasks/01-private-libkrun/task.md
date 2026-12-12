---
id: task-01
status: pending
depends-on: []
blocks: ["#1828"]
checks: [install, probe, boot, repair, isolation]
---

# Install libkrun in the private sandbox directory

## Outcome

`ewe_sandbox install --driver libkrun` prepares libkrun under `~/.config/ewe_sandbox/infra/` on each supported libkrun host.
The directory contains the runner, libkrun, firmware, and all required private runtime libraries for that host.
The runner is the program that checks libkrun and starts a guest.
Both operations open the same installed library by absolute path.
Each private dependency resolves inside the same installation, including dependencies of other libraries.
Neither operation reads or sets `LD_LIBRARY_PATH`, `DYLD_LIBRARY_PATH`, or other loader search variables to locate these files.

## Task scope

This task changes dependency installation and loading for existing commands.
It preserves existing guest data, registrations, and unrelated driver settings.
The static linking investigation runs independently.

## Dependencies

Use the existing verified release inventory for each supported operating system and processor.
Identify missing runtime assets before implementation. Record the required package changes with this task.
Host virtualization support and operating system libraries remain platform prerequisites.
This task blocks closure of [issue 1828](https://github.com/ewe-studios/ewe_platform/issues/1828).

## Steps

The following paths start at `backends/foundation_sandbox/src/native/`.

1. Resolve the private directory once in `operator/package.rs`. Use the same resolver for installation, diagnosis, and launch.
2. In `install.rs`, stage the verified runtime for the detected platform. Remove the global Homebrew installation step for libkrun.
3. Check file digests, architecture, dependency paths, and platform signatures before activation.
4. In `libkrun/ffi.rs`, load the selected library by absolute path. Reject missing private dependencies with a specific error.
5. Package dependent libraries with paths relative to their owning files. Verify each dependency chain on Linux and macOS.
6. In `libkrun/driver.rs`, remove loader path injection. Give the probe and guest runner the same verified paths.
7. Activate the complete installation atomically after a successful probe. Keep the previous installation usable if any step fails.
8. Reuse a valid installation. Repair missing or damaged files on the next install.
9. Update the [local sandbox guide](../../../../backends/foundation_sandbox/docs/guides/how-to-run-local-sandboxes.md) and its index with the verified commands and cleanup.

## Checks

Use a disposable account on Dark Tower Linux and Apple Silicon macOS with a matching staged operator.
Start without a global libkrun installation. Use the verified Alpine guest from the local sandbox guide.
Record the actual loaded paths for the runner and private dependencies on each host.

| Check | Command | Expected result |
| --- | --- | --- |
| install | `ewe_sandbox install --driver libkrun` twice | Both runs succeed. The second run reuses the verified files under `~/.config/ewe_sandbox/infra/`. |
| probe | `ewe_sandbox doctor --driver libkrun` | Record the absolute paths for libkrun and a private sibling dependency. Both paths resolve under `~/.config/ewe_sandbox/infra/`. |
| boot | `ewe_sandbox run --driver libkrun --image ewe/alpine:3.22.8 -- /bin/echo ready` | The guest prints `ready` and exits. The runner uses the same files as the probe. Verify the separately loaded firmware library path is inside `~/.config/ewe_sandbox/infra/`. |
| repair | Remove one private dependency in the disposable account. Run `ewe_sandbox doctor --driver libkrun`, then `ewe_sandbox install --driver libkrun`. | Diagnosis identifies the missing file. Installation restores it. Repeat the probe and boot checks. |
| isolation | Repeat the probe and boot with conflicting loader variables and a decoy library outside the installation. | Both commands use the private files. Child process environments contain no loader overrides. |

Interrupt an upgrade before activation. Repeat the probe and boot with the previous installation.
Check that an invalid signature or digest also preserves the working installation.

## Done when

- A fresh worker verifies all checks on both hosts and records the package versions and results.
- The guide includes prerequisites, commands, expected results, and cleanup for both platforms.
- The workbench progress and findings link the evidence.

## Risks and rollback

An incomplete upgrade can mix incompatible libraries. Stage and verify the entire set before switching versions.
On failure, keep the previous verified set active. Remove only the failed staging directory.
For a first installation failure, report the failing file and leave the command safe to retry.
