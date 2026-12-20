# auth_startup

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Repair the existing Authentication startup failure in #2622. Verify the all-feature run on the Mac.

## 1 · completed

Correct the WebAuthn domain and preserve the parsed origin for #2622. Initialize Valtron in rejection tests. Optimize only Argon2 in UAT for #2690. Verify the compiler depth fix for #2691 without editing its files.

Evidence: Mac foundation-ci run foundation_auth --profile uat --step test returned 0 including doc-tests. 490 passed, 2 ignored recovery tests. Both live cloud paths were disabled. Strict all-feature Clippy and formatting passed. See .artefacts/ci2663/auth-verified-run.log, auth-follow-clippy.log, auth-follow.log and auth-keystore-2691.log.
