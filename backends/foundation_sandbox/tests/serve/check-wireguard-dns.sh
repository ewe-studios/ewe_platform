#!/usr/bin/env bash
# Check a saved WireGuard host after the private resolver changes its answer.
set -euo pipefail
umask 077
operator=${1:?Supply the path to the installed ewe_sandbox command.}
test -x "$operator"
base=$(mktemp -d "${TMPDIR:-/tmp}/ewe-wg-dns.XXXXXXXX")
host_dir="$base/host"
client_dir="$base/client"
alias_host=wireguard.replay.invalid
server=
stage=prepare
cleanup() {
    status=$?
    if [[ -n "$server" ]]; then
        kill "$server" 2>/dev/null || true
        wait "$server" || true
    fi
    if [[ $status != 0 ]]; then
        printf 'First failing stage: %s\n' "$stage" >&2
    fi
    rm -rf -- "$base"
}
trap cleanup EXIT
port=$(python3 - <<'PY'
import socket
with socket.socket() as sock:
    sock.bind(("127.0.0.1",0))
    print(sock.getsockname()[1])
PY
)
export EWE_SANDBOX_SLAVE=${EWE_SANDBOX_SLAVE:-"$HOME/config/ewe_sandbox/cache/tools/guest/x86_64/agent_sandbox"}
test -x "$EWE_SANDBOX_SLAVE"
export EWE_SANDBOX_CONFIG_DIR="$client_dir"
mkdir -p "$host_dir" "$client_dir"
printf '%s\n' '127.0.0.1 localhost' > "$base/hosts"
printf '127.0.0.2 %s\n' "$alias_host" >> "$base/hosts"
client() {
    unshare --user --map-root-user --mount bash -c \
        'set -e; mount --bind "$1" /etc/hosts; shift; exec "$@"' _ "$base/hosts" "$operator" "$@"
}
switch_answer() {
    printf '%s\n%s %s\n' '127.0.0.1 localhost' "$1" "$alias_host" > "$base/hosts"
    unshare --user --map-root-user --mount bash -c \
        'set -e; mount --bind "$1" /etc/hosts; result=$(getent ahostsv4 "$2" | head -1); test "${result%% *}" = "$3"' \
        _ "$base/hosts" "$alias_host" "$1"
}
start_server() {
    local address=$1 state=$2
    : > "$base/server.log"
    EWE_SANDBOX_CONFIG_DIR="$state" "$operator" serve --wireguard --address "$address" \
        --port "$port" --endpoint "https://$alias_host:$port" --driver docker </dev/null >"$base/server.log" 2>&1 &
    server=$!
    for _ in {1..100}; do
        if grep -q 'listening on https:' "$base/server.log"; then
            return
        fi
        kill -0 "$server"
        sleep .1
    done
    return 1
}
stop_server() {
    kill "$server"
    wait "$server"
    server=
}
stage=original-listener
start_server 127.0.0.2 "$host_dir"
stage=enrollment
EWE_SANDBOX_CONFIG_DIR="$host_dir" "$operator" hosts invite --valid-for-seconds 120 > "$base/invitation"
client hosts add wireguard replay-peer --addr "$alias_host" --port "$port" --invitation-stdin < "$base/invitation" > "$base/enrollment.log" 2>&1
rm -f "$base/invitation"
stage=original-saved-probe
client list --host replay-peer > "$base/original-list"
test ! -s "$base/original-list"
stop_server
stage=changed-address
switch_answer 127.0.0.3
start_server 127.0.0.3 "$host_dir"
stage=changed-direct-probe
# The outside port only enrolls clients. It cannot serve a management request.
status=$(curl --noproxy '*' --insecure --silent --show-error --max-time 5 \
    --output /dev/null --write-out '%{http_code}' \
    --header 'Content-Type: application/json' --data '{}' \
    "https://127.0.0.3:$port/ewe.sandbox.control.v1.SandboxService/Probe")
test "$status" = 404
stage=changed-saved-probe
client list --host replay-peer > "$base/changed-list"
test ! -s "$base/changed-list"
printf '%s\n' 'The saved host authenticated after the resolver answer changed.'
stage=changed-address-lifecycle
client create --host replay-peer --name dns-replay --driver docker --image alpine:3.22 > "$base/id" 2> "$base/create.log"
client exec --name dns-replay -- /bin/echo 'dns-replay-saved-identity' </dev/null > "$base/result"
test "$(cat "$base/result")" = dns-replay-saved-identity
client stop --name dns-replay
client list --host replay-peer > "$base/end-list"
test ! -s "$base/end-list"
stop_server
stage=untrusted-replacement
switch_answer 127.0.0.4
mkdir "$base/other"
start_server 127.0.0.4 "$base/other"
if client list --host replay-peer > "$base/negative.log" 2>&1; then
    printf 'An unrelated host was accepted.\n' >&2
    exit 1
fi
grep -Eq 'deadline|unavailable|credential|unauthenticated|identity' "$base/negative.log"
stop_server
stage=final-trust
switch_answer 127.0.0.3
start_server 127.0.0.3 "$host_dir"
client list --host replay-peer > "$base/last-list"
test ! -s "$base/last-list"
printf '%s\n' 'An unrelated host failed authentication. The same saved host reconnected after restoration.'
