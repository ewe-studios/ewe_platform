#!/usr/bin/env bash
# Starts `wrangler dev` and the local fake model server, runs the Cloudflare
# end-to-end tests, then stops both processes by their saved process identifiers
# (PIDs).
#
#   test/run.sh                 start the local Worker and run the tests
#   test/run.sh --keep-running  leave the Worker up and print its PID
#   test/run.sh --url <url>     run the tests against a deployed Worker; set
#                               EWE_SANDBOX_WORKER_TOKEN
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WORKER_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
REPO_ROOT="$(cd "${WORKER_DIR}/../.." && pwd)"
REQUIRED="${EWE_SANDBOX_E2E_REQUIRED:-0}"

KEEP_RUNNING=0
SELF_TEST=0
DEPLOYED_URL=""
while [ $# -gt 0 ]; do
    case "$1" in
        --keep-running) KEEP_RUNNING=1 ;;
        --self-test) SELF_TEST=1 ;;
        --url)
            shift
            DEPLOYED_URL="${1:-}"
            ;;
        *)
            echo "unknown argument: $1" >&2
            exit 2
            ;;
    esac
    shift
done

need() {
    command -v "$1" >/dev/null 2>&1
}

# The tests that cargo reported as failed, one name each.
#
# The suite runs with `--nocapture`, so cargo prints no `---- <test> stdout ----`
# section. It prints the failed names under the final `failures:` line, and the
# harness reads them to rerun each test on a fresh Worker (issue #1409).
failed_tests_in() {
    awk '
        /^failures:$/ { in_failures = 1; next }
        in_failures && /^    / { sub(/^    /, ""); print; next }
        in_failures && NF == 0 { in_failures = 0 }
    ' "$1" | sort -u
}

# The harness self-test: the failed-test reader on a sample log.
self_test() {
    local log expected actual
    log="$(mktemp)"
    cat > "${log}" <<'LOG'
running 17 tests
test e2e_cloudflare::e2e_cloudflare_acceptance ... ok
test e2e_cloudflare::e2e_cloudflare_container_route ...
thread 'e2e_cloudflare::e2e_cloudflare_container_route' panicked
FAILED
test e2e_cloudflare::e2e_cloudflare_list ... ok

failures:

failures:
    e2e_cloudflare::e2e_cloudflare_container_route
    e2e_cloudflare::e2e_cloudflare_no_internet

test result: FAILED. 10 passed; 2 failed; 0 ignored; 0 measured; 5 filtered out; finished in 1.00s
LOG
    expected="e2e_cloudflare::e2e_cloudflare_container_route
e2e_cloudflare::e2e_cloudflare_no_internet"
    actual="$(failed_tests_in "${log}")"
    rm -f "${log}"
    if [ "${actual}" != "${expected}" ]; then
        printf 'self-test failed\nexpected:\n%s\nactual:\n%s\n' "${expected}" "${actual}" >&2
        exit 1
    fi
    echo "self-test ok"
}

if [ "${SELF_TEST}" = "1" ]; then
    self_test
    exit 0
fi

missing=""
for tool in cargo python3 npx curl; do
    need "$tool" || missing="${missing} ${tool}"
done
if [ -z "${DEPLOYED_URL}" ]; then
    for tool in wrangler worker-build docker; do
        need "$tool" || missing="${missing} ${tool}"
    done
fi
if [ -n "${missing}" ]; then
    if [ "${REQUIRED}" = "1" ]; then
        echo "the Cloudflare end-to-end tests need:${missing}" >&2
        exit 1
    fi
    echo "skipping the Cloudflare end-to-end tests: missing tools:${missing}"
    exit 0
fi

if [ -n "${DEPLOYED_URL}" ] && [ -z "${EWE_SANDBOX_WORKER_TOKEN:-}" ]; then
    echo "set EWE_SANDBOX_WORKER_TOKEN for --url ${DEPLOYED_URL}" >&2
    exit 2
fi

cd "${WORKER_DIR}"

# Use the pinned `wrangler` on the path when there is one. The CI job installs
# the version of `ci/sandbox.toml`, but `npx` can pick another cached one, and a
# different runtime version answers the container tests differently.
if [ -n "${WRANGLER_BIN:-}" ]; then
    WRANGLER=("${WRANGLER_BIN}")
elif command -v wrangler >/dev/null 2>&1; then
    WRANGLER=("$(command -v wrangler)")
