#!/usr/bin/env bash
# The live end-to-end proof of the Cloudflare demo matrix (spec 92 feature 06).
#
# The script:
#   1. deploys a preview Worker with its own container;
#   2. creates one sandbox for each enabled row: two DO-only, two container and
#      one Worker-local;
#   3. runs one chat on every row and checks the responder and the headers;
#   4. runs the evidence and a file write and read on both container rows;
#   5. proves the typed "no container" answer on a DO-only row and on the
#      Worker-local row;
#   6. destroys all and deletes the preview Worker and its container.
#
# It runs on every exit path and returns a non-zero status when a step fails.
# A machine without Cloudflare credentials prints which value is missing and
# returns 0: the live run did not happen.
#
#   test/live.sh                       deploy a preview name and remove it
#   EWE_DEMO_NAME=<name> test/live.sh  use this preview name
set -uo pipefail
set -o pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DEMO_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
cd "${DEMO_DIR}"

WRANGLER_VERSION="$(python3 -c "import tomllib; print(tomllib.load(open('${DEMO_DIR}/../../ci/sandbox.toml', 'rb'))['wrangler_version'])")"
WORKER_BUILD_VERSION="$(python3 -c "import tomllib; print(tomllib.load(open('${DEMO_DIR}/../../ci/sandbox.toml', 'rb'))['worker_build_version'])")"

need() {
    command -v "$1" >/dev/null 2>&1
}

missing=""
for tool in cargo python3 curl docker; do
    need "${tool}" || missing="${missing} ${tool}"
done
need wrangler || missing="${missing} wrangler"
need worker-build || missing="${missing} worker-build"
if [ -n "${missing}" ]; then
    echo "the live proof needs:${missing}" >&2
    exit 2
fi
for file in build/index.js agent_sandbox ai_agentrpc; do
    if [ ! -f "${file}" ]; then
        echo "run \`mise run build\` first: ${file} is absent" >&2
        exit 2
    fi
done

wrangler_seen="$(wrangler --version 2>/dev/null | grep -Eo '[0-9]+\.[0-9]+\.[0-9]+' | head -1)"
build_seen="$(worker-build --version 2>/dev/null | grep -Eo '[0-9]+\.[0-9]+\.[0-9]+' | head -1)"
if [ "${wrangler_seen}" != "${WRANGLER_VERSION}" ]; then
    echo "wrangler ${WRANGLER_VERSION} is required; ${wrangler_seen:-none} is installed" >&2
    exit 2
fi
if [ "${build_seen}" != "${WORKER_BUILD_VERSION}" ]; then
    echo "worker-build ${WORKER_BUILD_VERSION} is required; ${build_seen:-none} is installed" >&2
    exit 2
fi

if [ -n "${CLOUDFLARE_API_TOKEN:-}" ]; then
    export CLOUDFLARE_API_TOKEN
fi
logged_in=""
if wrangler whoami 2>/dev/null | grep -q "You are logged in"; then
    logged_in="yes"
fi
if [ -z "${CLOUDFLARE_ACCOUNT_ID:-}" ] || { [ -z "${CLOUDFLARE_API_TOKEN:-}" ] && [ -z "${logged_in}" ]; }; then
    echo "the live proof did not run: set CLOUDFLARE_ACCOUNT_ID and CLOUDFLARE_API_TOKEN, or log in with wrangler login"
    if [ "${EWE_DEMO_TEST_MODEL_ONLY:-0}" = 1 ]; then
        exit 2
    fi
    exit 0
fi

NAME="${EWE_DEMO_NAME:-ewe-sandbox-demo-test-$(date +%s)}"
CONTAINER="${NAME}-container"
PREVIEW_CONFIG="wrangler.preview.toml"
LOG_DIR="$(mktemp -d)"
URL=""
FAILED=0
STEP=0
SUMMARY_FILE="${LOG_DIR}/summary.txt"
: > "${SUMMARY_FILE}"

