# Deploy Artificial Intelligence JavaScript Providers on Cloudflare

This guide deploys the [Cloudflare Worker example](../../../foundation_ai_js_providers/examples/cloudflare_worker/README.md) with `ewe_sandbox` and Cloudflare Access.
The Worker runs the bundled official JavaScript (JS) Software Development Kit (SDK) adapters for OpenAI and Google Gemini.
It streams Server-Sent Events (SSE) from `gpt-6.3-astra`, `gemini-4-neon`, and `antigravity-preview-09-2026`.
The Worker never reads local Command Line Interface (CLI) credential stores or operating system keychains.

## Prerequisites

Run all steps on a macOS client machine.
Install these tools and export these variables on the macOS client:

- `ewe_sandbox` preview operator with Cloudflare Worker deployment support.
- `wrangler` (`4.170.0` in `Sandboxfile`, or local Wrangler CLI for dry runs and secrets).
- `CLOUDFLARE_API_TOKEN` with Workers, Containers, and Access permissions in the target account.
- `CLOUDFLARE_ACCOUNT_ID` for the target Cloudflare account.
- `OPENAI_API_KEY` for OpenAI requests (`gpt-6.3-astra`).
- `GEMINI_API_KEY` for Google Gemini and Antigravity requests (`gemini-4-neon`, `antigravity-preview-09-2026`).

## Provision the personal control plane

On the macOS client, create a personal Cloudflare control plane protected by Cloudflare Access.
Use `trinoxf@gmail.com` as the immutable owner email address.

```sh
ewe_sandbox create cloudflare --name ai-providers --host ai-providers --with-cf-access --email trinoxf@gmail.com
```

Complete the Cloudflare Access sign-in in your browser.
The operator saves the verified control plane under the local `--host ai-providers` alias.

## Grant a second user access

On the macOS client, grant access to the invited grantee `alex.ewetumo@gmail.com`.

```sh
ewe_sandbox cloudflare grant --host ai-providers --email alex.ewetumo@gmail.com
```

Verify that `ALLOWED_EMAILS` in `wrangler.toml` equals `"trinoxf@gmail.com,alex.ewetumo@gmail.com"`.
Cloudflare Access validates the JSON Web Token (JWT) at the edge and sets `Cf-Access-Authenticated-User-Email`.
The Worker rejects any missing or non-allowlisted email with Hypertext Transfer Protocol (HTTP) status `403`.

## Configure Worker secrets

Never place Application Programming Interface (API) keys in `wrangler.toml`.
On the macOS client, move to the example directory and upload both Worker secrets.

```sh
cd backends/foundation_ai_js_providers/examples/cloudflare_worker
printf '%s' "$OPENAI_API_KEY" | wrangler secret put OPENAI_API_KEY
printf '%s' "$GEMINI_API_KEY" | wrangler secret put GEMINI_API_KEY
```

If a required secret is absent, `/v1/stream` returns HTTP status `503` and names the missing binding.

## Deploy the Worker

On the macOS client, deploy from `backends/foundation_ai_js_providers/examples/cloudflare_worker`.

```sh
ewe_sandbox deploy --host ai-providers --name ai-js-providers-example .
```

The command reads `Sandboxfile` (`FROM Cloudflare/wrangler:4.170.0`) and packages `index.js` with `providers.bundle.mjs`.

## Verify health and streaming

On the macOS client, verify `/health` and `/v1/stream` through your authenticated Cloudflare Access session.
Replace `<WORKER_URL>` with the deployed Hypertext Transfer Protocol Secure (HTTPS) Worker address.
Replace `<CF_ACCESS_JWT>` with your Cloudflare Access session token.

```sh
curl -sS -H "Cf-Access-Jwt-Assertion: <CF_ACCESS_JWT>" "<WORKER_URL>/health"
```

Expect HTTP status `200` with `"ok": true` and `"zeroCliTokenExtraction": true`.
The JavaScript Object Notation (JSON) response lists `gpt-6.3-astra`, `gemini-4-neon`, and `antigravity-preview-09-2026`.

Test each streaming route with `curl -N`.

```sh
curl -N -X POST \
  -H "Content-Type: application/json" \
  -H "Cf-Access-Jwt-Assertion: <CF_ACCESS_JWT>" \
  -d '{"provider":"openai","model":"gpt-6.3-astra","prompt":"Say hello in five words."}' \
  "<WORKER_URL>/v1/stream"

curl -N -X POST \
  -H "Content-Type: application/json" \
  -H "Cf-Access-Jwt-Assertion: <CF_ACCESS_JWT>" \
  -d '{"provider":"gemini","model":"gemini-4-neon","prompt":"Say hello in five words."}' \
  "<WORKER_URL>/v1/stream"

curl -N -X POST \
  -H "Content-Type: application/json" \
  -H "Cf-Access-Jwt-Assertion: <CF_ACCESS_JWT>" \
  -d '{"provider":"antigravity","model":"antigravity-preview-09-2026","prompt":"Say hello in five words."}' \
  "<WORKER_URL>/v1/stream"
```

Expect SSE frames with `text_chunk`, `usage_update`, and `completion` events.
Use `"provider":"both"` to stream `gpt-6.3-astra` and `gemini-4-neon` in one response.

## Clean up

On the macOS client, stop and remove the named Worker workload from the personal control plane.

```sh
ewe_sandbox stop --host ai-providers --name ai-js-providers-example
```

## Verification record

Run the local checks on Apple Silicon macOS from the repository root.

```sh
node backends/foundation_ai_js_providers/examples/cloudflare_worker/test/worker.test.mjs
cd backends/foundation_ai_js_providers/examples/cloudflare_worker && wrangler deploy --dry-run --outdir /tmp/cf-worker-dry-run && rm -rf /tmp/cf-worker-dry-run
```

- Platform: Apple Silicon macOS (`workerd` via `miniflare` and Wrangler `4.144.0`).
- Local `workerd` check ([worker.test.mjs](../../../foundation_ai_js_providers/examples/cloudflare_worker/test/worker.test.mjs)): Passes all 9 cases against a local stub upstream.
- Local cases cover HTTP `403` Access rejection, `/health`, `gpt-6.3-astra`, `gemini-4-neon`, `antigravity-preview-09-2026`, dual streaming, HTTP `503` missing secrets, and secret redaction.
- Wrangler dry-run check (`wrangler deploy --dry-run`): Packages `index.js` and `providers.bundle.mjs` cleanly with exit code `0`.
- Live Cloudflare deployment with `ewe_sandbox create cloudflare` and `ewe_sandbox deploy`: Pending owner execution against an approved account.

See the [sandbox guide index](README.md) for other Cloudflare deployment workflows.
