---
id: native-image
trigger: after-story
order: 01
severity: high
---

# Check the native image and boot it

The build must produce the expected Linux file tree on all three hosts.
The two Linux guest drivers must boot a compatible disk.

Run this command on Apple Silicon macOS and native Linux and Windows:

```sh
cargo test --locked --profile uat -p foundation_diskimage
```

Expect ten acceptance tests and exit code zero.
Use [the boot guide](../../../../../../backends/foundation_sandbox/docs/guides/local/how-to-boot-a-composed-disk.md)
for the independent filesystem check and each live guest boot.

On Linux and macOS, compare both paths with the same input and capacity.
Use a fresh local image store for each import.

```sh
cargo build --locked --profile uat -p foundation_diskimage --example build_image
target/uat/examples/build_image ./rootfs.ext4 256 ./archive-143.tar
ewe_sandbox image import "tar:$PWD/archive-143.tar" --size-mib 256 --tag diskimage-proof
e2fsck -f -n ./rootfs.ext4
python3 .workbenches/foundation-diskimage/tools/verify_payload.py ./archive-143.tar ./rootfs.ext4 .
```

Inspect the imported image through its manifest and check its disk with `e2fsck -f -n`.
Use the [comparison record](../../../../RELEASE.md) for the fixture checksum and measurements.
On Windows, set `EWE_DISKIMAGE_E2FSCK=reader` to check the root entries with the native reader.
Check the resulting disk with `e2fsck -f -n` on Linux.

Return the exact revision, machine, commands, exit codes, image digests, and timing.
Record a failure or a missing run for any absent result.
