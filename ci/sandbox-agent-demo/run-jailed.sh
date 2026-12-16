#!/usr/bin/env bash
# Build a reader disk or run its two-agent check with a protected operator.
set -euo pipefail

if [[ $# != 4 || ( $3 != image && $3 != firecracker ) ]]; then
    echo "Usage: $0 OPERATOR GUEST image|firecracker DIRECTORY" >&2
    exit 2
fi
operator=$(realpath -- "$1")
guest=$(realpath -- "$2")
directory=$(realpath -- "$4")
demo=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
test -x "$operator"
test -x "$guest"
python3 -c 'import os; os.close(os.open("/dev/kvm", os.O_RDWR))'

jail=$(sudo mktemp -d /var/lib/ewe-agent-demo.XXXXXXXX)
group="ewe-demo.${jail##*.}"
cleanup() {
    local result=$?
    if [[ -d /sys/fs/cgroup/$group ]]; then
        sudo rmdir "/sys/fs/cgroup/$group" || result=1
    fi
    sudo rm -rf -- "$jail" || result=1
    exit "$result"
}
trap cleanup EXIT
sudo mkdir "/sys/fs/cgroup/$group"
sudo chmod 0755 "$jail"
sudo install -d -m 0700 "$jail/root" "$jail/home"
sudo install -m 0755 "$operator" "$jail/ewe_sandbox"
printf '+cpu +memory +pids\n' | sudo tee "/sys/fs/cgroup/$group/cgroup.subtree_control"
jail_environment=(
    "HOME=$jail/home"
    "AGENT_SANDBOX=$jail/ewe_sandbox"
    "EWE_SANDBOX_SLAVE=$guest"
    "EWE_SANDBOX_JAIL_ROOT=$jail/root"
    "EWE_SANDBOX_JAIL_CGROUP=$group"
    EWE_SANDBOX_JAIL_FIRST_ID=65240
    EWE_SANDBOX_JAIL_ID_COUNT=4
    EWE_SANDBOX_JAIL_MEMORY_OVERHEAD_MIB=96
    EWE_SANDBOX_JAIL_TASKS_MAX=32
)
if [[ $3 == firecracker ]]; then
    sudo env "${jail_environment[@]}" "$demo/run.sh" firecracker "$directory"
else
    # Keep the generated disk in the existing output path. Its inputs remain
    # in the caller's source directory.
    mkdir -p -- "$directory/builds"
    sudo env "${jail_environment[@]}" "$jail/ewe_sandbox" image list >/dev/null
    sudo env "${jail_environment[@]}" "$jail/ewe_sandbox" install --driver firecracker
    sudo env "${jail_environment[@]}" "$jail/ewe_sandbox" image build --size-mib 384 "$directory"
    sudo chown -- "$(id -u):$(id -g)" "$directory/builds/"{guest.ext4,guest.json,guest.sha256}
fi
