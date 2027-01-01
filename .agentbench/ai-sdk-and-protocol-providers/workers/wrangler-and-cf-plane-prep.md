# wrangler-and-cf-plane-prep

Worktree: .worktrees/ai-sdk-and-protocol-providers

Workbench: ai-sdk-and-protocol-providers

## Assignment

Upgrade local wrangler to latest, check how sandbox_worker validates Wrangler version, check Kiri container readiness, and read Cloudflare Zero Trust access_team and personal plane setup requirements.

## 1 · completed

Upgraded local wrangler to 4.177.0, confirmed Kiri 28.0.0 ready, confirmed Cloudflare Access team ewestudios and Workers subdomain trinoxf, and documented exact personal.toml build steps.

Evidence: wrangler --version=4.177.0; docker version=28.0.0 (kiri); GET /access/organizations HTTP 200 (ewestudios.cloudflareaccess.com); GET /workers/subdomain HTTP 200 (trinoxf).
