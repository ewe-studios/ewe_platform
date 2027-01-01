#!/usr/bin/env bash
# Check disposable registered Cloudflare projects with the ordinary operator.
# See ../../../docs/guides/cloudflare/how-to-deploy-worker-to-project.md#check-the-four-source-formats-on-two-projects.
set -euo pipefail

: "${EWE_NAMED_HOST_A:?Set the first disposable registered host}"
: "${EWE_NAMED_HOST_B:?Set the second disposable registered host}"
: "${EWE_NAMED_WORKLOAD_FIXTURES:?Set the directory with a and b source trees}"
: "${EWE_NAMED_REGISTRY_A:?Set the first client's registry directory}"
: "${EWE_NAMED_REGISTRY_B:?Set the second client's registry directory}"
test "$EWE_NAMED_HOST_A" != "$EWE_NAMED_HOST_B"
registry_a=$(cd -- "$EWE_NAMED_REGISTRY_A" && pwd -P)
registry_b=$(cd -- "$EWE_NAMED_REGISTRY_B" && pwd -P)
if [[ "$registry_a" == "$registry_b" ]]; then
    printf '%s\n' 'Use different registry directories for the two Access identities.' >&2
    exit 1
fi
operator=${EWE_SANDBOX_BIN:-ewe_sandbox}
prefix="named-proof-$(od -An -N6 -tx1 /dev/urandom | tr -d ' \n')"
current=""
active_a=0
active_b=0

run_for_host() (
    local host=$1 registry provider_token
    shift
    if [[ "$host" == "$EWE_NAMED_HOST_A" ]]; then
        registry=$registry_a
        provider_token=${EWE_NAMED_PROVIDER_TOKEN_A:-${CLOUDFLARE_API_TOKEN:-}}
    elif [[ "$host" == "$EWE_NAMED_HOST_B" ]]; then
        registry=$registry_b
        provider_token=${EWE_NAMED_PROVIDER_TOKEN_B:-${CLOUDFLARE_API_TOKEN:-}}
    else
        return 1
    fi
    unset EWE_NAMED_PROVIDER_TOKEN_A EWE_NAMED_PROVIDER_TOKEN_B
    EWE_SANDBOX_REGISTRY_DIR="$registry" CLOUDFLARE_API_TOKEN="$provider_token" "$operator" "$@"
)

assert_empty() {
    local entries
    entries=$(run_for_host "$1" list --host "$1") || return $?
    [[ -z "$entries" ]]
}

cleanup() {
    local status=$?
    trap - EXIT
    if (( active_a )); then
        run_for_host "$EWE_NAMED_HOST_A" stop --host "$EWE_NAMED_HOST_A" --name "$current" || status=1
    fi
    if (( active_b )); then
        run_for_host "$EWE_NAMED_HOST_B" stop --host "$EWE_NAMED_HOST_B" --name "$current" || status=1
    fi
    assert_empty "$EWE_NAMED_HOST_A" || status=1
    assert_empty "$EWE_NAMED_HOST_B" || status=1
    exit "$status"
}

assert_empty "$EWE_NAMED_HOST_A"
assert_empty "$EWE_NAMED_HOST_B"
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

check_reply() {
    local host=$1 expected=$2 reply
    reply=$(run_for_host "$host" deploy fetch --host "$host" --name "$current" /)
    [[ "$reply" == "$expected" ]]
}

for format in python js js-wasm rust; do
    current="$prefix-$format"
    first="$EWE_NAMED_WORKLOAD_FIXTURES/a/$format"
    second="$EWE_NAMED_WORKLOAD_FIXTURES/b/$format"
    [[ -f "$first/Sandboxfile" && -f "$second/Sandboxfile" ]]
    expected_a=$(cat "$first/expected.txt")
    expected_b=$(cat "$second/expected.txt")
    [[ -n "$expected_a" && -n "$expected_b" && "$expected_a" != "$expected_b" ]]

    active_a=1
    first_deploy=$(run_for_host "$EWE_NAMED_HOST_A" deploy --host "$EWE_NAMED_HOST_A" --name "$current" "$first")
    active_b=1
    run_for_host "$EWE_NAMED_HOST_B" deploy --host "$EWE_NAMED_HOST_B" --name "$current" "$second"
    check_reply "$EWE_NAMED_HOST_A" "$expected_a"
    check_reply "$EWE_NAMED_HOST_B" "$expected_b"

    if [[ "$format" == python ]]; then
        repeat=$(run_for_host "$EWE_NAMED_HOST_A" deploy --host "$EWE_NAMED_HOST_A" --name "$current" "$first")
        [[ "${repeat%%$'\n'*}" == "${first_deploy%%$'\n'*}" ]]
    fi

    run_for_host "$EWE_NAMED_HOST_A" stop --host "$EWE_NAMED_HOST_A" --name "$current"
    active_a=0
    assert_empty "$EWE_NAMED_HOST_A"
    check_reply "$EWE_NAMED_HOST_B" "$expected_b"
    run_for_host "$EWE_NAMED_HOST_B" stop --host "$EWE_NAMED_HOST_B" --name "$current"
    active_b=0
    assert_empty "$EWE_NAMED_HOST_B"
    printf '%s: both replies verified and both workloads removed\n' "$format"
done
