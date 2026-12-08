#!/usr/bin/env bash
# Assemble a guest image, boot it twice, and check both agent services.
set -euo pipefail

if [[ $# != 2 ]]; then
    echo "Usage: $0 libkrun|firecracker BUILD_DIRECTORY" >&2
    exit 2
fi
driver=$1
bundle=$(cd -- "$2" && pwd)
demo=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
cli=${AGENT_SANDBOX:-agent_sandbox}
case "$(uname -s):$(uname -m):$driver" in
    Darwin:arm64:libkrun | Linux:aarch64:libkrun | Linux:aarch64:firecracker)
        arch=aarch64
        kernel=Image
        ;;
    Linux:x86_64:libkrun | Linux:x86_64:firecracker)
        arch=x86_64
        kernel=vmlinux
        ;;
    *) echo "This host cannot run the requested driver and architecture." >&2; exit 2 ;;
esac
if [[ $driver == firecracker && ( ! -r /dev/kvm || ! -w /dev/kvm ) ]]; then
    echo 'Firecracker requires read and write access to /dev/kvm.' >&2
    exit 1
fi
(
    cd "$bundle"
    for file in "$kernel" kernel-release kernel-build.json base.tar \
        "agent_sandbox-$arch" ai_agentrpc agent_demo_client; do
        grep -Fq "  $file" SHA256SUMS || {
            printf 'SHA256SUMS omits %s.\n' "$file" >&2
            exit 1
        }
    done
    shasum -a 256 -c SHA256SUMS
)
read -r release < "$bundle/kernel-release"
if [[ $release != *"-ewe-agent-$driver" ]]; then
    echo "The kernel release $release does not match the $driver demo profile." >&2
    exit 1
fi
export EWE_SANDBOX_SLAVE="$bundle/agent_sandbox-$arch"
export EWE_SANDBOX_DRIVERS="$driver"
unset EWE_SANDBOX_TOKEN EWE_SANDBOX_CONNECT

work=$(mktemp -d /tmp/ewe-agent-demo.XXXXXX)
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

mkdir -m 0755 "$work/payload"
install -m 0644 "$demo/Sandboxfile" "$work/Sandboxfile"
install -m 0644 "$demo"/{image-marker,model_fixture.py,openrouter.json,service.json} "$work/payload"
install -m 0755 "$demo/start-service.sh" "$bundle/ai_agentrpc" "$work/payload"
install -m 0755 "$bundle/agent_demo_client" "$work/payload/client"
sandbox image import "tar:$bundle/base.tar" --tag agent-demo-base --size-mib 256
image=$(sandbox image build --file "$work/Sandboxfile" --size-mib 256 "$work")
[[ $image =~ ^[a-f0-9]{32}$ ]]
image_file="$EWE_SANDBOX_CACHE_DIR/images/store/$image/rootfs.ext4"
image_digest=$(shasum -a 256 "$image_file")
printf 'Built Sandboxfile image %s: %s\n' "$image" "$image_digest"
sandbox serve --listen "$address" --driver-order "$driver" >"$work/control.log" 2>&1 &
server_pid=$!
for _ in {1..100}; do
    [[ -S $work/control.sock ]] && break
    kill -0 "$server_pid"
    sleep 0.1
done
test -S "$work/control.sock"

create() {
    sandbox create --connect "$address" --driver "$driver" \
        --image-key "$image" --kernel "$bundle/$kernel" --memory-mib 512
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
exec_guest "$second" /opt/agent-demo/client turn second-agent 'second ready'
sandbox stop --require-clean --connect "$address" "$second"
test ! -e "$EWE_SANDBOX_STATE_DIR/$second"
wait_exit "$second_service"
second=
[[ $(shasum -a 256 "$image_file") == "$image_digest" ]]
echo 'Both guest services stopped, their run directories are gone, and the image digest matches.'