say() {
    printf '%s\n' "$*"
    printf '%s\n' "$*" >> "${SUMMARY_FILE}"
}

step() {
    STEP=$((STEP + 1))
    say ""
    say "== step ${STEP}: $* =="
}

pass() {
    say "PASS: $*"
}

fail() {
    FAILED=$((FAILED + 1))
    say "FAIL: $*"
}

# Creates sandboxes for one row. The created ids go to one line.
create_row() {
    local model_path=$1 deployment=$2 out=$3
    curl -sS -N --max-time 900 \
        -X POST "${URL}/api/sandboxes" \
        -H "content-type: application/json" \
        -d "{\"count\":1,\"model_path\":\"${model_path}\",\"deployment\":\"${deployment}\"}" \
        -o "${out}"
    python3 - "${out}" <<'PY'
import json
import sys

ids = []
for line in open(sys.argv[1], encoding="utf-8"):
    line = line.strip()
    if not line:
        continue
    event = json.loads(line)
    if event.get("event") == "error":
        print("ERROR: " + event.get("message", ""), file=sys.stderr)
        sys.exit(1)
    if event.get("event") == "created":
        ids.append(event["id"])
print(",".join(ids))
PY
}

# One command in one sandbox. Sets EXEC_CODE and EXEC_BODY.
exec_command() {
    local id=$1 command=$2
    local body
    body="$(mktemp)"
    python3 -c 'import json,sys; open(sys.argv[1],"w").write(json.dumps({"command":sys.argv[2]}))' "${body}" "${command}"
    EXEC_CODE=$(curl -sS -N --max-time 180 -o "${LOG_DIR}/exec.txt" -w '%{http_code}' \
        -X POST "${URL}/api/sandboxes/${id}/exec" \
        -H "content-type: application/json" --data-binary "@${body}") || EXEC_CODE="000"
    rm -f "${body}"
    EXEC_BODY="$(cat "${LOG_DIR}/exec.txt")"
}

# One agent turn. Sets REPLY_CODE, REPLY_BODY and the metadata headers.
chat_turn() {
    local id=$1 prompt=$2
    local body
    body="$(mktemp)"
    python3 -c 'import json,sys; open(sys.argv[1],"w").write(json.dumps({"prompt":sys.argv[2]}))' "${body}" "${prompt}"
    REPLY_CODE=$(curl -sS -N --max-time 240 \
        -D "${LOG_DIR}/chat-headers.txt" -o "${LOG_DIR}/chat-body.txt" \
        -w '%{http_code}' \
        -X POST "${URL}/api/sandboxes/${id}/chat" \
        -H "content-type: application/json" --data-binary "@${body}") || REPLY_CODE="000"
    rm -f "${body}"
    REPLY_PATH="$(header_value x-ewe-model-path)"
    REPLY_NAME="$(header_value x-ewe-sandbox-name)"
    REPLY_SERVICE="$(header_value x-ewe-model-service)"
    REPLY_ADDRESS="$(header_value x-ewe-model-address)"
    REPLY_PROTOCOL="$(header_value x-ewe-model-protocol)"
    REPLY_DELIVERY="$(header_value x-ewe-text-delivery)"
    REPLY_FRAMING="$(header_value x-ewe-text-framing)"
    # Apply the delivery that the row chose: a complete row replaces the text
    # on each event, and a delta row appends it. The framing says whether the
    # body holds one JSON line per event or raw text.
    REPLY_BODY="$(REPLY_DELIVERY="${REPLY_DELIVERY:-delta}" \
        REPLY_FRAMING="${REPLY_FRAMING:-text}" \
        python3 -c '
import json, os, sys

mode = os.environ.get("REPLY_DELIVERY", "delta")
framing = os.environ.get("REPLY_FRAMING", "text")
raw = sys.stdin.read()
if framing == "json-lines":
    text = ""
    for line in raw.splitlines():
        line = line.strip()
        if not line:
            continue
        try:
            value = json.loads(line).get("text", "")
        except ValueError:
            continue
        text = value if mode in ("complete", "final") else text + value
    sys.stdout.write(text)
else:
    sys.stdout.write(raw)
' < "${LOG_DIR}/chat-body.txt")"
}

