#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
if [[ "$(uname -s):$(uname -m)" != Linux:x86_64 ]]; then
    echo 'This example uses the native Linux AMD64 build image.' >&2
    exit 1
fi

if [[ -z ${AGENT_SANDBOX:-} ]]; then
    docker build -f Dockerfile --target tools --output type=local,dest=builds/tools ../..
    AGENT_SANDBOX="$PWD/builds/tools/agent_sandbox"
    export EWE_SANDBOX_SLAVE="$PWD/builds/tools/agent_sandbox-guest"
fi
docker build -f Dockerfile -t ewe-sandbox-agent-demo:base ../..
"$AGENT_SANDBOX" install --driver firecracker
"$AGENT_SANDBOX" kernel build --amd64
"$AGENT_SANDBOX" image build --size-mib 384 .