else
    WRANGLER=(npx wrangler)
fi

WRANGLER_PID=""
MODEL_PID=""

cleanup() {
    local status=$?
    if [ "${status}" -ne 0 ] && [ -f "${WORKER_DIR}/wrangler-dev.log" ]; then
        # The Worker and Durable Object console output lives here, not in the
        # test log. Print it so one CI failure shows the failing layer.
        echo "--- wrangler dev log (tail) ---" >&2
        tail -200 "${WORKER_DIR}/wrangler-dev.log" >&2 || true
    fi
    if [ -n "${WRANGLER_PID}" ]; then
        kill "${WRANGLER_PID}" 2>/dev/null || true
        wait "${WRANGLER_PID}" 2>/dev/null || true
    fi
    if [ -n "${MODEL_PID}" ]; then
        kill "${MODEL_PID}" 2>/dev/null || true
        wait "${MODEL_PID}" 2>/dev/null || true
    fi
}

start_wrangler() {
    local log="${WORKER_DIR}/wrangler-dev.log"
    local start_line=0
    if [ -f "${log}" ]; then
        start_line=$(wc -l < "${log}")
    fi
    # Ask the worker build and cargo for plain output. The readiness check
    # strips colour codes too, because a tool may ignore these variables.
    CARGO_TERM_COLOR=never NO_COLOR=1 CLICOLOR=0 \
        "${WRANGLER[@]}" dev --local --port "${WORKER_PORT}" --persist-to "${STATE_DIR}" \
        >>"${log}" 2>&1 &
    WRANGLER_PID=$!

    # Wait for the Rust worker build of *this* start. The log is appended to on
    # a restart, so search only the lines written since the process started.
    local now deadline built=0
    now=$(date +%s)
    # A cold `worker-build --release` can take several minutes.
    deadline=$((now + 900))
    while [ "$(date +%s)" -lt "${deadline}" ]; do
        if ! kill -0 "${WRANGLER_PID}" 2>/dev/null; then
            echo "wrangler dev stopped; see ${log}" >&2
            tail -200 "${log}" >&2 || true
            exit 1
        fi
        # `grep -c` reads the whole tail, so `pipefail` cannot see a SIGPIPE
        # from an early `grep -q` exit. Strip ANSI colour codes before the
        # match, and keep a tolerant pattern for a tool that colours anyway.
        # A cold build prints `Finished`; a warm rebuild prints `Done in`.
        if [ "$(tail -n "+$((start_line + 1))" "${log}" 2>/dev/null \
            | sed -E 's/\x1B\[[0-9;]*[mK]//g' \
            | grep -cE '\[custom build\].*(Finished|Done in)')" -gt 0 ]; then
            built=1
            break
        fi
        sleep 1
    done
    if [ "${built}" != "1" ]; then
        echo "the Worker build did not finish within 900 seconds; see ${log}" >&2
        tail -200 "${log}" >&2 || true
        exit 1
    fi

    # A finished build only means the bundle was written. Probe the service
    # until it answers 200, so a stale or partial bundle is never tested.
    local probe="${DEPLOYED_URL}/ewe.sandbox.control.v1.SandboxService/Probe"
    local status="" ready=0
    now=$(date +%s)
    deadline=$((now + 180))
    while [ "$(date +%s)" -lt "${deadline}" ]; do
        if ! kill -0 "${WRANGLER_PID}" 2>/dev/null; then
            echo "wrangler dev stopped; see ${log}" >&2
            tail -200 "${log}" >&2 || true
            exit 1
        fi
        status=$(curl -s -o /dev/null -w '%{http_code}' \
            -X POST -H "Authorization: Bearer ${TOKEN}" \
            -H "Content-Type: application/json" -d '{}' "${probe}" || true)
        if [ "${status}" = "200" ]; then
            ready=1
            break
        fi
        sleep 1
    done
    if [ "${ready}" != "1" ]; then
        echo "the Worker did not answer the Probe with 200 within 180 seconds (last status: ${status:-none})" >&2
        tail -200 "${log}" >&2 || true
        exit 1
    fi
}

LOCAL=0
if [ -z "${DEPLOYED_URL}" ]; then
    LOCAL=1
    WORKER_PORT="${EWE_SANDBOX_WORKER_PORT:-8787}"
    MODEL_PORT="${EWE_FAKE_MODEL_PORT:-8799}"
    TOKEN="${EWE_SANDBOX_WORKER_TOKEN:-test}"
    DEPLOYED_URL="http://127.0.0.1:${WORKER_PORT}"
    STATE_DIR="${WORKER_DIR}/.wrangler/restart-state"

    cat > .dev.vars <<EOF
