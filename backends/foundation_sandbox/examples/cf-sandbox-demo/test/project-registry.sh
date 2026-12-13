#!/usr/bin/env bash
# Verify two isolated project deployments and remove the preview resources.
set -euo pipefail

: "${CLOUDFLARE_ACCOUNT_ID:?Set the Cloudflare account identifier}"
: "${CLOUDFLARE_API_TOKEN:?Set a Cloudflare deployment credential}"
: "${EWE_DEMO_GUEST_IMAGE:?Stage the Linux AMD64 guest image in Docker Engine}"
demo="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
platform="$(cd "$demo/../../../.." && pwd)"
sandbox="${EWE_SANDBOX_BIN:-agent_sandbox}"
bundle="${EWE_DEMO_WORKER_MAIN:-$demo/build/index.js}"
[[ -f "$bundle" ]]
bundle="$(cd "$(dirname "$bundle")" && pwd)/$(basename "$bundle")"
image_id="$(docker image inspect --format '{{.Id}}' "$EWE_DEMO_GUEST_IMAGE")"
[[ "$image_id" =~ ^sha256:[a-f0-9]{64}$ ]]

umask 077
root="$(mktemp -d "${EWE_DEMO_SCRATCH:-$demo}/.project-registry.XXXXXX")"
preview="ewe-sandbox-rust-$(python3 -c 'import secrets; print(secrets.token_hex(8))')"
production="ewe-sandbox-rust-$(python3 -c 'import secrets; print(secrets.token_hex(8))')"
preview_started=""
production_started=""
preview_address=""
production_address=""
preview_guest=""
production_guest=""
cleanup() {
    local status=$?
    trap - EXIT
    if [[ -n "$preview_guest" ]]; then
        "$sandbox" stop "$preview_guest" --connect "$preview_address" --token-file "$root/preview.token" || status=1
    fi
    if [[ -n "$production_guest" ]]; then
        "$sandbox" stop "$production_guest" --connect "$production_address" --token-file "$root/production.token" || status=1
    fi
    if [[ -n "$preview_started" ]]; then
        python3 "$demo/test/remove-preview.py" "$preview" --image-tag "${image_id#sha256:}" || status=1
    fi
    if [[ -n "$production_started" ]]; then
        python3 "$demo/test/remove-preview.py" "$production" --image-tag "${image_id#sha256:}" || status=1
    fi
    rm -rf -- "$root"
    exit "$status"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

registry=(--project registry-proof --project-root "$root")
"$sandbox" deploy project setup "${registry[@]}" --platform-root "$platform"
printf '\n// Keep this project edit.\n' >>"$root/src/tasks/deploy.rs"
cp "$root/src/tasks/deploy.rs" "$root/task-copy"
"$sandbox" deploy project setup "${registry[@]}" --platform-root "$platform"
cmp "$root/task-copy" "$root/src/tasks/deploy.rs"

"$sandbox" deploy project register preview "${registry[@]}" \
    --account-id "$CLOUDFLARE_ACCOUNT_ID" --worker "$preview" --container "$preview" \
    --durable-object-location-hint apac-se >/dev/null
"$sandbox" deploy project register production "${registry[@]}" \
    --account-id "$CLOUDFLARE_ACCOUNT_ID" --worker "$production" --container "$production" >/dev/null
records="$root/deploy/cf/sandboxes"
test -s "$records/preview/deployment.toml"
test -s "$records/production/deployment.toml"
test ! -e "$records/preview/state.toml"
test ! -e "$records/production/state.toml"
grep -q '^durable_object_location_hint = "apac-se"$' "$records/preview/deployment.toml"
! grep -q '^durable_object_location_hint' "$records/production/deployment.toml"
"$sandbox" deploy project list "${registry[@]}" |
    python3 -c 'import json, sys; assert {row["definition"]["key"]["name"] for row in json.load(sys.stdin)} == {"preview", "production"}'

python3 - "$root" <<'PY'
from pathlib import Path
import secrets
import sys

root = Path(sys.argv[1])
for section in ("preview", "production"):
    (root / (section + ".token")).write_text(secrets.token_urlsafe(32) + "\n", encoding="utf-8")
PY
task=(cargo run --manifest-path "$root/Cargo.toml" --)
if [[ -n "${EWE_PROJECT_TASK_BIN:-}" ]]; then
    task=("$EWE_PROJECT_TASK_BIN")
fi
"${task[@]}" tasks deploy --help

deploy() {
    local name=$1
    shift
    "${task[@]}" tasks deploy "$name" --project-root "$root" --worker-main "$bundle" \
        --guest-image "$EWE_DEMO_GUEST_IMAGE" --token-file "$root/$name.token" "$@"
}
if deploy preview --durable-object-location-hint unsupported >"$root/invalid" 2>&1; then
    echo "The task accepted an unsupported Durable Object location." >&2
    exit 1
fi
grep -q durable_object_location_hint "$root/invalid"
test ! -e "$records/preview/state.toml"

preview_started=1
deploy preview --durable-object-location-hint apac-se
preview_address="$("$sandbox" deploy project address preview "${registry[@]}")"
[[ "$preview_address" = https://"$preview".*.workers.dev ]]
production_started=1
deploy production
production_address="$("$sandbox" deploy project address production "${registry[@]}")"
[[ "$production_address" = https://"$production".*.workers.dev ]]
preview_args=(--connect "$preview_address" --token-file "$root/preview.token")
production_args=(--connect "$production_address" --token-file "$root/production.token")
preview_guest="$("$sandbox" create cloudflare container --image sandbox "${preview_args[@]}")"
production_guest="$("$sandbox" create cloudflare container --image sandbox "${production_args[@]}")"
[[ -n "$preview_guest" && -n "$production_guest" && "$preview_guest" != "$production_guest" ]]
preview_list="$("$sandbox" list "${preview_args[@]}")"
production_list="$("$sandbox" list "${production_args[@]}")"
[[ "$preview_list" == *"$preview_guest"* && "$preview_list" != *"$production_guest"* ]]
[[ "$production_list" == *"$production_guest"* && "$production_list" != *"$preview_guest"* ]]

cp "$records/production/state.toml" "$root/production-state"
cp "$records/production/deployment.toml" "$root/production-definition"
"$sandbox" deploy project update preview "${registry[@]}" --revision 2 --plan-ref src/tasks/deploy.rs#verified --durable-object-location-hint apac-se >/dev/null
deploy preview
cmp "$records/production/state.toml" "$root/production-state"
cmp "$records/production/deployment.toml" "$root/production-definition"
"$sandbox" deploy project show preview "${registry[@]}" |
    python3 -c 'import json, sys; record = json.load(sys.stdin); assert record["revision"] == 4 and record["confirmed"]["definition_revision"] == 3'
[[ "$("$sandbox" deploy project address production "${registry[@]}")" = "$production_address" ]]
actual="$("$sandbox" exec "$production_guest" "${production_args[@]}" -- printf '%s' project-production)"
[[ "$actual" = project-production ]]
python3 - "$records" "$root" <<'PY'
from pathlib import Path
import os
import sys

records, root = map(Path, sys.argv[1:])
secret_values = [os.environ["CLOUDFLARE_API_TOKEN"]]
secret_values.extend(path.read_text().strip() for path in root.glob("*.token"))
for path in records.glob("*/*.toml"):
    text = path.read_text(encoding="utf-8")
    assert all(secret not in text for secret in secret_values), path
PY
echo "Both registered control planes passed guest isolation. Updating preview preserved production."
