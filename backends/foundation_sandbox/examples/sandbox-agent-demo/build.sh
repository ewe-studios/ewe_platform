#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
if [[ "$(uname -s):$(uname -m)" != Linux:x86_64 ]]; then
    echo 'This example uses the native Linux AMD64 build image.' >&2
    exit 1
fi

repo=$(git rev-parse --show-toplevel)
tools="$PWD/builds/tools"
mkdir -p "$tools"

# Send only the committed workspace. Local configuration and builds stay outside Docker.
build_image() {
    "$repo/ci/sandbox-agent-demo/archive-source.sh" |
        docker build -f backends/foundation_sandbox/examples/sandbox-agent-demo/Dockerfile "$@" -
}

if [[ -z ${AGENT_SANDBOX:-} ]]; then
    (
        cd "$repo"
        cargo run --locked --profile uat -p foundation_ci -- sandbox-prepare-firecracker
        manifest=infrastructure/sandbox_firecracker_host/Cargo.toml
        RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }-C target-feature=+crt-static" \
            cargo build --locked --release --target x86_64-unknown-linux-gnu --manifest-path "$manifest"
        target=$(cargo metadata --locked --no-deps --manifest-path "$manifest" --format-version 1 |
            python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
        install -m 0755 "$target/x86_64-unknown-linux-gnu/release/ewe_sandbox" "$tools/ewe_sandbox"
    )
    AGENT_SANDBOX="$tools/ewe_sandbox"
fi
build_image --target tools --output "type=local,dest=$tools"
build_image --target base -t ewe-sandbox-agent-demo:base
export EWE_SANDBOX_SLAVE=${EWE_SANDBOX_SLAVE:-"$tools/ewe_sandbox_slave"}
"$AGENT_SANDBOX" kernel build --amd64
"$repo/ci/sandbox-agent-demo/run-jailed.sh" "$AGENT_SANDBOX" "$EWE_SANDBOX_SLAVE" image "$PWD"