# One response header value, without the carriage return.
header_value() {
    grep -i "^$1:" "${LOG_DIR}/chat-headers.txt" | tail -1 | cut -d' ' -f2- | tr -d '\r'
}

# One field of the row with the key `<model>:<deployment>` from rows.tsv.
row_field() {
    awk -F'\t' -v key="$1" -v col="$2" '$3":"$4 == key { print $col; exit }' "${LOG_DIR}/rows.tsv"
}

cleanup() {
    local status=$?
    trap - EXIT INT TERM
    say ""
    say "== teardown =="
    if [ -n "${URL}" ]; then
        curl -sS -o /dev/null -X DELETE "${URL}/api/sandboxes" --max-time 120 || true
    fi
    if [ -n "${URL}" ] || [ -n "${NAME}" ]; then
        wrangler delete --name "${NAME}" --config "${PREVIEW_CONFIG}" --force \
            >> "${LOG_DIR}/delete.log" 2>&1 || true
    fi

    local deadline=$(( $(date +%s) + 180 ))
    local worker_left="unknown"
    local container_left="unknown"
    local container_id=""
    while [ "$(date +%s)" -lt "${deadline}" ]; do
        if wrangler deployments list --name "${NAME}" --config "${PREVIEW_CONFIG}" --json \
            > "${LOG_DIR}/deployments.json" 2>"${LOG_DIR}/deployments.err"; then
            worker_left="$(python3 - "${LOG_DIR}/deployments.json" <<'PY'
import json
import sys
try:
    entries = json.load(open(sys.argv[1], encoding="utf-8"))
except (ValueError, OSError):
    entries = []
print("yes" if entries else "no")
PY
)"
        else
            worker_left="no"
        fi
        if wrangler containers list --json > "${LOG_DIR}/containers.json" 2>"${LOG_DIR}/containers.err"; then
            container_id="$(python3 - "${LOG_DIR}/containers.json" "${CONTAINER}" <<'PY'
import json
import sys
try:
    entries = json.load(open(sys.argv[1], encoding="utf-8"))
except (ValueError, OSError):
    entries = []
for entry in entries:
    if sys.argv[2] in json.dumps(entry):
        print(entry.get("id") or entry.get("application_id") or "")
        break
PY
)"
            if [ -n "${container_id}" ]; then
                container_left="yes"
            else
                container_left="no"
            fi
        else
            container_left="unknown"
        fi
        [ "${worker_left}" = "no" ] && [ "${container_left}" = "no" ] && break
        sleep 5
    done
    if [ "${container_left}" = "yes" ] && [ -n "${container_id}" ]; then
        wrangler containers delete "${container_id}" >> "${LOG_DIR}/containers-delete.log" 2>&1 || true
        sleep 5
        if wrangler containers list --json > "${LOG_DIR}/containers.json" 2>/dev/null \
            && ! grep -q "${CONTAINER}" "${LOG_DIR}/containers.json"; then
            container_left="no"
        fi
    fi
    say "teardown: Worker deployment remains: ${worker_left}"
    say "teardown: container ${CONTAINER} remains: ${container_left}"
    if [ "${worker_left}" = "yes" ] || [ "${container_left}" = "yes" ]; then
        say "TEARDOWN FAILED: the preview left a Worker or a container behind"
        FAILED=$((FAILED + 1))
        status=1
    fi
    rm -f "${PREVIEW_CONFIG}"
    say ""
    say "== summary =="
    if [ "${FAILED}" -eq 0 ]; then
        say "every step passed; the preview is gone"
    else
        say "${FAILED} step(s) failed"
    fi
    say "the preview URL was ${URL:-none}"
    say "the logs are in ${LOG_DIR}"
    if [ "${FAILED}" -ne 0 ]; then
        status=1
    fi
    exit "${status}"
}
trap cleanup EXIT INT TERM

