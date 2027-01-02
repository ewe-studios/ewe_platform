#!/usr/bin/env bash
# Build and check the sandbox package for the compiler host.
set -euo pipefail

tag=${1:?supply a release tag}
tag=${tag//\//-}
[[ "$tag" =~ ^[[:alnum:]_.-]+$ ]] || { echo "Invalid release tag." >&2; exit 2; }

# Use an untagged operator for build tools and runtime checks.
unset FOUNDATION_SANDBOX_RELEASE_TAG
unset FOUNDATION_SANDBOX_EMBED_CATALOG
unset FOUNDATION_SANDBOX_STATIC_LIBKRUN_DIR
toolchain=$(cat ci/release-rust-toolchain)
rustup toolchain install "$toolchain" --profile minimal --component rustfmt --no-self-update
cargo=(cargo "+$toolchain")
target=$(rustc "+$toolchain" -vV | sed -n 's/^host: //p')
python=python3
if command -v cygpath >/dev/null 2>&1; then
    python=python
fi
target_dir=$("${cargo[@]}" metadata --locked --no-deps --format-version 1 | "$python" -c '
import json, sys
print(json.load(sys.stdin)["target_directory"])
')
name="agent_sandbox-$tag-$target"
stage=$(mktemp -d "${TMPDIR:-/tmp}/sandbox-package.XXXXXXXX")
trap 'rm -rf -- "$stage"' EXIT
mkdir -p "$stage/$name" dist
export EWE_SANDBOX_CONFIG_DIR="$stage/config"
export EWE_SANDBOX_CACHE_DIR="$stage/cache"
export EWE_SANDBOX_STATE_DIR="$stage/state"
ext=
linked_firecracker=0
full_linux_package=0
case "$target" in
    x86_64-unknown-linux-gnu|aarch64-unknown-linux-gnu)
        linked_firecracker=${EWE_SANDBOX_LINKED_FIRECRACKER:-0}
        full_linux_package=${EWE_SANDBOX_FULL_LINUX_PACKAGE:-0}
        if [[ "$full_linux_package" == 1 ]]; then linked_firecracker=1; fi
        case "$target" in
            x86_64-*) protoc_platform=linux-x64 ;;
            aarch64-*) protoc_platform=linux-arm64 ;;
        esac
        ;;
    aarch64-apple-darwin)
        protoc_platform=macos-arm64
        ;;
    x86_64-pc-windows-msvc)
        target_dir=$(cygpath -u "$target_dir")
        ext=.exe
        protoc_platform=windows-x64
        ;;
    *)
        echo "No sandbox package for $target." >&2
        exit 2
        ;;
esac

