# Run two agent services in native sandboxes

On Apple Silicon, use libkrun to boot two Arm64 guests. A guest is a Linux
system that runs inside a virtual machine. The same check runs with
Firecracker on a Linux host with the Kernel-based Virtual Machine (KVM) device.

The guests run the sandbox guest control process and the `ai_agentrpc` agent
service. The agent service reads its JavaScript Object Notation (JSON) manifest.
Its real OpenAI client sends requests to a local application programming
interface (API) fixture. The fixture returns two text events. It does not
perform model inference or require an API key.

## Build the files

Run the commands from the repository root. Install the host command with the
selected driver and image support. On Apple Silicon, sign a source build with
the Hypervisor Framework entitlement:

```bash
cargo build --locked --profile uat -p foundation_sandbox --no-default-features \
  --features installer,images --bin agent_sandbox
cargo_target=$(cargo metadata --locked --no-deps --format-version 1 |
  python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
export AGENT_SANDBOX="$cargo_target/uat/agent_sandbox"
codesign --force --sign - \
  --entitlements backends/foundation_sandbox/hvf-entitlements.plist "$AGENT_SANDBOX"
export EWE_SANDBOX_CACHE_DIR="$cargo_target/sandbox-agent-demo/cache-libkrun"
"$AGENT_SANDBOX" install --driver libkrun
"$AGENT_SANDBOX" doctor --driver-order libkrun
```

On Linux, omit the signing step. For Firecracker, add `firecracker` to the
feature list and select `firecracker` for installation and the host check.
Make sure the current account can read and write `/dev/kvm`.

Use the project Linux test container to build the Linux programs. On this Mac,
mount the shared Cargo target at its existing path. Configure that same path
inside the container. Choose `x86_64` for AMD64 Linux guests.

```bash
export DOCKER_CONTEXT=kiri
arch=aarch64
bundle="$cargo_target/sandbox-agent-demo/libkrun-$arch/builds"
mkdir -p "$bundle"
examples/sandbox-agent-demo/build-base.sh "$arch" "$bundle"
docker run --rm --platform linux/amd64 -v "$PWD:/repo:ro" \
  -v "$cargo_target:$cargo_target" -w /repo \
  ewestudios/ewe-platform-ci:latest bash -ec '
    apt-get update
    apt-get install -y bc bison cpio flex gcc-aarch64-linux-gnu libelf-dev libssl-dev lld
    config="${CARGO_HOME:-$HOME/.cargo}/config.toml"
    mkdir -p "$(dirname "$config")"
    printf "\n[build]\ntarget-dir = \"%s\"\n" "$1" >> "$config"
    bash examples/sandbox-agent-demo/build-programs.sh "$2" "$3"
    bash examples/sandbox-agent-demo/build-kernel.sh libkrun "$2" "$3"
  ' bash "$cargo_target" "$arch" "$bundle"
```

The `build-base.sh` command exports an Ubuntu file tree with Python and
certificate authorities. It removes the temporary Docker container.

The `build-kernel.sh` command copies the libkrun Kernelfile. It invokes
`agent_sandbox kernel build --arm64` inside the Linux container, then checks
the export checksums. The Arm64 kernel is in `builds/arm64/Image`. For Firecracker, pass
`firecracker` to this script. On AMD64, pass `x86_64` to get the
`kernel build --amd64` export.

Build the image on the native sandbox host. The command stages the Linux
programs in the base tree, then uses the Sandboxfile to add the service
manifests, the fixture, and the image marker.

```bash
examples/sandbox-agent-demo/build-image.sh libkrun "$bundle"
(cd "$bundle" && shasum -a 256 -c guest.sha256)
```

The image build exports `builds/guest.ext4`, its manifest `builds/guest.json`,
and its checksum file `builds/guest.sha256`.

## Boot and check both guests

```bash
examples/sandbox-agent-demo/run.sh libkrun "$bundle"
# On a Firecracker host use the same entry point:
# examples/sandbox-agent-demo/run.sh firecracker "$bundle"
```

The entry point verifies the exported disk and kernel. It starts a private
control socket and makes two `agent_sandbox create` calls with
`--rootfs builds/guest.ext4` and an explicit `--kernel` path. Each guest reports
`uname -m`, `uname -r`, and the marker installed by the Sandboxfile.
The guests write different values at the same path in their writable overlays.

The two agent services stay in foreground guest command streams. The host
runs the generated Connect client inside each guest through
`agent_sandbox exec`. The client creates a different instance in each service
and checks the text events and final reply. The host stops the first guest,
proves it cannot answer, then sends a new turn to the existing second instance.
It stops the second guest and verifies both run directories are removed.

The service binds to guest loopback. The demo does not publish an unauthenticated
agent service port. Kiri builds and checks Linux files. Its Docker engine does
not have a KVM device. Run Firecracker on a Linux KVM host for a boot check.

## Use an external model provider

The image includes `/opt/agent-demo/openrouter.json`. In a separate
Firecracker session, create the guest with `--network host`. Supply the
provider key through standard input to the service in that guest. Do not add
the key to the Sandboxfile, manifest, command arguments, or exported files.

```bash
# Set address and id to the control address and ID of the new guest.
# Keep provider.key readable by its owner only, with one line ending in a newline.
"$AGENT_SANDBOX" exec --connect "$address" "$id" -- /bin/sh -ec '
    IFS= read -r OPENROUTER_API_KEY
    export OPENROUTER_API_KEY
    exec /opt/agent-demo/ai_agentrpc serve --manifest /opt/agent-demo/openrouter.json
' < provider.key
```

The fixture check tests a predictable stream. Use a client of your choice to
exercise the remote model, since its reply will differ from the fixture text.
