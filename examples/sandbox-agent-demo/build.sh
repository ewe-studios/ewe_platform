#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
case "$(uname -s):$(uname -m)" in
    Linux:x86_64) kernel_target=--amd64 ;;
    Linux:aarch64) kernel_target=--arm64 ;;
    *) echo 'Build this example on native Linux.' >&2; exit 1 ;;
esac

if [[ -z ${AGENT_SANDBOX:-} ]]; then
    docker build -f Dockerfile --target tools --output type=local,dest=builds/tools ../..
    AGENT_SANDBOX="$PWD/builds/tools/agent_sandbox"
    export EWE_SANDBOX_SLAVE="$PWD/builds/tools/agent_sandbox-guest"
fi
docker build -f Dockerfile -t ewe-sandbox-agent-demo:base ../..
"$AGENT_SANDBOX" install --driver firecracker
"$AGENT_SANDBOX" kernel build "$kernel_target"
"$AGENT_SANDBOX" image build --size-mib 384 .
