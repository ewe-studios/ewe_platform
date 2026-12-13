#!/bin/sh
# Keep both processes in the guest command's process group.
set -eu

python3 /opt/agent-demo/model_fixture.py "$1" &
fixture=$!
trap 'kill "$fixture" 2>/dev/null || true' EXIT
DEMO_MODEL_KEY=local-fixture /opt/agent-demo/ai_agentrpc serve \
    --manifest /opt/agent-demo/service.json
