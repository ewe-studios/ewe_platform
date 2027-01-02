#!/usr/bin/env bash
# Boot the exported guest image twice and check both agent services.
# Guide: backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md
set -euo pipefail

if [[ $# != 2 ]]; then
    echo "Usage: $0 libkrun|firecracker BUILD_DIRECTORY" >&2
    exit 2
fi
digest() {
    if command -v sha256sum >/dev/null; then
        sha256sum "$@"
    else
        shasum -a 256 "$@"
    fi
}

driver=$1
bundle=$(cd -- "$2" && pwd)
cli=${AGENT_SANDBOX:-ewe_sandbox}
case "$(uname -s):$(uname -m):$driver" in
    Darwin:arm64:libkrun | Linux:aarch64:libkrun | Linux:aarch64:firecracker)
        arch=aarch64
        kernel_dir="$bundle/arm64"
        kernel=Image
        ;;
    Linux:x86_64:libkrun | Linux:x86_64:firecracker)
        arch=x86_64
        kernel_dir="$bundle/amd64"
        kernel=vmlinux
        ;;
    *) echo "This host cannot run the requested driver and architecture." >&2; exit 2 ;;
esac
if [[ $driver == firecracker && ( ! -r /dev/kvm || ! -w /dev/kvm ) ]]; then
    echo 'Firecracker requires read and write access to /dev/kvm.' >&2
    exit 1
fi
(
    cd "$kernel_dir"
    digest -c SHA256SUMS
)
(
    cd "$bundle"
    digest -c guest.sha256
)
image_file="$bundle/guest.ext4"
image_digest=$(digest "$image_file")
release=$(python3 - "$kernel_dir/build.json" "$bundle/guest.json" "$arch" "${image_digest%% *}" "$image_file" "$driver" <<'PYTHON'
import json
import sys
from pathlib import Path

with open(sys.argv[1]) as file:
    kernel = json.load(file)
with open(sys.argv[2]) as file:
    image = json.load(file)
if kernel["arch"] != sys.argv[3] or image["arch"] != sys.argv[3]:
    raise SystemExit("The kernel and exported image must match the guest architecture.")
if image["rootfs_sha256"] != sys.argv[4]:
    raise SystemExit("The guest image digest differs from its manifest.")
if image["rootfs_size"] != Path(sys.argv[5]).stat().st_size:
    raise SystemExit("The guest image size differs from its manifest.")
profile = {
    ("firecracker", "x86_64"): "FirecrackerX86_64",
    ("firecracker", "aarch64"): "FirecrackerAarch64",
    ("libkrun", "x86_64"): "LibkrunX86_64",
    ("libkrun", "aarch64"): "LibkrunAarch64",
}
if kernel["profile"] != profile[(sys.argv[6], sys.argv[3])]:
    raise SystemExit("The kernel profile does not match the selected driver.")
print(kernel["release"])
PYTHON
)
test -n "$release"
if [[ -f "$bundle/ewe_sandbox_slave-$arch" ]]; then
    export EWE_SANDBOX_SLAVE="$bundle/ewe_sandbox_slave-$arch"
elif [[ -f "$bundle/agent_sandbox-$arch" ]]; then
    export EWE_SANDBOX_SLAVE="$bundle/agent_sandbox-$arch"
fi
export EWE_SANDBOX_DRIVERS="$driver"
unset EWE_SANDBOX_TOKEN EWE_SANDBOX_CONNECT

work=$(mktemp -d "${TMPDIR:-/tmp}/ewe-agent-demo.XXXXXX")
export EWE_SANDBOX_CONFIG_DIR="$work/config"
export EWE_SANDBOX_REGISTRY_DIR="$work/registry"
export EWE_SANDBOX_STATE_DIR="$work/state"
export EWE_SANDBOX_CACHE_DIR=${EWE_SANDBOX_CACHE_DIR:-"$work/cache"}
address="unix:$work/control.sock"
server_pid=
first=
second=
first_service=
second_service=

sandbox() {
    "$cli" "$@"
}

wait_exit() {
    local pid=$1
    for _ in {1..100}; do
        if ! kill -0 "$pid" 2>/dev/null; then return 0; fi
        sleep 0.1
    done
    return 1
}

