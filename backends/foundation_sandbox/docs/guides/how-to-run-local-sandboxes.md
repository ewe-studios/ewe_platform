# How to run local sandboxes

Use a supported installed command. The public v0.0.8 command is `agent_sandbox`.
These commands run on the execution host.

## Check virtualization drivers

Use the preview operator on the execution host.

```sh
ewe_sandbox doctor --driver=firecracker
ewe_sandbox doctor --driver=libkrun
ewe_sandbox doctor --driver=all
```

Each command prints one report for each selected driver. A driver reports
`ok` or `not usable`, followed by the individual checks. The `all` selector
reports both drivers. The command returns status 1 if none of its selected
drivers are usable. The checks require no sandbox cleanup.

The libkrun host checks share a 30-second startup deadline.
Set a longer deadline for a slow executable volume.

```sh
EWE_SANDBOX_LIBKRUN_PROBE_TIMEOUT_SECONDS=60 ewe_sandbox doctor --driver=libkrun
```

A timed-out library check reports block-device support as unknown.
A completed probe can report if the library lacks block-device support.

## Docker on Linux

Start Docker Engine and use an account that can reach it.

```sh
agent_sandbox run --driver docker --image alpine:3.22 -- /bin/echo hello
```

The guest prints `hello`. The one-shot command stops the container on exit.

## Firecracker on AMD64 Linux

Use a host with Kernel-based Virtual Machine (KVM) and tunnel device access.
Use a preview operator that includes the Firecracker doctor command.

```sh
ewe_sandbox doctor --driver=firecracker
ewe_sandbox run --driver firecracker -- /bin/echo 'Hello from a Firecracker guest.'
```

The driver reports `firecracker: ok`. The guest prints the exact line and stops.

## libkrun on Linux and Apple Silicon macOS

On the execution host, use a verified operator package that includes the private libkrun runner.
Use a preview with the private runtime installer. Linux requires read and write access to `/dev/kvm`.
Apple Silicon macOS requires the signed package and hardware virtualization support.

```sh
ewe_sandbox install
ewe_sandbox doctor --driver libkrun
ewe_sandbox run --driver libkrun --image ewe/alpine:3.22.8 -- /bin/echo ready
```

The installer reports that it verified the private libkrun runtime.
On Linux, plain install also prepares Firecracker.
The diagnosis reports a runner under `~/.config/ewe_sandbox/infra/`.
The guest prints `ready` and stops when the command ends.

If diagnosis reports a missing or damaged runtime file, run `ewe_sandbox install --driver libkrun` and repeat diagnosis.
The installer keeps a verified repair copy and activates a complete replacement after it checks the staged runner.
Existing sandbox data and named host settings stay in their existing locations.
The one-shot guest stops itself. To remove the infrastructure from a disposable account, first stop all its libkrun guests.
Remove only that account's `infra` directory.

Dark Tower Linux passed these steps with a preview operator and the verified v0.0.9 runtime.
Both runner processes had an empty environment. The kernel trace showed that firmware loaded from the private directory.
The same guest booted after moving the extracted package and after repairing a missing firmware file.
A second run used the statically linked libkrun runner. The private package needed only the runner and its firmware.
Plain install reused the verified runtime. After the package moved, repair restored the missing firmware and the guest booted.

The [packaged runtime check](../../tests/install/private_runtime.rs) repeats install, diagnosis, boot, and repair in a disposable home.
For a root directory or a custom kernel, see [Run guests with a selected kernel](how-to-run-guests-with-a-selected-kernel.md).

## Named host processes on Linux

Use a preview operator with the host driver. Start the foreground control plane in a Linux terminal.

```sh
ewe_sandbox serve
```

In another terminal under the same account:

```sh
ewe_sandbox create --driver host --name local-builder
ewe_sandbox exec --name local-builder -- /bin/hostname
ewe_sandbox stop --name local-builder --require-clean
```

The command prints the Linux machine name. The host driver runs with the service account's permissions.
The final command stops the owned process. Press Ctrl-C in the control-plane terminal.

See the [local acceptance record](README.md#local-operations) for verified release and preview paths.

## Find the local control plane

Start the local management listener with `ewe_sandbox serve`. Use another terminal for client commands.
Unix hosts use a socket. Windows operators with named pipe support use a private pipe for the current account.

```bash
ewe_sandbox hosts
ewe_sandbox list
```

The `local` row shows the endpoint that replied to the authenticated probe.
Saved remote hosts also appear. A failed probe appears as `registered (ping failed)`.
Use `hosts --probe-timeout-seconds 10` to change the total probe time.

Add an encrypted loopback listener while keeping the private Unix socket.

```bash
ewe_sandbox serve --address 127.0.0.1 --port 7072
```

In another terminal, run both commands from the same account.

```bash
ewe_sandbox list
ewe_sandbox list --local-transport https
```

The first command uses the private socket. The second uses the managed client certificate.
Both commands show the same guests. The server publishes their management endpoints in `.server.json`.
The discovery record contains no secret values. The client also reads the previous `.server` format.
An invalid record or failed identity check stops the command.

`--listen tcp:127.0.0.1:7072` also adds a network listener and keeps the private socket.
Use `--socket PATH` on Unix to change the socket. Use `--no-socket` for network-only service on either platform.
On Windows the pipe name comes from the current account and the configuration directory.
With an explicit certificate and bearer token, register that endpoint with `hosts add https` first.
A network-only bare List uses one authorized profile with the same endpoint and identity.
Use `--host NAME` or `--connect ADDRESS` to select a different control plane.

A second control plane needs a different configuration directory and socket.
An occupied local endpoint stops startup. Use a different configuration directory for a second private listener.
On Windows, `ewe_sandbox list` selects the private pipe. Use `--local-transport https` to select an authorized network entry.

The [separate-process fixture](../../tests/cli/entry.rs) checks both local discovery transports and orderly removal.

The default configuration directory is `$HOME/config/ewe_sandbox`.
Set `EWE_SANDBOX_CONFIG_DIR` in both processes to use another directory.
The same directory holds `ssl/default` and `logs/server.log`.

## Diagnose a failed create

On a Linux control plane with Docker enabled, request a missing release image from a separate terminal.
Then read the private file under the configuration directory.

```bash
ewe_sandbox create --name log-proof --driver docker --image ewe/alpine:0.0.0
tail -n 40 "${EWE_SANDBOX_CONFIG_DIR:-$HOME/config/ewe_sandbox}/logs/server.log"
```

The control plane appends to this file in foreground and background operation.
The file records startup and failure stages. It excludes credentials and guest output.

The control plane and slave default to DEBUG. To enable more detail for the control plane,
start it with `ewe_sandbox serve --log-level trace`.
To enable more detail for slaves that it starts, use `ewe_sandbox serve --slave-log-level trace`.
For a standalone slave, add `--log-level trace` to the `ewe_sandbox slave` command.
