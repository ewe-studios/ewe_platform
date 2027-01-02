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

In Rust, `ContainerHandle::exec` reports the process identifier from the Docker Engine when it is available.
The [Docker simulation](../../../tests/docker/sim.rs) verifies the identifier and output on Apple Silicon.

### Read a Docker container's current state

Use a preview Rust build with the Docker feature enabled. Run this code on the host that manages the sandbox.
Use the handle returned when you start or attach to the Docker sandbox.

```rust
if let Some(container) = sandbox.container() {
    let snapshot = container.info();
    let current = container.inspect().await?;
    assert_eq!(snapshot.created_unix_ms, current.created_unix_ms);
}
```

`info()` reads the saved information without a Docker request. The time is in milliseconds since the Unix epoch.
`inspect()` asks Docker Engine for the current state. It returns the engine error if the request fails.
Stop the sandbox with its existing handle when your work ends.
The [Docker acceptance test](../../../tests/docker/e2e.rs) checks both reads and the error after removal.
The [Docker simulation](../../../tests/docker/sim.rs) checks stopped and paused states.

## Firecracker on AMD64 Linux

Use a host with Kernel-based Virtual Machine (KVM) and tunnel device access.
Use a preview operator that includes the Firecracker doctor command.

```sh
ewe_sandbox doctor --driver=firecracker
ewe_sandbox run --driver firecracker -- /bin/echo 'Hello from a Firecracker guest.'
```

The driver reports `firecracker: ok`. The guest prints the exact line and stops.
The guest reports an invalid listen address on its serial console and powers off.
The [bad-listener startup test](../../../tests/firecracker/e2e.rs#L511) verifies the diagnostic on Linux.

## libkrun on Linux and Apple Silicon macOS

On the execution host, start with the verified `ewe_sandbox` operator and access to signed releases.
Use a preview with the private firmware installer. Linux needs read and write access to `/dev/kvm`.
Apple Silicon macOS needs the signed operator and hardware virtualization support.

```sh
ewe_sandbox install
ewe_sandbox doctor --driver libkrun
ewe_sandbox run --driver libkrun --image ewe/alpine:3.22.8 -- /bin/echo ready
```

Install selects the latest compatible signed operator archive for the host.
It verifies the archive and installs its firmware and any required libraries under `~/.config/ewe_sandbox/infra/`.
On Linux, plain install also prepares Firecracker.
Diagnosis shows the current operator as the executable. It reports static libkrun when the operator includes it.
The guest prints `ready` and stops when the command ends.

If diagnosis reports a missing private file, run `ewe_sandbox install --driver libkrun` and repeat diagnosis.
Install uses the verified repair copy when the release endpoint is unavailable.
It also uses the verified guest catalog and archives from the previous installation.
It checks the staged runtime before it activates the replacement.
To remove the infrastructure from a disposable account, first stop all its libkrun guests.
Remove only that account's `infra` directory.

The [signed download check](../../../tests/install/private_runtime_download.py) starts with only the operator in a disposable home.
It serves prebuilt runtime data from a signed loopback fixture and checks compatibility, reuse, rollback, repair, and boot.
On Apple Silicon, firmware repair and guest boot passed while both release services refused requests.
Follow [Install private libkrun](../release/how-to-install-private-libkrun.md) for prerequisites, commands, expected results, and cleanup.
The [local package check](../../../tests/install/private_runtime.rs) verifies an existing package and repairs its runtime after relocation.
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

See the [local acceptance record](../README.md#local-operations) for verified release and preview paths.

## Set a command deadline from Rust

Use a running Linux guest and a preview build with guest deadline support.
On the execution host, set the `timeout` field before you pass a `Command` to the sandbox.

```rust
let mut command = Command::new(["/bin/sleep", "3"]);
command.timeout = Some(std::time::Duration::from_millis(100));
let execution = sandbox.exec(command).await?;
let result = execution.wait().await;
```

An overdue command returns `SandboxError::ExecTimeout`. The guest stops and reaps it.
Stop the sandbox when no other command needs it.
The [Linux Arm64 check](../../../tests/slave/exec.rs) verifies expiry with the response stream open.

## Cancel one command in a managed sandbox

Use a preview operator and a Linux sandbox that runs the guest executor.
On the execution host, start two commands on the same managed sandbox.

```rust
let selected = sandbox.exec(Command::new(["/bin/sleep", "60"])).await?;
let independent = sandbox.exec(Command::new(["/bin/echo", "still running"])).await?;
selected.signal(libc::SIGKILL).await?;
let status = selected.wait().await?;
let other_status = independent.wait().await?;
```

The selected command exits on signal 9. The independent command exits with code 0.
The sandbox stays ready. Stop it with the normal sandbox stop command when you finish.
Docker Engine execution through a raw container handle reports unsupported for per-command signaling.

An authenticated sandbox client can set `background` on its scoped `Exec` request.
A background invocation continues when its response stream disconnects.
Use the same sandbox and execution identifier in `ExecSignal` to cancel it.
The guest retains recent terminal results within its session limit.
The [guest executor tests](../../../tests/slave/exec.rs) check these paths on Linux.

## Set the wait before a forced stop

On the execution host, set `EWE_SANDBOX_TERMINATE_GRACE_MS` before you start the operator.
Firecracker and libkrun use it as the time between the termination signal and forced stop.
The default is 1,000 milliseconds. The sandbox shutdown grace applies before the termination signal.
The driver tests verify separate waits of 10 and 20 milliseconds on Linux and Apple Silicon.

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

The [separate-process fixture](../../../tests/cli/entry.rs) checks both local discovery transports and orderly removal.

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

## Run a program through a guest link

On a Linux execution host, use a preview operator with the updated guest executable.
Install the Alpine guest image as described in the driver section above.
Run the Alpine `echo` applet, which links to BusyBox inside the guest.

```sh
ewe_sandbox run --image ewe/alpine:3.22.8 -- /bin/echo guest-link
```

The guest prints `guest-link`. The one-shot command stops the guest.
The guest file service also resolves absolute links inside the same guest root.
A runtime that cannot enforce this boundary refuses the file request.

The Linux Arm64 and emulated AMD64 guest tests cover valid links, refusal, and a matching file outside the guest.
See the [executable checks](../../../tests/slave/exec.rs) and [file checks](../../../tests/slave/files.rs).
