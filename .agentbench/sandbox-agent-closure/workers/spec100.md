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

## 4 · verifying

14:53 UTC. The sandbox and provider tests wait for their normal shared build lock. The formatter, diff checks, guide example parser and links pass. The upload test covers an initial migration, a same-identifier update and refusal after replacement. Cleanup skips a proven deployment even when readiness fails.

## 5 · verifying

14:57 UTC. Both Cargo checks still wait behind earlier jobs in the shared target. The active builds continue compiling. No storage changes or live calls. Next inspect both test results and correct any failures.

## 6 · verifying

15:02 UTC. The sandbox operation profile now has the shared lock. It has compiled or started 33 Cloudflare groups. The provider test follows in the queue. No new failures.

## 7 · verifying

15:08 UTC. The regenerated Cloudflare library and native sandbox library now compile. The sandbox integration test binary is building. The provider test job waits for this build. No provider mutation or changes to storage files.

## 8 · verifying

15:11 UTC. On Apple Silicon macOS the sandbox deployment selection passes 41 tests in 23.96 seconds. The broader selection with the same binary passes all 96 in 23.76 seconds. It covers all seven feature areas. The provider test builds now. Live provider, offsite and published product acceptance remain separate.

## 9 · verifying

15:16 UTC. All 96 sandbox checks pass. The provider regression job has the shared build lock and has reached the regenerated Workers, Access, zones and DNS crates. Waiting for the test binary and provider results.

## 10 · completed

The local #2462 fix and all seven feature selections pass on Apple Silicon macOS. Review 14 files including the untracked worker-create.json overlay, two generated outputs, generated_api.rs and its personal_access module, two provider test modules, native/deploy/{mod,docker}.rs, project_deploy/files/personal.rs, both deployment guides and spec 100 progress and learnings. A successful creation alone permits cleanup by immutable identifier. Lost creation responses require administrator review. No commits or live provider requests. Live acceptance, offsite routing and published release checks remain open.

Evidence: 96 sandbox tests pass in 23.76 seconds including the 41 deploy tests. All 26 container_api tests pass in 71.46 seconds. Four new fixtures cover concurrent 409, rejection, empty reservation cleanup and initial migrations with a same-key retry. Guide example parsing, local links, rustfmt and git diff --check pass. See specifications/100-sandbox-hosts-and-deployment/progress.md and .spec100-{all,regenerated}.log.
