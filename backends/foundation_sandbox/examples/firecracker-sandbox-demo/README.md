# Firecracker command-line demo

See the [operator how-to](../../docs/guides/local/how-to-run-guests-with-a-selected-kernel.md) for direct commands and expected results.

Build a Linux kernel and a guest image, then run two Firecracker guests with `agent_sandbox`.
Each guest runs its own Python web service. The host reaches both services while they run.
Each guest also resolves and reaches an external HTTPS endpoint.

## Start with a release

Use an x86-64 Ubuntu Linux host with KVM access to run the example. From the
repository root, install a matching official release with its checksum.
The downloader needs Bash, curl and Python 3.

```bash
scripts/sandbox/install-release.sh
export PATH="$HOME/.local/bin:$PATH"
agent_sandbox --help
```

To choose a release, pass its exact GitHub tag with `--tag`. Without a tag, the
script looks for the newest stable release that has both x86-64 Linux assets.
If GitHub Releases has no matching sandbox archive and checksum yet, use the
[source build](#build-the-host-and-guest-programs) or a
[verified CI bundle](#retrieve-a-hosted-build). A bundle already contains the
built image and kernel. Run `run.sh` directly on it.

### Build the image and kernel from the release

Install the Ubuntu build tools on the build host. The Linux source and Ubuntu
packages come from the network.

```bash
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  bc bison build-essential ca-certificates curl debootstrap e2fsprogs \
  flex libelf-dev libssl-dev ubuntu-keyring wget xz-utils

artifact_dir=$(mktemp -d /tmp/firecracker-demo-artifacts.XXXXXX)
backends/foundation_sandbox/examples/firecracker-sandbox-demo/build.sh "$artifact_dir"
(cd "$artifact_dir" && sha256sum --strict --check SHA256SUMS)
```

`build.sh` uses the installed `agent_sandbox` to make an ext4 image from an
empty Ubuntu root tree populated with Python and public certificates. It then
builds the guest kernel from the verified source and configuration. This path
uses no Cargo compilation or Protocol Buffers compiler. The bundle contains the
host command. The packaged command contains the static Linux guest.

### Boot both guests

On the execution host, run as a user that can open `/dev/kvm` and `/dev/net/tun`
for reading and writing. KVM means Kernel-based Virtual Machine. TUN is the
kernel device used by the network helper. Check that the user can create a user
and network namespace.

```bash
test -r /dev/kvm && test -w /dev/kvm
test -r /dev/net/tun && test -w /dev/net/tun
unshare -Urn true
backends/foundation_sandbox/examples/firecracker-sandbox-demo/run.sh "$artifact_dir"
```

The run script verifies the bundle again. `agent_sandbox install --driver
firecracker` installs the pinned Firecracker executable and extracts the
embedded guest into the run's cache. The script boots the two guests as the
current user and checks their services, public secure reachability and cleanup.

## Build the host and guest programs

Use this source recipe for development or CI. To build the full bundle from source,
run `backends/foundation_sandbox/examples/firecracker-sandbox-demo/build.sh --source "$artifact_dir"` after
setting up the compiler and Linux build tools.

If the AMD64 Ubuntu build host already has the updated command and Rust toolchain,
run `agent_sandbox install --driver firecracker --build-tools` to select its build tools.

Run these commands from the repository root on x86-64 Linux.
Install the pinned Rust toolchain and the Protocol Buffers compiler (`protoc`) on this build machine.
The [Connect build script](../../../foundation_connectrpc/build.rs) always uses the compiler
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
sudo install -m 0644 backends/foundation_sandbox/examples/firecracker-sandbox-demo/{server,check_internet}.py \
  "$stage/root/opt/firecracker-demo/"
sudo chroot "$stage/root" /usr/bin/dpkg-query -W python3 ca-certificates
sudo chroot "$stage/root" /usr/bin/python3 --version

image_key=$(sudo env EWE_SANDBOX_CACHE_DIR="$stage/cache" "$artifact_dir/agent_sandbox" \
  image create --from-dir "$stage/root" --size-mib 512)
sudo cp --sparse=always "$stage/cache/images/store/$image_key/rootfs.ext4" "$artifact_dir/rootfs.ext4"
sudo chown "$(id -u):$(id -g)" "$artifact_dir/rootfs.ext4"

backends/foundation_sandbox/examples/firecracker-sandbox-demo/kernel/build.sh "$artifact_dir"
(
  cd "$artifact_dir"
  sha256sum agent_sandbox agent_sandbox-x86_64 rootfs.ext4 vmlinux kernel-release \
    kernel-provenance.txt > SHA256SUMS
  sha256sum --strict --check SHA256SUMS
)
```

The [kernel build](kernel/) verifies the pinned Linux source and configuration, then compiles `vmlinux`.
The image and kernel are in the same directory. The run passes the kernel as
`--kernel "$artifact_dir/vmlinux"`. It uses this built file directly. The
`KERNEL` directive in a Sandboxfile instead records a named kernel from the
artifact manifest. It does not compile Linux or add a kernel file to the image.
An explicit `--kernel` or `--kernel-name` takes precedence over a stored image's
kernel setting.

## Build the Python guest with a Sandboxfile

Use this path if you want a repeatable image definition and an image tag.
The main walkthrough uses `image create --from-dir` to show that a prepared
directory needs no definition. Neither image path installs host Firecracker.
Run `agent_sandbox install --driver firecracker` first on the KVM host.

From the repository root, prepare a Python base image and a fresh image cache.
Use the Ubuntu tools from the release walkthrough. Give the execution user
ownership of the new cache after the formatter has read the root-owned files.

```bash
cli=$(command -v agent_sandbox)
build=$(mktemp -d /tmp/ewe-fc-sandboxfile.XXXXXX)
export EWE_SANDBOX_CACHE_DIR="$build/cache"
export EWE_SANDBOX_STATE_DIR="$build/state"
export EWE_SANDBOX_DRIVERS=firecracker
agent_sandbox install --driver firecracker
sudo debootstrap --variant=minbase --include=python3,ca-certificates \
  --keyring=/usr/share/keyrings/ubuntu-archive-keyring.gpg \
  noble "$build/root" https://archive.ubuntu.com/ubuntu/
sudo install -d -m 0755 "$build/root/opt/firecracker-demo"
sudo env EWE_SANDBOX_CACHE_DIR="$EWE_SANDBOX_CACHE_DIR" "$cli" \
  image create --from-dir "$build/root" --size-mib 512 --tag firecracker-python-base
sudo chown -R "$(id -u):$(id -g)" "$EWE_SANDBOX_CACHE_DIR"

cat > "$build/Sandboxfile" <<'SANDBOXFILE'
FROM image:firecracker-python-base
KERNEL firecracker-kernel-x86_64
ADD --mode 0644 server.py /opt/firecracker-demo/server.py
ADD --mode 0644 check_internet.py /opt/firecracker-demo/check_internet.py
CMD ["/usr/bin/python3", "/opt/firecracker-demo/server.py", "firecracker", "8080"]
SANDBOXFILE
agent_sandbox image build -f "$build/Sandboxfile" --tag firecracker-python \
  backends/foundation_sandbox/examples/firecracker-sandbox-demo
agent_sandbox run --driver firecracker --image firecracker-python \
  -- /usr/bin/python3 --version
```

The builder needs a usable driver with a writable guest root. Its `ADD` steps
start build guests and copy files from the local context. The build uses the named x86-64 kernel from the artifact manifest. It needs access to that
artifact or an existing verified cache. This image stores the example service
command as metadata. The command-line `run` still requires a program after
`--`. Pass one explicitly as above. To boot the resulting image with a
locally built kernel, add `--kernel "$artifact_dir/vmlinux"` before `--`.

## Start the control plane and two guests

The control plane keeps its state in a new directory.
The two guests both listen on guest port 8080. Each gets a separate host port on the loopback interface.
The guests send their DNS queries through the first IPv4 resolver in the host configuration.

```bash
(cd "$artifact_dir" && sha256sum --strict --check SHA256SUMS)
cli="$artifact_dir/agent_sandbox"
unset EWE_SANDBOX_SLAVE
export EWE_FIRECRACKER_NET="$cli"
chmod u+x "$cli"
if grep -Eq '^[[:xdigit:]]{64}  agent_sandbox-x86_64$' "$artifact_dir/SHA256SUMS"; then
  export EWE_SANDBOX_SLAVE="$artifact_dir/agent_sandbox-x86_64"
  chmod u+x "$EWE_SANDBOX_SLAVE"
fi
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

probe=$(cat backends/foundation_sandbox/examples/firecracker-sandbox-demo/check_service.py)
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

## Build and run from source with the scripts

From the repository root, pass an empty directory to the build script.

```bash
artifact_dir=$(mktemp -d /tmp/firecracker-demo-artifacts.XXXXXX)
backends/foundation_sandbox/examples/firecracker-sandbox-demo/build.sh --source "$artifact_dir"
backends/foundation_sandbox/examples/firecracker-sandbox-demo/run.sh "$artifact_dir"
```

## Retrieve a hosted build

The [Sandbox E2E workflow](../../../../.github/workflows/sandbox-e2e.yaml) uses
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
backends/foundation_sandbox/examples/firecracker-sandbox-demo/run.sh "$download_dir"
```

## Upload your local build to another host

Use an empty writable directory on an x86-64 Linux KVM host you control.
Replace the example host and directory with your destination.
The destination needs the run host access described above and a checkout of this project.
The run script installs Firecracker in its cache.

```bash
files=(agent_sandbox rootfs.ext4 vmlinux kernel-release kernel-provenance.txt SHA256SUMS)
if grep -Eq '^[[:xdigit:]]{64}  agent_sandbox-x86_64$' "$artifact_dir/SHA256SUMS"; then
  files+=(agent_sandbox-x86_64)
fi
(cd "$artifact_dir" && scp -p "${files[@]}" operator@kvm-host.example:/srv/firecracker-demo/)
ssh operator@kvm-host.example 'cd /srv/firecracker-demo && sha256sum --strict --check SHA256SUMS'
```

On the destination, run the example from the project checkout.
The script verifies the files again before it uses them.

```bash
backends/foundation_sandbox/examples/firecracker-sandbox-demo/run.sh /srv/firecracker-demo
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
