#!/usr/bin/env bash
# Build an x86-64 Firecracker guest kernel from checked source inputs.
set -euo pipefail

fail() {
    printf 'Guest kernel: %s\n' "$*" >&2
    exit 1
}

[[ $# == 1 ]] || fail "Usage: $0 OUTPUT_DIRECTORY"
[[ $(uname -s) == Linux ]] || fail 'Run the build on Linux.'
if [[ $(uname -m) != x86_64 && -z ${CROSS_COMPILE:-} ]]; then
    fail 'Set CROSS_COMPILE to an x86-64 compiler prefix on a different Linux architecture.'
fi

export LC_ALL=C
output=$1
mkdir -p -- "$output"
output=$(cd -- "$output" && pwd)

linux_version=6.1.155
source_url="https://cdn.kernel.org/pub/linux/kernel/v6.x/linux-$linux_version.tar.xz"
source_sha=c29387aeee085fbcbd91236224b9df805063bac43615e75cea2c6b29604a5c73
config_revision=7db02adc28eaeb5f54a0d4a8c312e7e9954070b6
config_url="https://raw.githubusercontent.com/firecracker-microvm/firecracker/$config_revision/resources/guest_configs/microvm-kernel-ci-x86_64-6.1.config"
config_sha=391d8d498f89e56b391be5ea4a7501ebc44e6d094331ecaabdefed1da6b28a96

jobs=${JOBS:-$(nproc)}
[[ $jobs =~ ^[1-9][0-9]*$ ]] || fail 'JOBS must be a positive integer.'
compiler=${CROSS_COMPILE:-}gcc
for program in curl sha256sum tar xz make gcc bison flex bc readelf "$compiler"; do
    command -v "$program" >/dev/null || fail "Required program is missing [$program]."
done

work=$(mktemp -d)
stage=
cleanup() {
    rm -rf -- "$work"
    if [[ -n $stage ]]; then
        rm -rf -- "$stage"
    fi
}
trap cleanup EXIT

download_checked() {
    local url=$1 digest=$2 destination=$3
    curl --fail --location --retry 3 --proto '=https' --proto-redir '=https' \
        --output "$work/$destination" "$url"
    (
        cd -- "$work"
        printf '%s  %s\n' "$digest" "$destination" | sha256sum --check --strict
    )
}

download_checked "$source_url" "$source_sha" "linux-$linux_version.tar.xz"
download_checked "$config_url" "$config_sha" firecracker-x86_64-6.1.config
tar --extract --xz --file "$work/linux-$linux_version.tar.xz" --directory "$work"
source_dir="$work/linux-$linux_version"
build_dir="$work/build"
mkdir -p -- "$build_dir"
cp -- "$work/firecracker-x86_64-6.1.config" "$build_dir/.config"

# Keep the console, disk, network, and host-to-guest socket drivers built in.
# Enable Peripheral Component Interconnect (PCI) for the upstream Linux build.
"$source_dir/scripts/config" --file "$build_dir/.config" \
    --set-str LOCALVERSION '' --disable LOCALVERSION_AUTO \
    --enable PCI --enable VIRTIO_PCI --enable VIRTIO_MMIO_CMDLINE_DEVICES \
    --disable MODULES

export KBUILD_BUILD_USER=ewe KBUILD_BUILD_HOST=firecracker
export KBUILD_BUILD_VERSION=1 KBUILD_BUILD_TIMESTAMP='Wed Oct 1 00:00:00 UTC 2025'
kernel_make=(make --no-print-directory -C "$source_dir" "O=$build_dir" ARCH=x86_64
    "CROSS_COMPILE=${CROSS_COMPILE:-}")
"${kernel_make[@]}" olddefconfig

for option in X86_64 KVM_GUEST BLK_DEV_INITRD RD_GZIP SERIAL_8250_CONSOLE \
    DEVTMPFS DEVTMPFS_MOUNT EXT4_FS OVERLAY_FS TMPFS INET VIRTIO_BLK VIRTIO_NET VSOCKETS VIRTIO_VSOCKETS \
    VIRTIO_MMIO VIRTIO_MMIO_CMDLINE_DEVICES VIRTIO_PCI; do
    grep -Fxq "CONFIG_$option=y" "$build_dir/.config" ||
        fail "The resolved configuration must build CONFIG_$option into the kernel."
done

"${kernel_make[@]}" -j "$jobs" vmlinux
test -s "$build_dir/vmlinux" || fail 'The build did not produce vmlinux.'
readelf --file-header "$build_dir/vmlinux" | grep -F 'Machine:' | grep -F 'X86-64'

stage=$(mktemp -d "$output/.kernel.XXXXXXXX")
install -m 0644 -- "$build_dir/vmlinux" "$stage/vmlinux"
"${kernel_make[@]}" --silent kernelrelease >"$stage/kernel-release"
grep -Fxq "$linux_version" "$stage/kernel-release" || fail 'Unexpected kernel release.'
{
    printf 'source_url=%s\nsource_sha256=%s\n' "$source_url" "$source_sha"
    printf 'config_url=%s\nconfig_sha256=%s\n' "$config_url" "$config_sha"
    printf 'compiler=%s\n' "$("$compiler" -dumpfullversion)"
    printf 'resolved_config_sha256=%s\n' "$(sha256sum "$build_dir/.config" | cut -d ' ' -f 1)"
    (cd -- "$stage" && sha256sum vmlinux kernel-release)
} >"$stage/kernel-provenance.txt"
mv -f -- "$stage/vmlinux" "$stage/kernel-release" "$stage/kernel-provenance.txt" "$output/"
printf 'Built guest kernel [%s/vmlinux]\n' "$output"
