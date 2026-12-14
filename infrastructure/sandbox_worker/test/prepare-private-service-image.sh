#!/usr/bin/env bash
# Prepare a local fixture. See the operator guide for prerequisites.
set -euo pipefail

if [[ $# != 2 ]]; then
    printf 'Usage: %s LOCAL_PYTHON_IMAGE LOCAL_GUEST_IMAGE\n' "$0" >&2
    exit 2
fi

[[ "${DOCKER_CONTEXT:-}" == kiri ]]
[[ "${DOCKER_HOST:-}" == unix://*/.kiri/run/docker.sock ]]
[[ "$(docker context inspect kiri --format '{{.Endpoints.docker.Host}}')" == "$DOCKER_HOST" ]]

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
directory="$(mktemp -d "$PWD/.private-service-image.XXXXXX")"
python_container=""
guest_container=""
cleanup() {
    if [[ -n "$guest_container" ]]; then docker container rm "$guest_container" >/dev/null; fi
    if [[ -n "$python_container" ]]; then docker container rm "$python_container" >/dev/null; fi
    for path in "$directory/agent_sandbox_real" "$directory/agent_sandbox"; do
        if [[ -f "$path" ]]; then rm "$path"; fi
    done
    rmdir "$directory"
}
trap cleanup EXIT

for image in "$1" "$2"; do
    [[ "$(docker image inspect --format '{{.Os}}/{{.Architecture}}' "$image")" == linux/amd64 ]]
done
python_container="$(docker create --pull=never "$1")"
guest_container="$(docker create --pull=never "$2")"
docker cp "$guest_container:/usr/local/bin/agent_sandbox" "$directory/agent_sandbox_real"
cp "$script_dir/private-service-guest.sh" "$directory/agent_sandbox"
chmod 0755 "$directory/agent_sandbox" "$directory/agent_sandbox_real"
docker cp "$directory/agent_sandbox_real" "$python_container:/usr/local/bin/agent_sandbox_real"
docker cp "$directory/agent_sandbox" "$python_container:/usr/local/bin/agent_sandbox"
tag="ewe-private-service-fixture:${directory##*.}"
docker commit "$python_container" "$tag" >/dev/null
printf '%s\n' "$tag"
