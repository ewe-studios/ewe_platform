#!/usr/bin/env bash
# Deploy two distinct workloads and remove only this run's preview resources.
set -euo pipefail

if [[ $# != 2 ]]; then
    echo "Usage: verify-preview.sh WORKLOAD_OUTPUT_DIRECTORY WORKER_INDEX_JS" >&2
    exit 2
fi
: "${CLOUDFLARE_ACCOUNT_ID:?Set a Cloudflare account identifier}"
: "${CLOUDFLARE_API_TOKEN:?Set a scoped Cloudflare deployment token}"
demo="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
platform="$(cd -- "$demo/../../../.." && pwd)"
output="$(cd -- "$1" && pwd)"
bundle="$(cd -- "$(dirname -- "$2")" && pwd)/$(basename -- "$2")"
test -s "$bundle"
sandbox="${EWE_SANDBOX_BIN:-agent_sandbox}"

umask 077
root="$(mktemp -d "${TMPDIR:-/tmp}/generic-cloudflare.XXXXXX")"
names=(greeting report)
workers=()
images=()
image_ids=()
addresses=()
guests=()
started=()
cleanup() {
    local status=$? index
    trap - EXIT
    for index in 0 1; do
        if [[ -n "${guests[index]:-}" ]]; then
            "$sandbox" stop "${guests[index]}" --connect "${addresses[index]}" \
                --token-file "$root/${names[index]}.token" || status=1
        fi
        if [[ -n "${started[index]:-}" ]]; then
            python3 "$platform/backends/foundation_sandbox/examples/cf-sandbox-demo/test/remove-preview.py" \
                "${workers[index]}" --image-tag "${image_ids[index]}" || status=1
        fi
        if [[ -n "${images[index]:-}" ]]; then
            docker image rm "${images[index]}" || status=1
        fi
    done
    rm -rf -- "$root"
    exit "$status"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

registry=(--project generic-cloudflare --project-root "$root")
"$sandbox" deploy project setup "${registry[@]}" --platform-root "$platform"
cp -- "$demo/deploy.rs" "$root/src/tasks/deploy.rs"
task=(cargo run --manifest-path "$root/Cargo.toml" --)
for index in 0 1; do
    name="${names[index]}"
    suffix="$(python3 -c 'import secrets; print(secrets.token_hex(8))')"
    worker="ewe-sandbox-rust-$suffix"
    image="ewe-sandbox-generic:$suffix"
    workers[index]="$worker"
    docker build --load --platform linux/amd64 -t "$image" -f "$demo/Dockerfile" "$output/$name/container"
    images[index]="$image"
    [[ "$(docker image inspect --format '{{.Os}}/{{.Architecture}}' "$image")" == linux/amd64 ]]
    image_id="$(docker image inspect --format '{{.Id}}' "$image")"
    [[ "$image_id" =~ ^sha256:[a-f0-9]{64}$ ]]
    image_ids[index]="${image_id#sha256:}"

    "$sandbox" deploy project register "$name" "${registry[@]}" \
        --account-id "$CLOUDFLARE_ACCOUNT_ID" --worker "$worker" --container "$worker" >/dev/null
    python3 -c 'import secrets; print(secrets.token_urlsafe(32))' >"$root/$name.token"
    started[index]=1
    "${task[@]}" tasks deploy "$name" --project-root "$root" --worker-main "$bundle" \
        --guest-image "$image" --token-file "$root/$name.token"
    addresses[index]="$("$sandbox" deploy project address "$name" "${registry[@]}")"
    [[ "${addresses[index]}" = https://"$worker".*.workers.dev ]]
    guests[index]="$("$sandbox" create cloudflare container --image sandbox \
        --connect "${addresses[index]}" --token-file "$root/$name.token")"
    [[ -n "${guests[index]}" ]]
done

[[ "${guests[0]}" != "${guests[1]}" ]]
[[ "${image_ids[0]}" != "${image_ids[1]}" ]]
expected=('Hello from the greeting deployment.' 'The report deployment is ready.')
for index in 0 1; do
    name="${names[index]}"
    connect=(--connect "${addresses[index]}" --token-file "$root/$name.token")
    other=$((1 - index))
    listing="$("$sandbox" list "${connect[@]}")"
    [[ "$listing" == *"${guests[index]}"* && "$listing" != *"${guests[other]}"* ]]
    if "$sandbox" list --connect "${addresses[index]}" --token-file "$root/${names[other]}.token"; then
        echo "The ${names[other]} token unexpectedly accessed $name" >&2
        exit 1
    fi
    answer="$("$sandbox" exec "${guests[index]}" "${connect[@]}" -- /usr/local/bin/workload)"
    [[ "$answer" == "${expected[index]}" ]]
    printf '%s\n' "$answer"
done