cleanup() {
    local result=$? id pid
    trap - EXIT
    for id in "$first" "$second"; do
        if [[ -n $id ]]; then
            sandbox stop --require-clean --connect "$address" "$id" || result=1
        fi
    done
    if [[ -n $server_pid ]]; then
        if kill -0 "$server_pid" 2>/dev/null; then
            kill -TERM "$server_pid" || result=1
        fi
        if ! wait_exit "$server_pid"; then
            kill -KILL "$server_pid" || true
            result=1
        fi
        wait "$server_pid" || result=1
    fi
    for pid in "$first_service" "$second_service"; do
        if [[ -n $pid ]]; then
            if ! wait_exit "$pid"; then
                kill -KILL "$pid" || true
                result=1
            fi
            wait "$pid" || true
        fi
    done
    if (( result )); then
        for log in "$work"/*.log; do
            if [[ -f $log ]]; then
                printf 'Diagnostics from %s\n' "$log" >&2
                tail -n 40 "$log" >&2
            fi
        done
    fi
    rm -rf "$work" || result=1
    exit "$result"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

if [[ $driver == firecracker && -n ${EWE_SANDBOX_JAIL_ROOT:-} && -z ${EWE_FIRECRACKER:-} ]]; then
    sandbox image list >/dev/null
    sandbox install --driver firecracker
    sandbox doctor --driver firecracker
fi

printf 'Verified exported guest disk: %s\n' "$image_digest"
"$cli" serve --listen "$address" --driver-order "$driver" >"$work/control.log" 2>&1 &
server_pid=$!
python3 - "$cli" "$address" "$server_pid" "$work/control-ready.log" <<'PYTHON'
import os
import subprocess
import sys
import time

command, address, server_pid, log_path = sys.argv[1:]
deadline = time.monotonic() + 10
with open(log_path, "w") as log:
    while (remaining := deadline - time.monotonic()) > 0:
        try:
            os.kill(int(server_pid), 0)
        except ProcessLookupError:
            raise SystemExit("The sandbox control process exited before List succeeded.")
        try:
            reply = subprocess.run(
                [command, "list", "--connect", address],
                stdout=log,
                stderr=subprocess.STDOUT,
                timeout=remaining,
            )
        except subprocess.TimeoutExpired:
            break
        if reply.returncode == 0:
            sys.exit(0)
        time.sleep(min(0.1, max(0, deadline - time.monotonic())))
raise SystemExit("The sandbox control process did not answer List within ten seconds.")
PYTHON

create() {
    sandbox create --connect "$address" --driver "$driver" \
        --rootfs "$image_file" --kernel "$kernel_dir/$kernel" --memory-mib 512 --vcpus 2
}

exec_guest() {
    local id=$1
    shift
    sandbox exec --connect "$address" "$id" -- "$@" </dev/null
}

verify_guest() {
    local id=$1
    [[ $(exec_guest "$id" /bin/uname -m) == "$arch" ]]
    [[ $(exec_guest "$id" /bin/uname -r) == "$release" ]]
    [[ $(exec_guest "$id" /bin/cat /opt/agent-demo/image-marker) == ewe-sandbox-agent-demo ]]
    printf '%s booted %s %s and read the image marker\n' "$id" "$arch" "$release"
}

wait_ready() {
    local id=$1 pid=$2
    for _ in {1..30}; do
        if exec_guest "$id" /opt/agent-demo/client ready 2>>"$work/$id-ready.log"; then return; fi
        kill -0 "$pid" || return 1
        sleep 0.2
    done
    echo "Agent service in $id did not start." >&2
    return 1
}

first=$(create)
second=$(create)
[[ $first =~ ^[a-f0-9]{12}$ && $second =~ ^[a-f0-9]{12}$ && $first != "$second" ]]
verify_guest "$first"
verify_guest "$second"
for guest in "$first" "$second"; do
    exec_guest "$guest" /bin/sh -ec 'umask 077; printf "%s\n" "$1" > /opt/agent-demo/runtime-id' sh "$guest"
done
for guest in "$first" "$second"; do
    [[ $(exec_guest "$guest" /bin/cat /opt/agent-demo/runtime-id) == "$guest" ]]
done
echo 'The two guests retained different values at the same writable path.'
exec_guest "$first" /opt/agent-demo/start-service.sh first >"$work/first.log" 2>&1 &
first_service=$!
exec_guest "$second" /opt/agent-demo/start-service.sh second >"$work/second.log" 2>&1 &
second_service=$!
wait_ready "$first" "$first_service"
wait_ready "$second" "$second_service"
exec_guest "$first" /opt/agent-demo/client create first-agent 'first ready'
exec_guest "$second" /opt/agent-demo/client create second-agent 'second ready'

sandbox stop --require-clean --connect "$address" "$first"
test ! -e "$EWE_SANDBOX_STATE_DIR/$first"
wait_exit "$first_service"
if exec_guest "$first" /opt/agent-demo/client ready >"$work/stopped.log" 2>&1; then
    echo 'The stopped guest still answers.' >&2
    exit 1
fi
first=
[[ $(exec_guest "$second" /bin/cat /opt/agent-demo/runtime-id) == "$second" ]]
exec_guest "$second" /opt/agent-demo/client turn second-agent 'second ready'
sandbox stop --require-clean --connect "$address" "$second"
test ! -e "$EWE_SANDBOX_STATE_DIR/$second"
wait_exit "$second_service"
second=
[[ $(digest "$image_file") == "$image_digest" ]]
echo 'Both guest services stopped, their run directories are gone, and the image digest matches.'
