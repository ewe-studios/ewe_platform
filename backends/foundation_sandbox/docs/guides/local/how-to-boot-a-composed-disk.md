# Boot a disk built from archive layers

Use a checkout that contains the `foundation_diskimage` preview example.
On the execution host, install `ewe_sandbox` and the runtime assets for its driver.
Use [staged installation](../release/how-to-install-staged-release-artifacts.md) to prepare these assets.

Give the builder a Linux userland archive for the execution host's architecture.
Use a userland archive that contains `/workspace`, `/run`, and `/tmp`.
Prepare the [143-file comparison archive](../../../../../.workbenches/foundation-diskimage/RELEASE.md).
Install the fourth extended filesystem (ext4) tools for the read-only image check.

## Build the image

On Linux or macOS, run these commands from the checkout.
Replace the two archive paths with the files you prepared.

```sh
cargo run --locked --profile uat -p foundation_diskimage --example build_image -- \
  ./rootfs.ext4 256 ./alpine-with-workspace.tar ./archive-143.tar
e2fsck -f -n ./rootfs.ext4
```

The example builds the image and runs the filesystem check before publication.
It prints a 268,435,456-byte capacity and the image digest.
The second command checks the published disk.

## Boot on Apple Silicon

On Apple Silicon macOS, use the matching Arm64 archives and the staged libkrun runtime.

```sh
ewe_sandbox run --driver libkrun --rootfs "$PWD/rootfs.ext4" --read-only -- \
  /bin/sh -ec 'uname -m; stat -c "%u:%g %a %s" /usr/local/share/import-proof/block-000; sha256sum /usr/local/share/import-proof/block-000'
```

The guest prints `aarch64`, `0:0 644 1048576`, and the fixture checksum.
The Apple M5 preview check starts the guest, reads the expected owner and mode, and matches the checksum.

## Boot on Linux

On an AMD64 Linux execution host, use the matching AMD64 archives and Firecracker assets.
Use the configured Firecracker kernel or supply the staged kernel path.

```sh
ewe_sandbox run --driver firecracker --rootfs "$PWD/rootfs.ext4" --read-only -- \
  /bin/sh -ec 'uname -m; stat -c "%u:%g %a %s" /usr/local/share/import-proof/block-000; sha256sum /usr/local/share/import-proof/block-000'
```

The guest prints `x86_64`, `0:0 644 1048576`, and the fixture checksum.
Dark Tower Linux runs the check with Firecracker 1.18.0 on disks from Linux and Windows.

The expected Secure Hash Algorithm 256-bit (SHA-256) checksum is
`0d8e8aaf6691eb643a9f9348b7a9bfcafe6595d5965e2cee1fa71acf01cbce44`.

## Cross-platform check on candidate 1217d48b6

The Apple M5, Dark Tower Linux, and Dark Tower Windows used the same source revision and the 143-file archive.
The Apple M5 and Windows Server 2022 pass all 13 `foundation_diskimage` acceptance tests.
The Linux and Windows fixed-capacity images have the same 256 MiB size and digest:
`5875cab984d20ff9c847a6f2ed95b6d5332e4ac38d01481d3aa70e1768468eac`.
The Mac image has the same digest.

Linux `e2fsck -f -n` and the independent payload checker accept the Linux and Windows images.
The checker finds all 143 files and matches each file's contents and metadata.
The Windows test uses `EWE_DISKIMAGE_E2FSCK=reader` before Linux checks its output.
The Mac host uses the native reader because it has no `e2fsck` command.

The exact Windows logs and images are in the assigned Dark Tower lane under
`windows/task02win1217d48/`.
The matching Linux output is in `linux/task02win1217d48/`.
The recorded Windows run also checks automatic sizing and a layered boot image.

The production import guide records the same candidate's Mac import and cache check.
The same candidate boots Alpine 3.22.8 through libkrun on the Apple M5 and Firecracker on Dark Tower Linux.
The boot receipts are recorded in the [disk image verification record](../../../../../.workbenches/foundation-diskimage/verification.md).

## Clean up

The `run` command stops the guest when its program exits.
On the execution host, remove `rootfs.ext4` when you finish with the disk.

See the [native image check](../../../../../.workbenches/foundation-diskimage/stories/01-build-image/checks/01-native-image/check.md)
for cross-platform and guest-extraction verification.
