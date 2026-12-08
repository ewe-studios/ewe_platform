# The host command starts this script in a private build directory.
set -euo pipefail
fail() { printf 'Kernel build: %s\n' "$*" >&2; exit 1; }

jobs=$1
expected_version=$2
unpacked_limit=$3
entry_limit=$4
driver=$5
arch=$6
shift 6
for tool in awk bc bison flex gcc make python3; do
    command -v "$tool" >/dev/null || fail "Required program is missing [$tool]."
done

mkdir source build output
python3 - "$unpacked_limit" "$entry_limit" <<'PYTHON'
import sys
import tarfile
from pathlib import PurePosixPath

unpacked_limit, entry_limit = map(int, sys.argv[1:])
size = 0
with tarfile.open("source.tar", mode="r|*") as archive:
    for index, member in enumerate(archive, start=1):
        path = PurePosixPath(member.name)
        if path.is_absolute() or ".." in path.parts:
            raise SystemExit(f"Unsafe source path [{member.name!r}].")
        if not (member.isfile() or member.isdir() or member.issym() or member.islnk()):
            raise SystemExit(f"Unsupported source entry [{member.name!r}].")
        size += member.size
        if index > entry_limit or size > unpacked_limit:
            raise SystemExit("The source archive exceeds the extraction limits.")
        archive.extract(member, "source", filter="data")
