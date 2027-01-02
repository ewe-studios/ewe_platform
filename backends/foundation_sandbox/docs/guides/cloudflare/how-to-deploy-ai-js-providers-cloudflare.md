# Deploy Artificial Intelligence JavaScript Providers on Cloudflare

This guide deploys the [Cloudflare Worker example](../../../../foundation_ai_js_providers/examples/cloudflare_worker/README.md) with `ewe_sandbox` and Cloudflare Access.
The Worker runs the bundled official JavaScript (JS) Software Development Kit (SDK) adapters for OpenAI and Google Gemini.
It streams Server-Sent Events (SSE) from `gpt-6.3-astra`, `gemini-4-neon`, and `antigravity-preview-09-2026`.
The Worker never reads local Command Line Interface (CLI) credential stores or operating system keychains.

## Prerequisites

Run all steps on a macOS client machine.
Prepare these tools, files, and environment variables on the macOS client:

- Preview `ewe_sandbox` binary built with `--features operator-cli` (or `--features deploy-cloudflare-cli,native-lan` for Cloudflare Access `grant` and `refresh`).
- `wrangler` matching the exact version in `Sandboxfile` (`4.177.0` by default). Check the local version with `wrangler --version`.
- A prepared personal control-plane project directory with `deploy/cf/personal.toml`, the built sandbox Worker upload archive, and the local guest image in Kiri or Docker Engine. See [Provision a personal Cloudflare Worker](how-to-provision-a-personal-cloudflare-worker.md).
- `CLOUDFLARE_API_TOKEN` with Workers, Containers, and Access permissions in the target account.
- `CLOUDFLARE_ACCOUNT_ID` for the target Cloudflare account.
- `OPENAI_API_KEY` for OpenAI requests (`gpt-6.3-astra`).
- `GEMINI_API_KEY` for Google Gemini and Antigravity requests (`gemini-4-neon`, `antigravity-preview-09-2026`).

## Provision the personal control plane

On the macOS client, create a personal Cloudflare control plane protected by Cloudflare Access.
Use `trinoxf@gmail.com` as the immutable owner email address.
Replace `<PROJECT_ROOT>` with the directory that holds `deploy/cf/personal.toml`.

```sh
ewe_sandbox create cloudflare \
  --project-root "<PROJECT_ROOT>" \
  --name ai-providers \
  --host ai-providers \
  --with-cf-access \
  --email trinoxf@gmail.com
```

Complete the interactive Cloudflare Access sign-in in your browser as `trinoxf@gmail.com`.
The operator verifies the owner binding and saves the control plane under the local `--host ai-providers` alias.
Check saved hosts with `ewe_sandbox hosts`.

## Grant a second user access

On the macOS client, grant access to the invited grantee `alex.ewetumo@gmail.com`.

```sh
ewe_sandbox cloudflare grant --host ai-providers --email alex.ewetumo@gmail.com
```

This command requires the `EWE_SANDBOX_GRANT_POLICY_TOKEN` secret on the control-plane Worker.
You can also manage the allowed email policy directly in the Cloudflare Access dashboard.
Cloudflare Access validates the JSON Web Token (JWT) at the edge and sets `Cf-Access-Authenticated-User-Email`.
The example Worker rejects any missing or non-allowlisted email with Hypertext Transfer Protocol (HTTP) status `403`.

## Deploy the Worker

On the macOS client, verify that `wrangler --version` equals the version in `Sandboxfile` (`4.177.0`).
Export `OPENAI_API_KEY` and `GEMINI_API_KEY` in the shell environment before deployment.
Never place Application Programming Interface (API) keys in `wrangler.toml`.
Deploy from `backends/foundation_ai_js_providers/examples/cloudflare_worker`.

```sh
cd backends/foundation_ai_js_providers/examples/cloudflare_worker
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

The command reads `Sandboxfile` (`FROM Cloudflare/wrangler:4.177.0`) and `wrangler.toml` (`main` and `compatibility_date`).
It packages `index.js` with `providers.bundle.mjs` and publishes a receipt-derived Worker script named `ewe-wl-<56-hex>`.
Each `--secret` option reads the named key from the local environment and uploads it as an encrypted Worker secret.
The `--with-cf-access` option creates a Cloudflare Access application for `<WORKER_SCRIPT_NAME>.<SUBDOMAIN>.workers.dev`.
Each `--allow-email` option adds an exact email rule to the workload Cloudflare Access policy.
The command prints the sandbox identifier and the live Hypertext Transfer Protocol Secure (HTTPS) address (`https://<WORKER_SCRIPT_NAME>.<SUBDOMAIN>.workers.dev`).
Record `<WORKER_URL>` and `<WORKER_SCRIPT_NAME>` from the output.

