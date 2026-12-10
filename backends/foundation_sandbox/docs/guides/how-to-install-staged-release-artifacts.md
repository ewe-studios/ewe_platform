# How to install staged release artifacts

Use a matching staged operator on an AMD64 Linux execution host.
Firecracker needs Kernel-based Virtual Machine (KVM) and tunnel device access, unprivileged namespaces, and an ext4 formatter.

The catalog directory must contain the catalog checksum and the guest and kernel archives named by that catalog.
The public v0.0.8 release does not contain this catalog.

## Linux execution host

The packaged operator installs published guest images and kernels without a Rust toolchain.
Use `--build-tools` only when you prepare an Ubuntu AMD64 host for the optional source example.

```sh
ewe_sandbox install --driver firecracker \
  --release-catalog /srv/sandbox-release/sandbox-release-catalog.json
```

Replace the example catalog path with your staged file.
The installer verifies the archives and registers `ewe/alpine:3.22.8` and `ewe/linux-kernel:6.1.155`.
The first name identifies the distribution and version. The second identifies the upstream Linux version.
A matching libkrun install uses `ewe/linux-kernel:6.12.62`.
A fresh installation keeps sandbox data under `$HOME/config/ewe_sandbox`.

A repeat installation keeps the verified artifacts. Retain them for later sandboxes.
To verify a boot on a Linux execution host with Firecracker, run:

```sh
ewe_sandbox run --driver firecracker --image ewe/alpine:3.22.8 \
  --kernel-name ewe/linux-kernel:6.1.155 -- /bin/sh -c 'uname -r; cat /etc/alpine-release'
```

The guest prints `6.1.155` and `3.22.8`. The one-shot command stops the guest on exit.
For the recorded named-host workflow, use the create, execute, and stop commands in the next guide.

Use these same artifact names in the [Mac-to-Linux named two-driver guide](how-to-run-two-drivers-from-macos.md).
The staged boot check covers AMD64 Firecracker. See the [acceptance record](README.md#release-and-builds) for other platforms.
