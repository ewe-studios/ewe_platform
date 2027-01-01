# How to run guests with a selected kernel

Use matching preview host and guest programs for a custom kernel and a Sandboxfile `ADD` build.
Use an AMD64 Linux execution host for the guest boot procedures.
Prepare the required kernel and guest files before you start a sandbox.

## Start a Firecracker Python guest

Use the [Firecracker demo recipes](../../../examples/firecracker-sandbox-demo/README.md) to prepare `vmlinux` and `rootfs.ext4`.
Run from the directory that contains these two files.

To run a downloaded demo bundle on the Linux host, use the documented `run.sh` command.
The script checks the bundle, creates private local storage, and copies the verified image and kernel into that storage.
Dark Tower Linux passes this check with the guest and kernel from hosted run `49619129534`.
Both guests report kernel `6.1.155`, reach the public test endpoint, and return distinct service replies.
The script stops both guests and verifies removal of their run directories and published ports.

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

On the Linux host, use the [agent demo recipes](../../../examples/sandbox-agent-demo/README.md) from a clean checkout.
Install Docker and the Linux kernel build tools. On Ubuntu, install `libseccomp-dev` for the linked operator.
Enable read and write access to `/dev/kvm`.
The preview build uses the committed source for the Docker images.
The disk build needs administrator access because it starts a jailed virtual machine to add files.

```sh
cd backends/foundation_sandbox/examples/sandbox-agent-demo
./build.sh
```

Use the [linked Firecracker guide](../release/how-to-run-linked-firecracker.md) to configure the protected host operator and its control group.
Use the matching `builds/tools/ewe_sandbox` as the operator in that protected location.
Keep the separate guest program available on the host.
The guest returns predictable replies without a model account.

```sh
export EWE_SANDBOX_SLAVE="$PWD/builds/tools/ewe_sandbox_slave"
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
On 16 December 2026, Dark Tower verified the rebuilt operator, guest program and disk with a previously verified Linux 6.1.155 kernel.
Both Firecracker agents streamed replies. The second agent answered again after the first stopped.
The operator removed both run directories. The original disk checksum stayed the same.
The same disk passes the two-agent check with libkrun 1.19.8 on Fedora 44 and Linux 6.12.62.
The second agent completes another turn after the first stops. Both guests leave the original disk unchanged.
These runs reuse verified kernels. Fresh kernel builds need a separate check.
It waits for the managed control plane to answer `list` before starting either guest.
A local operator fixture verifies that a delayed or unresponsive control plane cannot trigger an early Create.

## Record a kernel name for a local image

Use a preview operator with the metadata build fix and a `mkfs.ext4` formatter on the host command path.
Run in a new directory on the host. This build can run on an Apple Silicon Mac without a guest driver.

```sh
mkdir rootfs
printf 'sandbox\n' > rootfs/hello.txt
ewe_sandbox image create --from-dir rootfs --guest-disk-size-mib 16 --tag local-base
cat > Sandboxfile <<'EOF'
FROM image:local-base
KERNEL packet-capture
EOF
ewe_sandbox image build --guest-disk-size-mib 16 --tag local-meta .
ewe_sandbox image list
```

`--guest-disk-size-mib` sets the capacity in mebibytes. The older `--size-mib` spelling still works.
Omit the option to size a fresh image from its input. A build from a stored image keeps that disk's capacity.
The build prints `local-meta`. The list shows the new image key and its Sandboxfile source.
The `builds` directory contains `guest.ext4`, `guest.json`, and `guest.sha256`.
The manifest names `packet-capture`. Install that kernel before booting an image that uses it.
On 16 December 2026, Dark Tower passed nine kernel checks.
The operator resolves the local name and rejects changed kernel bytes. The default still selects the pinned kernel.

```sh
ewe_sandbox image rm local-meta
ewe_sandbox image rm local-base
ewe_sandbox image list
```

The list omits both images. Remove the example directory when you finish with the exported files.
On an Apple M5, the preview build passes this sequence with no registered driver.
The check verifies the checksum, file contents, file system, and image cleanup. [Worker check record](../../../../../.workbenches/sandbox-agent-closure/workers/import_1637/progress.md#sandboxfile-metadata-and-error-messages)
On Dark Tower Linux, a separate offline build checks both automatic sizing and an exact 32 MiB override. [Build capacity check](../../../tests/cli/mod.rs)

## Build a sandbox image from a local Docker image

Use a Linux execution host with a ready Firecracker driver and a matching installed guest and kernel.
The image must already exist in the host Docker store.
Use a new working directory as the build context.

```sh
cat > Sandboxfile <<'EOF'
FROM docker:local-demo:base
EOF
ewe_sandbox image build --no-cache --tag local-docker-image .
ewe_sandbox image list
```

Replace `local-demo:base` with your Docker image name and tag.
The build prints `local-docker-image` and writes the portable guest disk, manifest, and checksum to `builds`.
Run from the context directory so the output stays inside the build workspace.
Dark Tower verifies the workflow with its staged AMD64 operator, Firecracker 1.18.0, and a local 251,666,944-byte Docker export.
The cold build takes 143.14 seconds. The read-only ext4 check passes. [Native replay](https://github.com/ewe-studios/ewe_platform/issues/1685)

Remove the sandbox image when you finish. The original Docker image remains in Docker.

```sh
ewe_sandbox image rm local-docker-image
```

Remove the three portable files in `builds` when you no longer need the export.

## Cancel a build from Rust

Use a preview build with `BuildStream` cancellation support.
On the execution host, drop the stream from `ImageBuilder::build_with_progress` to cancel your build.
The builder stops active guest work and removes the current work disk.
The image cache keeps snapshots from completed steps.
The [blocked command test](../../../tests/sandboxfile/sim.rs) verifies cleanup on Linux Arm64 and Apple Silicon.

## Start a named sandbox on a remote host

With `ewe_sandbox create --kernel PATH`, the client sends the pathname without the file bytes.
The execution host resolves that path on its own filesystem.
For the catalog workflow, enroll the host and [install the staged catalog](../release/how-to-install-staged-release-artifacts.md) there.
In the client terminal, replace `baremetal` with the saved host name.

```sh
ewe_sandbox create --host baremetal --name alpine-demo --driver firecracker \
  --image ewe/alpine:3.22.8 --kernel-name ewe/linux-kernel:6.1.155
ewe_sandbox exec --host baremetal --name alpine-demo -- /bin/uname -r
ewe_sandbox stop --host baremetal --name alpine-demo
```

The guest reports kernel `6.1.155`. This example uses the verified preview catalog.
Guest file uploads write into an already running sandbox.
[Project deployment](../../../../../specifications/completed/100-sandbox-hosts-and-deployment/features/04-project-deployment/feature.md)
plans one transfer of a client-local kernel and matching guest disk.
The planned path supports any authenticated client, including another control plane through the public library.
The client streams the files. The execution host verifies and stores them before it boots the guest.
That transfer is pending.

See the [release and build acceptance record](../README.md#release-and-builds) for the scope of each proof.

## Published package check

The Linux AMD64 v0.0.9 package verifies against its published and internal checksums.
On Dark Tower, the installed operator creates an Alpine base with `image create`.
`image build` adds the marker and commits the output image.
The test uses the host's local developer policy and passes `--unjailed` to build and run.
The guest prints the marker text and stops. The test removes both image tags.
[Released ADD issue](https://github.com/ewe-studios/ewe_platform/issues/1666)

The linked preview uses a private writable disk lease for the default jail.
See [how to import on a linked Firecracker host](how-to-import-a-sandbox-image.md#import-on-a-linked-firecracker-host).
