# impl-named-vaults-per-env

Worktree: .worktrees/foundation_auth

Workbench: foundation_auth

## Assignment

Add named isolated vaults per environment (separate SQL table, separate KEK, vault-level environment lock, vault-scoped tokens, per-env vault in TOML/YAML manifests, /internal/vaults/:vault/* routes), update cf-private-secrets-worker tests, and update foundation_secrets production docs

## 1 · completed

Completed Wave 5C named vaults per environment.

Evidence: Implemented isolated named vaults per environment (separate SQL table, separate KEK, vault-level environment lock, vault-scoped tokens, mandatory per-env vault in TOML/YAML manifests, /internal/vaults/:vault/* routes) and updated cf-private-secrets-worker + production docs; foundation_secrets 20/20, test_service_binding.mjs 10/10, clippy, wasm, and link/STE checks all exited 0
