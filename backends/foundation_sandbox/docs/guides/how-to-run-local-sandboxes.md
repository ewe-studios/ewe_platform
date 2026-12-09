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

## libkrun on Apple Silicon macOS

Install the signed host command. Use a verified Arm64 Linux root directory with `/bin/sh`.
Place the directory at the path below or substitute your own path.

```sh
agent_sandbox install --driver krun
agent_sandbox run --driver libkrun --rootfs "$HOME/sandbox/alpine-arm64" \
  -- /bin/sh -c 'uname -sm; printf "%s\n" "guest is ready"'
```

The Linux guest reports `aarch64` and prints `guest is ready`. The command stops it afterward.
For the preview's explicit kernel form, see [Run guests with a selected kernel](how-to-run-guests-with-a-selected-kernel.md).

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
