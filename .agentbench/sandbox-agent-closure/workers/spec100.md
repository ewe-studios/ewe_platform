# spec100

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Own specification 100 through closure. Implement approved fixes for concurrent personal deployment and owner isolation under 2462. Run regression tests and update specification 100.

## 1 · active

Only project_deploy/files/personal.rs uses DeploymentManager::client in production. It pairs the personal receipt and staged upload. DeploymentManager::control_plane occurs only in tests/project_deploy/storage.rs. No production Worker adapter implements the pair. The Worker uses existing SandboxIndexDo and SandboxDo. Task 07 approves the Sandbox personal key. AgentRPC key remains undecided. No new service or object is approved. Checking provider creation semantics for #2462.

## 2 · active

The Cloudflare createWorker operation returns 409 code 10040 for a duplicate name. Added the name-only request overlay and reservation for both personal creation paths. The provider tests wait for the shared Cargo lock. Next verify initial staging, conflict and receipt recovery.

## 3 · verifying

The generator changes only the shared types and Workers output. Its first build compiles the old request before regenerating the dependency. Both test runs now queue for the shared lock with the corrected files. Guide example parsing and links pass. A successful reservation alone can release its own empty Worker by identifier. A missing response cannot authorize deletion.
