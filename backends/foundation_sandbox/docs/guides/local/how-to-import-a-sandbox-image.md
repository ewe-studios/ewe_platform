# Import a sandbox image

## Prerequisites

- A signed `ewe_sandbox` preview package with image import support.
- Use a build that includes [the disk sizing change](https://github.com/ewe-studios/ewe_platform/issues/2544) for `--guest-disk-size-mib`.
- A plain or gzip-compressed Linux root file system archive, or a supported Docker image.
- Enough free disk space for the compressed source, private build files, and final image.
- A Linux or Apple Silicon host to boot the image after import.
- Apple Silicon needs a signed operator with the hypervisor entitlement and private libkrun runtime.

Image import runs on the host. It writes a private fourth extended filesystem (ext4) disk and checks that disk before publication. Import does not start a guest or require `mkfs.ext4`.

## Import an archive on macOS

Run these commands on the Mac. Choose a size that fits the files and metadata.

```sh
ewe_sandbox image import tar:./rootfs.tar --guest-disk-size-mib 256 --tag imported-root
ewe_sandbox image list
ewe_sandbox image verify imported-root
```

The import publishes `imported-root` after the independent ext4 reader accepts the disk. The list shows its key, architecture, and source. Verification prints `Verified image imported-root`.

The import preserves valid fractional modification times before 1970 and past the 2038 boundary.
An invalid timestamp prevents image publication.

The same command accepts a gzip-compressed tar archive. It also accepts a Docker image when the local Docker Engine has that image.

## Choose guest disk capacity

Run these commands on the operator host. Omit the size to calculate capacity from the imported files or directory.
Install `mkfs.ext4` on the operator host before using `image create --from-dir`.

```sh
ewe_sandbox image import tar:./rootfs.tar --tag imported-auto
ewe_sandbox image create --from-dir ./rootfs --tag directory-auto
```

Automatic sizing budgets for file data, filesystem metadata, and free space.
The default reserve is 8 mebibytes (MiB). The default automatic capacity ceiling is 4,096 MiB.
A directory image is published only when the formatted filesystem has the required free space and a free inode.
A directory scan counts a symbolic link as a link and leaves its target outside the capacity calculation.

Use an explicit capacity when you expect later commands to write more data than the reserve can hold.
The older `--size-mib` option remains an alias.

```sh
ewe_sandbox image import tar:./rootfs.tar --guest-disk-size-mib 256 --tag imported-256
ewe_sandbox image build --guest-disk-size-mib 512 --tag app .
```

A build from a stored image keeps that disk's existing capacity. Import the base with enough room before building it.
Automatic sizing accounts for files available when the disk is created. It cannot predict files added by later build commands.

The [command tests](../../../tests/cli/mod.rs) cover the option and its alias.
The [import checks](../../../tests/images/import.rs) cover the reserve, capacity ceiling, and cache identity.
The [directory checks](../../../tests/images/directory.rs) read the formatted disk and check free blocks, free inodes, and symbolic links.
On Dark Tower Linux AMD64, the test leaves 35,696,640 free bytes and 10,722 free inodes with a 16 MiB reserve.

Remove the test image tags when you finish.

```sh
ewe_sandbox image rm imported-auto
ewe_sandbox image rm directory-auto
ewe_sandbox image rm imported-256
ewe_sandbox image rm app
```

## Verify a stored image

Run the checks on the operator host that stores the image. Use a tag or image key from `ewe_sandbox image list`.

| `EWE_SANDBOX_IMAGE_VERIFICATION` | What the operator checks |
| --- | --- |
| `on-change` (default) | Reads and hashes the disk on first use, after a file identity, size, or timestamp change, or when the verification record is missing. |
| `always` | Reads and hashes the disk before every use. |
| `manual` | Skips automatic disk verification. The explicit verify command and import and export integrity checks still run. |

The default can reuse a prior result when the file metadata and recorded digest match.
Matching metadata cannot prove that the bytes remain intact. Use `always` when each use needs a fresh digest.

Run an explicit check with any policy. This example uses the image from the archive import above.

```sh
EWE_SANDBOX_IMAGE_VERIFICATION=manual ewe_sandbox image verify imported-root
```

The command prints `Verified image imported-root` on success.
If the bytes differ from the recorded digest, it exits with status 125.
The error reports `artifact hash mismatch` and shows the expected and actual digests.
A failed check keeps the previous verification record.
Export checks the staged copy before it replaces the exported disk.
If this check fails, the previous export remains in place.

On Dark Tower Linux AMD64, four [verification checks](../../../tests/images/store.rs) pass.
They include repeated default cache hits, the [manual command](../../../tests/cli/entry.rs), and staged export cleanup.

Remove the test image after the check when you no longer need it.

```sh
ewe_sandbox image rm imported-root
```

## Build from a context outside the working directory

The build command writes portable guest files to a `builds` directory inside its context.
The context can use a relative or absolute path.
The image store must contain the local base image named in this example.

Run these commands on the operator host from a directory outside the build context.

```sh
mkdir -p /tmp/app-context
cat > /tmp/app-context/Sandboxfile <<'EOF'
FROM image:base
ENV APP_MODE=production
EOF
ewe_sandbox image build --tag app /tmp/app-context
ls /tmp/app-context/builds/guest.ext4 /tmp/app-context/builds/guest.json
```

The command prints `app`. The two files appear under `/tmp/app-context/builds`.
For a relative context, pass its path from the working directory, such as `app-context`.
The files then appear under `app-context/builds`.
Remove only the generated output and image when you finish.

```sh
rm -rf /tmp/app-context/builds
ewe_sandbox image rm app
```

The command-line regression test builds from both relative and absolute contexts while its file provider uses a separate working directory.
It checks that both exports stay inside the selected context.

## Build from a registry image

Use the same build command and cleanup steps on the operator host.
In the Sandboxfile, use `FROM oci:<registry>/<image>@sha256:<digest>` for an image available to the operator.
The build imports the registry layers into the local guest disk.
The simulation check serves a valid tar layer from a local test registry.
It checks that the build publishes an ext4 image and keeps the command and port from the Sandboxfile.
[Verification record](../../../../../specifications/completed/77-foundation-platform-sandbox/progress.md#registry-base-fixture-verification)

## Boot the image on Linux

Run these commands on the Linux execution host. The host needs a configured guest driver to run the image.

```sh
ewe_sandbox image import tar:./alpine-amd64-base.tar --size-mib 256 --tag imported-alpine
ewe_sandbox image verify imported-alpine
ewe_sandbox run --driver firecracker --network none --image imported-alpine -- /bin/cat /etc/alpine-release
ewe_sandbox image rm imported-alpine
```

The command prints `3.22.8` for the supplied Alpine archive. The run command starts a guest after the host builds and verifies the disk. The last command removes the image.

## Boot the image on Apple Silicon

Run these commands on an Apple Silicon Mac. Use an Alpine root file system archive.

```sh
ewe_sandbox install --driver libkrun
ewe_sandbox image import tar:./alpine-rootfs.tar --size-mib 256 --tag imported-alpine
ewe_sandbox image verify imported-alpine
ewe_sandbox run --driver libkrun --network none --image imported-alpine -- /bin/cat /etc/alpine-release
ewe_sandbox image rm imported-alpine
```

The command prints `3.22.8` for the supplied Alpine archive. The final command removes the imported image.

## Observe an import

On the operator host, use a signed preview build with image import support.
For a Docker source, make the image available in the local Docker Engine first.

```sh
ewe_sandbox image import docker:example-local --no-pull --tag observed-image
ewe_sandbox image list
ewe_sandbox image verify observed-image
ewe_sandbox image rm observed-image
```

The operator reports when all input is available and the disk build starts.
An application that embeds the importer can stop reading progress by dropping the import stream.
If the application disconnects before the Docker export ends, the host removes the partial export and its temporary Docker container.
If the application disconnects after all input is available, the host finishes the build and publishes the image.
The host can remove the temporary container before it publishes the tag.
On the same host, check `image list` until the tag appears. Then run `image verify`.
Run `image rm` only if the image was published.

Both disconnect checks passed 20 consecutive runs on Apple silicon with macOS 27.2.1 and a controlled Docker export.
The early disconnect removes the partial export and container.
The later disconnect completes the tagged disk, and the check reads an imported file from it.

Ctrl-C in the operator requests explicit cancellation. Use the next section for that workflow.

## Cancel an import and remove its files

Press Ctrl-C during import. The importer cancels the private build, waits for cleanup, removes its temporary Docker container, and publishes no image. Check the store and remove a completed image with these commands:

```sh
ewe_sandbox image list
ewe_sandbox image rm imported-root
ewe_sandbox image list
```

The last list omits `imported-root`.

## Import and run a local Docker image

Use the operator on the execution host. The host needs Docker Engine for the import
and a configured guest driver for the run. Make sure the image tag names an image
for the host architecture. Version 0.0.10 supports stored image commands.
In this example, the image includes `/bin/sh` and its stored command prints `ready`.

```sh
ewe_sandbox image import docker:example-local --no-pull --tag imported-example
ewe_sandbox image list
ewe_sandbox run --image imported-example
ewe_sandbox run --image imported-example -- /bin/sh -c 'echo override'
ewe_sandbox image rm imported-example
```

The list shows the image key, architecture, and source.
The first run prints `ready`. The explicit command takes priority and prints `override`.
The last command removes the imported image.

If the image has no stored command, supply one after `--`.
The operator reports usage status 64 and releases the sandbox if that command is missing.
Runs through a control-plane endpoint also require an explicit command.

## Keep a different default command for each local tag

On the operator host, use a preview that includes [issue 2602](https://github.com/ewe-studios/ewe_platform/issues/2602).
Use a local Docker image for the host architecture. The example uses `alpine:3.22`.
Choose unused local image tags. A configured guest driver is required for the run commands.

```sh
ewe_sandbox image import docker:alpine:3.22 --no-pull --tag command-first --guest-disk-size-mib 32 --cmd '["/bin/echo","first"]'
ewe_sandbox image import docker:alpine:3.22 --no-pull --tag command-second --guest-disk-size-mib 32 --cmd '["/bin/echo","second"]'
ewe_sandbox image list
ewe_sandbox run --image command-first
ewe_sandbox run --image command-second
ewe_sandbox run --image command-second -- /bin/echo override
ewe_sandbox image rm command-first
```

The second import reports that the image is already in the store. The list shows one disk.
The run commands print `first`, `second`, and `override`, in that order.
An explicit run command affects only that run.
Require a tag to set a different command for a disk already in the store.
An import without `--cmd` keeps the saved command when the same tag still selects the same disk.
A new tag without `--cmd` uses the stored disk default.
The removal command removes the shared disk and every tag that selects it.

Dark Tower Linux x86-64 verified both commands through separate operator invocations against the same disk.
It verified cache reuse, unchanged disk and manifest digests, and removal of all aliases.
The [image import tests](../../../tests/images/import.rs) check one export, reopened defaults, and the configured record limit.
The [command-line test](../../../tests/images/import/cli_flow.rs) uses a simulated guest.
It checks both tag defaults and an explicit override for one run, followed by the unchanged tag default.

## Import a Docker image without a default command

On Linux, use a preview operator that includes [issue 2599](https://github.com/ewe-studios/ewe_platform/issues/2599).
Version 0.0.10 lacks this fix.
Use a local Docker image with no entry point and no command.
Set `SOURCE` to its Docker name and tag. Choose an unused sandbox tag.
Choose one of the following commands for a first import.

To keep the image without a default command, run this command.

```sh
ewe_sandbox image import "docker:$SOURCE" --no-pull --tag without-command
```

To set a default command, use a program that exists in the image.

```sh
ewe_sandbox image import "docker:$SOURCE" --no-pull --tag with-override --cmd '["/usr/bin/service","--foreground"]'
```

The operator prints the selected tag. Docker exports the files from a stopped container.
The operator removes that container and keeps the source image.
Use `ewe_sandbox image list` to check the tag.
Remove the imported tag with `ewe_sandbox image rm without-command` or `ewe_sandbox image rm with-override`.

On 16 December 2026, Dark Tower Linux verifies both first imports with separate source tags and 64 MiB disks.
The first manifest has no command. The second contains the exact command from the example.
Neither import starts the temporary container.

## Run Python on Linux

Use the signed 0.0.10 operator on a Linux host with Docker and the [linked Firecracker setup](../release/how-to-run-linked-firecracker.md).
Use a local `python:3.12-slim` image for the host architecture.
Set `KERNEL` to the verified kernel path. Choose an unused sandbox image tag.

```sh
ewe_sandbox doctor --driver firecracker
ewe_sandbox image import docker:python:3.12-slim --no-pull --tag python
ewe_sandbox image list
ewe_sandbox run --driver firecracker --kernel "$KERNEL" --image python -- python3 -c 'print(1)' < /dev/null
ewe_sandbox image rm python
```

The list shows the imported image. Python prints `1` and exits with status zero.
The last command removes the sandbox image. It leaves the Docker source image in place.

On 16 December 2026, Dark Tower ran the command with a temporary Docker tag for the same Python image.
The guest printed `1`. Cleanup removed the private store, temporary tag, import container, jail and control group.
The separate operator test verifies `image rm`.

## Check archive size and file ownership on Linux

Use the Linux host and kernel from the Python check. Choose unused sandbox tags.
Use a tar archive with a 64 MiB file for the size check. Allow network access for the Alpine download.

```sh
ewe_sandbox image import tar:./large.tar --tag e2e-too-large --size-mib 32
ewe_sandbox image list
```

The signed 0.0.10 operator exits with status 125. The message identifies the 32 MiB limit.
The list contains no `e2e-too-large` image. No partial image needs removal.

```sh
ewe_sandbox image import alpine:3.22 --tag e2e-alpine
ewe_sandbox run --driver firecracker --kernel "$KERNEL" --image e2e-alpine -- /bin/sh -c 'echo ok' < /dev/null
ewe_sandbox image rm e2e-alpine
```

The guest prints `ok`. The last command removes the imported tag.

For the ownership check, set `SOURCE` to your local Docker image name and tag.
Use an image with the following files and the `stat` command.
The file `/data/f` has mode 0640. Its user and group numbers are both 1000.
The file `/bin/suidtool` has mode 4755. The leading 4 sets the user identity bit.

```sh
ewe_sandbox image import "docker:$SOURCE" --no-pull --tag e2e-owners
ewe_sandbox run --driver firecracker --kernel "$KERNEL" --image e2e-owners -- stat -c '%a %u %g' /data/f < /dev/null
ewe_sandbox run --driver firecracker --kernel "$KERNEL" --image e2e-owners -- stat -c '%a' /bin/suidtool < /dev/null
ewe_sandbox image rm e2e-owners
```

The guests print `640 1000 1000` and `4755`. The Docker source remains available.
On 16 December 2026, all three checks passed on Dark Tower Linux with the signed 0.0.10 operator.
The test removed its temporary Docker tag and preserved the existing images.
Docker must be available for the Docker import. After import, the guest can use the stored image without Docker.
The [Linux check](../../../tests/e2e_images/required-linux.sh) verifies this by running the guest with an unavailable Docker socket.

## Verification

On Apple Silicon, the operator image flow test checks import, list, local run, and removal.
It uses a fake Docker Engine and a simulated guest.
The test checks the selected disk, the explicit command, and its exit status.
The stored command test checks the imported arguments and the guest exit status.
The tar test checks local import without Docker and verifies cleanup after a missing command.
Dark Tower Linux passes all three checks at `c0d9b7abc` with a simulated guest.
The release tag and master contain the same test file.
On 16 December 2026, all three command tests and the separate importer cleanup test passed on Apple silicon.

[Operator image flow test](../../../tests/images/import/cli_flow.rs)


The focused image importer tests passed on macOS 27.2.1 with the host builder, private staging, independent ext4 read-back, cache hit, invalid archive cleanup, and Docker stream cancellation. The tests use a fake Docker Engine and do not start a guest.

On candidate `1217d48b6`, the Apple M5 imported the 143-file archive through this command:

```sh
ewe_sandbox image import tar:./archive-143.tar --size-mib 256 --tag diskimage-proof
ewe_sandbox image verify diskimage-proof
ewe_sandbox image import tar:./archive-143.tar --size-mib 256 --tag diskimage-proof
```

The first import took 44.50 seconds and published the image.
The second import reported that the image was already in the store and took 14.32 seconds.
The list recorded architecture `aarch64` and source digest
`7548bbdd3d2760890416eb4e0d8d3b0e339656424628ae2a9d975c56158e996d`.

The Apple M5, Dark Tower Linux, and Windows Server 2022 built matching fixed-capacity images on candidate `1217d48b6`.
All three images are 268,435,456 bytes and have digest
`5875cab984d20ff9c847a6f2ed95b6d5332e4ac38d01481d3aa70e1768468eac`.
Linux `e2fsck` and the independent payload checker accepted the Linux and Windows images.
They matched all 143 fixture files and their metadata.
The Windows run passed all 13 diskimage acceptance tests.

Candidate `1217d48b6` boots Alpine version `3.22.8` through libkrun on the Apple M5 and Firecracker on Dark Tower Linux.
The native builder comparison completes three runs.
The fixed-source guest baseline at revision `00b57f359` completes three imports with the five-second unpack call limit.
Each guest image passes the filesystem and payload checks.
The [disk image verification record](../../../../../.workbenches/foundation-diskimage/verification.md) lists the source-built binary, timings, and results.
The `RUN` step in a Sandboxfile still runs inside an isolated guest.