PYTHON
shopt -s nullglob dotglob
sources=(source/*)
(( ${#sources[@]} == 1 )) && [[ -d ${sources[0]} && ! -L ${sources[0]} ]] ||
    fail 'The archive must contain one Linux source directory.'
source_dir="$PWD/${sources[0]}"
build_dir="$PWD/build"
case $arch in
    x86_64) karch=x86_64; target=vmlinux; binary=vmlinux ;;
    aarch64) karch=arm64; target=Image; binary=arch/arm64/boot/Image ;;
    *) fail "Unsupported build architecture [$arch]." ;;
esac
cross=
if [[ $(uname -m) != "$arch" ]]; then
    cross="$arch-linux-gnu-"
fi
command -v "${cross}gcc" >/dev/null || fail "Required compiler is missing [${cross}gcc]."
kernel_make=(make --no-print-directory -C "$source_dir" "O=$build_dir" "ARCH=$karch" "CROSS_COMPILE=$cross")
version=$("${kernel_make[@]}" --silent kernelversion)
[[ -n $version && ( -z $expected_version || $version == "$expected_version" ) ]] ||
    fail "Unexpected source version [$version]; expected [$expected_version]."

cp profile.config "$build_dir/.config"
"$source_dir/scripts/config" --file "$build_dir/.config" \
    --set-str LOCALVERSION '' --disable LOCALVERSION_AUTO \
    --disable MODULES
if [[ $driver == firecracker ]]; then
    "$source_dir/scripts/config" --file "$build_dir/.config" \
        --enable PCI --enable VIRTIO_PCI --enable VIRTIO_MMIO_CMDLINE_DEVICES
    if [[ $arch == aarch64 ]]; then
        "$source_dir/scripts/config" --file "$build_dir/.config" --enable EFI --enable EFI_STUB
    fi
fi

# The same setting in a later fragment replaces an earlier request.
parts=()
labels=()
while (( $# )); do
    parts+=("$PWD/$1")
    labels+=("$2")
    if ! awk '
        /^[[:space:]]*$/ { next }
        /^# CONFIG_[A-Za-z0-9_]+ is not set$/ { next }
        /^# CONFIG_/ { bad = 1; next }
        /^#/ { next }
        /^CONFIG_[A-Za-z0-9_]+=.+$/ { next }
        { bad = 1 }
        END { exit bad }
    ' "$1"; then
        fail "Invalid configuration statement in $2."
    fi
    shift 2
done
if (( ${#parts[@]} )); then
    "$source_dir/scripts/kconfig/merge_config.sh" -m -O "$build_dir" "$build_dir/.config" "${parts[@]}"
    for index in "${!parts[@]}"; do
        awk -v fragment_number="$index" '
            /^CONFIG_[A-Za-z0-9_]+=/ { split($0, parts, "="); print fragment_number "\t" parts[1] "\t" $0 }
            /^# CONFIG_[A-Za-z0-9_]+ is not set$/ { print fragment_number "\t" $2 "\t" $0 }
        ' "${parts[index]}"
    done | awk -F '\t' '{ last[$2] = $0 } END { for (key in last) print last[key] }' > requested
fi

export KBUILD_BUILD_USER=ewe KBUILD_BUILD_HOST="$driver"
export KBUILD_BUILD_VERSION=1 KBUILD_BUILD_TIMESTAMP='Wed Oct 1 00:00:00 UTC 2025'
"${kernel_make[@]}" olddefconfig

if [[ -f requested ]]; then
    while IFS=$'\t' read -r index key setting; do
        if [[ $setting == "$key=n" ]]; then
            setting="# $key is not set"
        fi
        grep -Fxq -- "$setting" "$build_dir/.config" ||
            fail "$key from ${labels[index]} does not match the resolved configuration [$setting]."
    done < requested
fi

required=(DEVTMPFS EXT4_FS OVERLAY_FS TMPFS VIRTIO_BLK VSOCKETS VIRTIO_VSOCKETS)
if [[ $arch == x86_64 ]]; then
    required+=(X86_64 SERIAL_8250_CONSOLE)
else
    required+=(ARM64 ARM64_4K_PAGES)
fi
if [[ $driver == firecracker ]]; then
    required+=(BLK_DEV_INITRD RD_GZIP INET VIRTIO_NET VIRTIO_MMIO VIRTIO_PCI)
    if [[ $arch == x86_64 ]]; then
        required+=(KVM_GUEST VIRTIO_MMIO_CMDLINE_DEVICES)
    else
        required+=(EFI_STUB SERIAL_AMBA_PL011_CONSOLE)
    fi
else
    required+=(VIRTIO_FS VIRTIO_MMIO)
fi
for option in "${required[@]}"; do
    grep -Fxq "CONFIG_$option=y" "$build_dir/.config" ||
        fail "The resolved configuration must build CONFIG_$option into the kernel."
done

"${kernel_make[@]}" -j "$jobs" "$target"
test -s "$build_dir/$binary" || fail "The build did not produce $binary."
python3 - "$build_dir/$binary" "$arch" "$driver" <<'PYTHON_FORMAT'
import sys

path, arch, driver = sys.argv[1:]
with open(path, "rb") as image:
    header = image.read(64)
    if arch == "x86_64":
        # ELF64, little endian, executable, x86-64.
        if len(header) != 64 or header[:6] != b"\x7fELF\x02\x01" or header[16:20] != b"\x02\x00\x3e\x00":
            raise SystemExit("Expected an AMD64 ELF executable.")
    else:
        # The Arm64 Linux boot protocol stores its magic in bytes 56 to 59.
        if len(header) != 64 or header[56:60] != b"ARM\x64":
            raise SystemExit("Expected an Arm64 Linux Image.")
        if driver == "firecracker":
            # Firecracker's Arm64 loader also needs an AArch64 PE header.
            if header[:2] != b"MZ":
                raise SystemExit("Firecracker Arm64 requires the EFI stub in Linux Image.")
            image.seek(int.from_bytes(header[60:64], "little"))
            if image.read(6) != b"PE\x00\x00\x64\xaa":
                raise SystemExit("The EFI stub must identify an Arm64 PE image.")
PYTHON_FORMAT
"${kernel_make[@]}" --silent kernelrelease > output/kernel-release
release=$(<output/kernel-release)
[[ $release == "$version" || $release == "$version"-* ]] ||
    fail 'The built kernel release does not match the source.'
printf '%s\n' "$version" > output/source-version
"${cross}gcc" -dumpfullversion > output/compiler
mv "$build_dir/$binary" "output/$target"
cp "$build_dir/.config" output/resolved.config
