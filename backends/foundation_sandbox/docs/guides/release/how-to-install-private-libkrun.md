# Install private libkrun

Use this guide on a Linux or Apple Silicon macOS execution host.
The `ewe_sandbox` operator installs and checks the private libkrun runtime.
The runtime files stay under `~/.config/ewe_sandbox/infra/`.

## Prerequisites

- Use the signed `ewe_sandbox` package for your host.
- Use a preview package that includes the private runtime installer.
- The public version 0.0.9 package is a baseline. It does not include this installer.
- Allow access to the signed release service for a clean install.
- On Linux, allow the current user to read and write `/dev/kvm`.
- On Apple Silicon macOS, use the signed operator with its virtualization entitlement.
- Keep the verified runtime package when you need offline repair.

## Install and check the runtime

Run these commands on the Linux or Apple Silicon execution host.

```sh
ewe_sandbox install
ewe_sandbox doctor --driver libkrun
```

Install selects the configured host defaults. Linux also prepares Firecracker.
The operator verifies the runtime before it activates the private files.
The doctor report shows the operator and firmware paths.
Static mode reports that libkrun is linked into the operator.
Shared mode reports libkrun and its private dependencies under the infrastructure directory.
Neither mode uses `LD_LIBRARY_PATH` or `DYLD_LIBRARY_PATH`.

Run a guest on the same execution host.

```sh
ewe_sandbox run --driver libkrun --image ewe/alpine:3.22.8 -- /bin/echo ready
```

The guest prints `ready` and exits.
The command stops the guest after the command completes.

## Repair a missing private file

Run these commands on the same execution host.

```sh
ewe_sandbox doctor --driver libkrun
ewe_sandbox install --driver libkrun
ewe_sandbox doctor --driver libkrun
```

The first doctor report names the missing private file.
Install restores the verified runtime and keeps the previous runtime active until checks pass.
When the release service is offline, install uses the verified repair copy.
The final doctor report shows the restored runtime paths.

## Clean a disposable account

Run cleanup on the disposable execution host after all guests have stopped.

```sh
rm -rf "$HOME/.config/ewe_sandbox/infra"
```

This removes the private runtime files for that account.

## Verification

The [signed runtime fixture](../../../tests/install/private_runtime_download.py) checks install, reuse, upgrade, rollback, repair, and guest boot.
It also checks signed shared dependencies and rejects a missing dependency.
The test starts a loopback release service and uses a temporary signing key.
Use the commands above for a normal installation.

The [local sandbox guide](../local/how-to-run-local-sandboxes.md#libkrun-on-linux-and-apple-silicon-macos) lists the guest and kernel requirements.

### Linux shared runtime verification

On 15 December 2026, Dark Tower Linux AMD64 passes diagnosis and guest launch in shared mode.
Use a preview operator with the verified shared fallback. A static package covers a separate path.
Both commands load libkrun and firmware from the active infrastructure directory.
The guest prints `ready` after the original extracted package moves out of the input directory.

A signed loopback fixture checks a shared library that needs a private sibling.
Diagnosis names the missing sibling. Offline repair restores it.
See the [Task 01 verification record](../../../../../.workbenches/sandbox-agent-closure/tasks/01-private-libkrun/task.md#dark-tower-shared-runtime-verification) for revisions and checksums.
