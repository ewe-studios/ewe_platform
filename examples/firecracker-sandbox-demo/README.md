# Firecracker command-line demo

Build a Linux kernel and a guest image, then run two Firecracker guests with `agent_sandbox`.
Each guest runs its own Python web service. The host reaches both services while they run.
Each guest also resolves and reaches an external HTTPS endpoint.

## Requirements

Build on x86-64 Ubuntu Linux. The build needs Internet access for the Linux source and Ubuntu packages.
The separate [source-build step](#build-the-host-and-guest-programs) lists the tools for compiling the commands.
If you have a [verified bundle](#retrieve-a-hosted-build), use `run.sh` directly on the execution host.

```bash
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  bc bison build-essential ca-certificates curl debootstrap e2fsprogs \
  flex libelf-dev libssl-dev ubuntu-keyring wget xz-utils
```

The run host needs read and write access to `/dev/kvm` and `/dev/net/tun`.
KVM means Kernel-based Virtual Machine. TUN is the kernel device used by the network helper.
An unprivileged user and network namespace must work. Check it with `unshare -Urn true`.
The install command verifies Firecracker and stores it in the sandbox cache.
It also checks the host devices and network namespace.
The demo runs both guests as the current host user.

## Build the host and guest programs

Run these commands from the repository root on x86-64 Linux.
Install the pinned Rust toolchain and the Protocol Buffers compiler (`protoc`) on this build machine.
The [Connect build script](../../backends/foundation_connectrpc/build.rs) always uses the compiler
to generate Durable Streams types and service bindings from `durable.proto`.
Kernel compilation, root file system preparation, Python, and prebuilt commands work without `protoc`.
The output directory holds the programs, the guest image, and the kernel.

```bash
artifact_dir=$(mktemp -d /tmp/firecracker-demo-artifacts.XXXXXX)
protoc_dir=$(mktemp -d /tmp/firecracker-demo-protoc.XXXXXX)
curl -fsSL https://github.com/protocolbuffers/protobuf/releases/download/v36.2/protoc-36.2-linux-x86_64.zip \
  -o "$protoc_dir/protoc.zip"
printf '%s  %s\n' 121f6c7afe1d4d0e3ea6aab9432038599250134cbf4474cb1167d2c7decd4278 \
  "$protoc_dir/protoc.zip" | sha256sum --check
python3 -m zipfile -e "$protoc_dir/protoc.zip" "$protoc_dir"
chmod u+x "$protoc_dir/bin/protoc"
export PATH="$protoc_dir/bin:$PATH"

rustup component add rustfmt
rustup target add x86_64-unknown-linux-musl
cargo build --locked -p foundation_sandbox --profile uat --features "cli images installer" \
  --bin agent_sandbox
RUSTFLAGS="-C linker=rust-lld -C link-self-contained=yes" \
  cargo build --locked -p foundation_sandbox --profile agent \
  --target x86_64-unknown-linux-musl --no-default-features --features "cli slave" --bin agent_sandbox
cargo_target=$(cargo metadata --locked --no-deps --format-version 1 | \
  python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')
install -m 0755 "$cargo_target/uat/agent_sandbox" "$artifact_dir/agent_sandbox"
install -m 0755 "$cargo_target/x86_64-unknown-linux-musl/agent/agent_sandbox" "$artifact_dir/agent_sandbox-x86_64"
file "$artifact_dir/agent_sandbox-x86_64"
program_headers=$(readelf -l "$artifact_dir/agent_sandbox-x86_64")
if [[ "$program_headers" == *INTERP* ]]; then
  printf 'The guest program must be a static Linux executable.\n' >&2
  exit 1
fi
```

## Create the image and compile the kernel

Create an empty directory for the guest files. Install Python and its certificate bundle from the Ubuntu Noble archive.
The package installer verifies the archive with the Ubuntu archive keyring.
Use `sudo` for package installation and to copy the package files with their original permissions.

```bash
stage=$(mktemp -d /tmp/firecracker-demo-stage.XXXXXX)
mkdir "$stage/root"
test -z "$(find "$stage/root" -mindepth 1 -maxdepth 1 -print -quit)"
sudo debootstrap --variant=minbase --include=python3,ca-certificates \
  --keyring=/usr/share/keyrings/ubuntu-archive-keyring.gpg \
  noble "$stage/root" https://archive.ubuntu.com/ubuntu/
sudo install -d -m 0755 "$stage/root/opt/firecracker-demo"
sudo install -m 0644 examples/firecracker-sandbox-demo/{server,check_internet}.py \
  "$stage/root/opt/firecracker-demo/"
sudo chroot "$stage/root" /usr/bin/dpkg-query -W python3 ca-certificates
sudo chroot "$stage/root" /usr/bin/python3 --version

image_key=$(sudo env EWE_SANDBOX_CACHE_DIR="$stage/cache" "$artifact_dir/agent_sandbox" \
  image create --from-dir "$stage/root" --size-mib 512)
sudo cp --sparse=always "$stage/cache/images/store/$image_key/rootfs.ext4" "$artifact_dir/rootfs.ext4"
sudo chown "$(id -u):$(id -g)" "$artifact_dir/rootfs.ext4"

examples/firecracker-sandbox-demo/kernel/build.sh "$artifact_dir"
(
  cd "$artifact_dir"
  sha256sum agent_sandbox agent_sandbox-x86_64 rootfs.ext4 vmlinux kernel-release \
    kernel-provenance.txt > SHA256SUMS
  sha256sum --strict --check SHA256SUMS
)
```

The [kernel build](kernel/) verifies the pinned Linux source and configuration, then compiles `vmlinux`.
The image and kernel are in the same directory. The run uses those exact paths.

## Start the control plane and two guests

The control plane keeps its state in a new directory.
The two guests both listen on guest port 8080. Each gets a separate host port on the loopback interface.
The guests send their DNS queries through the first IPv4 resolver in the host configuration.

```bash
(cd "$artifact_dir" && sha256sum --strict --check SHA256SUMS)
cli="$artifact_dir/agent_sandbox"
export EWE_SANDBOX_SLAVE="$artifact_dir/agent_sandbox-x86_64"
export EWE_FIRECRACKER_NET="$artifact_dir/agent_sandbox"
chmod u+x "$cli" "$EWE_SANDBOX_SLAVE"
work=$(mktemp -d /tmp/ewe-fc-manual.XXXXXX)
export EWE_SANDBOX_STATE_DIR="$work/state"
export EWE_SANDBOX_CACHE_DIR="$work/cache"
address="unix:$work/control.sock"
dns=$(awk '$1 == "nameserver" && $2 ~ /^[0-9]+[.][0-9]+[.][0-9]+[.][0-9]+$/ { print $2; exit }' /etc/resolv.conf)
test -n "$dns"

unset EWE_SANDBOX_TOKEN EWE_SANDBOX_CONNECT
"$cli" install --driver firecracker
"$cli" serve --listen "$address" --driver-order firecracker &
control_pid=$!
```

After the control plane prints its listening address, start both guests.
The `--kernel` argument selects the `vmlinux` file that the build produces.
The `--rootfs` argument selects the newly built guest image.

```bash
first=$("$cli" create --connect "$address" --driver firecracker \
  --rootfs "$artifact_dir/rootfs.ext4" --kernel "$artifact_dir/vmlinux" \
  --network host --dns "$dns" --publish 127.0.0.1:18081:8080)
second=$("$cli" create --connect "$address" --driver firecracker \
  --rootfs "$artifact_dir/rootfs.ext4" --kernel "$artifact_dir/vmlinux" \
  --network host --dns "$dns" --publish 127.0.0.1:18082:8080)
test "$first" != "$second"

for guest in "$first" "$second"; do
  test "$("$cli" exec --connect "$address" "$guest" -- /usr/bin/uname -r </dev/null)" = \
    "$(cat "$artifact_dir/kernel-release")"
  "$cli" exec --connect "$address" "$guest" -- /usr/bin/python3 --version </dev/null
  "$cli" exec --connect "$address" "$guest" -- /usr/bin/python3 -c \
    'import pathlib; argv = pathlib.Path("/proc/1/cmdline").read_bytes(); assert argv == b"/init\0slave\0", repr(argv); print("Process 1 is /init slave")' \
    </dev/null
done

"$cli" exec --connect "$address" "$first" -- /usr/bin/python3 -c \
  'import pathlib; pathlib.Path("/tmp/demo.txt").write_text("firecracker-first")' </dev/null
"$cli" exec --connect "$address" "$second" -- /usr/bin/python3 -c \
  'import pathlib; pathlib.Path("/tmp/demo.txt").write_text("firecracker-second")' </dev/null
test "$("$cli" exec --connect "$address" "$first" -- /usr/bin/python3 -c \
  'import pathlib; print(pathlib.Path("/tmp/demo.txt").read_text())' </dev/null)" = firecracker-first
test "$("$cli" exec --connect "$address" "$second" -- /usr/bin/python3 -c \
  'import pathlib; print(pathlib.Path("/tmp/demo.txt").read_text())' </dev/null)" = firecracker-second

for guest in "$first" "$second"; do
  "$cli" exec --connect "$address" "$guest" -- /usr/bin/python3 \
    /opt/firecracker-demo/check_internet.py https://example.com/ </dev/null
done
```

Each internet check resolves the domain, validates its certificate, and checks the HTTP reply.
Start both Python services. Check their replies inside the guests, then check the published host ports.

```bash
"$cli" exec --connect "$address" "$first" -- /usr/bin/python3 \
  /opt/firecracker-demo/server.py firecracker-first 8080 </dev/null &
first_service=$!
"$cli" exec --connect "$address" "$second" -- /usr/bin/python3 \
  /opt/firecracker-demo/server.py firecracker-second 8080 </dev/null &
second_service=$!

probe=$(cat examples/firecracker-sandbox-demo/check_service.py)
timeout --kill-after=2s 15s "$cli" exec --connect "$address" "$first" -- /usr/bin/python3 \
  -c "$probe" firecracker-first 8080 </dev/null
timeout --kill-after=2s 15s "$cli" exec --connect "$address" "$second" -- /usr/bin/python3 \
  -c "$probe" firecracker-second 8080 </dev/null

test "$(curl --noproxy '*' -fsS --retry 10 --retry-all-errors --max-time 2 \
  http://127.0.0.1:18081/identity)" = firecracker-first
test "$(curl --noproxy '*' -fsS --retry 10 --retry-all-errors --max-time 2 \
  http://127.0.0.1:18082/identity)" = firecracker-second
kill -0 "$first_service" "$second_service"

"$cli" stop --connect "$address" --require-clean "$first"
test ! -e "$EWE_SANDBOX_STATE_DIR/$first"
test "$(curl --noproxy '*' -fsS --max-time 2 http://127.0.0.1:18082/identity)" = firecracker-second

"$cli" stop --connect "$address" --require-clean "$second"
test ! -e "$EWE_SANDBOX_STATE_DIR/$second"
test -z "$("$cli" list --connect "$address")"
kill -TERM "$control_pid"
wait "$control_pid"
```

The run script also checks that each published port refuses a new TCP connection after its guest stops.
It stops guests and the control plane on errors.

## Run the same steps with the scripts

From the repository root, pass an empty directory to the build script.

```bash
artifact_dir=$(mktemp -d /tmp/firecracker-demo-artifacts.XXXXXX)
examples/firecracker-sandbox-demo/build.sh "$artifact_dir"
examples/firecracker-sandbox-demo/run.sh "$artifact_dir"
```

## Retrieve a hosted build

The [Sandbox E2E workflow](../../.github/workflows/sandbox-e2e.yaml) uses
`actions/upload-artifact@v7` in the build job to upload `$RUNNER_TEMP/firecracker-demo-built/`
as `firecracker-demo-build`. The build job prints its artifact URL in the run summary.
The separate KVM job calls `actions/download-artifact@v8` with that exact artifact identifier.
It verifies the files and boots from `$RUNNER_TEMP/firecracker-demo-downloaded/`.
E2E means end-to-end.

Dispatch the upload and run jobs, then retrieve the result in a new directory.
Replace `YOUR_BRANCH` and `RUN_ID` with the branch and run identifier.

```bash
gh workflow run sandbox-e2e.yaml --ref YOUR_BRANCH -f demo_only=true
gh run list --workflow sandbox-e2e.yaml --branch YOUR_BRANCH
download_dir=$(mktemp -d /tmp/firecracker-demo-download.XXXXXX)
gh run download RUN_ID --name firecracker-demo-build --dir "$download_dir"
(cd "$download_dir" && sha256sum --strict --check SHA256SUMS)
examples/firecracker-sandbox-demo/run.sh "$download_dir"
```

## Upload your local build to another host

Use an empty writable directory on an x86-64 Linux KVM host you control.
Replace the example host and directory with your destination.
The destination needs the run host access described above and a checkout of this project.
The run script installs Firecracker in its cache.

```bash
scp -p "$artifact_dir"/{agent_sandbox,agent_sandbox-x86_64,rootfs.ext4,vmlinux,kernel-release,kernel-provenance.txt,SHA256SUMS} \
  operator@kvm-host.example:/srv/firecracker-demo/
ssh operator@kvm-host.example 'cd /srv/firecracker-demo && sha256sum --strict --check SHA256SUMS'
```

On the destination, run the example from the project checkout.
The script verifies the files again before it uses them.

```bash
examples/firecracker-sandbox-demo/run.sh /srv/firecracker-demo
```

## Repeat a runtime check

Keep the verified image and kernel when only the run commands change.
Pass the same directory to `run.sh` on a KVM host.

For a hosted check, name an earlier successful build on the same branch.
The builder verifies and copies its image and kernel. It builds the programs from the current branch.
The KVM job then downloads and checks the new artifact as usual.
Leave `demo_reuse_run` empty for a fresh build from source.

```bash
gh workflow run sandbox-e2e.yaml --ref YOUR_BRANCH -f demo_only=true -f demo_reuse_run=BUILD_RUN_ID
```

## Verified hosted run

The build job starts with an empty directory and installs Python 3.12.3 and public certificates.
It creates a 512 mebibyte ext4 image and builds Linux 6.1.155.
[Build job](https://github.com/ewe-studios/ewe_platform/actions/runs/47850298465/job/146737127372) · [Download artifact](https://github.com/ewe-studios/ewe_platform/actions/runs/47850298465/artifacts/16076085194)

The separate Linux job downloads the artifact and verifies its checksums.
The command installs Firecracker 1.15.0 and starts two guests with the downloaded kernel and image.
Each guest resolves `example.com`, validates its public certificate, and receives the expected secure response.
The host reads both service replies. The second service still answers after the first guest stops.
Both guests stop cleanly. The job checks their run directories and published ports.
[Boot and network job](https://github.com/ewe-studios/ewe_platform/actions/runs/47850298465/job/146751526269)
