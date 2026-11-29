#!/usr/bin/env bash
# The live proof of the agent host (issues #1367, #1368 and #1370).
#
# WHAT: deploy the preview Worker of `wrangler.agent-proof.toml`, create and
# read back a Worker-local sandbox, call `GetCapabilities`, `CreateInstance` and
# `ChatStream` on the agent runtime inside the sandbox Durable Object (DO), show
# the answer and a bounded log tail, then delete the Worker.
#
# WHY: the DO has no container binding, so no container starts. The Worker-local
# sandbox has no DO and no container.
#
# HOW: `wrangler` uses `CLOUDFLARE_API_TOKEN` when it is set, and otherwise its
# own OAuth login. `OPENROUTER_API_KEY` is the model secret. The script deletes
# the Worker on every exit path.

set -euo pipefail
cd "$(dirname "$0")/.."

config="wrangler.agent-proof.toml"
worker_name="ewe-agent-host-proof"
log_file="$(mktemp -t agent-proof-tail.XXXXXX.json)"
tail_pid=""

cleanup() {
    if [ -n "${tail_pid}" ]; then
        kill "${tail_pid}" 2>/dev/null || true
        wait "${tail_pid}" 2>/dev/null || true
    fi
    echo "--- deleting the preview Worker ---"
    wrangler delete "${worker_name}" --config "${config}" --force || true
    echo "--- containers that remain (none is expected) ---"
    wrangler containers list 2>/dev/null || true
    rm -f "${log_file}"
}
trap cleanup EXIT

if [ -z "${OPENROUTER_API_KEY:-}" ]; then
    echo "set OPENROUTER_API_KEY" >&2
    exit 2
fi

echo "--- build ---"
worker-build --release

echo "--- deploy ---"
deploy_log="$(wrangler deploy --config "${config}" 2>&1)"
printf '%s\n' "${deploy_log}"
url="$(printf '%s\n' "${deploy_log}" \
    | sed -E 's/\x1B\[[0-9;]*[mK]//g' \
    | grep -Eo 'https://[A-Za-z0-9._-]+\.workers\.dev' | head -1)"
if [ -z "${url}" ]; then
    echo "the deploy printed no workers.dev URL" >&2
    exit 1
fi
echo "the preview URL is ${url}"

printf '%s' "${OPENROUTER_API_KEY}" \
    | wrangler secret put OPENROUTER_API_KEY --config "${config}"

echo "--- wait for the Worker ---"
ready=""
for _ in $(seq 1 30); do
    if curl -fsS "${url}/api/probe" >/dev/null 2>&1; then
        ready="yes"
        break
    fi
    sleep 2
done
if [ -z "${ready}" ]; then
    echo "the Worker never answered /api/probe" >&2
    exit 1
fi

echo "--- start the log tail ---"
wrangler tail "${worker_name}" --config "${config}" --format json \
    >"${log_file}" 2>/dev/null &
tail_pid=$!
sleep 4

echo "--- Worker-local sandbox: create, read back and command in one request ---"
roundtrip_file="$(mktemp -t agent-proof-roundtrip.XXXXXX)"
curl -fsS -X POST "${url}/api/worker-local/roundtrip" >"${roundtrip_file}"
cat "${roundtrip_file}"
echo
python3 - "${roundtrip_file}" <<'PY'
import json
import sys

answer = json.load(open(sys.argv[1], encoding="utf-8"))
assert answer["same_id"], "the read back names another identifier"
assert answer["driver"] == "none", answer
assert answer["state"] == "ready", answer
command_error = answer.get("command_error") or ""
assert "no container" in command_error.lower(), command_error
print("worker-local: same identifier, driver none, ready, typed NoContainer")
PY
rm -f "${roundtrip_file}"

echo "--- DO agent: GetCapabilities ---"
curl -fsS -X POST "${url}/api/do-agent/capabilities" \
    -H 'content-type: application/json' \
    --data '{"do":"agent-proof"}'
echo

echo "--- DO agent: CreateInstance ---"
curl -fsS -X POST "${url}/api/do-agent/create" \
    -H 'content-type: application/json' \
    --data '{"do":"agent-proof","instance":"chat","model":"openrouter"}'
echo

echo "--- DO agent: ChatStream ---"
answer_file="$(mktemp -t agent-proof-answer.XXXXXX)"
curl -fsS -X POST "${url}/api/do-agent/chat" \
    -H 'content-type: application/json' \
    --data '{"do":"agent-proof","instance":"chat","prompt":"Say hello in one short sentence."}' \
    >"${answer_file}"
echo "the answer:"
cat "${answer_file}"
echo
if [ ! -s "${answer_file}" ]; then
    echo "the ChatStream answer is empty" >&2
    exit 1
fi
rm -f "${answer_file}"

echo "--- wait for the tail to settle ---"
sleep 5
kill "${tail_pid}" 2>/dev/null || true
wait "${tail_pid}" 2>/dev/null || true
tail_pid=""

echo "--- the bounded log tail ---"
tail -n 40 "${log_file}" || true
if grep -q 'exceededCpu' "${log_file}"; then
    echo "FAIL: the log holds exceededCpu" >&2
    exit 1
fi
echo "no exceededCpu in the tail"

echo "--- the proof passed ---"
