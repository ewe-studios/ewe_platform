#!/usr/bin/env bash
# Run in the installed release guest. Use only its loopback interface.
set -euo pipefail
agent_binary=${1:?Missing agent command}
port=${2:?Missing loopback port}
state=$(mktemp -d)
agent=
cleanup() {
  if [[ -n "$agent" ]]; then
    kill "$agent" 2>/dev/null || true
    wait "$agent" 2>/dev/null || true
  fi
  rm -rf -- "$state"
}
trap cleanup EXIT

cat > "$state/agent-serve.json" <<MANIFEST
{
  "bind": "127.0.0.1:$port",
  "state_dir": "state",
  "token_policy": "loopback_plaintext",
  "model": {
    "kind": "api",
    "name": "release-probe-model",
    "provider": "openrouter",
    "model_id": "test/model",
    "api_key_secret": {"kind": "worker_secret", "name": "RELEASE_PROBE_KEY"}
  }
}
MANIFEST
RELEASE_PROBE_KEY=local-release-fixture "$agent_binary" serve --manifest "$state/agent-serve.json" \
  > "$state/server.log" 2>&1 &
agent=$!

connect() {
  for attempt in {1..30}; do
    if { exec 3<>"/dev/tcp/127.0.0.1/$port"; } 2>/dev/null; then
      return 0
    fi
    if ! kill -0 "$agent" 2>/dev/null; then
      break
    fi
    sleep 1
  done
  echo 'The installed agent did not start its loopback listener.' >&2
  cat "$state/server.log" >&2
  return 1
}

connect
printf 'POST /ewe.agent_rpc.v1.AgentService/GetCapabilities HTTP/1.1\r\nHost: 127.0.0.1:%s\r\nContent-Type: application/json\r\nConnect-Protocol-Version: 1\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}' "$port" >&3
if ! IFS= read -r -t 5 status <&3 || [[ "$status" != 'HTTP/1.1 200 '* ]]; then
  echo 'The installed agent did not return successful capabilities.' >&2
  exit 1
fi
headers_complete=false
while IFS= read -r -t 5 header <&3; do
  if [[ "$header" == $'\r' ]]; then
    headers_complete=true
    break
  fi
done
if [[ "$headers_complete" != true ]] ||
   ! LC_ALL=C timeout 5 grep -aEq '"name"[[:space:]]*:[[:space:]]*"release-probe-model"' <&3; then
  echo 'The installed agent did not report the configured model.' >&2
  exit 1
fi
printf '%s\n' 'Installed agent returned release-probe-model.'
