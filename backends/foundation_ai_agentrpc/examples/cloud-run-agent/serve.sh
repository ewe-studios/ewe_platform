#!/bin/sh
set -eu
: "${PORT:?Cloud Run must set PORT}"
: "${EWE_MODEL_ID:?Set the OpenRouter model identifier}"
: "${EWE_MODEL_LABEL:?Set the service model label}"
export EWE_AGENT_RPC_MANIFEST
EWE_AGENT_RPC_MANIFEST=$(jq -cn \
  --arg bind "0.0.0.0:$PORT" \
  --arg name "$EWE_MODEL_LABEL" \
  --arg model "$EWE_MODEL_ID" \
  --arg base "${EWE_MODEL_BASE_URL:-}" \
  '{bind:$bind, state_dir:"/tmp/agent", token_policy:"ingress_bearer",
    ingress_token_secret:"EWE_SLAVE_TOKEN",
    model:{kind:"api", name:$name, provider:"openrouter",
           model_id:$model, api_key_secret:{kind:"worker_secret",name:"OPENROUTER_API_KEY"}}}
    | if $base != "" then .model.base_url = $base else . end')
exec ai_agentrpc serve