# The preview configuration: the Worker name and the container name both carry
# the preview suffix, so two previews never meet.
python3 - "${NAME}" "${PREVIEW_CONFIG}" <<'PY'
import sys

name, path = sys.argv[1], sys.argv[2]
text = open("wrangler.toml", encoding="utf-8").read()
text = text.replace('name = "ewe-sandbox-demo"', f'name = "{name}"', 1)
text = text.replace('name = "ewe-sandbox-demo-container"', f'name = "{name}-container"', 1)
open(path, "w", encoding="utf-8").write(text)
PY

step "deploy the preview Worker ${NAME}"
start=$(date +%s)
if ! wrangler deploy --config "${PREVIEW_CONFIG}" > "${LOG_DIR}/deploy.log" 2>&1; then
    say "the deploy failed:"
    tail -60 "${LOG_DIR}/deploy.log" | tee -a "${SUMMARY_FILE}" >/dev/null
    fail "wrangler deploy"
    exit 1
fi
URL="$(sed -E 's/\x1B\[[0-9;]*[mK]//g' "${LOG_DIR}/deploy.log" | grep -Eo 'https://[A-Za-z0-9._-]+\.workers\.dev' | head -1)"
if [ -z "${URL}" ]; then
    fail "the deploy printed no workers.dev URL"
    exit 1
fi
say "deployed in $(( $(date +%s) - start )) s: ${URL}"

if [ "${EWE_DEMO_TEST_MODEL_ONLY:-0}" = 1 ]; then
    say "the local model needs no model provider secret"
elif [ -n "${OPENROUTER_API_KEY:-}" ]; then
    printf '%s' "${OPENROUTER_API_KEY}" \
        | wrangler secret put OPENROUTER_API_KEY --config "${PREVIEW_CONFIG}" \
            > "${LOG_DIR}/secret.log" 2>&1 \
        && pass "the OpenRouter secret is set" \
        || fail "the OpenRouter secret was not set"
else
    say "OPENROUTER_API_KEY is absent: the OpenRouter rows fail with the missing secret"
fi

step "wait for the probe"
ready=0
for _ in $(seq 1 180); do
    code=$(curl -s -o /dev/null -w '%{http_code}' "${URL}/api/probe" || true)
    if [ "${code}" = "200" ]; then
        ready=1
        break
    fi
    sleep 2
done
if [ "${ready}" = "1" ]; then
    pass "the probe answers 200"
else
    fail "the probe did not answer 200"
    exit 1
fi

step "the page shows the six create rows"
page="$(curl -sS "${URL}/")"
if printf '%s' "${page}" | grep -q 'Workers AI + DO' \
    && printf '%s' "${page}" | grep -q 'OpenRouter + DO' \
    && printf '%s' "${page}" | grep -q 'Workers AI + container' \
    && printf '%s' "${page}" | grep -q 'OpenRouter + container' \
    && printf '%s' "${page}" | grep -q 'Worker only' \
    && printf '%s' "${page}" | grep -q 'Local model + container' \
    && ! printf '%s' "${page}" | grep -q 'id="create-container"[^>]*disabled'; then
    pass "the page has all six create rows"
else
    fail "the page is missing a row"
fi

