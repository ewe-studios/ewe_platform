#!/usr/bin/env bash
# Run the two services behind a local authenticated HTTPS ingress.
set -euo pipefail

if [[ $# != 1 ]]; then
    echo "Usage: local.sh STATIC_AMD64_AGENT_RPC" >&2
    exit 2
fi
example="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
root="$(cd -- "$example/../../../.." && pwd)"
scratch="$(mktemp -d)"
suffix="$(openssl rand -hex 6)"
prefix="cloud-run-test-$suffix"
image="$prefix:local"
network="$prefix"
names=()
cleanup() {
    local status=$? index
    trap - EXIT
    for ((index=${#names[@]}-1; index>=0; index--)); do
        docker rm -f "${names[index]}" >/dev/null || status=1
    done
    if [[ -n "${network_ready:-}" ]]; then docker network rm "$network" >/dev/null || status=1; fi
    if [[ -n "${image_ready:-}" ]]; then docker image rm "$image" >/dev/null || status=1; fi
    python3 - "$scratch" <<'PY'
import shutil
import sys
shutil.rmtree(sys.argv[1])
PY
    exit "$status"
}
trap cleanup EXIT

export EWE_TOKEN_A="$(openssl rand -hex 32)"
export EWE_TOKEN_B="$(openssl rand -hex 32)"
export EWE_ID_TOKEN_A="$(openssl rand -hex 32)"
export EWE_ID_TOKEN_B="$(openssl rand -hex 32)"
export EWE_RUN_ID="local-$suffix"
"$example/build-image.sh" "$1" "$image"
image_ready=1
docker network create "$network" >/dev/null
network_ready=1

for label in amber indigo; do
    if [[ $label == amber ]]; then token="$EWE_TOKEN_A"; else token="$EWE_TOKEN_B"; fi
    model="$prefix-model-$label"
    app="$prefix-agent-$label"
    docker create --name "$model" --network "$network" --network-alias "$label" \
        python:3.13-alpine python /tmp/model.py "OpenRouter serves $label." >/dev/null
    names+=("$model")
    docker cp "$root/backends/foundation_sandbox/examples/sandbox-agent-demo/model_fixture.py" "$model:/tmp/model.py"
    docker start "$model" >/dev/null
    EWE_SLAVE_TOKEN="$token" OPENROUTER_API_KEY=fixture docker run -d --name "$app" \
        --platform linux/amd64 --network "container:$model" \
        -e EWE_SLAVE_TOKEN -e OPENROUTER_API_KEY -e PORT=8080 \
        -e EWE_MODEL_ID=fixture -e "EWE_MODEL_LABEL=openrouter-$label" \
        -e EWE_MODEL_BASE_URL=http://127.0.0.1:8000 "$image" >/dev/null
    names+=("$app")
done

openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj /CN=localhost \
    -addext subjectAltName=DNS:localhost -keyout "$scratch/key.pem" -out "$scratch/cert.pem" \
    >/dev/null 2>&1
cat >"$scratch/Caddyfile" <<'CADDY'
{
    auto_https disable_redirects
}
https://localhost:8443 {
    tls /etc/caddy/cert.pem /etc/caddy/key.pem
    @allowed header X-Serverless-Authorization "Bearer {$EWE_ID_TOKEN_A}"
    handle @allowed {
        reverse_proxy h2c://amber:8080
    }
    handle {
        respond 401
    }
}
https://localhost:8444 {
    tls /etc/caddy/cert.pem /etc/caddy/key.pem
    @allowed header X-Serverless-Authorization "Bearer {$EWE_ID_TOKEN_B}"
    handle @allowed {
        reverse_proxy h2c://indigo:8080
    }
    handle {
        respond 401
    }
}
CADDY
ingress="$prefix-ingress"
docker create --name "$ingress" --network "$network" \
    -p 127.0.0.1::8443 -p 127.0.0.1::8444 -e EWE_ID_TOKEN_A -e EWE_ID_TOKEN_B \
    caddy:2-alpine >/dev/null
names+=("$ingress")
for file in Caddyfile cert.pem key.pem; do docker cp "$scratch/$file" "$ingress:/etc/caddy/$file"; done
docker start "$ingress" >/dev/null

export EWE_URL_A="https://localhost:$(docker port "$ingress" 8443/tcp | cut -d: -f2)"
export EWE_URL_B="https://localhost:$(docker port "$ingress" 8444/tcp | cut -d: -f2)"
export EWE_INGRESS_CERT_SHA256="$(openssl x509 -in "$scratch/cert.pem" -outform DER | openssl dgst -sha256 -r | cut -d' ' -f1)"
for address in "$EWE_URL_A" "$EWE_URL_B"; do
    status="$(curl -sS --retry 10 --retry-connrefused --cacert "$scratch/cert.pem" \
        -o /dev/null -w '%{http_code}' "$address")"
    [[ "$status" == 401 ]]
done
"$example/test/live.sh"
