# Run the linked Firecracker host

The linked Linux package runs Firecracker in a separate process of the installed
`ewe_sandbox` executable. The package uses Firecracker 1.18.0, revision
`eaf83bb718a559d324613d566eaf776b31a62340`. The version and source digests are in
[the release pin](../../specs/firecracker-release.toml).

## Run the operator

The staged static operator uses the pinned upstream jailer by default.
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

Use `--unjailed` with `create`, `run` or a prebuilt Firecracker guest deployment to request direct launch.
The host grants direct launch only when its administrator enables it.
Direct mode keeps the selected guest image, kernel and syscall filters.

The ordinary GNU release retains the existing drivers, including libkrun.
Selection of the staged static operator for public release needs separate verification.

## Verify the full linked package

The package experiment installs a static operator and a private GNU libkrun runner.
The installed layout keeps `bin/ewe_sandbox`, `bin/agent-sandbox-krun`, and
`lib/ewe-sandbox/` under the same root-owned prefix.
Keep these directories and their files writable only by the administrator.
Verify the archive digest before extraction.
The libkrun runner uses the libraries in this prefix.

Use a verified staged archive for the host architecture.
The verified test hosts use Debian 13 on AMD64 and Arm64.
The public downloader still installs the ordinary release layout.
Keep the pinned Firecracker jailer and the guest assets in their normal cache.
Use the host setup from the preceding section.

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

The normal operator starts Firecracker under the jailer and starts libkrun through
the private runner. The fixture supplies no library or runner overrides.
The current public release uses its existing packaging.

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
EWE_SANDBOX_LINKED_FIRECRACKER=1 bash ci/package_sandbox.sh local-linked-test
```

The packaging command builds the GNU linked preview and verifies the embedded Linux guest. It creates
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
