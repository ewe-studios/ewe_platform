#!/usr/bin/env bash
# Deploy an isolated Cloudflare preview with the Rust sandbox command.
set -euo pipefail

: "${CLOUDFLARE_ACCOUNT_ID:?Set the Cloudflare account identifier}"
: "${CLOUDFLARE_API_TOKEN:?Set a Cloudflare deployment credential}"
: "${EWE_DEMO_GUEST_IMAGE:?Stage a linux/amd64 image from the demo Dockerfile}"
digest="$(docker image inspect --format '{{.Id}}' "$EWE_DEMO_GUEST_IMAGE")"
[[ "$digest" =~ ^sha256:[a-f0-9]{64}$ ]]
repo_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
sandbox="${EWE_SANDBOX_BIN:-agent_sandbox}"
wrangler="${EWE_WRANGLER_BIN:-wrangler}"
module="${EWE_DEMO_WORKER_MAIN:-$repo_dir/build/index.js}"
for tool in "$sandbox" "$wrangler" python3; do
    command -v "$tool" >/dev/null
done
[[ -f "$module" ]]
"$sandbox" deploy cloudflare --help >/dev/null

# The only resource names this test can delete include this run's random string.
name="ewe-sandbox-rust-$(python3 -c 'import secrets; print(secrets.token_hex(8))')"
registry_tag="$name-$name:${digest#sha256:}"
umask 077
scratch="$(mktemp -d "${EWE_DEMO_SCRATCH:-$repo_dir}/.rust-deploy.XXXXXX")"
url=""
id=""
started=""
cleanup() {
    local result=$?
    trap - EXIT
    if [[ -n "$id" ]]; then
        "$sandbox" stop "$id" --connect "$url" --token-file "$scratch/token" || result=1
    fi
    if [[ -n "$started" ]]; then
        if ! python3 "$repo_dir/test/remove-preview.py" "$name"; then
            result=1
        fi
        if "$wrangler" containers images list --filter "^$name-$name$" --json >"$scratch/registry.json" &&
            python3 - "$scratch/registry.json" "$name" <<'PY'
import json
import sys

rows = json.load(open(sys.argv[1], encoding="utf-8"))
if not isinstance(rows, list):
    raise SystemExit(2)
name = sys.argv[2]
raise SystemExit(0 if name + "-" + name in json.dumps(rows) else 1)
PY
        then
            "$wrangler" containers images delete "$registry_tag" -y >"$scratch/image-delete.log" 2>&1 || result=1
        fi
        if ! "$wrangler" containers images list --filter "^$name-$name$" --json >"$scratch/registry.json" ||
            ! python3 - "$scratch/registry.json" "$name" <<'PY'
import json
import sys

rows = json.load(open(sys.argv[1], encoding="utf-8"))
name = sys.argv[2]
raise SystemExit(0 if isinstance(rows, list) and name + "-" + name not in json.dumps(rows) else 1)
PY
        then
            echo "Preview registry image absence could not be verified." >&2
            result=1
        fi
    fi
    rm -rf -- "$scratch"
    exit "$result"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

python3 - "$scratch/token" "$scratch/wrong-token" <<'PY'
import pathlib
import secrets
import sys

for target in sys.argv[1:]:
    pathlib.Path(target).write_text(secrets.token_urlsafe(32) + "\n", encoding="utf-8")
PY
export CI=1
connect=()
deploy() {
    "$sandbox" deploy cloudflare --name "$name" --worker-main "$module" \
        --guest-image "$EWE_DEMO_GUEST_IMAGE" --token-file "$scratch/token"
}

bad_credential="sandbox-test-invalid-deployment-credential"
if CLOUDFLARE_API_TOKEN="$bad_credential" deploy >"$scratch/bad-deploy.out" 2>&1; then
    echo "Cloudflare accepted an incorrect deployment credential." >&2
    exit 1
fi
grep -Eiq 'Cloudflare deployment.*failed|authentication failed' "$scratch/bad-deploy.out"
if grep -Fq "$bad_credential" "$scratch/bad-deploy.out"; then
    echo "The deployment error exposed a credential." >&2
    exit 1
fi

started=1
deploy | tee "$scratch/deploy.out"
url="$(awk '/^Address / { print $2 }' "$scratch/deploy.out")"
[[ "$url" = https://"$name".*.workers.dev ]]
connect=(--connect "$url" --token-file "$scratch/token")
deployed_image="$(awk '/^Image / { print $2 }' "$scratch/deploy.out")"
[[ "$deployed_image" = "registry.cloudflare.com/${CLOUDFLARE_ACCOUNT_ID}/$registry_tag" ]]
"$sandbox" list "${connect[@]}"
if "$sandbox" list --connect "$url" --token-file "$scratch/wrong-token" >"$scratch/wrong.out" 2>&1; then
    echo "Cloudflare accepted an incorrect sandbox token." >&2
    exit 1
fi
grep -Eiq 'unauthorized|unauthenticated' "$scratch/wrong.out"

id="$("$sandbox" create cloudflare container --image "$deployed_image" "${connect[@]}")"
[[ -n "$id" ]]
actual="$("$sandbox" exec "$id" "${connect[@]}" -- printf '%s' cloudflare-guest-ok)"
[[ "$actual" = cloudflare-guest-ok ]]
"$sandbox" stop "$id" "${connect[@]}"
id=""
deploy | tee "$scratch/redeploy.out"
[[ "$(awk '/^Address / { print $2 }' "$scratch/redeploy.out")" = "$url" ]]
"$sandbox" list "${connect[@]}"
python3 "$repo_dir/test/remove-preview.py" "$name" --check-present
echo "Rust deployment, sandbox authentication, guest lifecycle, and repeat deployment passed."
