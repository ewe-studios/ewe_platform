# The host command starts this script in a private build directory.
set -euo pipefail
fail() { printf 'Kernel build: %s\n' "$*" >&2; exit 1; }

jobs=$1
expected_version=$2
shift 2
for tool in awk bc bison flex gcc make readelf tar; do
    command -v "$tool" >/dev/null || fail "Required program is missing [$tool]."
done

mkdir source build output
tar --extract --file source.tar --directory source --no-same-owner --no-same-permissions
shopt -s nullglob dotglob
sources=(source/*)
(( ${#sources[@]} == 1 )) && [[ -d ${sources[0]} && ! -L ${sources[0]} ]] ||
    fail 'The archive must contain one Linux source directory.'
source_dir="$PWD/${sources[0]}"
build_dir="$PWD/build"
kernel_make=(make --no-print-directory -C "$source_dir" "O=$build_dir" ARCH=x86_64)
version=$("${kernel_make[@]}" --silent kernelversion)
[[ -n $version && ( -z $expected_version || $version == "$expected_version" ) ]] ||
    fail "Unexpected source version [$version]; expected [$expected_version]."

cp profile.config "$build_dir/.config"
"$source_dir/scripts/config" --file "$build_dir/.config" \
    --set-str LOCALVERSION '' --disable LOCALVERSION_AUTO \
    --enable PCI --enable VIRTIO_PCI --enable VIRTIO_MMIO_CMDLINE_DEVICES \
    --disable MODULES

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
        awk -v index="$index" '
            /^CONFIG_[A-Za-z0-9_]+=/ { split($0, parts, "="); print index "\t" parts[1] "\t" $0 }
            /^# CONFIG_[A-Za-z0-9_]+ is not set$/ { print index "\t" $2 "\t" $0 }
        ' "${parts[index]}"
    done | awk -F '\t' '{ last[$2] = $0 } END { for (key in last) print last[key] }' > requested
fi

export KBUILD_BUILD_USER=ewe KBUILD_BUILD_HOST=firecracker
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

for option in X86_64 KVM_GUEST BLK_DEV_INITRD RD_GZIP SERIAL_8250_CONSOLE \
    DEVTMPFS DEVTMPFS_MOUNT EXT4_FS OVERLAY_FS TMPFS INET VIRTIO_BLK VIRTIO_NET \
    VSOCKETS VIRTIO_VSOCKETS VIRTIO_MMIO VIRTIO_MMIO_CMDLINE_DEVICES VIRTIO_PCI; do
    grep -Fxq "CONFIG_$option=y" "$build_dir/.config" ||
        fail "The resolved configuration must build CONFIG_$option into the kernel."
done

"${kernel_make[@]}" -j "$jobs" vmlinux
test -s "$build_dir/vmlinux" || fail 'The build did not produce vmlinux.'
readelf --file-header "$build_dir/vmlinux" | awk '
    /Machine:.*X86-64/ { machine = 1 }
    /Class:.*ELF64/ { class = 1 }
    END { exit !(machine && class) }
' || fail 'The kernel must be an x86-64 ELF file.'
"${kernel_make[@]}" --silent kernelrelease > output/kernel-release
grep -Fxq "$version" output/kernel-release || fail 'The built kernel release does not match the source.'
gcc -dumpfullversion > output/compiler
mv "$build_dir/vmlinux" output/vmlinux
cp "$build_dir/.config" output/resolved.config
