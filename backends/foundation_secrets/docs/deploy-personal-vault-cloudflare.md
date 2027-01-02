# Deploy a Personal `foundation_secrets` Vault on Cloudflare

Use this operator guide to deploy your personal `foundation_secrets` Worker (`VaultRegistryDo` and `SecretsVaultDo`) on Cloudflare.
You deploy the Worker with `ewe_sandbox` behind Cloudflare Access.

This personal instance holds your operator secrets, such as `ewe-studios-dev`.
Each product project deploys its own separate Durable Object (`DO`) pair beside its own Worker.

## Glossary

| Term | Meaning |
| :--- | :--- |
| Command-Line Interface (`CLI`) | Terminal binary that runs vault, manifest, and deployment commands |
| Durable Object (`DO`) | Stateful Cloudflare Workers runtime object with isolated storage |
| Hypertext Transfer Protocol Secure (`HTTPS`) | Encrypted network protocol for remote vault requests |
| JavaScript Object Notation (`JSON`) | Structured text format for vault payloads and key maps |
| JSON Web Token (`JWT`) | Signed assertion header sent to Cloudflare Access |
| Key Encryption Key (`KEK`) | Symmetric 32-byte key that seals secrets inside one vault |
| Secure Hash Algorithm 256-bit (`SHA-256`) | Hash function that derives per-vault keys from a default key |
| Structured Query Language (`SQL`) | Relational database language used inside each vault `DO` |
| Tom's Obvious, Minimal Language (`TOML`) | Configuration format for `wrangler.toml` and secret-free manifests |
| Uniform Resource Locator (`URL`) | Network address of your deployed Cloudflare Worker |
| WebAssembly (`Wasm`) | Compiled binary target that runs inside Cloudflare Workers |

---

## Prerequisites

Run all commands on your local workstation (`macOS` or `Linux`) unless a step names Cloudflare Edge.

- Install Rust with the `wasm32-unknown-unknown` target and `worker-build`.
- Install Node.js and `npx` (for uploading encrypted Worker secrets with `wrangler`).
- Export `CLOUDFLARE_ACCOUNT_ID` for your target Cloudflare account.
- Export `CLOUDFLARE_API_TOKEN` with permissions for Workers, Durable Objects, and Cloudflare Access.
- Keep your existing `~/.userenv` file intact on disk if you plan to import personal variables.

---

## Step 1: Build `ewe_sandbox` and `foundation-secrets`

1. Build the `ewe_sandbox` operator binary with Cloudflare deployment support.

```sh
cargo build -p foundation_sandbox --features deploy-cloudflare-cli,native-lan --bin ewe_sandbox
```

2. Build the `foundation-secrets` `CLI` binary.

```sh
cargo build -p foundation_secrets --features cli --bin foundation-secrets
```

3. Add `target/debug` to `PATH` or run the built binaries directly from `target/debug/`.

```sh
export PATH="$PWD/target/debug:$PATH"
```

---

## Step 2: Register or Provision the `cf-secrets` Control Plane Alias

Check whether your workstation already holds the `cf-secrets` host alias.
Follow [Run a Cloudflare sandbox](../../foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md) for host registration and Access session details.

1. Check if `cf-secrets` already exists in your local host registry.

```sh
ewe_sandbox list --host cf-secrets
```

2. If `cf-secrets` exists, skip registration and move to Step 3.
3. If an Access-protected Cloudflare control plane already exists, register it under the `cf-secrets` alias.

```sh
ewe_sandbox hosts add cloudflare cf-secrets \
  --endpoint "https://<your-control-plane-host>" \
  --with-cf-access
```

4. Complete the browser sign-in prompt when `ewe_sandbox` opens Cloudflare Access.
5. If no personal Cloudflare control plane exists yet, provision one with [Provision a personal Cloudflare Worker](../../foundation_sandbox/docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md).

```sh
ewe_sandbox create cloudflare \
  --name cf-secrets \
  --host cf-secrets \
  --with-cf-access \
  --email "<your-owner-email>"
```

6. Verify the `cf-secrets` registration before deploying.

```sh
ewe_sandbox list --host cf-secrets
```

---

## Step 3: Deploy `backends/foundation_secrets/worker` with `ewe_sandbox`

The [Worker crate](../worker/src/lib.rs) delegates straight to [`foundation_secrets::worker`](../src/worker/mod.rs).
Its [Sandboxfile](../worker/Sandboxfile) uses `FROM ewe/Cloudflare:0.5.0` and binds `VAULT_REGISTRY` (`VaultRegistryDo`) and `SECRETS_VAULT` (`SecretsVaultDo`).
Its [wrangler.toml](../worker/wrangler.toml) sets `workers_dev = false` and declares `SQL` migration `v1` for both `DO` classes.
`ewe_sandbox` protects the deployed endpoint behind Cloudflare Access by default.

