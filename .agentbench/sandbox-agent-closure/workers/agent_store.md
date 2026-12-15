# agent_store

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Implement paired storage for the agent service

## 1 · active

Use the existing personal host key and retain the Worker principal, session identifiers and instance names. The agent adapter checks both tables in one Durable Object. Locked metadata passes for six manifests. Root, cf-agent-rpc and cf-sandbox-demo lockfiles add dependencies without version changes. Native build in progress. Next wire the Worker and verify persistent restart and isolation.

## 2 · verifying

The personal Worker now checks the current plane, provisioned principal, object address and forwarded subject before opening storage. The adapter checks prior instance scopes and session references before any writes. It rejects orphaned data, missing tables and partial bindings. The original session and record keys stay unchanged. Added five tests for persistent restart, isolation, data preservation, mismatches and interruption. Worker compilation runs. Native checks wait for the shared build lock.

## 3 · verifying

The sandbox Worker check for wasm32-unknown-unknown passes with locked offline dependencies. A second check covers the final schema and interruption review. The adapter checks current table columns and prevents schema repair for personal planes. Standalone Workers retain their existing behavior. Rust formatting and whitespace checks pass. Native checks still wait for the shared Cargo target.

## 4 · verifying

The native build now runs. I stop my queued duplicate Worker check. Worker storage owns the final integrated Worker check after the separate ResumeSignal change. The first locked Worker check passed at 14:59 UTC.
