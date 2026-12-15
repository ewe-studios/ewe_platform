#!/usr/bin/env bash
# Deploy an isolated Cloudflare preview with the Rust sandbox command.
set -euo pipefail

: "${CLOUDFLARE_ACCOUNT_ID:?Set the Cloudflare account identifier}"
: "${CLOUDFLARE_API_TOKEN:?Set a Cloudflare deployment credential}"
: "${EWE_DEMO_OWNER_EMAIL:?Set the exact owner email for this preview}"
: "${EWE_DEMO_GUEST_IMAGE:?Stage a linux/amd64 image from the demo Dockerfile}"
digest="$(docker image inspect --format '{{.Id}}' "$EWE_DEMO_GUEST_IMAGE")"
[[ "$digest" =~ ^sha256:[a-f0-9]{64}$ ]]
repo_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
sandbox="${EWE_SANDBOX_BIN:-ewe_sandbox}"
module="${EWE_DEMO_WORKER_MAIN:-$repo_dir/build/index.js}"
for tool in "$sandbox" python3; do
    command -v "$tool" >/dev/null
done
[[ -f "$module" ]]
"$sandbox" deploy cloudflare --help >/dev/null

# The cleanup helper derives the resource name from this run's random plane name.
plane="ewe-sandbox-rust-$(python3 -c 'import secrets; print(secrets.token_hex(8))')"
name="$(python3 "$repo_dir/test/remove-preview.py" "$plane" --personal --print-worker-name)"
account="$(printf '%s' "$CLOUDFLARE_ACCOUNT_ID" | tr '[:upper:]' '[:lower:]')"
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
        if ! python3 "$repo_dir/test/remove-preview.py" "$plane" --personal --image-tag "${digest#sha256:}"; then
            echo "Preview cleanup failed for $name." >&2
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
    "$sandbox" deploy cloudflare --name "$plane" --email "$EWE_DEMO_OWNER_EMAIL" --worker-main "$module" \
        --guest-image "$EWE_DEMO_GUEST_IMAGE" --token-file "$scratch/token"
}

started=1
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

deploy | tee "$scratch/deploy.out"
url="$(awk '/^Address / { print $2 }' "$scratch/deploy.out")"
[[ "$url" = https://"$name".*.workers.dev ]]
connect=(--connect "$url" --token-file "$scratch/token")
deployed_image="$(awk '/^Image / { print $2 }' "$scratch/deploy.out")"
[[ "$deployed_image" = "registry.cloudflare.com/$account/$registry_tag" ]]
attempt=0
until "$sandbox" list "${connect[@]}"; do
    (( attempt += 1 ))
    [[ "$attempt" -lt 12 ]] || exit 1
    sleep 5
done
if "$sandbox" list --connect "$url" --token-file "$scratch/wrong-token" >"$scratch/wrong.out" 2>&1; then
    echo "Cloudflare accepted an incorrect sandbox token." >&2
    exit 1
fi
grep -Eiq 'unauthorized|unauthenticated' "$scratch/wrong.out"

id="$("$sandbox" create cloudflare container --image sandbox "${connect[@]}")"
[[ -n "$id" ]]
actual="$("$sandbox" exec "$id" "${connect[@]}" -- printf '%s' cloudflare-guest-ok)"
[[ "$actual" = cloudflare-guest-ok ]]
if [[ "${EWE_DEMO_PROBE_KVM:-0}" = 1 ]]; then
kvm="$("$sandbox" exec "$id" "${connect[@]}" -- /bin/sh -c '
    if [ -c /dev/kvm ]; then
        printf "%s" "/dev/kvm character device is present"
    else
        printf "%s" "/dev/kvm character device is absent"
    fi
')"
python3 - "$url" "$id" "$scratch/token" "$kvm" <<'PYPROBE'
import json
import pathlib
import subprocess
import sys

url, sandbox, token_file, kvm = sys.argv[1:]
token = pathlib.Path(token_file).read_text(encoding="utf-8").splitlines()[0]
# Read the token through curl's headers input to keep it out of process arguments.
body = subprocess.run(
    [
        "curl", "--fail", "--silent", "--show-error", "--compressed",
        "--connect-timeout", "10", "--max-time", "30",
        "--header", "@-",
        "--header", "Content-Type: application/json",
        "--header", "Connect-Protocol-Version: 1",
        "--data", json.dumps({"sandbox_id": sandbox}),
        url + "/ewe.sandbox.control.v1.SandboxService/Get",
    ],
    input="Authorization: Bearer " + token + "\n",
    text=True, capture_output=True, check=False,
)
if body.returncode != 0:
    raise SystemExit("The authenticated Cloudflare diagnostic request failed: " + body.stderr.strip())
info = json.loads(body.stdout)
if info.get("id") != sandbox or not isinstance(info.get("slave"), dict):
    raise SystemExit("The preview response did not identify the selected sandbox slave.")
print(f"Preview sandbox {sandbox}. {kvm}.")
PYPROBE
fi
"$sandbox" stop "$id" "${connect[@]}"
id=""
if deploy >"$scratch/redeploy.out" 2>&1; then
    echo "Direct creation replaced an existing Worker." >&2
    exit 1
fi
grep -Fq 'already occupies the personal deployment name' "$scratch/redeploy.out"
"$sandbox" list "${connect[@]}"
python3 "$repo_dir/test/remove-preview.py" "$plane" --personal --check-present
echo "Rust deployment, sandbox authentication, guest lifecycle, and occupied-name rejection passed."