1. Enter `backends/foundation_secrets/worker` on your local workstation.

```sh
cd backends/foundation_secrets/worker
```

2. Deploy the Worker crate to the `cf-secrets` host under workload name `cf-secrets`.

```sh
ewe_sandbox deploy --host cf-secrets --name cf-secrets .
```

3. Record the deployed Worker `URL` (`https://<your-worker-host>`) from the command output.
4. Record the Worker script name (the subdomain prefix of `<your-worker-host>`, such as `ewe-wl-...`).

If you prefer the Wrangler build container pathway, copy [Sandboxfile.wrangler](../worker/Sandboxfile.wrangler) over `Sandboxfile` before deploying.
See [Deploy a secrets vault Worker on Cloudflare](../../foundation_sandbox/docs/guides/cloudflare/how-to-deploy-secrets-vault-cloudflare.md) for both build pathways.

---

## Step 4: Generate and Set Encrypted Worker Secrets

The deployed Worker requires two secrets at runtime:

- `VAULT_OWNER_TOKEN`: Owner bearer token that authorizes `/internal/vaults` administration and audit reads.
- `VAULT_DEFAULT_KEK_HEX`: Master 32-byte key written as 64 hexadecimal characters.

When you use `VAULT_DEFAULT_KEK_HEX`, the Worker derives a unique 32-byte key per vault with `SHA-256`.
Optional `VAULT_DEFAULT_KEK_ID` sets the active `KEK` identifier for derived keys (default `"kek-default-v1"`).

Alternatively, set `VAULT_KEKS_JSON` instead of `VAULT_DEFAULT_KEK_HEX` to declare explicit per-vault `active` and `previous` `KEK` entries.
Never commit secret values or keys to `wrangler.toml`, `Sandboxfile`, or Git.

1. Generate a random owner bearer token and a 32-byte (64-hexadecimal-character) default `KEK` in your shell.

```sh
export VAULT_OWNER_TOKEN="$(openssl rand -hex 32)"
export VAULT_DEFAULT_KEK_HEX="$(openssl rand -hex 32)"
```

2. Save `VAULT_OWNER_TOKEN` in a private mode `0600` credential file outside Git for future operator sessions.

```sh
umask 077
printf '%s\n' "$VAULT_OWNER_TOKEN" > "$HOME/.ewe-secrets-owner-token"
```

3. Upload `VAULT_OWNER_TOKEN` as an encrypted Cloudflare Worker secret via standard input.

```sh
printf '%s' "$VAULT_OWNER_TOKEN" | npx wrangler secret put VAULT_OWNER_TOKEN --name "<deployed-worker-name>"
```

4. Upload `VAULT_DEFAULT_KEK_HEX` as an encrypted Cloudflare Worker secret via standard input.

```sh
printf '%s' "$VAULT_DEFAULT_KEK_HEX" | npx wrangler secret put VAULT_DEFAULT_KEK_HEX --name "<deployed-worker-name>"
```

5. Optionally upload `VAULT_DEFAULT_KEK_ID` if you want a custom identifier instead of `"kek-default-v1"`.

```sh
printf '%s' "kek-dev-v1" | npx wrangler secret put VAULT_DEFAULT_KEK_ID --name "<deployed-worker-name>"
```

6. If you prefer explicit per-vault key rotation entries, upload `VAULT_KEKS_JSON` instead of `VAULT_DEFAULT_KEK_HEX`.

```sh
printf '%s' '{"ewe-studios-dev":{"active":{"kek_id":"kek-dev-v1","kek_hex":"'"$VAULT_DEFAULT_KEK_HEX"'"},"previous":[]}}' \
  | npx wrangler secret put VAULT_KEKS_JSON --name "<deployed-worker-name>"
```

7. Clear `VAULT_DEFAULT_KEK_HEX` from your local shell after upload because only the Worker needs it.

```sh
unset VAULT_DEFAULT_KEK_HEX
```

8. Export your Cloudflare Access service token credentials (`CF_ACCESS_CLIENT_ID` and `CF_ACCESS_CLIENT_SECRET`) for remote `CLI` calls.

---

## Step 5: Verify Worker Health

1. Probe `/healthz` on Cloudflare Edge through your authenticated `ewe_sandbox` session.

```sh
ewe_sandbox deploy fetch --host cf-secrets --name cf-secrets /healthz
```

2. Confirm the response matches this `JSON` payload:

