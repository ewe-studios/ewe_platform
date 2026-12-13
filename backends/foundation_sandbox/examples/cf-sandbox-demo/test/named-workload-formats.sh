#!/usr/bin/env bash
# Check disposable registered Cloudflare projects with the ordinary operator.
set -euo pipefail

: "${EWE_NAMED_HOST_A:?Set the first disposable registered host}"
: "${EWE_NAMED_HOST_B:?Set the second disposable registered host}"
: "${EWE_NAMED_WORKLOAD_FIXTURES:?Set the directory with a and b source trees}"
test "$EWE_NAMED_HOST_A" != "$EWE_NAMED_HOST_B"
operator=${EWE_SANDBOX_BIN:-ewe_sandbox}
prefix="named-proof-$(od -An -N6 -tx1 /dev/urandom | tr -d ' \n')"
current=""
active_a=0
active_b=0

assert_empty() {
    local entries
    entries=$("$operator" list --host "$1")
    [[ -z "$entries" ]]
}

cleanup() {
    local status=$?
    trap - EXIT
    if (( active_a )); then
        "$operator" stop --host "$EWE_NAMED_HOST_A" --name "$current" || status=1
    fi
    if (( active_b )); then
        "$operator" stop --host "$EWE_NAMED_HOST_B" --name "$current" || status=1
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
    reply=$("$operator" deploy fetch --host "$host" --name "$current" /)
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
    first_deploy=$("$operator" deploy --host "$EWE_NAMED_HOST_A" --name "$current" "$first")
    active_b=1
    "$operator" deploy --host "$EWE_NAMED_HOST_B" --name "$current" "$second"
    check_reply "$EWE_NAMED_HOST_A" "$expected_a"
    check_reply "$EWE_NAMED_HOST_B" "$expected_b"

    if [[ "$format" == python ]]; then
        repeat=$("$operator" deploy --host "$EWE_NAMED_HOST_A" --name "$current" "$first")
        [[ "${repeat%%$'\n'*}" == "${first_deploy%%$'\n'*}" ]]
    fi

    "$operator" stop --host "$EWE_NAMED_HOST_A" --name "$current"
    active_a=0
    assert_empty "$EWE_NAMED_HOST_A"
    check_reply "$EWE_NAMED_HOST_B" "$expected_b"
    "$operator" stop --host "$EWE_NAMED_HOST_B" --name "$current"
    active_b=0
    assert_empty "$EWE_NAMED_HOST_B"
    printf '%s: both replies verified and both workloads removed\n' "$format"
done
