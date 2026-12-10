# Run the linked Firecracker host

The linked Linux package runs Firecracker in a separate process of the installed
`ewe_sandbox` executable. The package uses Firecracker 1.18.0, revision
`eaf83bb718a559d324613d566eaf776b31a62340`. The version and source digests are in
[the release pin](../../specs/firecracker-release.toml).

## Run the operator

Build the linked preview package for a staged test. The public release uses the
external Firecracker monitor by default. The preview loads the upstream secure
computing mode (seccomp) syscall filters.

For a hosted preview, select both `sandbox_only` and
`linked_firecracker_preview` in the Release binaries workflow. The preview
switch defaults to off. Tag builds keep the public package settings.

Before a production release can select the linked monitor, its package must
verify the upstream jailer or equivalent confinement. The production check must
verify filesystem isolation, a dedicated process identity, and control group
(cgroup) resource limits for each guest.

Use a Linux host that supplies Kernel-based Virtual Machine (KVM) access. Check the device
before you launch a guest. For published packages, use the package's normal
installation procedure. For a package that uses staged release assets, pass its
catalog path.

```sh
ewe_sandbox install --driver firecracker --release-catalog /path/to/sandbox-release-catalog.json
ewe_sandbox doctor --driver firecracker
ewe_sandbox install --driver firecracker --check
ewe_sandbox run --driver firecracker --image ewe/alpine:3.22.8 \
  --kernel-name ewe/linux-kernel:6.1.155 -- /bin/uname -r
```

The doctor and installer report the linked Firecracker version. The installer
extracts the guest executable and verifies the selected image and kernel. It
uses the linked process for Firecracker. Set `EWE_FIRECRACKER` only when you need
an existing external monitor.

For a local service, run `ewe_sandbox serve --driver firecracker` in one terminal.
Use `ewe_sandbox list`, `ewe_sandbox create`, and `ewe_sandbox stop` in another
terminal. Start with `ewe_sandbox serve --help` for the supported options. The
server records failures under the configuration directory at `logs/server.log`.
A running guest also keeps monitor and network diagnostics in its runtime
directory.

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

The packaging command builds and verifies the embedded Linux guest and creates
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
