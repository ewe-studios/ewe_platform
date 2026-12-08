#!/usr/bin/env bash
# Run one command in a Firecracker guest with the released host program.
set -euo pipefail

if [[ $(uname -s):$(uname -m) != Linux:x86_64 || ! -r /dev/kvm || ! -w /dev/kvm ]]; then
    printf 'Run this sample on x86-64 Linux with read and write access to /dev/kvm.\n' >&2
    exit 1
fi

sandbox=${AGENT_SANDBOX_BIN:-agent_sandbox}
work=$(mktemp -d /tmp/agent-sample.XXXXXX)
trap 'find "$work" -depth -delete' EXIT
export EWE_SANDBOX_CACHE_DIR="$work/cache"
export EWE_SANDBOX_STATE_DIR="$work/state"
unset EWE_SANDBOX_CONNECT EWE_SANDBOX_TOKEN

"$sandbox" install --driver firecracker >&2
expected='Hello from a Firecracker guest.'
reply=$("$sandbox" run --driver firecracker -- /usr/bin/printf '%s\n' "$expected")
if [[ $reply != "$expected" ]]; then
    printf 'Unexpected guest reply [%s].\n' "$reply" >&2
    exit 1
fi
printf '%s\n' "$reply"