The `ewe_sandbox deploy` publisher forwards `main`, `compatibility_date`, Durable Object bindings, migrations, and declared `--secret` bindings.
It does not copy `[vars]` from `wrangler.toml`.
Because `env.ALLOWED_EMAILS` is absent, `index.js` uses its default allowlist (`trinoxf@gmail.com,alex.ewetumo@gmail.com`).
If a required secret is absent, `/v1/stream` returns HTTP status `503` and names the missing binding.

## Verify health and streaming

On the macOS client, confirm that an unauthenticated request fails.

```sh
curl -i -sS "<WORKER_URL>/health"
curl -i -sS -H "Accept: text/html" "<WORKER_URL>/health"
```

Expect HTTP status `401` (`invalid_token`) for bare `curl`.
Expect a `302` redirect to `ewestudios.cloudflareaccess.com` with `Accept: text/html`, or `403` from the Worker guard.

Next, verify `/health` through your authenticated Cloudflare Access session.
Replace `<WORKER_URL>` with the deployed HTTPS Worker address.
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

Remove the Cloudflare Access application for `<WORKER_SCRIPT_NAME>.<SUBDOMAIN>.workers.dev` if you created one for testing.

## Verification record

Run the local and live deployment checks on Apple Silicon macOS from the repository root.

```sh
storage_home=$(scripts/build-storage.sh setup) && export CARGO_HOME="$storage_home"
cargo build -p foundation_sandbox --bin ewe_sandbox --features operator-cli
./target/debug/ewe_sandbox hosts
export PATH="$HOME/.local/share/mise/shims:$PATH"
wrangler --version
node backends/foundation_ai_js_providers/examples/cloudflare_worker/test/worker.test.mjs
cd backends/foundation_ai_js_providers/examples/cloudflare_worker && wrangler deploy --dry-run --outdir /tmp/cf-worker-dry-run && rm -rf /tmp/cf-worker-dry-run
./target/debug/ewe_sandbox deploy \
  --host promise-demo \
  --name ai-js-providers-example \
  --secret OPENAI_API_KEY \
  --secret GEMINI_API_KEY \
  --with-cf-access \
  --allow-email trinoxf@gmail.com \
  --allow-email alex.ewetumo@gmail.com \
  backends/foundation_ai_js_providers/examples/cloudflare_worker
```

- Platform: Apple Silicon macOS (`workerd` via `miniflare`, Wrangler `4.177.0` via `mise`, `ewe_sandbox` built with `--features operator-cli`).
- Operator build and CLI check (`./target/debug/ewe_sandbox`): Passes and confirms `create cloudflare`, `cloudflare grant`, `hosts`, `deploy`, and `stop` commands.
- Registered hosts check (`./target/debug/ewe_sandbox hosts`): Finds `dark-tower` (HTTPS bearer, unreachable) and `promise-demo` (HTTPS bearer personal Cloudflare host, running).
- Local `workerd` check ([worker.test.mjs](../../../../foundation_ai_js_providers/examples/cloudflare_worker/test/worker.test.mjs)): Passes all 9 cases against a local stub upstream.
- Local cases cover HTTP `403` Access rejection, `/health`, `gpt-6.3-astra`, `gemini-4-neon`, `antigravity-preview-09-2026`, dual streaming, HTTP `503` missing secrets, and secret redaction.
- Wrangler dry-run check (`wrangler deploy --dry-run`): Packages `index.js` and `providers.bundle.mjs` (`1723.01 KiB` / `324.86 KiB` gzip) with exit code `0`.
- Live Cloudflare Access deployment (`./target/debug/ewe_sandbox deploy --host promise-demo --with-cf-access`): Passes with exit code `0` and Wrangler `4.177.0`.
  - Sandbox identifier: `abebdc1a1bad`.
  - Live Uniform Resource Locator (URL): `https://ewe-wl-11222a384551bfa0fe3f53140a0ee42da341693aa121446058bf00bb.trinoxf.workers.dev`.
  - Unauthenticated `curl -i` on `/health`: Returns HTTP status `401` (`invalid_token`, missing or invalid access token).
  - Unauthenticated `curl -i -H "Accept: text/html"` on `/health`: Returns HTTP status `302` to `ewestudios.cloudflareaccess.com`.
  - Authenticated `/health` and `/v1/stream` checks use an interactive Cloudflare Access JWT from `trinoxf@gmail.com` or `alex.ewetumo@gmail.com`.

See the [sandbox guide index](../README.md) for other Cloudflare deployment workflows.
