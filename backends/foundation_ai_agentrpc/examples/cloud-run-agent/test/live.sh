#!/usr/bin/env bash
set -euo pipefail
root=$(cd -- "$(dirname -- "$0")/../../../../.." && pwd)
export EWE_REQUEST_TIMEOUT=${EWE_REQUEST_TIMEOUT:-300}
export EWE_MAX_TOKENS=${EWE_MAX_TOKENS:-128}
: "${EWE_URL_A:?Set the first Cloud Run service URL}"
: "${EWE_URL_B:?Set the second Cloud Run service URL}"
: "${EWE_TOKEN_A:?Set the first bearer token}"
: "${EWE_TOKEN_B:?Set the second bearer token}"
: "${EWE_RUN_ID:?Set the deployment identifier}"
: "${EWE_ID_TOKEN_A:?Set the identity token with the first service audience}"
: "${EWE_ID_TOKEN_B:?Set the identity token with the second service audience}"
if [[ -z "${EWE_INGRESS_CERT_SHA256:-}" ]]; then
  for address in "$EWE_URL_A" "$EWE_URL_B"; do
    [[ "$address" == https://* ]]
    status=$(curl -sS --max-time 15 -o /dev/null -w '%{http_code}' "$address")
    [[ "$status" == 401 || "$status" == 403 ]]
  done
fi
cd "$root"
exec cargo run --locked --profile uat -p foundation_ai_agentrpc \
  --no-default-features --features multi --example cloud-run-client
