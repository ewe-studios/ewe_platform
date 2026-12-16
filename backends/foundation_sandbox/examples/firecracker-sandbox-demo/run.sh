#!/usr/bin/env bash
# Boot and check two guests using the verified artifacts and the sandbox CLI.
set -euo pipefail

demo_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
source "$demo_dir/demo.conf"
if [[ $# -ne 1 || $(uname -s) != Linux || $(uname -m) != x86_64 ]]; then
    echo "Usage on x86-64 Linux: $0 ARTIFACT_DIRECTORY" >&2
    exit 2
fi
out=$(cd -- "$1" && pwd)
(
    cd -- "$out"
    sha256sum --strict --check SHA256SUMS
)
cli="$out/agent_sandbox"
export EWE_FIRECRACKER_NET="$cli"
unset EWE_SANDBOX_SLAVE
chmod u+x -- "$cli"
if grep -Eq '^[[:xdigit:]]{64}  agent_sandbox-x86_64$' "$out/SHA256SUMS"; then
    export EWE_SANDBOX_SLAVE="$out/agent_sandbox-x86_64"
    chmod u+x -- "$EWE_SANDBOX_SLAVE"
fi
test -x "$cli"
test -r /dev/kvm && test -w /dev/kvm || {
    echo "The current user needs read and write access to /dev/kvm." >&2
    exit 1
}
unset EWE_SANDBOX_TOKEN EWE_SANDBOX_CONNECT
dns=$(awk '$1 == "nameserver" && $2 ~ /^[0-9]+[.][0-9]+[.][0-9]+[.][0-9]+$/ { print $2; exit }' /etc/resolv.conf)
if [[ -z "$dns" ]]; then
    echo "No IPv4 DNS resolver is listed in /etc/resolv.conf." >&2
    exit 1
fi

work=$(mktemp -d /tmp/ewe-fc-run.XXXXXX)
export EWE_SANDBOX_CONFIG_DIR="$work/config"
export EWE_SANDBOX_STATE_DIR="$work/state"
export EWE_SANDBOX_CACHE_DIR="$work/cache"
export EWE_SANDBOX_REGISTRY_DIR="$work/registry"
address="unix:$work/control.sock"
server_pid=
first_id=
second_id=
first_service=
second_service=

trace() {
    printf '%q ' "$@" >&2
    printf '\n' >&2
}

sandbox() {
    trace "$cli" "$@"
    "$cli" "$@"
}

wait_for_exit() {
    local pid=$1
    for _ in {1..100}; do
        if ! kill -0 "$pid" 2>/dev/null; then return 0; fi
        sleep 0.1
    done
    return 1
}

cleanup() {
    local status=$? id pid
    trap - EXIT
    for id in "$first_id" "$second_id"; do
        if [[ -n "$id" ]] && ! timeout --kill-after=2s 15s "$cli" stop --connect "$address" "$id"; then
            echo "Cleanup failed for guest $id." >&2
            status=1
        fi
    done
    if [[ -n "$server_pid" ]]; then
        if kill -0 "$server_pid" 2>/dev/null; then
            kill -TERM "$server_pid" || status=1
        fi
        if ! wait_for_exit "$server_pid"; then
            echo "The control plane did not stop within ten seconds." >&2
            kill -KILL "$server_pid" || :
            status=1
        fi
        wait "$server_pid" || status=1
    fi
    for pid in "$first_service" "$second_service"; do
        if [[ -n "$pid" ]]; then
            # Guest shutdown closes the command stream.
            if ! wait_for_exit "$pid"; then
                echo "The guest service command did not stop within ten seconds." >&2
                kill -KILL "$pid" || :
                status=1
            fi
            wait "$pid" || :
        fi
    done
    if (( status != 0 )); then
        for log in "$work/server.log" "$work/first-service.log" "$work/second-service.log"; do
            if [[ -f "$log" ]]; then
                printf 'Last lines of %s\n' "$log" >&2
                tail -n 80 -- "$log" >&2
            fi
        done
    fi
    rm -rf -- "$work" || status=1
    exit "$status"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

root_args=(--rootfs "$out/rootfs.ext4" --kernel "$out/vmlinux")
kernel_release_file="$out/kernel-release"
kernel_checksum=
if [[ -f "$out/named-base-key" ]]; then
    read -r named_base < "$out/named-base-key"
    [[ "$named_base" =~ ^[a-f0-9]{32}$ ]]
    sandbox image list >/dev/null
    name_dir="$EWE_SANDBOX_CACHE_DIR/kernel-build"
    mkdir -p -- "$name_dir"
    cp -R --sparse=always -- "$out/cache/images" "$EWE_SANDBOX_CACHE_DIR/"
    cp -R --sparse=always -- "$out/cache/kernel-build/"{entries,tags,Kernelfile.lock} "$name_dir/"
    kernel_key=$(cat "$name_dir/tags/packet-capture")
    [[ "$kernel_key" =~ ^[a-f0-9]{64}$ ]]
    kernel_entry="$name_dir/entries/$kernel_key"
    kernel_checksum=$(sha256sum "$kernel_entry/vmlinux" | cut -d ' ' -f 1)
    kernel_release_file="$kernel_entry/kernel-release"
    jq -e --arg sha "$kernel_checksum" '.kernel_sha256 == $sha' "$kernel_entry/build.json"
fi

sandbox install --driver firecracker
if [[ -z ${EWE_SANDBOX_SLAVE:-} ]]; then
    test -x "$EWE_SANDBOX_CACHE_DIR/tools/guest/x86_64/agent_sandbox" || {
        echo 'The host package must contain the embedded x86-64 Linux guest.' >&2
        exit 1
    }
fi

if [[ -n "$kernel_checksum" ]]; then
    printf 'FROM image:%s\nKERNEL packet-capture\n' "$named_base" > "$work/Sandboxfile"
    named_image=$(sandbox image build --file "$work/Sandboxfile" --size-mib "$DEMO_IMAGE_SIZE_MIB" "$work")
    [[ "$named_image" =~ ^[a-f0-9]{32}$ ]]
    jq -e '.kernel == "packet-capture"' "$EWE_SANDBOX_CACHE_DIR/images/store/$named_image/manifest.json"
    root_args=(--image-key "$named_image")
fi

trace "$cli" serve --listen "$address" --driver-order firecracker
"$cli" serve --listen "$address" --driver-order firecracker >"$work/server.log" 2>&1 &
server_pid=$!
for _ in {1..100}; do
    if [[ -S "$work/control.sock" ]]; then break; fi
    kill -0 "$server_pid"
    sleep 0.1
done
test -S "$work/control.sock"

first_id=$(sandbox create --connect "$address" --driver firecracker \
    "${root_args[@]}" --network host --dns "$dns" \
    --publish "127.0.0.1:$DEMO_FIRST_PORT:$DEMO_GUEST_PORT")
second_id=$(sandbox create --connect "$address" --driver firecracker \
    "${root_args[@]}" --network host --dns "$dns" \
    --publish "127.0.0.1:$DEMO_SECOND_PORT:$DEMO_GUEST_PORT")
[[ "$first_id" =~ ^[a-f0-9]{12}$ && "$second_id" =~ ^[a-f0-9]{12}$ && "$first_id" != "$second_id" ]]
printf 'Started two independent guests, %s and %s.\n' "$first_id" "$second_id"

read -r expected_kernel < "$kernel_release_file"
for id in "$first_id" "$second_id"; do
    if [[ -n "$kernel_checksum" ]]; then
        test "$(cat "$EWE_SANDBOX_STATE_DIR/$id/kernel.sha256")" = "$kernel_checksum"
        printf 'Guest %s selected verified kernel %s.\n' "$id" "$kernel_checksum"
    fi
    release=$(sandbox exec --connect "$address" "$id" -- /usr/bin/uname -r </dev/null)
    if [[ "$release" != "$expected_kernel" ]]; then
        printf 'Guest %s reports Linux %s. Expected %s.\n' "$id" "$release" "$expected_kernel" >&2
        exit 1
    fi
    printf 'Guest %s reports Linux %s.\n' "$id" "$release"
    sandbox exec --connect "$address" "$id" -- /usr/bin/python3 --version </dev/null
    sandbox exec --connect "$address" "$id" -- /usr/bin/python3 -c \
        'import pathlib; argv = pathlib.Path("/proc/1/cmdline").read_bytes(); assert argv == b"/init\0slave\0", repr(argv); print("Process 1 is /init slave")' \
        </dev/null
done

write_file() {
    sandbox exec --connect "$address" "$1" -- /usr/bin/python3 -c \
        'import pathlib, sys; pathlib.Path("/tmp/demo.txt").write_text(sys.argv[1])' "$2" </dev/null
}
read_file() {
    sandbox exec --connect "$address" "$1" -- /usr/bin/python3 -c \
        'import pathlib; print(pathlib.Path("/tmp/demo.txt").read_text(), end="")' </dev/null
}
write_file "$first_id" firecracker-first
write_file "$second_id" firecracker-second
first_contents=$(read_file "$first_id")
second_contents=$(read_file "$second_id")
if [[ "$first_contents" != firecracker-first || "$second_contents" != firecracker-second ]]; then
    echo "The guest file round-trip returned unexpected contents." >&2
    exit 1
fi
printf 'Guest file round-trip returned %s and %s.\n' "$first_contents" "$second_contents"

for id in "$first_id" "$second_id"; do
    sandbox exec --connect "$address" "$id" -- /usr/bin/python3 \
        /opt/firecracker-demo/check_internet.py "$DEMO_INTERNET_URL" </dev/null
done

trace "$cli" exec --connect "$address" "$first_id" -- \
    /usr/bin/python3 /opt/firecracker-demo/server.py firecracker-first "$DEMO_GUEST_PORT"
"$cli" exec --connect "$address" "$first_id" -- \
    /usr/bin/python3 /opt/firecracker-demo/server.py firecracker-first "$DEMO_GUEST_PORT" \
    </dev/null >"$work/first-service.log" 2>&1 &
first_service=$!
trace "$cli" exec --connect "$address" "$second_id" -- \
    /usr/bin/python3 /opt/firecracker-demo/server.py firecracker-second "$DEMO_GUEST_PORT"
"$cli" exec --connect "$address" "$second_id" -- \
    /usr/bin/python3 /opt/firecracker-demo/server.py firecracker-second "$DEMO_GUEST_PORT" \
    </dev/null >"$work/second-service.log" 2>&1 &
second_service=$!

probe=$(cat "$demo_dir/check_service.py")
check_guest_service() {
    local id=$1 label=$2
    trace "$cli" exec --connect "$address" "$id" -- \
        /usr/bin/python3 -c "$probe" "$label" "$DEMO_GUEST_PORT"
    if ! timeout --kill-after=2s 15s "$cli" exec --connect "$address" "$id" -- \
        /usr/bin/python3 -c "$probe" "$label" "$DEMO_GUEST_PORT" </dev/null; then
        printf 'Guest service readiness failed for %s.\n' "$label" >&2
        return 1
    fi
}
check_guest_service "$first_id" firecracker-first
check_guest_service "$second_id" firecracker-second

service_reply() {
    curl --noproxy '*' --fail --silent --show-error --connect-timeout 1 --max-time 2 \
        "http://127.0.0.1:$1/identity"
}
port_is_open() {
    timeout 2 bash -c 'exec 3<>"/dev/tcp/127.0.0.1/$1"' _ "$1" 2>/dev/null
}

wait_for_reply() {
    local port=$1 expected=$2 pid=$3 reply deadline=$((SECONDS + 10))
    while (( SECONDS < deadline )); do
        if ! kill -0 "$pid" 2>/dev/null; then
            echo "The guest service command exited before host port $port answered." >&2
            return 1
        fi
        if reply=$(service_reply "$port" 2>/dev/null); then
            if [[ "$reply" == "$expected" ]]; then return 0; fi
            printf 'Host port %s answered %s. Expected %s.\n' "$port" "$reply" "$expected" >&2
            return 1
        fi
        sleep 0.2
    done
    echo "The guest service passed its local check. Host forwarding did not answer on port $port." >&2
    return 1
}
wait_for_reply "$DEMO_FIRST_PORT" firecracker-first "$first_service"
wait_for_reply "$DEMO_SECOND_PORT" firecracker-second "$second_service"
kill -0 "$first_service" "$second_service"
first_reply=$(service_reply "$DEMO_FIRST_PORT")
second_reply=$(service_reply "$DEMO_SECOND_PORT")
[[ "$first_reply" == firecracker-first && "$second_reply" == firecracker-second ]]
printf 'Both Python services are running. The host received %s and %s.\n' "$first_reply" "$second_reply"

sandbox stop --connect "$address" --require-clean "$first_id"
test ! -e "$EWE_SANDBOX_STATE_DIR/$first_id"
first_id=
if port_is_open "$DEMO_FIRST_PORT"; then
    echo "The first guest port remains open after shutdown." >&2
    exit 1
fi
[[ $(service_reply "$DEMO_SECOND_PORT") == firecracker-second ]]
printf 'The second Python service still responds after the first guest stops.\n'

sandbox stop --connect "$address" --require-clean "$second_id"
test ! -e "$EWE_SANDBOX_STATE_DIR/$second_id"
second_id=
if port_is_open "$DEMO_SECOND_PORT"; then
    echo "The second guest port remains open after shutdown." >&2
    exit 1
fi
[[ -z $(sandbox list --connect "$address") ]]
printf 'Both guests shut down cleanly. Their run directories and published ports are gone.\n'
