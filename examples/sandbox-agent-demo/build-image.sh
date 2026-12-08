#!/usr/bin/env bash
# Prepare a base tree and export the image built from the Sandboxfile.
set -euo pipefail
if [[ $# != 2 ]]; then
    echo "Usage: $0 libkrun|firecracker BUILDS_DIRECTORY" >&2
    exit 2
fi
driver=$1
case "$driver" in
    libkrun | firecracker) ;;
    *) echo "Unsupported driver: $driver" >&2; exit 2 ;;
esac
arch=$(uname -m)
if [[ $arch == arm64 ]]; then arch=aarch64; fi
bundle=$(cd -- "$2" && pwd)
demo=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
cli=$(command -v "${AGENT_SANDBOX:-agent_sandbox}")
export EWE_SANDBOX_SLAVE="$bundle/agent_sandbox-$arch"
export EWE_SANDBOX_DRIVERS="$driver"

work=$(mktemp -d "$bundle/image-build.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
export EWE_SANDBOX_CACHE_DIR=${EWE_SANDBOX_CACHE_DIR:-"$work/cache"}
mkdir -p "$work/root/opt/agent-demo" "$work/payload"
tar --no-same-owner -xf "$bundle/base.tar" -C "$work/root"
install -m 0755 "$bundle/ai_agentrpc" "$work/root/opt/agent-demo/ai_agentrpc"
install -m 0755 "$bundle/agent_demo_client" "$work/root/opt/agent-demo/client"
install -m 0644 "$demo/Sandboxfile" "$work/Sandboxfile"
install -m 0644 "$demo"/{image-marker,model_fixture.py,openrouter.json,service.json} "$work/payload"
install -m 0755 "$demo/start-service.sh" "$work/payload"
"$cli" image create --from-dir "$work/root" --size-mib 256 --tag agent-demo-base
(
    cd "$work"
    "$cli" image build --size-mib 256 .
    cd builds
    shasum -a 256 -c guest.sha256
    mv -- guest.ext4 guest.json guest.sha256 "$bundle/"
)
printf 'Exported guest image to %s/guest.ext4\n' "$bundle"
