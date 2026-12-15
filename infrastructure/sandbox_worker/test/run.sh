#!/usr/bin/env bash
# Starts `wrangler dev` and the local fake model server, runs the Cloudflare
# end-to-end tests, then stops both processes by their saved process identifiers
# (PIDs).
#
#   test/run.sh                 start the local Worker and run the tests
#   test/run.sh --keep-running  leave the Worker up and print its PID
#   test/run.sh --url <url>     run the tests against a deployed Worker; set
#                               EWE_SANDBOX_WORKER_TOKEN
#   test/run.sh --stream-cap --url <url>
#                             prove guest process cleanup at the deployed cap
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WORKER_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
REPO_ROOT="$(cd "${WORKER_DIR}/../.." && pwd)"
REQUIRED="${EWE_SANDBOX_E2E_REQUIRED:-0}"

KEEP_RUNNING=0
SELF_TEST=0
STREAM_CAP=0
DEPLOYED_URL=""
while [ $# -gt 0 ]; do
    case "$1" in
        --keep-running) KEEP_RUNNING=1 ;;
        --self-test) SELF_TEST=1 ;;
        --stream-cap) STREAM_CAP=1 ;;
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

if [ "${STREAM_CAP}" = "1" ] && [ -z "${DEPLOYED_URL}" ]; then
    echo "--stream-cap requires --url for a deployed Worker." >&2
    exit 2
fi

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

registry_check="${REPO_ROOT}/backends/foundation_sandbox/examples/cf-sandbox-demo/test/named-workload-registries.sh"
if [ "${SELF_TEST}" = "1" ]; then
    self_test
    bash "$registry_check"
    exit 0
fi
if [ -z "${DEPLOYED_URL}" ]; then
    bash "$registry_check"
fi

missing=""
for tool in cargo python3 npx curl; do
    need "$tool" || missing="${missing} ${tool}"
done
if [ -z "${DEPLOYED_URL}" ]; then
    for tool in node wrangler worker-build docker; do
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
    # Run wrangler from the Worker directory. The repository root holds a
    # different `wrangler.toml` (the foundation-db-test empty Worker), and
    # wrangler reads the configuration and `.dev.vars` from its working
    # directory. The first call runs here already; the per-test calls run
    # after `cd "${REPO_ROOT}"` and must come back.
    pushd "${WORKER_DIR}" >/dev/null
    # Ask the worker build and cargo for plain output. The readiness check
    # strips colour codes too, because a tool may ignore these variables.
    CARGO_TERM_COLOR=never NO_COLOR=1 CLICOLOR=0 \
        "${WRANGLER[@]}" dev --local --port "${WORKER_PORT}" --persist-to "${STATE_DIR}" \
        >>"${log}" 2>&1 &
    WRANGLER_PID=$!
    popd >/dev/null

    # The Probe is the readiness check. A cold build can take several minutes,
    # and a warm rebuild prints no `Finished` or `Done in` line at all, so a
    # build line is not a reliable signal (issue #1409).
    local probe="${DEPLOYED_URL}/ewe.sandbox.control.v1.SandboxService/Probe"
    local status="" ready=0 deadline
    deadline=$(($(date +%s) + 900))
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
        echo "the Worker did not answer the Probe with 200 within 900 seconds (last status: ${status:-none})" >&2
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
AGENT_RPC_PUBLIC_URL=${DEPLOYED_URL}
AGENT_RPC_LOCAL_PRINCIPAL=local-tests
AGENT_RPC_MODELS='[{"name":"fake","provider":"openrouter","model_id":"fake","base_url":"http://127.0.0.1:${MODEL_PORT}","api_key_secret":{"kind":"worker_secret","name":"MODEL_API_KEY"}}]'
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
    EWE_WRANGLER_BIN="${WRANGLER[0]}" node "${SCRIPT_DIR}/agent_migration.mjs"
    EWE_WRANGLER_BIN="${WRANGLER[0]}" node "${SCRIPT_DIR}/agent_migration.mjs" build --legacy-delivery-table
    python3 "${SCRIPT_DIR}/agent_service.py" "${DEPLOYED_URL}"
fi

export EWE_SANDBOX_WORKER_URL="${DEPLOYED_URL}"
if [ "${LOCAL}" = "0" ]; then
    export EWE_SANDBOX_E2E_HOSTED=1
else
    unset EWE_SANDBOX_E2E_HOSTED
fi
cd "${REPO_ROOT}"

if [ "${STREAM_CAP}" = "1" ]; then
    export EWE_SANDBOX_STREAM_CAP_REQUIRED=1
    exec cargo test --locked -p foundation_sandbox --features "testing cloudflare" \
        --profile uat --test mod e2e_cloudflare::e2e_cloudflare_stream_cap_kills_program \
        -- --exact --nocapture --test-threads=1
fi

