#!/usr/bin/env bash
# Check two networked Firecracker guests with a staged Linux operator.
set -euo pipefail

if [[ $# != 4 ]]; then
    echo "Usage: $0 ABSOLUTE_OPERATOR RELEASE_CATALOG PYTHON_EXT4 DISK_SHA256" >&2
    exit 2
fi
operator=$(realpath -- "$1")
catalog=$(realpath -- "$2")
source_disk=$(realpath -- "$3")
expected_digest=$4
expected_exe=$(realpath -- "${EWE_FIRECRACKER:-$operator}")
jailed=0
launch=()
if [[ ${EWE_SANDBOX_TEST_UNJAILED:-0} == 1 ]]; then
    export EWE_SANDBOX_ALLOW_UNJAILED=1
    launch=(--unjailed)
elif [[ -n ${EWE_SANDBOX_JAIL_ROOT:-} && -z ${EWE_FIRECRACKER:-} ]]; then
    jailed=1
fi
test -x "$operator"
test -r "$catalog"
test "$(sha256sum "$source_disk" | cut -d' ' -f1)" = "$expected_digest"

work=$(mktemp -d /tmp/ewe-linked-demo.XXXXXX)
export EWE_SANDBOX_CONFIG_DIR="$work"
unset EWE_SANDBOX_SLAVE EWE_SANDBOX_CONNECT EWE_SANDBOX_STATE_DIR EWE_SANDBOX_CACHE_DIR EWE_SANDBOX_TOKEN
if [[ -n ${EWE_FIRECRACKER:-} ]]; then
    export EWE_FIRECRACKER_NET="$operator"
else
    unset EWE_FIRECRACKER_NET
fi
address="unix:$work/control.sock"
server=
first=
second=
logs=()
cleanup() {
    local result=$? id log_fd
    trap - EXIT
    for id in "$first" "$second"; do
        if [[ -n $id ]]; then
            "$operator" stop --connect "$address" "$id" || result=1
        fi
    done
    if [[ -n $server ]]; then
        kill -TERM "$server" 2>/dev/null || true
        wait "$server" || result=1
    fi
    if (( result )); then
        for log_fd in "${logs[@]}"; do
            tail -n 30 "/proc/$$/fd/$log_fd" >&2 || true
        done
        if [[ -r $work/control.log ]]; then
            tail -n 30 "$work/control.log" >&2
        fi
    fi
    rm -rf -- "$work"
    exit "$result"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

"$operator" install --driver firecracker --release-catalog "$catalog"
"$operator" doctor --driver firecracker
cp --reflink=auto --sparse=always "$source_disk" "$work/guest.ext4"
"$operator" serve --listen "$address" --driver-order firecracker >"$work/control.log" 2>&1 &
server=$!
for _ in {1..100}; do
    [[ -S $work/control.sock ]] && break
    kill -0 "$server"
    sleep .05
done
test -S "$work/control.sock"

read -r first_port second_port < <(python3 - <<'PYTHON'
import socket
with socket.socket() as first, socket.socket() as second:
    first.bind(("127.0.0.1", 0))
    second.bind(("127.0.0.1", 0))
    print(first.getsockname()[1], second.getsockname()[1])
PYTHON
)
create() {
    "$operator" create --connect "$address" --driver firecracker "${launch[@]}" --rootfs "$work/guest.ext4" \
        --kernel-name ewe/linux-kernel:6.1.155 --network host --publish "127.0.0.1:$1:8080"
}

first=$(create "$first_port")
second=$(create "$second_port")
[[ $first =~ ^[a-f0-9]{12}$ && $second =~ ^[a-f0-9]{12}$ && $first != "$second" ]]
guest_service=$(cat <<'PYTHON'
import http.server
import os
import sys

value = sys.argv[1].encode()

class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.send_header("Content-Length", str(len(value)))
        self.end_headers()
        self.wfile.write(value)

server = http.server.HTTPServer(("0.0.0.0", 8080), Handler)
if os.fork():
    os._exit(0)
os.setsid()
with open("/dev/null", "r+") as quiet:
    for fd in range(3):
        os.dup2(quiet.fileno(), fd)
server.serve_forever()
PYTHON
)
run_guest() {
    local id=$1 runtime="$work/state/$1" helper monitor status fd
    test "$("$operator" exec --connect "$address" "$id" -- /bin/uname -m </dev/null)" = "$(uname -m)"
    test "$("$operator" exec --connect "$address" "$id" -- /bin/uname -r </dev/null)" = "6.1.155"
    "$operator" exec --connect "$address" "$id" -- /usr/local/bin/python3 -c "$guest_service" "$id" </dev/null
    exec {fd}<"$runtime/vmm.log"
    logs+=("$fd")
    if (( jailed )); then
        local jail="$EWE_SANDBOX_JAIL_ROOT/ewe_sandbox/$id/root"
        local group="/sys/fs/cgroup/$EWE_SANDBOX_JAIL_CGROUP/$id"
        monitor=$(cat "$runtime/pid")
        test "$(cat "$jail/ewe_sandbox.pid")" = "$monitor"
        test "$(stat -Lc '%d:%i' "/proc/$monitor/root")" = "$(stat -Lc '%d:%i' "$jail")"
        cmp "$operator" "/proc/$monitor/exe"
        grep -Fx "$monitor" "$group/cgroup.procs"
        grep -Eq '^NSpid:.*[[:space:]]1$' "/proc/$monitor/status"
        awk '/^Uid:|^Gid:/' "/proc/$monitor/status"
        cat "$group/memory.max" "$group/cpu.max" "$group/pids.max"
    else
        helper=$(cat "$runtime/pid")
        monitor=$(pgrep -P "$helper" -f 'firecracker|fc_monitor')
        test "$(readlink "/proc/$monitor/exe")" = "$expected_exe"
    fi
    for status in /proc/"$monitor"/task/*/status; do
        grep -E '^Name:|^Seccomp:|^Seccomp_filters:' "$status"
        grep -qE '^Seccomp:[[:space:]]+2$' "$status"
    done
    printf '%s\n' "$monitor"
}

# Record the policy and the monitor process identifier before stopping the guest.
run_guest "$first" >"$work/first-process"
run_guest "$second" >"$work/second-process"
cat "$work/first-process" "$work/second-process"

check_response() {
    local port=$1 id=$2 actual
    actual=$(curl -fsS --retry 10 --retry-connrefused --max-time 2 "http://127.0.0.1:$port/")
    test "$actual" = "$id"
    printf 'Guest %s returns its own response.\n' "$id"
}
check_stopped() {
    local id=$1 port=$2 pid
    pid=$(tail -n 1 "$3")
    test ! -e "$work/state/$id"
    if (( jailed )); then
        test ! -e "$EWE_SANDBOX_JAIL_ROOT/ewe_sandbox/$id"
        test ! -e "/sys/fs/cgroup/$EWE_SANDBOX_JAIL_CGROUP/$id"
    fi
    if kill -0 "$pid" 2>/dev/null; then return 1; fi
    if curl -fsS --max-time 2 "http://127.0.0.1:$port/" >/dev/null 2>&1; then return 1; fi
}

check_response "$first_port" "$first"
check_response "$second_port" "$second"
"$operator" stop --connect "$address" --require-clean "$first"
check_stopped "$first" "$first_port" "$work/first-process"
first=
check_response "$second_port" "$second"
"$operator" stop --connect "$address" --require-clean "$second"
check_stopped "$second" "$second_port" "$work/second-process"
second=
test "$(sha256sum "$source_disk" | cut -d' ' -f1)" = "$expected_digest"
cmp "$work/guest.ext4" "$source_disk"
echo 'Both guest processes and ports are gone. The source disk is unchanged.'
