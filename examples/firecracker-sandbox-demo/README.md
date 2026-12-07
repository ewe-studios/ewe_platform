# Firecracker sandbox demo

Run one Linux guest from the terminal.
See the [Rust example](../../backends/foundation_sandbox/examples/firecracker-sandbox-demo/main.rs). The example starts the guest, runs an
`echo` command, and writes and reads a file through the sandbox file service.
It asks the guest to shut down and checks that the host removes the run directory.

## Requirements

- An x86-64 or Arm64 Linux host with Kernel-based Virtual Machine (KVM) support.
  The current user must have read and write access to `/dev/kvm`.
- The Firecracker executable for the host architecture. See
  [the repository's version pin](../../ci/sandbox.toml).
  Put `firecracker` on `PATH` or set `EWE_FIRECRACKER` to its absolute path.
- The Rust toolchain and Protocol Buffers compiler (`protoc`) used by this repository.
- Internet access on the first run to download the pinned kernel and root file system.
  The guest runs with networking disabled.

## Run the example

From the repository root, build the static guest program with `mise`.

```sh
mise run sandbox:slave
```

Select the guest program for the host architecture, then run the example.

```sh
export EWE_SANDBOX_SLAVE="$PWD/target/sandbox/agent-slave-$(uname -m)"
cargo run --locked -p foundation_sandbox --example firecracker-sandbox-demo --profile uat
```

The program prints the sandbox identifier and the result of each check. Any failed
check or missing host requirement gives a nonzero exit status. Set
`EWE_SANDBOX_CACHE_DIR` to change the artifact cache directory or
`EWE_SANDBOX_STATE_DIR` to change the directory for running guests.

The [Sandbox E2E workflow](../../.github/workflows/sandbox-e2e.yaml) runs the
same example on a Linux runner with KVM. E2E means end-to-end.
