#!/usr/bin/env bash
# Run one command in a Firecracker guest on AMD64 Linux.
set -euo pipefail

if [[ $(uname -s) != Linux || $(uname -m) != x86_64 ]]; then
    printf 'This Firecracker sample requires AMD64 Linux.\n' >&2
    exit 1
fi

if command -v agent_sandbox >/dev/null; then
    sandbox=$(command -v agent_sandbox)
elif [[ -x ${HOME:-}/.local/bin/agent_sandbox ]]; then
    sandbox="$HOME/.local/bin/agent_sandbox"
else
    printf 'Install agent_sandbox before running the sample.\n' >&2
    exit 1
fi

state=$(mktemp -d)
trap 'rm -rf -- "$state"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
export EWE_SANDBOX_STATE_DIR="$state"
unset EWE_SANDBOX_CONNECT EWE_SANDBOX_TOKEN

message='Hello from a Firecracker guest.'
reply=$("$sandbox" run --driver=firecracker -- /usr/bin/printf '%s\n' "$message" </dev/null)
if [[ "$reply" != "$message" ]]; then
    printf 'The guest returned an unexpected reply.\n' >&2
    exit 1
fi
printf '%s\n' "$reply"
