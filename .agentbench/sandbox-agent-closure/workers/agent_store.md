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

## 5 · verifying

Native agent check passes on macOS with multi and agent-storage. The integrated Worker check also passes after the shared fixes. The native test binary and the local Worker bundle both compile the agent crate. The local storage fixture will use a mock model and block external requests.

Evidence: See .agentbench/sandbox-agent-closure/agent_store-check.log and target/worker-store-full.log.

## 6 · verifying

The first local Miniflare run rejects a valid indexed insert. The cursor reports two writes for one inserted row. I change the adapter to reject zero writes and verify the exact binding after both inserts. The new tests/agent_storage_worker.mjs checks initial creation, restart, wrong principal and reopening with no external provider. I requested a linked rebuild from worker_store. Native tests still compile.

## 7 · verifying

All five agent storage tests pass on macOS. The linked native library includes the index write count correction. Test coverage includes disk restart with four identities, stale keys, exchanged and missing bindings, incomplete initialization and foreign session data. The local Worker fixture still needs the corrected linked module.

Evidence: cargo test --locked --offline -p foundation_ai_agentrpc --no-default-features --features multi,agent-storage --test agent_storage_tests. See .agentbench/sandbox-agent-closure/agent_store-test.log.

## 8 · completed

Completed the personal agent provider, Worker integration, native tests and local Miniflare fixture. Reuse the verified PersonalHostKey and existing principal, instance, session and memory keys. Preserve current records only after scope and session checks. Reject missing or mixed bindings, partial initialization and personal imports. No native standalone change. Five native tests pass. The rebuilt Worker creates, restarts, rejects the wrong principal and reopens with status codes 200, 200, 503 and 200. The fixture omits optional archive sealing. No live provider runs. Rust formatting, JavaScript syntax and whitespace checks pass. Six locked metadata checks pass. Include root, cf-agent-rpc and cf-sandbox-demo lockfiles. The Worker storage agent owns the infrastructure lock. Review the new files src/host/storage.rs, tests/agent_storage_tests.rs and tests/agent_storage_worker.mjs with the tracked changes. No commits per assignment.

Evidence: See .agentbench/sandbox-agent-closure/agent_store-{check,test,miniflare}.log and target/worker-store-full.log. The Mac runs cargo test --locked --offline -p foundation_ai_agentrpc --no-default-features --features multi,agent-storage --test agent_storage_tests and node backends/foundation_ai_agentrpc/tests/agent_storage_worker.mjs with the rebuilt local Worker.
