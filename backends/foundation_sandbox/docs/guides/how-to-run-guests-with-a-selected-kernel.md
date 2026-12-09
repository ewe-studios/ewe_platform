# How to run guests with a selected kernel

Use matching preview host and guest programs for a custom kernel and a Sandboxfile `ADD` build.
Use an AMD64 Linux execution host for the procedures below.
Prepare the required kernel and guest files before you start a sandbox.

## Start a Firecracker Python guest

Use the [Firecracker demo recipes](../../../../examples/firecracker-sandbox-demo/README.md) to prepare `vmlinux` and `rootfs.ext4`.
Run from the directory that contains these two files.

```sh
ewe_sandbox run --driver firecracker --kernel ./vmlinux --rootfs ./rootfs.ext4 \
  -- /usr/bin/python3 --version
```

The guest prints its Python version and stops when that command exits.
For the two-service demo, use the prepared image with `/opt/firecracker-demo/server.py`.

In two Linux terminals, start separate guests with separate published loopback ports.

```sh
ewe_sandbox run --driver firecracker --kernel ./vmlinux --rootfs ./rootfs.ext4 \
  --network host --publish 127.0.0.1:18081:8080 \
  -- /usr/bin/python3 /opt/firecracker-demo/server.py firecracker-first 8080
```

```sh
ewe_sandbox run --driver firecracker --kernel ./vmlinux --rootfs ./rootfs.ext4 \
  --network host --publish 127.0.0.1:18082:8080 \
  -- /usr/bin/python3 /opt/firecracker-demo/server.py firecracker-second 8080
```

In another Linux terminal, request each service's identity.

```sh
curl --noproxy '*' -fsS http://127.0.0.1:18081/identity
curl --noproxy '*' -fsS http://127.0.0.1:18082/identity
```

The replies are `firecracker-first` and `firecracker-second`.
Press Ctrl-C in each guest terminal. After the first stops, only the second responds.
The recorded demo check uses a managed control plane and verifies the additional guest isolation checks.

## Start an agent guest

Use the [agent demo recipes](../../../../examples/sandbox-agent-demo/README.md) to prepare the matching disk and kernel.
The image includes an agent fixture that supplies deterministic replies without a model account.

```sh
ewe_sandbox run --driver firecracker --kernel ./builds/amd64/vmlinux \
  --rootfs ./builds/guest.ext4 -- /opt/agent-demo/start-service.sh example
```

The service listens on guest loopback port 7443. Press Ctrl-C to stop it.
For the Linux libkrun variant, use a libkrun-profile kernel and the same verified guest disk.

```sh
ewe_sandbox run --driver libkrun --kernel ./builds/libkrun/amd64/vmlinux \
  --rootfs ./builds/guest.ext4 -- /bin/uname -r
```

Here the libkrun profile output is in a separate directory. The checked kernel reports Linux 6.12.62.
The agent acceptance check verifies streamed replies and teardown in two guests.

See the [release and build acceptance record](README.md#release-and-builds) for the scope of each proof.
