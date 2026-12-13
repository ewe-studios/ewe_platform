#!/usr/bin/env bash
set -euo pipefail

: "${EWE_PROJECT:?Set the Google Cloud project}"
: "${EWE_REGION:?Set the Google Cloud region}"
: "${EWE_RUN_ID:?Set a new deployment identifier}"
if [[ ! $EWE_RUN_ID =~ ^[a-z][a-z0-9-]{5,17}[a-z0-9]$ ]]; then
  echo "Use 7 to 19 lowercase characters, digits, or hyphens for EWE_RUN_ID." >&2
  exit 2
fi
root=$(cd -- "$(dirname -- "$0")/../../../.." && pwd)
prefix="ewe-demo-$EWE_RUN_ID"
registry="$EWE_REGION-docker.pkg.dev"
image="$registry/$EWE_PROJECT/$prefix/agent"
declare -a services=("$prefix-amber" "$prefix-indigo")
declare -a secrets=("$prefix-token-a" "$prefix-token-b" "$prefix-provider")
gcp() { gcloud --project "$EWE_PROJECT" "$@"; }

service_names() {
  gcp run services list --region "$EWE_REGION" --format='value(metadata.name)'
}
secret_names() {
  gcp secrets list --format='value(name.basename())'
}
repository_names() {
  gcp artifacts repositories list --location "$EWE_REGION" --format='value(name.basename())'
}
exists() {
  printf '%s\n' "$2" | grep -Fqx -- "$1"
}
check_enabled() {
  local enabled api
  enabled=$(gcp services list --enabled --format='value(config.name)')
  for api in run.googleapis.com artifactregistry.googleapis.com secretmanager.googleapis.com; do
    if ! exists "$api" "$enabled"; then
      printf 'Required service API is disabled: %s\n' "$api" >&2
      return 1
    fi
  done
}
label_matches() {
  [[ $1 == "$EWE_RUN_ID" ]] || {
    printf 'Ownership label does not match deployment %s\n' "$EWE_RUN_ID" >&2
    return 1
  }
}

