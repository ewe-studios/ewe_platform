# Cloudflare Worker Example for Official JavaScript Providers

This example runs the bundled official JavaScript (JS) Software Development Kit (SDK) adapters inside a Cloudflare Worker.
It streams responses from `openai` (`gpt-6.3-astra`) and `@google/genai` (`gemini-4-neon` and `antigravity-preview-09-2026`).
Cloudflare Access checks every caller at the edge.
The Worker checks the `Cf-Access-Authenticated-User-Email` header against `ALLOWED_EMAILS` (`trinoxf@gmail.com,alex.ewetumo@gmail.com`) as a second guard.
`trinoxf@gmail.com` is the immutable control-plane owner, and `alex.ewetumo@gmail.com` is the invited grantee.

Read the full [Cloudflare deployment guide](../../../foundation_sandbox/docs/guides/cloudflare/how-to-deploy-ai-js-providers-cloudflare.md) before you deploy to a live account.

## Files

| File | Purpose |
| --- | --- |
| `Sandboxfile` | Selects `Cloudflare/wrangler:4.177.0` for `ewe_sandbox` deployment. |
| `wrangler.toml` | Configures the Worker name, compatibility date, and `ALLOWED_EMAILS`. |
| `index.js` | Serves `/health` and Server-Sent Events (SSE) on `/v1/stream`. |
| `providers.bundle.mjs` | Synced copy of the WinterCG bundle built by `js/scripts/build.mjs`. |
| `test/worker.test.mjs` | Verifies all routes inside local Cloudflare `workerd` with `miniflare`. |

## Routes

- `GET /health`: Returns JavaScript Object Notation (JSON) status, authenticated email, and configured provider defaults.
- `POST /v1/stream`: Streams `text_chunk`, `tool_call`, `usage_update`, `completion`, and `error` events over SSE.

## Deploy with `ewe_sandbox`

Run one command from this directory after you register the `--host ai-providers` personal control plane.
Set `OPENAI_API_KEY` and `GEMINI_API_KEY` in the local shell environment before deployment.

```sh
ewe_sandbox deploy \
  --host ai-providers \
  --name ai-js-providers-example \
  --secret OPENAI_API_KEY \
  --secret GEMINI_API_KEY \
  --with-cf-access \
  --allow-email trinoxf@gmail.com \
  --allow-email alex.ewetumo@gmail.com \
  .
```

## Run local checks

Run these commands on macOS from the repository root.

```sh
node backends/foundation_ai_js_providers/examples/cloudflare_worker/test/worker.test.mjs
cd backends/foundation_ai_js_providers/examples/cloudflare_worker && wrangler deploy --dry-run --outdir /tmp/cf-worker-dry-run-4177 && rm -rf /tmp/cf-worker-dry-run-4177
```

The `workerd` test checks Access denial, both allowlisted emails, all three models, dual streaming, missing secrets, and secret redaction.
