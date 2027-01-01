# lockfile-sync-fixer

Worktree: .worktrees/ai-sdk-and-protocol-providers

Workbench: ai-sdk-and-protocol-providers

## Assignment

Regenerate stale standalone Cargo.lock files affected by adding foundation_jsonrpc and verify foundation-ci check-lockfiles exits 0.

## 1 · completed

Updated all 12 stale standalone Cargo.lock files to resolve foundation_jsonrpc v0.0.1 without bumping unrelated crates.

Evidence: foundation-ci check-lockfiles exit 0; foundation-ci plan --base origin/master --head HEAD exit 0; git diff --check exit 0.
