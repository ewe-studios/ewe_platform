# impl-secrets-do-sandbox-and-import

Worktree: .worktrees/foundation_auth

Workbench: foundation_auth

## Assignment

Add backends/foundation_secrets/worker/ (Worker + SQLite VaultRegistryDo + per-vault SecretsVaultDo + Sandboxfile + Sandboxfile.wrangler + multi-Worker Service/DO binding Miniflare tests) and add import-env + remote --url support to foundation-secrets clap CLI

## 1 · active

Build foundation_secrets DO worker, Sandboxfile, and CLI remote/import/copy

## 2 · completed

Implemented reusable foundation_secrets::worker DOs, thin Sandboxfile worker, and CLI remote HTTPS/Cloudflare Access/import-env/vault get/copy/bulk-put.

Evidence: foundation_secrets 29/29 pass, clippy native+wasm worker 0 warnings, worker-build + npm test 9/9 pass, foundation-ci plan pass
