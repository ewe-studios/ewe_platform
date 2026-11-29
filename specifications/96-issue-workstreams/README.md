# Issue workstreams

This directory tracks open high-severity issues that belong to the spec 92 closure. It adds no
new feature. Each document owns one set of issues, and one worker owns each document.

| Set | Document | Issues | Branch |
|---|---|---|---|
| 1 | [Sandbox and Cloudflare](01-sandbox-cloudflare.md) | #1221, #1281, #1369 | `fix/ws-sandbox` |
| 2 | [Wasm, HTTP and valtron](02-wasm-http-valtron.md) | #699, #1084, #1199 | `fix/ws-wasm` |
| 3 | [Agent RPC and native](03-agent-rpc-native.md) | #829, #1051, #1277 | `fix/ws-agentrpc` |

## Rules for a worker

1. Work one issue at a time. Commit and push each finished issue.
2. Update the issue row in your document: state, commit, evidence.
3. Close an issue only with evidence: a red/green test, a live proof or a written reason that the
   defect no longer exists.
4. File a new GitHub issue with a severity for each new finding.
5. Do not fix an issue of another set. Report the problem to the coordinator instead.
6. Tests live in the crate's `tests/` directory and run in CI. No inline tests.
7. Limits are configuration fields with documented defaults.
8. Build in the shared target directory `/Volumes/Outside/cargo-target`. The machine cargo config
   sets it, so do not pass another `CARGO_TARGET_DIR`. If the cargo lock makes you wait, wait.
   Never create a per-worktree target.
9. Write in ASD-STE100 Simplified Technical English.
10. All three workstream branches merge into master through one pull request. The coordinator opens
   it after the workers report.

## Status meanings

| State | Meaning |
|---|---|
| `open` | Not started. |
| `in progress` | A worker is on it. |
| `fixed` | The change is pushed; the issue is closed. |
| `blocked` | A named blocker exists; the reason is in the row. |
