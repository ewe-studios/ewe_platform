# Run the linked Firecracker host

The linked Linux package runs Firecracker in a separate process of the installed
`ewe_sandbox` executable. The package uses Firecracker 1.18.0, revision
`eaf83bb718a559d324613d566eaf776b31a62340`. The version and source digests are in
[the release pin](../../specs/firecracker-release.toml).

## Run the operator

The static Linux package uses the pinned upstream jailer by default.
The administrator provisions Kernel-based Virtual Machine (KVM) access and a Linux control group (cgroup) version 2 subtree.
The subtree must supply the memory, processor and process-count controllers.

| Host variable | Required value |
|---|---|
| `EWE_SANDBOX_JAIL_ROOT` | Protected absolute directory on a filesystem that permits devices. |
| `EWE_SANDBOX_JAIL_CGROUP` | Path relative to `/sys/fs/cgroup`. |
| `EWE_SANDBOX_JAIL_FIRST_ID` | First reserved user and group identifier. |
| `EWE_SANDBOX_JAIL_ID_COUNT` | Number of reserved identifiers. |
| `EWE_SANDBOX_JAIL_MEMORY_OVERHEAD_MIB` | Monitor memory allowance in mebibytes. |
| `EWE_SANDBOX_JAIL_TASKS_MAX` | Maximum tasks per guest. |
| `EWE_SANDBOX_ALLOW_UNJAILED` | Set to `1` only if the host administrator permits direct launch. |

Use a short jail root so that guest socket paths fit the Linux limit.
Start the control plane with `ewe_sandbox serve --driver-order firecracker`.

```sh
ewe_sandbox install --driver firecracker --release-catalog /path/to/sandbox-release-catalog.json
ewe_sandbox install --driver firecracker --check
ewe_sandbox doctor --driver firecracker
ewe_sandbox run --driver firecracker --image ewe/alpine:3.22.8 \
  --kernel-name ewe/linux-kernel:6.1.155 -- /bin/uname -r
```

The installer verifies the matching jailer at `cache/tools/jailer` under the configuration root.
The default launch fails if the jailer or its configuration is unavailable.
The server logs failures to `logs/server.log`. A running guest has console and network logs in its runtime directory.

Use `--unjailed` with `create`, `run`, `image build`, or a Firecracker guest deployment to request direct launch.
The host grants direct launch only when its administrator enables it.
Direct mode keeps the selected guest image, kernel and syscall filters.

A user installation supports clients and host-authorized direct launch.
Privileged jailed launch uses an administrator-installed package and the configured jail policy.

## Recover a surviving guest

Use a Linux preview build that includes the recovery change for issue #1580.
The runtime must keep the direct monitor and its two local sockets alive.
The normal Linux launch stops the monitor when its parent dies.
A normal service restart can therefore leave no guest to recover.
The operator cannot recover a jail supervisor or a network helper that loses its private channel.
The old operator releases its published listeners when it exits.

On the Linux host, use the original account, state directory and launch policy.
Assume the surviving guest has the name `builder` and includes `/bin/hostname`.
Start the replacement operator after the old operator exits.

```sh
ewe_sandbox serve --driver firecracker
```

In a second terminal on the same host, check the saved identifier and run a command.

```sh
ewe_sandbox list
ewe_sandbox exec --name builder -- /bin/hostname
```

The list must show the original identifier. The command must print the same host name as before the restart.
The operator checks the owner of each socket and the running monitor identity.
It skips a guest if the checks fail. It does not start a replacement.

When you finish with the test guest, remove only that guest on the Linux host.

```sh
ewe_sandbox stop --name builder
ewe_sandbox list
```

