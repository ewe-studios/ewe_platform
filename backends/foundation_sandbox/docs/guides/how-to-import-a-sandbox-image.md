# Import a sandbox image

## Prerequisites

- An Apple Silicon Mac with hardware virtualization support.
- A signed `ewe_sandbox` preview package with private libkrun firmware and its matching `ewe_sandbox_slave` guest.
- The `mkfs.ext4` formatter on the Mac. Run `brew install e2fsprogs` and add `$(brew --prefix e2fsprogs)/sbin` to the command path. [Homebrew formula](https://formulae.brew.sh/formula/e2fsprogs)
- An uncompressed tar archive of a Linux root file system. This example uses `rootfs.tar`.

## Import the archive on the Mac

Run these commands on the Mac. Use a disk size that fits the extracted files and file system metadata.

```sh
ewe_sandbox install
ewe_sandbox image import tar:./rootfs.tar --size-mib 256 --tag imported-root
ewe_sandbox image list
```

The installer selects libkrun on Apple Silicon.
The import reports how many bytes it reads, commits the image, and prints `imported-root`.
The list shows the image key, processor architecture, and tar source.

## Remove the imported image on the Mac

Stop any sandbox that uses the image. Run these commands on the Mac.

```sh
ewe_sandbox image rm imported-root
ewe_sandbox image list
```

The list omits the removed image. The import stops its temporary guest when it ends.

## Import on a linked Firecracker host

Use a Linux execution host with KVM and a staged operator that includes the linked Firecracker jail.
Ask the host administrator to configure the protected jail and reserve its non-root identity range.
See the [staged package guide](how-to-install-staged-release-artifacts.md).
For the Docker example, keep an Alpine 3.22 image in the host's Docker image cache.

Run these commands on the Linux execution host.

```sh
ewe_sandbox install --driver firecracker
ewe_sandbox image import docker:alpine:3.22 --no-pull --size-mib 64 --tag imported-alpine
ewe_sandbox image list
ewe_sandbox run --driver firecracker --network none --image imported-alpine -- /bin/cat /etc/alpine-release
ewe_sandbox image rm imported-alpine
```

The guest prints the Alpine version, then stops. The final command removes the imported image.
Press Ctrl-C during import to request cancellation. The command waits for the temporary guest and disk cleanup.

## Verify a stored image

On the execution host, use a tag or the image key from `ewe_sandbox image list`.

```sh
ewe_sandbox image verify imported-root
```

The command prints `Verified image imported-root` on success. A corrupt disk returns a nonzero status and reports the size or hash mismatch.

The execution host uses `EWE_SANDBOX_IMAGE_VERIFICATION=on-change` by default.
It reads the full disk on the first use without a trusted receipt, or after the file identity, size, or timestamps change.
A matching receipt confirms those attributes only. It cannot prove that the current bytes are intact.
Set the host variable to `always` to read the full disk before every use.
Set it to `manual` to check only when you run `image verify`. Import and portable export retain their integrity checks.

## Verification

An Apple M5 on macOS 27.2.1 uses the signed operator package and its embedded Arm64 guest.
The 150,026,240-byte replay archive imports successfully in three fresh image stores.
The check compares all 143 file hashes, modes, and owners against the archive.
It also checks the file system, lists the image, and removes it.
The two- and sixteen-mebibyte controls also pass. A truncated archive returns an error and leaves no work image. [Import proof record](../../../../.workbenches/sandbox-agent-closure/workers/import_1637/progress.md)

The linked preview passes on Dark Tower with Linux AMD64 and Firecracker 1.18.0.
The archive import boots and returns the exact marker file. The Docker import boots and reports Alpine 3.22.8.
The monitor runs with the reserved non-root identity while it fills its private mode-0600 disk.
A startup failure and an interrupted import restore the disk owner and release the guest resources.
The protected Sandboxfile build still adds and reads its test file.
[Verification record](../../../../specifications/77-foundation-platform-sandbox/progress.md#private-writable-disk-for-jailed-import)
