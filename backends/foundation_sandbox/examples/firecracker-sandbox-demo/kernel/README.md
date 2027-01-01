# Build the Firecracker guest kernel

See the [operator how-to](../../../docs/guides/local/how-to-run-guests-with-a-selected-kernel.md) for direct commands and expected results.

## Build a named kernel

Use an x86-64 Linux host. Install the host release that includes `agent_sandbox kernel build`.
Install Bash, GNU Make, GCC, binutils, Python 3.12 or later, bison, flex, and bc.
Install the ELF and OpenSSL development headers for the Linux build.
On Ubuntu, use `build-essential binutils python3 bison flex bc libelf-dev libssl-dev`.

Copy [Kernelfile](Kernelfile) and [packet-capture.config](packet-capture.config) to a writable directory.
Keep the configuration file next to the recipe.
Run the build from that directory.

```sh
agent_sandbox kernel build --file Kernelfile --tag packet-capture
```

The checked source alias is `linux:6.1.155`.
For a different source, use its complete Hypertext Transfer Protocol Secure (HTTPS) archive address.
The command reads the address as written.

```dockerfile
FROM "https://cdn.kernel.org/pub/linux/kernel/v6.x/linux-6.1.155.tar.xz" WITH_SHA c29387aeee085fbcbd91236224b9df805063bac43615e75cea2c6b29604a5c73
PROFILE firecracker/x86_64
CONFIG ./packet-capture.config
```

`WITH_SHA` checks the Secure Hash Algorithm 256 (SHA-256) digest of the compressed archive.
A new address without `WITH_SHA` trusts the first successful download.
A source archive contains build code. Use a source you trust.
The build writes `Kernelfile.lock` next to the recipe.
Keep it with the recipe. To change a locked input, review the change and create a new recipe or remove its lock before building.

The command prints the kernel digest and path.
The cache entry contains `vmlinux`, `resolved.config`, `kernel-release`, and `build.json`.
The build record includes the compiler version and the input and output digests.
A failed build preserves an existing tag.

Name the tag in the image recipe.

```dockerfile
FROM image:my-base-image
KERNEL packet-capture
```

Build the image and start Firecracker on the host that has the kernel cache.

```sh
agent_sandbox image build --file Sandboxfile --tag packet-capture-image
agent_sandbox run --driver firecracker --image packet-capture-image -- /usr/bin/uname -r
```

An explicit `--kernel` path takes precedence over the image setting.
For a named local kernel, the sandbox driver writes `kernel.sha256` in the guest state directory.
The usual [demo build](../build.sh) still supports the previously released host command.
Set `EWE_DEMO_NAMED_KERNEL=1` to build and check the named kernel with a host command that supports it.

## Build a loose kernel file

Run the build on a Linux x86-64 host. On Ubuntu, install the build tools.

```sh
sudo apt-get update
sudo apt-get install build-essential bc bison flex libelf-dev libssl-dev curl xz-utils ca-certificates
backends/foundation_sandbox/examples/firecracker-sandbox-demo/kernel/build.sh "$PWD/artifacts/firecracker"
```

Use `JOBS=4` to limit the number of parallel compiler jobs. For a Linux Arm64
host, also install `gcc-x86-64-linux-gnu` and set `CROSS_COMPILE=x86_64-linux-gnu-`.
This cross build produces the same guest architecture.

The build writes the following files in the directory you give it.

| File | Content |
| --- | --- |
| `vmlinux` | The x86-64 kernel in Executable and Linkable Format (ELF). |
| `kernel-release` | The Linux release that the kernel reports. |
| `kernel-provenance.txt` | The source and configuration digests, compiler version, and output checksums. |

To check the two output files after a transfer, run the checksum tool from the
output directory.

```sh
cd artifacts/firecracker
grep -E '  (vmlinux|kernel-release)$' kernel-provenance.txt | sha256sum --check --strict
```