SANDBOX_TOKEN=${TOKEN}
MODEL_BACKEND=openrouter
MODEL_BASE_URL=http://127.0.0.1:${MODEL_PORT}
MODEL_NAME=fake
MODEL_API_KEY=test
EOF

    python3 "${SCRIPT_DIR}/fake_model.py" --port "${MODEL_PORT}" &
    MODEL_PID=$!
    : >"${WORKER_DIR}/wrangler-dev.log"
    start_wrangler

    if [ "${KEEP_RUNNING}" = "1" ]; then
        echo "wrangler dev PID ${WRANGLER_PID}; fake model PID ${MODEL_PID}"
    else
        trap cleanup EXIT
    fi
    export EWE_SANDBOX_WORKER_TOKEN="${TOKEN}"
fi

export EWE_SANDBOX_WORKER_URL="${DEPLOYED_URL}"
cd "${REPO_ROOT}"

if [ "${LOCAL}" = "1" ]; then
    # The local runtime binds the container input/output of an isolate to the
    # first container Durable Object (#1409). A test that fails on that limit
    # passes on a fresh Worker. Run the suite; rerun each failed test on its own
    # fresh Worker.
    suite_log="$(mktemp)"
    set +e
    cargo test -p foundation_sandbox --features "testing cloudflare" --profile uat \
        e2e_cloudflare -- --nocapture --test-threads=1 2>&1 | tee "${suite_log}"
    suite_status="${PIPESTATUS[0]}"
    set -e
    if [ "${suite_status}" -ne 0 ]; then
        failed_tests="$(failed_tests_in "${suite_log}")"
        if [ -z "${failed_tests}" ]; then
            rm -f "${suite_log}"
            exit "${suite_status}"
        fi
        for test_name in ${failed_tests}; do
            echo "rerun on a fresh Worker: ${test_name}"
            kill "${WRANGLER_PID}" 2>/dev/null || true
            wait "${WRANGLER_PID}" 2>/dev/null || true
            start_wrangler
            cargo test -p foundation_sandbox --features "testing cloudflare" --profile uat \
                "${test_name}" -- --exact --nocapture --test-threads=1
        done
    fi
    rm -f "${suite_log}"
else
    cargo test -p foundation_sandbox --features "testing cloudflare" --profile uat \
        e2e_cloudflare -- --nocapture --test-threads=1
fi

# The restart scenario: create a sandbox, restart `wrangler dev` with the same
# state directory, then check the exact outcome of the surviving or lost
# sandbox (#917). It needs the local Worker, so a deploy run skips it.
if [ "${LOCAL}" = "1" ] && [ "${KEEP_RUNNING}" = "0" ]; then
    # The create must be the first container Durable Object of its isolate
    # (#1409), so start a fresh Worker first.
    kill "${WRANGLER_PID}" 2>/dev/null || true
    wait "${WRANGLER_PID}" 2>/dev/null || true
    start_wrangler
    restart_id_file="$(mktemp)"
    EWE_SANDBOX_RESTART_CREATE=1 \
        EWE_SANDBOX_RESTART_ID_FILE="${restart_id_file}" \
        cargo test -p foundation_sandbox --features "testing cloudflare" --profile uat \
        e2e_cloudflare::e2e_cloudflare_restart_create -- --nocapture --test-threads=1
    restart_id="$(cat "${restart_id_file}")"
    rm -f "${restart_id_file}"
    if [ -z "${restart_id}" ]; then
        echo "the restart harness made no sandbox" >&2
        exit 1
    fi
    kill "${WRANGLER_PID}" 2>/dev/null || true
    wait "${WRANGLER_PID}" 2>/dev/null || true
    start_wrangler
    if docker ps --format '{{.Names}}' 2>/dev/null | grep -q 'ewe-sandbox'; then
        restart_state="ready"
    else
        restart_state="absent"
    fi
    EWE_SANDBOX_RESTART_ID="${restart_id}" \
        EWE_SANDBOX_RESTART_STATE="${restart_state}" \
        cargo test -p foundation_sandbox --features "testing cloudflare" --profile uat \
        e2e_cloudflare::e2e_cloudflare_restart -- --nocapture --test-threads=1
fi
