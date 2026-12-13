#!/usr/bin/env bash
# Extract one executable from each Sandboxfile-built ext4 image.
set -euo pipefail

if [[ $# != 1 ]]; then
    echo "Usage: build-context.sh NEW_OUTPUT_DIRECTORY" >&2
    exit 2
fi
: "${EWE_SANDBOX_CACHE_DIR:?Set the cache that contains the cloudflare-project-base image}"
: "${EWE_SANDBOX_SLAVE:?Set the path to the matching static Linux AMD64 guest binary}"
demo="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
sandbox="$(command -v "${EWE_SANDBOX_BIN:-agent_sandbox}")"
sandbox="$(cd -- "$(dirname -- "$sandbox")" && pwd)/$(basename -- "$sandbox")"
slave="$(cd -- "$(dirname -- "$EWE_SANDBOX_SLAVE")" && pwd)/$(basename -- "$EWE_SANDBOX_SLAVE")"
output="$1"
mkdir -- "$output"

for name in greeting report; do
    work="$output/$name"
    mkdir -- "$work" "$work/container"
    (
        cd -- "$work"
        "$sandbox" image build --tag "cloudflare-project-$name" --size-mib 512 "$demo/workloads/$name"
        (
            cd builds
            sha256sum -c guest.sha256
        )
        mode="$(debugfs -R 'stat /usr/local/bin/workload' builds/guest.ext4)"
        if [[ ! "$mode" =~ Type:[[:space:]]+regular[[:space:]]+Mode:[[:space:]]+0755 ]]; then
            printf 'Missing regular mode-0755 workload in %s.\n%s\n' "$name" "${mode%%$'\n'*}" >&2
            exit 1
        fi
        cd container
        debugfs -R 'dump /usr/local/bin/workload workload' ../builds/guest.ext4
        test -s workload
        install -m 0755 "$slave" agent_sandbox
        chmod 0755 workload
    )
done