# The local model test uses the same isolated deployment and teardown.
model_turn() {
    local endpoint=$1 prompt=$2 id=$3 result=$4
    local payload
    payload=$(python3 -c 'import json,sys; print(json.dumps({"prompt": sys.argv[1]}))' "${prompt}")
    curl -fsSN --max-time 240 -X POST "${URL}/api/${endpoint}" \
        -H 'content-type: application/json' --data-binary "${payload}" \
        --dump-header "${LOG_DIR}/${result}.headers" --output "${LOG_DIR}/${result}.ndjson" || return 1
    grep -Fqi "x-ewe-sandbox-id: ${id}" "${LOG_DIR}/${result}.headers" &&
        grep -Fqi 'x-ewe-model-path: local-gguf' "${LOG_DIR}/${result}.headers" &&
        grep -Fqi 'x-ewe-model: smollm2-135m-instruct' "${LOG_DIR}/${result}.headers" &&
        grep -Fqi 'x-ewe-model-service: llama.cpp in the sandbox container' "${LOG_DIR}/${result}.headers" &&
        python3 - "${LOG_DIR}/${result}.ndjson" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as stream:
    chunks = [json.loads(line)["text"] for line in stream if line.strip()]
assert sum(bool(chunk.strip()) for chunk in chunks) >= 2, chunks
text = "".join(chunks)
assert any(char.isalpha() for char in text), text
print(text)
PY
}

create_model_container() {
    local output=$1 id attempt
    for attempt in 1 2 3; do
        if id=$(create_row local-gguf container "${output}") && [ -n "${id}" ]; then
            printf '%s\n' "${id}"
            return 0
        fi
        if [ "${attempt}" -lt 3 ]; then
            sleep 5
        fi
    done
    return 1
}

run_model_proof() {
    local first second code second_tab
    step "start two distinct sandbox containers that serve the local model"
    first=$(create_model_container "${LOG_DIR}/first-create.ndjson") || return 1
    second=$(create_model_container "${LOG_DIR}/second-create.ndjson") || return 1
    [ -n "${first}" ] && [ -n "${second}" ] && [ "${first}" != "${second}" ] || return 1
    pass "created ${first} and ${second}"

    step "stream text from the selected container"
    model_turn "sandboxes/${first}/chat" "What is the capital city of France? Reply in a short sentence." "${first}" first || return 1
    second_tab=$(curl -fsS --max-time 30 "${URL}/api/sandboxes" | python3 -c         'import json,sys; print(next(tab["name"] for tab in json.load(sys.stdin)["sandboxes"] if tab["id"] == sys.argv[1]))' "${second}") || return 1
    model_turn chat "@${second_tab} Name three common colors." "${second}" second || return 1
    pass "both containers supplied model text in multiple chunks"

    step "reject public maintenance on the model container"
    code=$(curl -sS --max-time 30 -o "${LOG_DIR}/blocked-exec.json" -w '%{http_code}' \
        -X POST "${URL}/api/sandboxes/${first}/exec" -H 'content-type: application/json' \
        --data-binary '{"argv":["/bin/true"]}') || return 1
    [ "${code}" = 403 ] || return 1
    code=$(curl -sS --max-time 30 -o "${LOG_DIR}/blocked-file.json" -w '%{http_code}' \
        "${URL}/api/sandboxes/${first}/file?path=example") || return 1
    [ "${code}" = 403 ] || return 1
    pass "public execution and file access are rejected"

    step "stop the first sandbox and stream another turn from the second"
    curl -fsS --max-time 120 -X DELETE "${URL}/api/sandboxes/${first}" >/dev/null || return 1
    code=$(curl -sS --max-time 30 -o "${LOG_DIR}/stopped-chat.json" -w '%{http_code}' \
        -X POST "${URL}/api/sandboxes/${first}/chat" -H 'content-type: application/json' \
        --data-binary '{"prompt":"Hello"}') || return 1
    [ "${code}" = 404 ] || return 1
    curl -fsS --max-time 30 "${URL}/api/sandboxes" | python3 -c         'import json,sys; assert [tab["id"] for tab in json.load(sys.stdin)["sandboxes"]] == [sys.argv[1]]' "${second}" || return 1
    model_turn "sandboxes/${second}/chat" "Write one sentence about a cat." "${second}" after_stop || return 1
    curl -fsS --max-time 30 "${URL}/api/probe" >/dev/null || return 1
    pass "the second model and the Worker are still available"
}

