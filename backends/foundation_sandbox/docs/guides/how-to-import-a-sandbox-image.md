# Import a sandbox image

## Prerequisites

- A signed `ewe_sandbox` preview package with image import support.
- A plain or gzip-compressed Linux root file system archive, or a supported Docker image.
- Enough free disk space for the compressed source, private build files, and final image.
- A Linux or Apple Silicon host to boot the image after import.

Image import runs on the host. It writes a private fourth extended filesystem (ext4) disk and checks that disk before publication. Import does not start a guest or require `mkfs.ext4`.

## Import an archive on macOS

Run these commands on the Mac. Choose a size that fits the files and metadata.

```sh
ewe_sandbox image import tar:./rootfs.tar --size-mib 256 --tag imported-root
ewe_sandbox image list
ewe_sandbox image verify imported-root
```

The import publishes `imported-root` after the independent ext4 reader accepts the disk. The list shows its key, architecture, and source. Verification prints `Verified image imported-root`.

The same command accepts a gzip-compressed tar archive. It also accepts a Docker image when the local Docker Engine has that image.

## Boot the image on Linux

Run these commands on the Linux execution host. The host needs a configured guest driver to run the image.

```sh
ewe_sandbox image import docker:alpine:3.22 --no-pull --size-mib 64 --tag imported-alpine
ewe_sandbox image verify imported-alpine
ewe_sandbox run --driver firecracker --network none --image imported-alpine -- /bin/cat /etc/alpine-release
ewe_sandbox image rm imported-alpine
```

The command prints the Alpine release. The run command starts a guest after the host builds and verifies the disk. The last command removes the image.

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

Real Linux and macOS guest boots, Windows output comparison, and the release performance comparison remain pending for this integration revision. The `RUN` step in a Sandboxfile still runs inside an isolated guest.
