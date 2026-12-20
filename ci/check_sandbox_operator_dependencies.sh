#!/usr/bin/env bash
# Write the checked Linux operator lock patch to standard output.
set -euo pipefail

manifest=infrastructure/sandbox_firecracker_host/Cargo.toml
lock=infrastructure/sandbox_firecracker_host/Cargo.lock

if ! git diff --quiet HEAD --; then
    printf '%s\n' 'Start from a clean tracked checkout.' >&2
    exit 1
fi

check_linux_targets() {
    for target in x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu; do
        cargo tree --locked --manifest-path "$manifest" --target "$target" > /dev/null
        printf 'The locked operator graph resolves for %s.\n' "$target" >&2
    done
}

lock_sources() {
    python3 - "$lock" "$1" <<'PYTHON'
import sys
import tomllib

lock_path, source_kind = sys.argv[1:]
with open(lock_path, "rb") as lock_file:
    packages = tomllib.load(lock_file)["package"]

for package in packages:
    source = package.get("source", "")
    if source_kind == "registry" and source.startswith("registry+"):
        print(f"{package['name']}@{package['version']}")
    if source_kind == "git" and source.startswith("git+"):
        print(f"{package['name']}@{package['version']} {source}")
PYTHON
}

check_update_scope() {
    updated_git_pins=$(lock_sources git)
    if [[ "$updated_git_pins" != "$git_pins" ]]; then
        printf '%s\n' 'Dependency resolution changed a pinned Git dependency.' >&2
        exit 1
    fi
    if ! git diff --quiet HEAD -- . ":(exclude)$lock"; then
        printf '%s\n' 'Dependency resolution changed a tracked file outside the operator lock.' >&2
        exit 1
    fi
}

foundation-ci sandbox-prepare-firecracker >&2
check_linux_targets

registry_specs=$(lock_sources registry)
git_pins=$(lock_sources git)
if [[ -z "$registry_specs" ]]; then
    printf '%s\n' 'The operator lock contains no registry dependencies to check.' >&2
    exit 1
fi

packages=()
while IFS= read -r spec; do
    packages+=("$spec")
done <<< "$registry_specs"
cargo update --manifest-path "$manifest" "${packages[@]}" >&2

check_update_scope
foundation-ci sandbox-prepare-firecracker >&2
check_linux_targets
check_update_scope
git diff --check HEAD -- "$lock" >&2

if git diff --quiet HEAD -- "$lock"; then
    printf '%s\n' 'The operator lock has no compatible updates.' >&2
else
    git diff --binary HEAD -- "$lock"
fi
