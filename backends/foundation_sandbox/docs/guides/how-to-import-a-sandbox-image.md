# Import a tar archive as a sandbox image on Apple Silicon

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

## Verification

An Apple M5 on macOS 27.2.1 uses the signed operator package and its embedded Arm64 guest.
The 150,026,240-byte replay archive imports successfully in three fresh image stores.
The check compares all 143 file hashes, modes, and owners against the archive.
It also checks the file system, lists the image, and removes it.
The two- and sixteen-mebibyte controls also pass. A truncated archive returns an error and leaves no work image. [Import proof record](../../../../.workbenches/sandbox-agent-closure/workers/import_1637/progress.md)
