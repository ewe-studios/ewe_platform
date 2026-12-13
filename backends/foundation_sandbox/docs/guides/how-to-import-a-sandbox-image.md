# Import a sandbox image

## Prerequisites

- A signed `ewe_sandbox` preview package with image import support.
- A plain or gzip-compressed Linux root file system archive, or a supported Docker image.
- Enough free disk space for the compressed source, private build files, and final image.
- A Linux or Apple Silicon host to boot the image after import.
- Apple Silicon needs a signed operator with the hypervisor entitlement and private libkrun runtime.

Image import runs on the host. It writes a private fourth extended filesystem (ext4) disk and checks that disk before publication. Import does not start a guest or require `mkfs.ext4`.

## Import an archive on macOS

Run these commands on the Mac. Choose a size that fits the files and metadata.

```sh
ewe_sandbox image import tar:./rootfs.tar --size-mib 256 --tag imported-root
ewe_sandbox image list
ewe_sandbox image verify imported-root
```

The import publishes `imported-root` after the independent ext4 reader accepts the disk. The list shows its key, architecture, and source. Verification prints `Verified image imported-root`.

The import preserves valid fractional modification times before 1970 and past the 2038 boundary.
An invalid timestamp prevents image publication.

The same command accepts a gzip-compressed tar archive. It also accepts a Docker image when the local Docker Engine has that image.

## Build from a context outside the working directory

The build command writes portable guest files to a `builds` directory inside its context.
The context can use a relative or absolute path.
The image store must contain the base image named by the `FROM` step.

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

## Cancel an import and remove its files

Press Ctrl-C during import. The importer cancels the private build, waits for cleanup, removes its temporary Docker container, and publishes no image. Check the store and remove a completed image with these commands:

```sh
ewe_sandbox image list
ewe_sandbox image rm imported-root
ewe_sandbox image list
```

The last list omits `imported-root`.

## Verification

The focused image importer tests passed on macOS 27.2.1 with the host builder, private staging, independent ext4 read-back, cache hit, invalid archive cleanup, and Docker stream cancellation. The tests use a fake Docker Engine and do not start a guest.

The Apple Silicon Mac proof at candidate `dec946bd0` verified an imported image, booted it with libkrun, and printed the Alpine release.
The Dark Tower Linux proof at candidate `eb8ee827c` imported a 256 MiB Alpine archive, passed all five `e2fsck` checks, verified the image independently, and booted it with Firecracker 1.18.0. The guest printed `3.22.8` and exited in three seconds. The image, jail, and control group were removed after the boot.
Windows output comparison and release performance comparison remain pending for this integration revision.
The `RUN` step in a Sandboxfile still runs inside an isolated guest.