The other guests must keep their original identifiers.
The [driver checks](../../tests/firecracker/driver.rs) cover recovery and rejection.
On 14 December 2026, Linux Arm64 passes the simulated restart and real socket ownership checks.
The [live restart check](../../tests/firecracker/e2e.rs) runs in the existing Sandbox E2E workflow.
It uses two direct guests without host networking.
The check confirms that both original guests answer after restart and that stopping one leaves the other running.
The test passes on Linux AMD64 in continuous integration and on Dark Tower.
Both runs use source revision `ea2d46d9b`.
[Hosted result](https://github.com/ewe-studios/ewe_platform/actions/runs/49331097441/job/151800186990)

## Verify the full linked package

The versioned package puts the static operator beside its private GNU libkrun runner.
The installed layout keeps `bin/ewe_sandbox`, `bin/agent-sandbox-krun`, and
`lib/ewe-sandbox/` under one version directory.
Install each version before moving the command link to it.
Keep older versions while their operators or guests are active.
The libkrun runner uses the libraries from its own version directory.
Debian 13 with GNU C library version 2.41 is the verified baseline for libkrun.

The downloader verifies the ML-DSA-65 release signature first.
It uses `release-key.pub` beside the installer. Download the installer, the key,
and their `.sha256` files from one release into one directory.
It then checks the archive digest and every member against its manifest.
An ordinary user can install into the default command and package directories.
The administrator can install a protected version.
Each parent of the prefix must be owned by root with mode `0755`.

```sh
sudo bash ./install-release.sh --tag RELEASE_TAG \
  --package-dir /opt/ewe-sandbox/versions --bin-dir /usr/local/bin --download-only
```

For an unpublished package, supply `--archive /path/to/archive.tar.gz`,
`--manifest operator-release.json`, and `--signature operator-release.json.sig`.
Use the host setup from the preceding section.
Keep the verified Firecracker jailer and the guest assets in their normal cache.

```sh
ewe_sandbox install --driver firecracker --release-catalog /path/to/sandbox-release-catalog.json
ewe_sandbox install --driver firecracker --check
ewe_sandbox install --driver libkrun --check
ewe_sandbox serve --driver-order firecracker,libkrun
```

Run ordinary commands in a second terminal. Use a verified guest disk and the
matching Firecracker kernel.

```sh
jailed_id=$(ewe_sandbox create --name jailed-test --driver firecracker \
  --rootfs /path/to/guest-python.ext4 --kernel /path/to/vmlinux \
  --memory-mib 256 --workdir /tmp)

krun_id=$(ewe_sandbox create --name krun-test --driver libkrun \
  --rootfs /path/to/guest-python.ext4 --memory-mib 384 --workdir /tmp)

ewe_sandbox exec "$jailed_id" -- /usr/local/bin/python3 --version
ewe_sandbox exec "$krun_id" -- /usr/local/bin/python3 --version
ewe_sandbox stop --require-clean "$jailed_id"
ewe_sandbox stop --require-clean "$krun_id"
ewe_sandbox list
```

The operator starts Firecracker under the jailer and starts itself in libkrun mode.
The fixture uses the verified private firmware and the default operator path.
The standalone `ewe_sandbox_slave` is a separate Linux release asset.

## Build the linked Linux package

Run these build steps on a supported Linux host with Git, a C linker, curl,
patch, the pinned Rust toolchain, and the Protocol Buffers compiler. Install
the libseccomp development package to compile the production policy. Source
preparation checks the pinned commit, interface, dependency lockfile, and
production syscall filters. It applies three ordered patches without changing
the submodule.

```sh
cargo run --locked --profile uat -p foundation_ci -- sandbox-prepare-firecracker
cargo run --locked --profile uat -p foundation_ci -- check-lockfiles
EWE_SANDBOX_FULL_LINUX_PACKAGE=1 bash ci/package_sandbox.sh local-linked-test
```

Install a musl C toolchain and Docker for the full Linux package.
The command builds the static operator and GNU runner. It verifies the embedded Linux guest and creates
the archive in `dist/`. The guest has its own static executable and excludes the
monitor. The linked product has a separate workspace lockfile. If Cargo reports that
`source/firecracker/src/firecracker/Cargo.toml` or
`source/vmm-sys-util-0.15.0/Cargo.toml` is missing, run the source preparation task.

For a test on an Apple silicon Mac, see the [nested Arm64 Linux host guide](../../../../ci/sandbox-agent-demo/nested-arm64.md).
That guide prepares the Linux test host. Run the ordinary operator commands above
inside the prepared Linux host.

## Check two guests

Use the staged package, matching Linux release catalog, and a verified Python
guest disk. The check creates a private runtime directory. It checks both
published responses, each monitor's filters, and cleanup after each stop.

```sh
bash ci/sandbox-agent-demo/check-linked-host.sh \
  /path/to/ewe_sandbox /path/to/sandbox-release-catalog.json \
  /path/to/python-guest.ext4 DISK_SHA256
```