if [ "${EWE_DEMO_TEST_MODEL_ONLY:-0}" = 1 ]; then
    if run_model_proof; then
        exit 0
    fi
    fail "the local container model proof failed"
    exit 1
fi

step "start from zero sandboxes"
curl -sS -o /dev/null -X DELETE "${URL}/api/sandboxes" --max-time 120 || true
count_now="$(curl -sS "${URL}/api/sandboxes" | python3 -c 'import json,sys; print(json.load(sys.stdin)["count"])')"
if [ "${count_now}" = "0" ]; then
    pass "the count starts at 0"
else
    fail "the count starts at ${count_now}, not 0"
fi

step "create the five enabled rows"
ROWS=(
    "workers-ai:do"
    "openrouter:do"
    "workers-ai:container"
    "openrouter:container"
    "workers-ai:worker-local"
)
for row in "${ROWS[@]}"; do
    model_path="${row%%:*}"
    deployment="${row##*:}"
    id=""
    ok=0
    for attempt in 1 2 3; do
        start=$(date +%s)
        if id="$(create_row "${model_path}" "${deployment}" "${LOG_DIR}/create-${deployment}-${model_path}.ndjson")" && [ -n "${id}" ]; then
            ok=1
            break
        fi
        # A container start can fail once with "the substrate exited". Retry.
        sleep 5
    done
    if [ "${ok}" = "1" ]; then
        pass "created ${id} (${model_path}, ${deployment}) in $(( $(date +%s) - start )) s"
    else
        fail "create ${model_path} ${deployment} returned no id"
    fi
done
count_now="$(curl -sS "${URL}/api/sandboxes" | python3 -c 'import json,sys; print(json.load(sys.stdin)["count"])')"
if [ "${count_now}" = "5" ]; then
    pass "the count is 5"
else
    fail "the count is ${count_now}, not 5"
fi

step "the index names the deployment and the model path of every row"
curl -sS "${URL}/api/sandboxes" -o "${LOG_DIR}/sandboxes.json"
if python3 - "${LOG_DIR}/sandboxes.json" > "${LOG_DIR}/rows.tsv" <<'PY'
import json
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))
rows = data["sandboxes"]
expected = sorted([
    ("workers-ai", "do"),
    ("openrouter", "do"),
    ("workers-ai", "container"),
    ("openrouter", "container"),
    ("workers-ai", "worker-local"),
])
actual = sorted([(row["model_path"], row["deployment"]) for row in rows])
if actual != expected:
    sys.exit(f"the rows are {actual}")
for row in rows:
    for key in ("name", "id", "model_path", "deployment", "model_service", "model_address", "model_protocol"):
        if not row.get(key):
            sys.exit(f"{row.get('id')} has no {key}")
    print("\t".join([row["name"], row["id"], row["model_path"], row["deployment"]]))
PY
then
    pass "the index lists the five rows with the deployment and model metadata"
else
    fail "the index rows or metadata are wrong"
fi

step "one chat on every enabled row"
while IFS=$'\t' read -r name id model_path deployment; do
    if [ -z "${id}" ]; then
        continue
    fi
    chat_turn "${id}" "Reply with the single word ready."
    if [ "${REPLY_CODE}" = "200" ] && [ "${REPLY_NAME}" = "${name}" ] \
        && [ "${REPLY_PATH}" = "${model_path}" ] \
        && [ -n "${REPLY_SERVICE}" ] && [ -n "${REPLY_ADDRESS}" ] && [ -n "${REPLY_PROTOCOL}" ] \
        && [ -n "${REPLY_DELIVERY}" ] \
        && [ -n "$(printf '%s' "${REPLY_BODY}" | tr -d '[:space:]')" ]; then
        pass "${name} ${model_path} ${deployment}: ${REPLY_SERVICE} ${REPLY_ADDRESS} ${REPLY_PROTOCOL} delivery ${REPLY_DELIVERY}: $(printf '%s' "${REPLY_BODY}" | head -c 120)"
    else
        fail "${name} ${model_path} ${deployment} chat (status ${REPLY_CODE}, name ${REPLY_NAME:-none}, path ${REPLY_PATH:-none}): $(printf '%s' "${REPLY_BODY}" | head -c 300)"
    fi
