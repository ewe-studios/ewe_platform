# How to install staged release artifacts

Use a matching staged operator on an AMD64 Linux execution host.
Firecracker needs Kernel-based Virtual Machine (KVM) and tunnel device access, unprivileged namespaces, and an ext4 formatter.

The catalog directory must contain the catalog checksum and the guest and kernel archives named by that catalog.
The public v0.0.8 release does not contain this catalog.

## Linux execution host

```sh
ewe_sandbox install --driver firecracker \
  --release-catalog /srv/sandbox-release/sandbox-release-catalog.json
```

Replace the example catalog path with your staged file.
The installer verifies the archives and registers the image as `linux-build` and kernel as `build-kernel`.
A fresh installation keeps sandbox data under `$HOME/config/ewe_sandbox`.

A repeat installation keeps the verified artifacts. Retain them for later sandboxes.
To verify a real boot, complete the named Firecracker create, execute, and stop steps below.

Use these same artifact names in the [Mac-to-Linux named two-driver guide](how-to-run-two-drivers-from-macos.md).
The staged boot check covers AMD64 Firecracker. See the [acceptance record](README.md#release-and-builds) for other platforms.
