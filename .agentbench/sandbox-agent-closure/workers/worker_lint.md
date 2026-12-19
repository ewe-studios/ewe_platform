# worker_lint

Worktree: .worktrees/sandbox-agent-closure

Workbench: sandbox-agent-closure

## Assignment

Implement #2632 in the Worker library and verify the WebAssembly feature checks.

## 1 · active

Implement #2632 in the Worker library and verify the WebAssembly feature checks.

## 2 · verifying

The Worker fix passes five direct lint runs, formatting and offline owner isolation. The automated feature combinations still run.

Evidence: Both default and no-default builds pass. The offline check passes five cases with Wrangler 4.156.2.

## 3 · completed

The Worker repair passes the automated feature sweep and offline tests.

Evidence: Five build combinations and five strict Clippy combinations pass on the Mac. The pinned Wrangler fixture passes all five cases.