done < "${LOG_DIR}/rows.tsv"

step "evidence and a file write and read on both container rows"
for key in "workers-ai:container" "openrouter:container"; do
    id="$(row_field "${key}" 2)"
    if [ -z "${id}" ]; then
        continue
    fi
    exec_command "${id}" "uname -a"
    if [ "${EXEC_CODE}" = "200" ] && printf '%s' "${EXEC_BODY}" | grep -q "Linux"; then
        pass "${key}: $(printf '%s' "${EXEC_BODY}" | head -1)"
    else
        fail "${key} uname (${EXEC_CODE}): $(printf '%s' "${EXEC_BODY}" | head -c 200)"
    fi
    marker="${key}-$(date +%s)"
    body="$(mktemp)"
    python3 -c 'import json,sys; open(sys.argv[1],"w").write(json.dumps({"path":"row.txt","content":sys.argv[2]}))' "${body}" "${marker}"
    write_code=$(curl -sS -o "${LOG_DIR}/write.json" -w '%{http_code}' \
        -X POST "${URL}/api/sandboxes/${id}/file" \
        -H "content-type: application/json" --data-binary "@${body}")
    rm -f "${body}"
    read_code=$(curl -sS -o "${LOG_DIR}/read.txt" -w '%{http_code}' \
        "${URL}/api/sandboxes/${id}/file?path=row.txt")
    if [ "${write_code}" = "200" ] && [ "${read_code}" = "200" ] \
        && [ "$(cat "${LOG_DIR}/read.txt")" = "${marker}" ]; then
        pass "${key}: the file write and read match"
    else
        fail "${key}: the file write (${write_code}) and read (${read_code}) did not match"
    fi
done

step "a DO-only row answers the typed no-container error"
for key in "workers-ai:do" "openrouter:do"; do
    id="$(row_field "${key}" 2)"
    if [ -z "${id}" ]; then
        continue
    fi
    exec_command "${id}" "hostname"
    if printf '%s' "${EXEC_BODY}" | grep -qi "no container"; then
        pass "${key}: $(printf '%s' "${EXEC_BODY}" | head -c 160)"
    else
        fail "${key} did not answer the typed error (${EXEC_CODE}): $(printf '%s' "${EXEC_BODY}" | head -c 200)"
    fi
done

step "the Worker-only row answers the typed no-container error"
id="$(row_field "workers-ai:worker-local" 2)"
if [ -n "${id}" ]; then
    exec_command "${id}" "hostname"
    if [ "${EXEC_CODE}" = "503" ] && printf '%s' "${EXEC_BODY}" | grep -qi "no container"; then
        pass "Worker only: $(printf '%s' "${EXEC_BODY}" | head -c 160)"
    else
        fail "Worker only (${EXEC_CODE}): $(printf '%s' "${EXEC_BODY}" | head -c 200)"
    fi
fi

step "destroy all and check the count"
delete_code=$(curl -sS -o "${LOG_DIR}/destroy-all.json" -w '%{http_code}' \
    -X DELETE "${URL}/api/sandboxes" --max-time 300)
count_now="$(curl -sS "${URL}/api/sandboxes" | python3 -c 'import json,sys; print(json.load(sys.stdin)["count"])')"
if [ "${delete_code}" = "200" ] && [ "${count_now}" = "0" ]; then
    pass "destroyed all sandboxes; the count is 0"
else
    fail "destroy all (${delete_code}) left the count at ${count_now}"
fi

say ""
say "the live matrix proof finished with ${FAILED} failed step(s)"
if [ "${FAILED}" -ne 0 ]; then
    exit 1
fi