# Read the Protocol Buffers compiler pin that the workspace uses.
protoc_dir="$stage/protoc"
mkdir -p "$protoc_dir"
protoc_url=$("$python" -c '
import sys, tomllib
with open("mise.lock", "rb") as lock:
    print(tomllib.load(lock)["tools"]["protoc"][0][f"platforms.{sys.argv[1]}"]["url"])
' "$protoc_platform")
curl --fail --silent --show-error --location --proto '=https' --proto-redir '=https' \
    "$protoc_url" --output "$protoc_dir/protoc.zip"
"$python" - "$protoc_platform" "$protoc_dir" <<'PYTHON'
import hashlib
from pathlib import Path
import sys
import tomllib
import zipfile

platform = sys.argv[1]
directory = Path(sys.argv[2])
with open("mise.lock", "rb") as lock:
    expected = tomllib.load(lock)["tools"]["protoc"][0][f"platforms.{platform}"]["checksum"]
with (directory / "protoc.zip").open("rb") as archive:
    actual = hashlib.file_digest(archive, "sha256").hexdigest()
    if f"sha256:{actual}" != expected:
        raise SystemExit("Protocol Buffers compiler checksum mismatch.")
    with zipfile.ZipFile(archive) as files:
        files.extractall(directory)
PYTHON
chmod +x "$protoc_dir/bin/protoc$ext"
export PATH="$protoc_dir/bin:$PATH"

checksum() {
    "$python" -c '
import hashlib, sys
with open(sys.argv[1], "rb") as file:
    print(hashlib.file_digest(file, "sha256").hexdigest())
' "$1"
}

if [[ -z "$ext" ]]; then
    arch=${target%%-*}
    guest_target="$arch-unknown-linux-musl"
    rustup target add --toolchain "$toolchain" "$guest_target"
    RUSTFLAGS="-C linker=rust-lld -C link-self-contained=yes" \
        "${cargo[@]}" build --locked -p foundation_sandbox --profile agent \
        --target "$guest_target" --no-default-features --features slave-cli --bin ewe_sandbox_slave
    guest="$stage/ewe_sandbox_slave"
    install -m 0755 "$target_dir/$guest_target/agent/ewe_sandbox_slave" "$guest"
    "$python" ci/verify_sandbox_guest.py "$arch" "$guest"
    if [[ "$target" == *-linux-gnu ]]; then
        "$guest" slave --help | grep -F 'Usage: ewe_sandbox_slave'
    fi
    "${cargo[@]}" tree --locked -p foundation_sandbox --target "$guest_target" \
        --no-default-features --features slave-cli --edges normal --prefix none \
        > "$stage/guest-dependencies.log"
    if grep -Eq '^(firecracker|libloading|foundation_deployment(_[a-z0-9_]+)?) v' "$stage/guest-dependencies.log"; then
        echo "The guest depends on host runtime crates." >&2
        exit 1
    fi
    export FOUNDATION_SANDBOX_EMBED_GUEST="$guest"
    guest_sha256=$(checksum "$guest")
    export FOUNDATION_SANDBOX_GUEST_SHA256="$guest_sha256"
fi

private_krun=0
krun_firmware=libkrunfw.so.5
krun_licenses=(LICENSE.libkrun)
operator_build_env=()
if [[ "$target" == *-linux-gnu ]]; then
    private_krun=1
    krun_licenses+=(COPYRIGHT.libkrunfw)
elif [[ "$target" == aarch64-apple-darwin ]]; then
    private_krun=1
    krun_firmware=libkrunfw.5.dylib
    krun_licenses+=(LICENSE.libkrunfw-GPL-2.0-only LICENSE.libkrunfw-LGPL-2.1-only)
fi
if [[ "$private_krun" == 1 ]]; then
    bash ci/build_sandbox_libkrun.sh "$stage/libkrun" "$target" "$toolchain" "$target_dir"
    operator_build_env=("FOUNDATION_SANDBOX_STATIC_LIBKRUN_DIR=$stage/libkrun"
        CARGO_PROFILE_UAT_LTO=false CARGO_PROFILE_RELEASE_LTO=false)
fi
if [[ "$target" == *-linux-gnu ]]; then
    # The jail starts the operator after changing root. Keep the GNU C library
    # static, with dynamic loading available for the dependency-free firmware.
    operator_build_env+=("RUSTFLAGS=${RUSTFLAGS:+$RUSTFLAGS }-C target-feature=+crt-static")
fi

build_operator() {
    if [[ "$linked_firecracker" == 1 ]]; then
        local product=infrastructure/sandbox_firecracker_host
        "${cargo[@]}" run --locked --profile uat -p foundation_ci -- sandbox-prepare-firecracker
        env "${operator_build_env[@]}" "${cargo[@]}" build --locked --release --target "$target" \
            --manifest-path "$product/Cargo.toml"
        local link_target_dir
        link_target_dir=$("${cargo[@]}" metadata --manifest-path "$product/Cargo.toml" \
            --locked --no-deps --format-version 1 | "$python" -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')
        operator="$link_target_dir/$target/release/ewe_sandbox"
    else
        operator="$target_dir/$target/uat/ewe_sandbox$ext"
        env "${operator_build_env[@]}" "${cargo[@]}" build --locked -p foundation_sandbox --profile uat --target "$target" \
            --no-default-features --features operator-cli --bin ewe_sandbox
    fi
}
build_operator

archive="$name.tar.gz"
write_archive() {
    local package="$stage/$name"
    local binary="$package/bin/ewe_sandbox$ext"
    install -d "$package/bin"
    install -m 0755 "$operator" "$binary"
    if [[ "$private_krun" == 1 ]]; then
        install -d "$package/lib/ewe-sandbox"
        install -m 0644 "$stage/libkrun/$krun_firmware" "$package/lib/ewe-sandbox/"
        printf 'mode = "static"\nfirmware_abi = 5\n' > "$package/lib/ewe-sandbox/runtime.toml"
        for license in "${krun_licenses[@]}"; do
            install -m 0644 "$stage/libkrun/$license" "$package/"
        done
    fi
    if [[ "$linked_firecracker" == 1 ]]; then
        local monitor_source=infrastructure/sandbox_firecracker_host/source/firecracker
        cp "$monitor_source/LICENSE" "$package/LICENSE.firecracker"
        cp "$monitor_source/NOTICE" "$package/NOTICE.firecracker"
        cp "$monitor_source/THIRD-PARTY" "$package/THIRD-PARTY.firecracker"
        cp "${monitor_source%/firecracker}/vmm-sys-util-0.15.0/LICENSE-BSD-3-Clause" \
            "$package/LICENSE.vmm-sys-util"
    fi
    if [[ "$target" == aarch64-apple-darwin ]]; then
        codesign --force --sign - --entitlements backends/foundation_sandbox/hvf-entitlements.plist "$binary"
        codesign --verify --strict "$binary"
        otool -L "$binary" | awk 'NR > 1 && $1 !~ /^\/(usr\/lib|System\/Library)\// { print; bad=1 } END { exit bad }'
    fi
    (
        cd "$package"
        sha256sum "${package_members[@]}" > SHA256SUMS
    )
    COPYFILE_DISABLE=1 tar -czf "dist/$archive" -C "$stage" "$name"
    (
        cd dist
        printf '%s  %s\n' "$(checksum "$archive")" "$archive" > "$archive.sha256"
    )
}
package_members=("bin/ewe_sandbox$ext")
if [[ "$private_krun" == 1 ]]; then
    package_members+=("lib/ewe-sandbox/$krun_firmware" lib/ewe-sandbox/runtime.toml "${krun_licenses[@]}")
fi
if [[ "$linked_firecracker" == 1 ]]; then
    package_members+=(LICENSE.firecracker LICENSE.vmm-sys-util NOTICE.firecracker THIRD-PARTY.firecracker)
fi
printf 'Create sandbox archive %s\n' "$archive"
write_archive
printf 'Check archived operator for %s\n' "$target"
mkdir "$stage/check"
tar -xzf "dist/$archive" -C "$stage/check"
binary="$stage/check/$name/bin/ewe_sandbox$ext"
members=$(cd "$stage/check/$name" && find . -type f -print | tr -d '\r' | LC_ALL=C sort)
expected_members=$(printf './%s\n' SHA256SUMS "${package_members[@]}" | LC_ALL=C sort)
if [[ ! -f "$binary" || "$members" != "$expected_members" ]]; then
    printf 'Unexpected files in the sandbox archive.\n%s\n' "$members" >&2
    exit 1
fi
(cd "$stage/check/$name" && sha256sum -c SHA256SUMS)
if [[ "$private_krun" == 1 ]]; then
    firmware="$stage/check/$name/lib/ewe-sandbox/$krun_firmware"
    env -i "$binary" krun --probe --firmware "$firmware" | grep -F 'statically linked libkrun'
fi
if [[ "$target" == *-linux-gnu ]]; then
    "$python" - "$arch" "$binary" "$firmware" <<'ELF'
import re
import subprocess
import sys

arch, operator, firmware = sys.argv[1:]
machine = {"x86_64": "Advanced Micro Devices X86-64", "aarch64": "AArch64"}[arch]
for file in (operator, firmware):
    elf = subprocess.check_output(["readelf", "-Whld", file], text=True)
    if not re.search(rf"Machine:\s+{machine}\s*$", elf, re.MULTILINE):
        raise SystemExit(f"Wrong architecture for {file}")
    if re.search(r"\(NEEDED\)|^\s*INTERP\s", elf, re.MULTILINE):
        raise SystemExit(f"Unexpected dynamic dependency for {file}")
    if file == firmware and not re.search(r"\(SONAME\).*\[libkrunfw\.so\.5\]", elf):
        raise SystemExit(f"Wrong firmware shared object name for {file}")
    print(f"Verified Linux architecture and no dynamic dependencies for {file}")
ELF
fi
if "$binary" --help > "$stage/operator-help.log" 2>&1; then
    cat "$stage/operator-help.log"
else
    status=$?
    cat "$stage/operator-help.log" >&2
    printf 'The archived operator --help command exited with status %s.\n' "$status" >&2
    exit "$status"
fi
expected='address-reporter cloudflare create deploy doctor exec exec-result help hosts image install invite kernel kill list migrate-native-storage run serve stop tasks'
commands=$(awk '/^Commands:/{commands=1;next} /^Options:/{commands=0} commands && NF {print $1}' "$stage/operator-help.log" |
    LC_ALL=C sort | paste -sd ' ' -)
if [[ "$commands" != "$expected" ]]; then
    printf 'Unexpected operator commands.\nExpected: %s\nFound: %s\n' "$expected" "$commands" >&2
    exit 1
fi
if [[ "$linked_firecracker" == 1 ]]; then
    status=0
    "$binary" fc_monitor > "$stage/direct-monitor.log" 2>&1 || status=$?
    test "$status" -eq 125
    grep -F 'requires the private parent channel' "$stage/direct-monitor.log"
fi
"$binary" install --help
public_operator="$stage/check/ewe_sandbox$ext"
cp "$binary" "$public_operator"
"$public_operator" install --help | grep -E '^Usage: ewe_sandbox([.]exe)? install([[:space:]]|$)'
reporter_help=$("$public_operator" address-reporter --help)
grep -F -- '--manifest <MANIFEST>' <<< "$reporter_help"
grep -F -- '--state <STATE>' <<< "$reporter_help"
doctor_help=$("$binary" doctor --help)
grep -F -- '--driver <DRIVER>' <<< "$doctor_help"
grep -F -- '--driver-order' <<< "$doctor_help"
check_doctor_selection() {
    local selection=$1 expected_drivers=$2 log="$stage/doctor-selection-$1.log"
    local status=0 drivers
    "$binary" doctor --driver="$selection" > "$log" 2>&1 || status=$?
    cat "$log"
    # Doctor can return 1 when the runner cannot use any selected driver.
    test "$status" -le 1
    drivers=$(tr -d '\r' < "$log" |
        sed -nE 's/^(firecracker|libkrun): (ok|not usable)$/\1/p' |
        LC_ALL=C sort | paste -sd ' ' -)
    test "$drivers" = "$expected_drivers"
}
"$binary" image --help
"$binary" kernel build --help
if [[ "$target" != *-linux-gnu ]]; then
    if "$binary" kernel build > "$stage/kernel-unavailable.log" 2>&1; then
        echo "Expected a Linux build host requirement." >&2
        exit 1
    fi
    grep -F 'kernel build requires a Linux build host' "$stage/kernel-unavailable.log"
fi
if [[ "$target" == *-linux-gnu ]]; then
    guest_name="ewe_sandbox_slave-$tag-$guest_target"
    install -m 0755 "$guest" "dist/$guest_name"
    (
        cd dist
        printf '%s  %s\n' "$(checksum "$guest_name")" "$guest_name" > "$guest_name.sha256"
    )
    standalone="$PWD/dist/$guest_name"
    "$python" ci/verify_sandbox_guest.py "$arch" "$standalone"
    "$standalone" --help | tee "$stage/slave-help.log"
    grep -F 'Usage: ewe_sandbox_slave' "$stage/slave-help.log"
    grep -F -- '--service-manifest' "$stage/slave-help.log"
    for command in install image kernel deploy serve; do
        if "$standalone" "$command" --help; then
            printf 'The slave accepted a host command: %s\n' "$command" >&2
            exit 1
        fi
    done
    EWE_STANDALONE_SLAVE="$standalone" "${cargo[@]}" test --locked --profile uat \
        -p foundation_sandbox --no-default-features --features slave-cli --test mod \
        slave::release::packaged_slave_runs_commands_and_declared_services -- --exact
    printf 'guest_name=%s\n' "$guest_name" >> "${GITHUB_OUTPUT:-/dev/stdout}"
    guest_install="$EWE_SANDBOX_CACHE_DIR/tools/guest/$arch/ewe_sandbox_slave"
    firecracker="$EWE_SANDBOX_CACHE_DIR/tools/firecracker"
    # Require successful installation and accept a report of missing virtualization
    # support on a hosted runner. Verify the embedded guest independently.
    for attempt in 1 2; do
        if "$binary" install > "$stage/install.log" 2>&1; then
            cat "$stage/install.log"
        else
            cat "$stage/install.log" >&2
            grep -E 'cannot open /dev/(kvm|net/tun)|namespace check failed' "$stage/install.log"
        fi
        if [[ "$linked_firecracker" == 1 ]]; then
            test ! -e "$firecracker"
            test -x "$EWE_SANDBOX_CACHE_DIR/tools/jailer"
            grep -F 'ok: linked Firecracker' "$stage/install.log"
        else
            test -x "$firecracker"
            "$firecracker" --version
            if [[ "$attempt" == 2 ]]; then
                grep -F 'verified Firecracker' "$stage/install.log"
            fi
        fi
        cmp "$guest_install" "$guest"
        "$python" ci/verify_sandbox_guest.py "$arch" "$guest_install"
        if [[ "$attempt" == 2 ]]; then
            grep -F 'verified Linux' "$stage/install.log"
        fi
    done
    if "$binary" install --check > "$stage/check.log" 2>&1; then
        cat "$stage/check.log"
    else
        cat "$stage/check.log" >&2
        grep -E 'cannot open /dev/(kvm|net/tun)|namespace check failed' "$stage/check.log"
    fi
    grep -F "ok: slave: the slave is at $guest_install" "$stage/check.log"
    grep -F 'ok: firecracker_version:' "$stage/check.log"
    if ! "$binary" install --driver libkrun > "$stage/libkrun-install.log" 2>&1; then
        cat "$stage/libkrun-install.log" >&2
        grep -E 'cannot open /dev/kvm|missing: kvm:' "$stage/libkrun-install.log"
    fi
    grep -F 'ok: verified the private libkrun runtime' "$stage/libkrun-install.log"
elif [[ "$target" == aarch64-apple-darwin ]]; then
    guest_install="$EWE_SANDBOX_CACHE_DIR/tools/guest/$arch/ewe_sandbox_slave"
    for attempt in 1 2; do
        if "$binary" install > "$stage/install.log" 2>&1; then
            cat "$stage/install.log"
        else
            cat "$stage/install.log" >&2
            grep -F 'missing: hypervisor: sysctl kern.hv_support is not 1' "$stage/install.log"
        fi
        grep -F 'ok: libkrun:' "$stage/install.log"
        grep -F 'ok: runner_signed:' "$stage/install.log"
        cmp "$guest_install" "$guest"
        "$python" ci/verify_sandbox_guest.py "$arch" "$guest_install"
        if [[ "$attempt" == 2 ]]; then
            grep -F 'verified Linux' "$stage/install.log"
        fi
    done
    if "$binary" doctor --driver=firecracker > "$stage/doctor-firecracker.log" 2>&1; then
        echo "Expected the macOS package to report Firecracker unavailable." >&2
        exit 1
    fi
    grep -F 'Firecracker requires a Linux build' "$stage/doctor-firecracker.log"
    if ! "$binary" doctor --driver=libkrun > "$stage/doctor-libkrun.log" 2>&1; then
        grep -F 'sysctl kern.hv_support is not 1' "$stage/doctor-libkrun.log"
    fi
    cat "$stage/doctor-libkrun.log"
    grep -F '  libkrun: ok' "$stage/doctor-libkrun.log"
elif [[ "$target" == *-windows-msvc ]]; then
    if "$binary" doctor --driver=all > "$stage/doctor-all.log" 2>&1; then
        echo "Expected the Windows package to report both native drivers unavailable." >&2
        exit 1
    fi
    grep -Fx 'firecracker: not usable' "$stage/doctor-all.log"
    grep -Fx 'libkrun: not usable' "$stage/doctor-all.log"
    if "$binary" image list > "$stage/image-unavailable.log" 2>&1; then
        echo "Expected a local image host requirement." >&2
        exit 1
    fi
    grep -F 'local image operations require a Linux or macOS host' "$stage/image-unavailable.log"
    # See backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#check-local-readiness-with-the-preview-operator
    if "$binary" install --check > "$stage/install.log" 2>&1; then
        echo "Expected the Windows client to report a missing execution host." >&2
        exit 1
    else
        test "$?" -eq 1
    fi
    grep -F 'requires a configured execution host' "$stage/install.log"
    grep -F 'ewe_sandbox install' "$stage/install.log"
    grep -F 'https://ewe-studios.github.io/ewe-sandbox/#host-setup' "$stage/install.log"
    if grep -F 'agent_sandbox install' "$stage/install.log"; then
        echo "The Windows client names the old operator." >&2
        exit 1
    fi
fi
if [[ "$private_krun" == 1 ]]; then
    test -d "$EWE_SANDBOX_CONFIG_DIR/infra"
    test -z "$(find "$EWE_SANDBOX_CONFIG_DIR/infra" -type f \( -name ewe_sandbox -o -name agent-sandbox-krun \) -print)"
fi
check_doctor_selection firecracker firecracker
if [[ "$linked_firecracker" == 1 ]]; then
    # A missing jail root blocks the linked driver before it starts a guest.
    if (unset EWE_SANDBOX_JAIL_ROOT; "$binary" doctor --driver firecracker) > "$stage/doctor-jail.log" 2>&1; then
        echo "The linked driver requires a jail root." >&2
        exit 1
    fi
    grep -F 'jail: failed' "$stage/doctor-jail.log"
fi
check_doctor_selection libkrun libkrun
check_doctor_selection all 'firecracker libkrun'
if [[ "$tag" =~ ^agent_sandbox-v[0-9]+[.][0-9]+[.][0-9]+$ ]]; then
    if [[ "$target" == *-linux-gnu ]]; then
        bash ci/build_sandbox_release_assets.sh "$tag" "$binary"
    fi
    if [[ -z "$ext" ]]; then
        export FOUNDATION_SANDBOX_EMBED_GUEST="$guest"
        export FOUNDATION_SANDBOX_GUEST_SHA256="$guest_sha256"
    fi
    # The matrix builds before the final preset catalog exists.
    # Load the complete catalog from the release tag at install time.
    FOUNDATION_SANDBOX_RELEASE_TAG="$tag" build_operator
    write_archive
    mkdir "$stage/release-check"
    tar -xzf "dist/$archive" -C "$stage/release-check"
    tagged="$stage/release-check/$name/bin/ewe_sandbox$ext"
    tagged_help="$stage/tagged-install-help.log"
    printf 'Check tagged operator for %s\n' "$target"
    if ! "$tagged" install --help > "$tagged_help" 2>&1; then
        cat "$tagged_help" >&2
        printf 'The tagged operator did not print install help.\n' >&2
        exit 1
    fi
    if [[ "$target" == *-windows-msvc ]]; then
        grep -F -- '--connect <CONNECT>' "$tagged_help"
        if grep -F -- '--release-catalog' "$tagged_help"; then
            printf 'The Windows client must use a separate execution host for a release catalog.\n' >&2
            exit 1
        fi
    else
        grep -F -- '--release-catalog' "$tagged_help"
    fi
fi
printf 'name=%s\n' "$name" >> "${GITHUB_OUTPUT:-/dev/stdout}"
