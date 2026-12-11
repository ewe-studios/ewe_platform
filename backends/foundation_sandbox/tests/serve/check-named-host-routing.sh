#!/usr/bin/env bash
# Run the named routing acceptance against two local control planes.
set -euo pipefail
umask 077
operator=${1:?Supply the installed ewe_sandbox command.}
test -x "$operator"
export EWE_SANDBOX_SLAVE=${EWE_SANDBOX_SLAVE:-"$HOME/config/ewe_sandbox/cache/tools/guest/x86_64/agent_sandbox"}
test -x "$EWE_SANDBOX_SLAVE"
root=$(mktemp -d "${TMPDIR:-/tmp}/ewe-named-route.XXXXXXXX")
export EWE_SANDBOX_CONFIG_DIR="$root/client"
mkdir "$root/client"
pids=()
stage=prepare
cleanup() {
    local failure=$?
    for pid in "${pids[@]}"; do
        kill "$pid" 2>/dev/null || true
        wait "$pid" || true
    done
    if [[ $failure != 0 ]]; then
        printf 'First failing stage: %s\n' "$stage" >&2
    fi
    rm -rf -- "$root"
}
trap cleanup EXIT
read -r tower_port lab_port < <(python3 - <<'PY'
import socket
with socket.socket() as tower, socket.socket() as lab:
    tower.bind(("127.0.0.1",0))
    lab.bind(("127.0.0.1",0))
    print(tower.getsockname()[1], lab.getsockname()[1])
PY
)
register() {
    local host=$1 port=$2 folder="$root/$1" pid
    mkdir "$folder"
    : > "$folder/listener.log"
    EWE_SANDBOX_CONFIG_DIR="$folder" "$operator" serve --address 127.0.0.1 \
        --port "$port" --driver docker </dev/null >"$folder/listener.log" 2>&1 &
    pid=$!
    pids+=("$pid")
    for _ in {1..100}; do
        if grep -q 'listening on https:' "$folder/listener.log"; then
            break
        fi
        kill -0 "$pid"
        sleep .1
    done
    grep -q 'listening on https:' "$folder/listener.log"
    stage="invite-$host"
    EWE_SANDBOX_CONFIG_DIR="$folder" "$operator" invite --endpoint "https://127.0.0.1:$port" \
        --valid-for-seconds 120 > "$folder/invitation"
    stage="add-$host"
    "$operator" hosts add "$host" < "$folder/invitation" > "$folder/enrollment.log"
    rm -f "$folder/invitation"
}
for host in darktower lab; do
    stage="register-$host"
    if [[ "$host" == darktower ]]; then
        register "$host" "$tower_port"
    else
        register "$host" "$lab_port"
    fi
    stage="create-$host"
    "$operator" create --host "$host" --name build --driver docker --image alpine:3.22 \
        </dev/null >"$root/$host/id" 2>"$root/$host/create.log"
    "$operator" exec --host "$host" --name build -- /bin/sh -c \
        'printf "%s\n" "$1" > /tmp/ewe-route-reply' _ "reply-from-$host" </dev/null
done
test -s "$root/darktower/id"
test -s "$root/lab/id"
test "$(cat "$root/darktower/id")" != "$(cat "$root/lab/id")"
stage=reject-ambiguous
if "$operator" exec --name build -- /bin/touch /tmp/ewe-ambiguous-action \
    </dev/null >"$root/ambiguous.out" 2>"$root/ambiguous.log"; then
    printf 'An unqualified name executed on an ambiguous route.\n' >&2
    exit 1
fi
grep -Fq darktower "$root/ambiguous.log"
grep -Fq lab "$root/ambiguous.log"
test ! -s "$root/ambiguous.out"
printf '%s\n' 'The ambiguous command reported darktower and lab.'
for host in darktower lab; do
    stage="select-$host"
    "$operator" exec --host "$host" --name build -- /bin/sh -c \
        'test ! -e /tmp/ewe-ambiguous-action && cat /tmp/ewe-route-reply' \
        </dev/null > "$root/$host/reply"
    test "$(cat "$root/$host/reply")" = "reply-from-$host"
done
printf '%s\n' 'Neither guest received the ambiguous command. Each qualified call returned its own reply.'
stage=reject-duplicate
if "$operator" create --host darktower --name build --driver docker --image alpine:3.22 \
    </dev/null >"$root/duplicate.out" 2>"$root/duplicate.log"; then
    printf 'The host accepted a duplicate sandbox name.\n' >&2
    exit 1
fi
grep -Eiq 'conflict|already' "$root/duplicate.log"
"$operator" exec --host darktower --name build -- /bin/cat /tmp/ewe-route-reply \
    </dev/null > "$root/darktower/original"
test "$(cat "$root/darktower/original")" = "reply-from-darktower"
for host in darktower lab; do
    stage="cleanup-$host"
    "$operator" stop --host "$host" --name build </dev/null
    "$operator" list --host "$host" </dev/null >"$root/$host/end-list"
    test ! -s "$root/$host/end-list"
done
printf '%s\n' 'Duplicate creation preserved the original. Both named sandboxes stopped and each host list is empty.'