The build pins upstream Linux 6.1.155, the release used by the platform's
Firecracker fixture. It checks both downloaded inputs with the Secure Hash
Algorithm 256 (SHA-256) before it reads the source archive.
[Linux checksum index](https://cdn.kernel.org/pub/linux/kernel/v6.x/sha256sums.asc) · [Platform fixture](../../../src/native/artifacts/manifest.rs)

The guest configuration starts from Firecracker 1.15.0. The build enables
Peripheral Component Interconnect (PCI), the driver for Virtio over PCI, and
command-line registration of memory-mapped input and output devices.
It builds the drivers for the root disk, serial console, network, and virtual
sockets into the kernel. It also verifies OverlayFS, tmpfs, and Internet Protocol networking. The sandbox driver supplies an uncompressed
`newc` archive as its initial memory file system. The build also verifies
support for gzip-compressed archives. [Pinned Firecracker configuration](https://github.com/firecracker-microvm/firecracker/blob/7db02adc28eaeb5f54a0d4a8c312e7e9954070b6/resources/guest_configs/microvm-kernel-ci-x86_64-6.1.config)

## Source verification and compiler commands

The build script checks these two input files before it extracts Linux or
uses the Firecracker configuration.

```sh
printf '%s  %s\n' \
  c29387aeee085fbcbd91236224b9df805063bac43615e75cea2c6b29604a5c73 linux-6.1.155.tar.xz \
  391d8d498f89e56b391be5ea4a7501ebc44e6d094331ecaabdefed1da6b28a96 firecracker-x86_64-6.1.config \
  | sha256sum --check --strict
```

After it prepares the configuration in the build directory, the script
runs these compiler commands. It sets `source_dir` to the extracted Linux
source and `build_dir` to the separate build directory.

```sh
make -C "$source_dir" "O=$build_dir" ARCH=x86_64 "CROSS_COMPILE=${CROSS_COMPILE:-}" olddefconfig
for option in OVERLAY_FS TMPFS INET; do
  grep -Fx "CONFIG_$option=y" "$build_dir/.config" || exit 1
done
make -C "$source_dir" "O=$build_dir" ARCH=x86_64 "CROSS_COMPILE=${CROSS_COMPILE:-}" \
  -j "${JOBS:-$(nproc)}" vmlinux
```

## Build check

The Ubuntu 24.04 Linux cross build uses GCC 13.3.0 to produce Linux 6.1.155.
The kernel is a static 64-bit x86-64 ELF executable.
Both source checks and both artifact checks pass. The build check verifies the kernel file and its resolved configuration.

The `vmlinux` SHA-256 for this build is
`f7b6b236a0d89b6135b70cd9b22852d5ee61a652638f550be7d56fad2190768a`.

## Export portable kernels

Run these commands on Linux from the `portable` directory.

```sh
cd backends/foundation_sandbox/examples/firecracker-sandbox-demo/kernel/portable
agent_sandbox kernel build --all
(cd builds/amd64 && sha256sum -c SHA256SUMS)
(cd builds/arm64 && sha256sum -c SHA256SUMS)
docker build -t sandbox-kernel-files .
```

Use `--amd64` or `--arm64` to export one target.
Use one target flag per command.
Use `--tag NAME` if the target also needs a local cache name.
The old `--file FILE --tag NAME` command still publishes a local cache entry.

Install GNU Compiler Collection (GCC), GNU Make, awk, bc, bison, flex, Python 3, and the Linux build headers.
An AMD64 host also needs `aarch64-linux-gnu-gcc` for Arm64.
An Arm64 host also needs `x86_64-linux-gnu-gcc` for AMD64.
The recipe uses the same source and packet capture configuration for both targets.
The Firecracker profile selects the checked configuration for each architecture.

The files in `builds/amd64` and `builds/arm64` contain the kernel, the resolved configuration, and the build record.
`SHA256SUMS` covers all three files.
Copy the files to a compatible execution host or into a container image.
Use a guest filesystem that matches the kernel architecture.

## Export a guest disk

Run `agent_sandbox image build` from the directory for one guest architecture.
Use a Sandboxfile whose base programs match that architecture.
The image build keeps each kernel target directory in `builds/`.
It writes `guest.ext4`, `guest.json`, and `guest.sha256` beside them.
The manifest records the architecture, exact length, and checksum.
An ancestor `ADD` skips `builds/`. Name a source within that directory to copy it explicitly.

```sh
agent_sandbox image build
(cd builds && sha256sum -c guest.sha256)
agent_sandbox run --driver firecracker --kernel ./builds/amd64/vmlinux \
  --rootfs ./builds/guest.ext4 -- /bin/uname -m
```

Use separate guest build directories for AMD64 and Arm64.
A Dockerfile can copy `builds/guest.ext4` and the kernel for that disk.
