#!/usr/bin/env bash
# See docs/guides/local/how-to-import-a-sandbox-image.md#check-archive-size-and-file-ownership-on-linux.
set -euo pipefail

if [[ $# != 4 ]]; then
    echo "Usage: bash $0 LINKED_OPERATOR GUEST JAILER KERNEL" >&2
    exit 2
fi
require() {
    if ! "$@"; then
        printf 'Missing prerequisite or failed check: %s\n' "$*" >&2
        exit 1
    fi
}

require test "$(uname -s)" = Linux
require test -x "$1"
require test -x "$2"
require test -x "$3"
require test -r "$4"
operator=$(realpath -- "$1")
guest=$(realpath -- "$2")
jailer=$(realpath -- "$3")
kernel=$(realpath -- "$4")
require sudo -n true
require test -c /dev/kvm
docker() { command docker --host unix:///var/run/docker.sock "$@"; }
require test "$(docker info --format '{{.OSType}}')" = linux
python_id=$(docker image inspect --format '{{.Id}}' python:3.12-slim)
alpine_id=$(docker image inspect --format '{{.Id}}' alpine:3.22)
if [[ -z $python_id || -z $alpine_id ]]; then
    echo 'The Docker Engine must already have python:3.12-slim and alpine:3.22.' >&2
    exit 1
fi

jail=$(sudo -n mktemp -d /var/lib/ewe-image-test.XXXXXXXX)
suffix=${jail##*.}
group="ewe-image-test.$suffix"
python_tag="ewe-image-test-${suffix,,}:python"
owners_tag="ewe-image-test-${suffix,,}:owners"
python_owned=0
owners_owned=0
group_owned=0
owners_id=
passed=0

# Match the exact container source. Docker ancestry also matches other tags for the same image.
owned_containers() {
    local tag=$1 ids id source
    ids=$(docker ps -aq --filter "ancestor=$tag") || return 1
    for id in $ids; do
        source=$(docker inspect --type container --format '{{.Config.Image}}' "$id") || return 1
        if [[ $source == "$tag" ]]; then
            printf '%s\n' "$id"
        fi
    done
}

clean_image() {
    local tag=$1 expected_id=$2 ids id images label
    images=$(docker image ls -q "$tag") || return 1
    if [[ -z $images ]]; then return 0; fi
    id=$(docker image inspect --format '{{.Id}}' "$tag") || return 1
    if [[ $tag == "$owners_tag" ]]; then
        label=$(docker image inspect --format '{{ index .Config.Labels "org.ewe-studios.sandbox.owner-fixture" }}' "$tag") || return 1
        if [[ $label != "$tag" ]]; then
            printf 'Refusing to clean Docker tag %s with a different owner.\n' "$tag" >&2
            return 1
        fi
    fi
    if [[ -n $expected_id && $id != "$expected_id" ]]; then
        printf 'Refusing to clean Docker tag %s with a different image ID.\n' "$tag" >&2
        return 1
    fi
    ids=$(owned_containers "$tag") || return 1
    for id in $ids; do
        docker rm "$id" || return 1
    done
    docker image rm "$tag" || return 1
}

cleanup() {
    local result=$?
    trap - EXIT
    if (( python_owned )); then clean_image "$python_tag" "$python_id" || result=1; fi
    if (( owners_owned )); then clean_image "$owners_tag" "$owners_id" || result=1; fi
    if (( group_owned )) && ! sudo -n rmdir "/sys/fs/cgroup/$group"; then
        printf 'Cannot remove the active test cgroup. Jail retained at %s\n' "$jail" >&2
        exit 1
    fi
    # The path comes from mktemp under /var/lib and is unique to this test.
    sudo -n rm -r -- "$jail" || result=1
    if (( result == 0 && passed )); then
        echo 'All required Linux image-import checks and cleanup passed.'
    fi
    exit "$result"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

python_existing=$(docker image ls -q "$python_tag")
owners_existing=$(docker image ls -q "$owners_tag")
test -z "$python_existing"
test -z "$owners_existing"
sudo -n mkdir "/sys/fs/cgroup/$group"
group_owned=1
printf '+cpu +memory +pids\n' | sudo -n tee "/sys/fs/cgroup/$group/cgroup.subtree_control"
sudo -n chmod 0755 "$jail"
sudo -n install -d -m 0700 "$jail/root" "$jail/home" "$jail/cache/tools"
sudo -n install -d -m 0700 -o "$(id -u)" -g "$(id -g)" "$jail/results"
sudo -n install -m 0755 "$operator" "$jail/ewe_sandbox"
sudo -n install -m 0755 "$guest" "$jail/ewe_sandbox_slave"
sudo -n install -m 0755 "$jailer" "$jail/cache/tools/jailer"
sudo -n install -m 0644 "$kernel" "$jail/vmlinux"

command=(
    sudo -n env -i
    "HOME=$jail/home"
    PATH=/usr/local/sbin:/usr/local/bin:/usr/bin:/bin
    "EWE_SANDBOX_STATE_DIR=$jail/state"
    "EWE_SANDBOX_CACHE_DIR=$jail/cache"
    "EWE_SANDBOX_REGISTRY_DIR=$jail/registry"
    "EWE_SANDBOX_SLAVE=$jail/ewe_sandbox_slave"
    "EWE_SANDBOX_JAIL_ROOT=$jail/root"
    "EWE_SANDBOX_JAIL_CGROUP=$group"
    EWE_SANDBOX_JAIL_FIRST_ID=65240
    EWE_SANDBOX_JAIL_ID_COUNT=4
    EWE_SANDBOX_JAIL_MEMORY_OVERHEAD_MIB=96
    EWE_SANDBOX_JAIL_TASKS_MAX=32
)
docker_endpoint=unix:///var/run/docker.sock
absent_endpoint="unix://$jail/no-docker.sock"
op() {
    "${command[@]}" "DOCKER_HOST=$docker_endpoint" "$jail/ewe_sandbox" "$@" </dev/null
}
check_guest() {
    local expected=$1 tag=$2
    shift 2
    local output="$jail/results/$tag.stdout"
    docker_endpoint="$absent_endpoint" op run --driver firecracker --kernel "$jail/vmlinux" --image "$tag" -- "$@" >"$output"
    printf 'Guest %s output:\n' "$tag"
    cat "$output"
    printf '%s\n' "$expected" | cmp - "$output"
}

doctor=$(op doctor --driver firecracker)
printf '%s\n' "$doctor"
grep -F 'linked Firecracker' <<<"$doctor"

sudo -n truncate -s 64M "$jail/big"
sudo -n tar --format=ustar -cf "$jail/big.tar" -C "$jail" big
status=0
over=$(op image import "tar:$jail/big.tar" --tag e2e-too-large --size-mib 32 2>&1) || status=$?
printf '%s\n' "$over"
test "$status" -eq 125
grep -F 'size_mib = 32' <<<"$over"
images=$(op image list)
staging=$(sudo -n find "$jail/cache/images/work" -mindepth 1 -print -quit)
test -z "$images"
test -z "$staging"

op image import alpine:3.22 --tag e2e-alpine
check_guest ok e2e-alpine /bin/sh -c 'echo ok'
op image rm e2e-alpine

python_owned=1
docker image tag "$python_id" "$python_tag"
test ! -e "$jail/no-docker.sock"
status=0
no_docker=$(docker_endpoint="$absent_endpoint" op image import "docker:$python_tag" \
    --no-pull --tag unavailable-docker 2>&1) || status=$?
printf '%s\n' "$no_docker"
test "$status" -eq 125
case "$no_docker" in
    *[Dd]ocker*) ;;
    *) echo 'The missing Docker socket did not produce a Docker error.' >&2; exit 1 ;;
esac
images=$(op image list)
test -z "$images"
op image import "docker:$python_tag" --no-pull --tag e2e-python
check_guest 1 e2e-python python3 -c 'print(1)'
op image rm e2e-python

sudo -n mkdir "$jail/owners"
sudo -n tee "$jail/owners/Dockerfile" >/dev/null <<'DOCKERFILE'
FROM alpine:3.22
RUN adduser -D -u 1000 app \
    && mkdir -p /data \
    && echo hi > /data/f \
    && chown 1000:1000 /data/f \
    && chmod 0640 /data/f \
    && cp /bin/busybox /bin/suidtool \
    && chmod 4755 /bin/suidtool
DOCKERFILE
owners_owned=1
docker build --pull=false --tag "$owners_tag" \
    --label "org.ewe-studios.sandbox.owner-fixture=$owners_tag" "$jail/owners" </dev/null
owners_id=$(docker image inspect --format '{{.Id}}' "$owners_tag")
op image import "docker:$owners_tag" --no-pull --tag e2e-owners
check_guest '640 1000 1000' e2e-owners stat -c '%a %u %g' /data/f
check_guest 4755 e2e-owners stat -c '%a' /bin/suidtool
op image rm e2e-owners

images=$(op image list)
staging=$(sudo -n find "$jail/cache/images/work" -mindepth 1 -print -quit)
test -z "$images"
test -z "$staging"
python_containers=$(owned_containers "$python_tag")
owners_containers=$(owned_containers "$owners_tag")
jail_guests=$(sudo -n find "$jail/root" -mindepth 2 -maxdepth 2 -type d -print -quit)
guest_groups=$(sudo -n find "/sys/fs/cgroup/$group" -mindepth 1 -type d -print -quit)
test -z "$python_containers"
test -z "$owners_containers"
test -z "$jail_guests"
test -z "$guest_groups"
passed=1
