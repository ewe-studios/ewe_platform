#!/usr/bin/env bash
# Prove the project's native deployment task with a separate demo preview.
set -euo pipefail

: "${CLOUDFLARE_ACCOUNT_ID:?Set the Cloudflare account identifier}"
: "${CLOUDFLARE_API_TOKEN:?Set a Cloudflare deployment credential}"
: "${OPENROUTER_API_KEY:?Set the model provider secret}"
: "${EWE_DEMO_GUEST_IMAGE:?Stage the demo Linux AMD64 guest image in Docker Engine}"
repo_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
module="${EWE_DEMO_WORKER_MAIN:-$repo_dir/build/index.js}"
[[ -f "$module" ]]
digest="$(docker image inspect --format '{{.Id}}' "$EWE_DEMO_GUEST_IMAGE")"
[[ "$digest" =~ ^sha256:[a-f0-9]{64}$ ]]
task=(cargo run --locked --manifest-path "$repo_dir/Cargo.toml" --)
if [[ -n "${EWE_DEMO_TASK_BIN:-}" ]]; then
    task=("$EWE_DEMO_TASK_BIN")
fi
"${task[@]}" tasks deploy --help

name="ewe-sandbox-rust-$(python3 -c 'import secrets; print(secrets.token_hex(8))')"
umask 077
scratch="$(mktemp -d "${EWE_DEMO_SCRATCH:-$repo_dir}/.project-deploy.XXXXXX")"
url=""
started=""
cleanup() {
    local result=$?
    trap - EXIT
    if [[ -n "$url" ]]; then
        curl -fsS --max-time 120 -X DELETE "$url/api/sandboxes" >/dev/null || result=1
    fi
    if [[ -n "$started" ]]; then
        python3 "$repo_dir/test/remove-preview.py" "$name" --image-tag "${digest#sha256:}" || result=1
    fi
    rm -rf -- "$scratch"
    exit "$result"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

started=1
"${task[@]}" tasks deploy --name "$name" --worker-main "$module" \
    --guest-image "$EWE_DEMO_GUEST_IMAGE" | tee "$scratch/deploy"
address="$(awk '/^Address / {print $2}' "$scratch/deploy")"
[[ "$address" = https://"$name".*.workers.dev ]]
url="$address"
[[ "$(awk '/^Image / {print $2}' "$scratch/deploy")" = \
    "registry.cloudflare.com/$CLOUDFLARE_ACCOUNT_ID/$name-$name:${digest#sha256:}" ]]
curl -fsS --retry 8 --retry-all-errors --max-time 20 "$url/api/probe" |
    python3 -c 'import json, sys; assert "local-gguf" in json.load(sys.stdin)["model_paths"]'
curl -fsS --max-time 20 "$url/" >"$scratch/index"
grep -q '/api/sandboxes' "$scratch/index"
curl -fsS --max-time 240 -H 'content-type: application/json' --data '{"count":1,"model_path":"local-gguf","deployment":"container"}' \
    "$url/api/sandboxes" >"$scratch/create"
id="$(python3 - "$scratch/create" <<'PY'
import json
import pathlib
import sys

events = [json.loads(line) for line in pathlib.Path(sys.argv[1]).read_text().splitlines() if line]
assert not any(event.get("event") == "error" for event in events), events
created = [event["id"] for event in events if event.get("event") == "created"]
assert len(created) == 1, events
print(created[0])
PY
)"
curl -fsS -N --max-time 240 -H 'content-type: application/json' --data '{"prompt":"Reply with one word: hello."}' \
    --dump-header "$scratch/headers" --output "$scratch/chat" "$url/api/sandboxes/$id/chat"
grep -iq '^x-ewe-model-path: local-gguf' "$scratch/headers"
grep -iq '^x-ewe-model-service: llama\.cpp in the sandbox container' "$scratch/headers"
grep -iq '^x-ewe-model-protocol: Connect RPC' "$scratch/headers"
grep -iq '^x-ewe-text-framing: json-lines' "$scratch/headers"
python3 -c 'import json, sys; assert any(value["text"].strip() for value in map(json.loads, sys.stdin))' <"$scratch/chat"
curl -fsS --max-time 120 -X DELETE "$url/api/sandboxes/$id" >/dev/null
curl -fsS --max-time 20 "$url/api/sandboxes" | python3 -c 'import json, sys; assert json.load(sys.stdin)["count"] == 0'
python3 "$repo_dir/test/remove-preview.py" "$name" --check-present
echo "The project task deployed the interactive demo and served a local model response."