if [ "${LOCAL}" = "1" ]; then
    # The local runtime binds container input/output of an isolate to the first
    # container Durable Object (#1409, #1221) and binds the container handle to
    # the wrong object (#1526). A container test corrupts the shared connection,
    # so run the deterministic tests first, then each container test on its own
    # fresh Worker after a hard reset.
    skip_file="${WORKER_DIR}/.wrangler/skip-1526"
    rm -f "${skip_file}"
    export EWE_SANDBOX_SKIP_1526_FILE="${skip_file}"

    hard_reset() {
        # Stop the Worker by its saved PID and wait for it to exit.
        if [ -n "${WRANGLER_PID}" ]; then
            kill "${WRANGLER_PID}" 2>/dev/null || true
            for _ in $(seq 1 50); do
                kill -0 "${WRANGLER_PID}" 2>/dev/null || break
                sleep 0.2
            done
            wait "${WRANGLER_PID}" 2>/dev/null || true
            WRANGLER_PID=""
        fi
        # Remove every container of this Worker, running and stopped, by name.
        # This also clears leftovers from earlier runs.
        for name in $(docker ps -a --format '{{.Names}}' 2>/dev/null \
            | grep -i 'ewe-sandbox'); do
            docker rm -f "${name}" 2>/dev/null || true
        done
        # Delete the persist state directories this run uses.
        rm -rf "${STATE_DIR}"
        # Wait until no matching container remains.
        local deadline=$(( $(date +%s) + 60 ))
        while [ "$(date +%s)" -lt "${deadline}" ]; do
            if [ -z "$(docker ps -a --format '{{.Names}}' 2>/dev/null | grep -i 'ewe-sandbox')" ]; then
                return 0
            fi
            sleep 1
        done
        echo "containers remain after the reset" >&2
        docker ps -a --format '{{.Names}}' 2>/dev/null | grep -i 'ewe-sandbox' >&2 || true
        return 1
    }

    deterministic_tests="e2e_cloudflare::e2e_cloudflare_bad_id e2e_cloudflare::e2e_cloudflare_not_found e2e_cloudflare::e2e_cloudflare_token e2e_cloudflare::index_put_delete_list"
    container_tests="e2e_cloudflare::e2e_cloudflare_acceptance e2e_cloudflare::e2e_cloudflare_create_streams_before_ready e2e_cloudflare::e2e_cloudflare_container_route e2e_cloudflare::e2e_cloudflare_large_stream e2e_cloudflare::e2e_cloudflare_list e2e_cloudflare::e2e_cloudflare_no_internet e2e_cloudflare::e2e_cloudflare_stale_index e2e_cloudflare::e2e_cloudflare_stop e2e_cloudflare::e2e_cloudflare_two_sandboxes e2e_cloudflare::e2e_cloudflare_versions"

    # Hard reset once before the suite, then start a fresh Worker for the
    # deterministic tests.
    hard_reset
    start_wrangler

    suite_status=0
    for test_name in ${deterministic_tests}; do
        if ! cargo test -p foundation_sandbox --features "testing cloudflare" --profile uat \
            "${test_name}" -- --exact --nocapture --test-threads=1; then
            suite_status=1
        fi
    done

    # The container tests corrupt one another. Give each one a hard reset and a
    # fresh Worker.
    for test_name in ${container_tests}; do
        echo "container test on a fresh Worker: ${test_name}"
        hard_reset
        start_wrangler
        if ! cargo test -p foundation_sandbox --features "testing cloudflare" --profile uat \
            "${test_name}" -- --exact --nocapture --test-threads=1; then
            suite_status=1
        fi
    done

    if [ "${suite_status}" -ne 0 ]; then
        exit "${suite_status}"
    fi
else
    cargo test -p foundation_sandbox --features "testing cloudflare" --profile uat \
        e2e_cloudflare -- --nocapture --test-threads=1
fi

# The restart scenario: create a sandbox, restart `wrangler dev` with the same
# state directory, then check that the persisted Ready sandbox can run a command.
# This harness step needs the local Worker.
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
    if [ "${restart_id}" = "skip" ]; then
        # The create printed the reason: the local runtime refused
        # input/output for another Durable Object (issue #1409).
        echo "skip: the restart scenario needs a create; the local runtime refused input/output for another Durable Object (issue #1409); this scenario returns"
        exit 0
    fi
    if [ -z "${restart_id}" ]; then
        echo "the restart harness made no sandbox" >&2
        exit 1
    fi
    kill "${WRANGLER_PID}" 2>/dev/null || true
    wait "${WRANGLER_PID}" 2>/dev/null || true
    start_wrangler
    EWE_SANDBOX_RESTART_ID="${restart_id}" \
        EWE_SANDBOX_RESTART_STATE="ready" \
        cargo test -p foundation_sandbox --features "testing cloudflare" --profile uat \
        e2e_cloudflare::e2e_cloudflare_restart -- --nocapture --test-threads=1
fi