deploy() (
  : "${EWE_AGENT_RPC_BIN:?Set the static Linux AMD64 ai_agentrpc binary path}"
  : "${EWE_SERVICE_ACCOUNT:?Set a dedicated runtime service account email}"
  : "${EWE_INVOKER:?Set the invoker IAM member, for example serviceAccount:caller@example.iam.gserviceaccount.com}"
  : "${EWE_TOKEN_A:?Set the first bearer token}"
  : "${EWE_TOKEN_B:?Set the second bearer token}"
  : "${OPENROUTER_API_KEY:?Set the OpenRouter API key}"
  : "${EWE_MODEL_ID:?Set the OpenRouter model identifier}"
  local request_timeout=${EWE_REQUEST_TIMEOUT:-300}
  if [[ ! $request_timeout =~ ^[1-9][0-9]{0,3}$ ]] || ((request_timeout > 3600)); then
    echo 'EWE_REQUEST_TIMEOUT must be a whole number from 1 through 3600.' >&2
    return 2
  fi
  [[ $EWE_TOKEN_A != "$EWE_TOKEN_B" ]] || { echo 'Use two distinct bearer tokens.' >&2; return 1; }
  [[ $EWE_MODEL_ID =~ ^[a-zA-Z0-9_:./-]+$ ]] || { echo 'Invalid model identifier.' >&2; return 1; }
  check_enabled
  local existing_services existing_secrets existing_repositories name
  existing_services=$(service_names)
  existing_secrets=$(secret_names)
  existing_repositories=$(repository_names)
  for name in "${services[@]}"; do
    if exists "$name" "$existing_services"; then
      printf 'Service already exists: %s\n' "$name" >&2
      return 1
    fi
  done
  for name in "${secrets[@]}"; do
    if exists "$name" "$existing_secrets"; then
      printf 'Secret already exists: %s\n' "$name" >&2
      return 1
    fi
  done
  if exists "$prefix" "$existing_repositories"; then
    printf 'Repository already exists: %s\n' "$prefix" >&2
    return 1
  fi

  local scratch image_digest context endpoint
  scratch=$(mktemp -d)
  trap 'rm -rf -- "$scratch"' EXIT
  "$root/backends/foundation_ai_agentrpc/examples/cloud-run-agent/build-image.sh" "$EWE_AGENT_RPC_BIN" "$image:demo"
  gcp artifacts repositories create "$prefix" --repository-format=docker \
    --location "$EWE_REGION" --labels "ewe-demo=$EWE_RUN_ID"
  context=$(docker context show)
  endpoint=$(docker context inspect "$context" --format '{{.Endpoints.docker.Host}}')
  mkdir -p "$scratch/docker"
  unset DOCKER_CONTEXT
  export DOCKER_HOST="$endpoint"
  export DOCKER_CONFIG="$scratch/docker"
  gcp auth print-access-token | docker login -u oauth2accesstoken --password-stdin "$registry"
  docker push "$image:demo"
  image_digest=$(gcp artifacts docker images describe "$image:demo" --format='value(image_summary.fully_qualified_digest)')
  [[ $image_digest == "$image@sha256:"* ]]

  create_secret "${secrets[0]}" "$EWE_TOKEN_A"
  create_secret "${secrets[1]}" "$EWE_TOKEN_B"
  create_secret "${secrets[2]}" "$OPENROUTER_API_KEY"

  local index service label service_url
  for index in 0 1; do
    service=${services[$index]}
    label=${service##*-}
    existing_services=$(service_names)
    if exists "$service" "$existing_services"; then
      printf 'Service already exists: %s\n' "$service" >&2
      return 1
    fi
    gcp run deploy "$service" --region "$EWE_REGION" --image "$image_digest" \
      --service-account "$EWE_SERVICE_ACCOUNT" --use-http2 --port 8080 \
      --min-instances 0 --max-instances 1 --timeout "$request_timeout" \
      --invoker-iam-check --no-allow-unauthenticated --labels "ewe-demo=$EWE_RUN_ID" \
      --set-env-vars "EWE_MODEL_ID=$EWE_MODEL_ID,EWE_MODEL_LABEL=openrouter-$label" \
      --set-secrets "EWE_SLAVE_TOKEN=${secrets[$index]}:1,OPENROUTER_API_KEY=${secrets[2]}:1"
    gcp run services add-iam-policy-binding "$service" --region "$EWE_REGION" \
      --member "$EWE_INVOKER" --role roles/run.invoker --condition=None
    service_url=$(gcp run services describe "$service" --region "$EWE_REGION" --format='value(status.url)')
    [[ $service_url == https://* ]] || { echo "Missing HTTPS address for $service." >&2; return 1; }
    printf '%s %s\n' "$service" "$service_url"
  done
)

create_secret() {
  local name=$1 value=$2
  printf %s "$value" | gcp secrets create "$name" --data-file=- \
    --replication-policy=automatic --labels "ewe-demo=$EWE_RUN_ID"
  gcp secrets add-iam-policy-binding "$name" --role roles/secretmanager.secretAccessor \
    --member "serviceAccount:$EWE_SERVICE_ACCOUNT" --condition=None
}

destroy() {
  check_enabled
  local current name
  current=$(service_names)
  for name in "${services[@]}"; do
    if exists "$name" "$current"; then
      label_matches "$(gcp run services describe "$name" --region "$EWE_REGION" --format='value(metadata.labels.ewe-demo)')"
      gcp run services delete "$name" --region "$EWE_REGION" --quiet
    fi
  done
  current=$(secret_names)
  for name in "${secrets[@]}"; do
    if exists "$name" "$current"; then
      label_matches "$(gcp secrets describe "$name" --format='value(labels.ewe-demo)')"
      gcp secrets delete "$name" --quiet
    fi
  done
  current=$(repository_names)
  if exists "$prefix" "$current"; then
    label_matches "$(gcp artifacts repositories describe "$prefix" --location "$EWE_REGION" --format='value(labels.ewe-demo)')"
    gcp artifacts repositories delete "$prefix" --location "$EWE_REGION" --quiet
  fi
  current=$(service_names)
  for name in "${services[@]}"; do
    if exists "$name" "$current"; then return 1; fi
  done
  current=$(secret_names)
  for name in "${secrets[@]}"; do
    if exists "$name" "$current"; then return 1; fi
  done
  current=$(repository_names)
  if exists "$prefix" "$current"; then return 1; fi
  printf 'Services, secrets, and image repository removed for %s\n' "$EWE_RUN_ID"
}

case "${1:-}" in
  deploy) deploy ;;
  test) exec "$root/backends/foundation_ai_agentrpc/examples/cloud-run-agent/test/live.sh" ;;
  destroy) destroy ;;
  *) echo 'Usage: deploy.sh {deploy|test|destroy}' >&2; exit 2 ;;
esac