```json
{"status":"ok","mode":"durable_object_sqlite"}
```

---

## Step 6: Create the Initial `ewe-studios-dev` Vault

Match `--kek-id` to `VAULT_DEFAULT_KEK_ID` (`kek-default-v1` by default) or the active `kek_id` in `VAULT_KEKS_JSON`.

1. Run `foundation-secrets vault create` over `HTTPS` with your owner token and Cloudflare Access headers.

```sh
foundation-secrets vault create \
  --url "https://<your-worker-host>" \
  --vault ewe-studios-dev \
  --environment dev \
  --kek-id kek-default-v1 \
  --owner-token-env VAULT_OWNER_TOKEN \
  --cf-access-client-id "$CF_ACCESS_CLIENT_ID" \
  --cf-access-client-secret "$CF_ACCESS_CLIENT_SECRET"
```

2. Confirm `foundation-secrets` prints the created vault record (`ewe-studios-dev`) and `SQL` table name.

```sh
foundation-secrets vault list \
  --url "https://<your-worker-host>" \
  --owner-token-env VAULT_OWNER_TOKEN \
  --cf-access-client-id "$CF_ACCESS_CLIENT_ID" \
  --cf-access-client-secret "$CF_ACCESS_CLIENT_SECRET"
```

---

## Step 7: Copy `~/.userenv` Non-Destructively

`foundation-secrets import-env` opens `~/.userenv` strictly read-only.
The command never edits, rewrites, moves, or deletes `~/.userenv`.

1. Import `~/.userenv` into vault `ewe-studios-dev` under scope `env` and emit a secret-free `secrets.toml` manifest.

```sh
foundation-secrets import-env \
  --file ~/.userenv \
  --vault ewe-studios-dev \
  --scope env \
  --emit-manifest secrets.toml \
  --url "https://<your-worker-host>" \
  --owner-token-env VAULT_OWNER_TOKEN \
  --cf-access-client-id "$CF_ACCESS_CLIENT_ID" \
  --cf-access-client-secret "$CF_ACCESS_CLIENT_SECRET"
```

2. Verify that `~/.userenv` still exists unchanged on disk.

```sh
ls -la ~/.userenv
```

3. Verify the imported key metadata inside `ewe-studios-dev` without printing secret values.

```sh
foundation-secrets vault list-secrets \
  --url "https://<your-worker-host>" \
  --vault ewe-studios-dev \
  --scope env \
  --owner-token-env VAULT_OWNER_TOKEN \
  --cf-access-client-id "$CF_ACCESS_CLIENT_ID" \
  --cf-access-client-secret "$CF_ACCESS_CLIENT_SECRET"
```

4. Inspect `secrets.toml` to confirm it maps variable names to `env/<KEY>` paths with zero plaintext values.

If you authenticate with a user `JWT` instead of a service token, pass `--cf-access-jwt "$CF_ACCESS_JWT"`.

---

## Step 8: Follow the Per-Project Isolation Principle

**Do not share one account-wide vault across product projects.**

This deployed instance is your personal operator vault (holding personal or template entries such as `ewe-studios-dev`).
Each product project embeds `foundation_secrets = { ..., features = ["worker"] }` in its own Worker crate.
Each project deploys its own scoped `VaultRegistryDo` and `SecretsVaultDo` `DO` pair beside its own application Worker.

Project A and Project B therefore share zero `DO` namespaces, zero `KEK` keys, and zero Service Bindings.
When a project needs template keys from your personal vault, copy explicit keys with `foundation-secrets vault copy`.

See the [Production Guide](./production-guide.md) and [Thinking and Deployment Guide](./thinking-and-deployment-guide.md) for Service Binding and External `DO` Binding patterns.

---

## Step 9: Cleanup

When you want to tear down the deployed personal Worker from your Cloudflare control plane, run `ewe_sandbox stop`.

1. Remove the `cf-secrets` workload on your local workstation.

```sh
ewe_sandbox stop --host cf-secrets --name cf-secrets
```

2. Confirm the workload list no longer shows `cf-secrets`.

```sh
ewe_sandbox list --host cf-secrets
```

---

## Related Documentation

- [foundation_secrets README](../README.md) — Crate overview, features, and `CLI` commands.
- [Cloudflare Secrets Vault Sandbox Guide](../../foundation_sandbox/docs/guides/cloudflare/how-to-deploy-secrets-vault-cloudflare.md) — Pathway comparison and local Miniflare verification summary.
- [Thinking and Deployment Guide](./thinking-and-deployment-guide.md) — Boundary-injection architecture and rotation runbooks.
- [Production Guide](./production-guide.md) — Internal routes, access control, and `KEK` custody reference.
