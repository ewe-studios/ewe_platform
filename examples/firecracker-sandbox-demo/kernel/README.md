# Build the Firecracker guest kernel

Run the build on a Linux x86-64 host. On Ubuntu, install the build tools.

```sh
sudo apt-get update
sudo apt-get install build-essential bc bison flex libelf-dev libssl-dev curl xz-utils ca-certificates
examples/firecracker-sandbox-demo/kernel/build.sh "$PWD/artifacts/firecracker"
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
[Linux checksum index](https://cdn.kernel.org/pub/linux/kernel/v6.x/sha256sums.asc) · [Platform fixture](../../../backends/foundation_sandbox/src/native/artifacts/manifest.rs)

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
