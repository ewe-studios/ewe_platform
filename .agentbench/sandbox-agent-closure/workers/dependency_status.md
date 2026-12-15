# dependency_status

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Verify approved dependency maintenance and release readiness for 447 and 2317 against master and integration.

## 1 · completed

Completed read-only verification. Master Cargo.lock and infrastructure/sandbox_firecracker_host/Cargo.lock retain foundation_auth 0.0.19, foundation_connectrpc_auth 0.0.2, foundation_deployment_cloudflare 0.3.0 and jwt-simple 0.12.x (workspace 0.12.14; operator 0.12.17); crypto-bigint 0.5.5 remains. origin/integration/sandbox-agent-closure updates both locks to foundation_auth 0.0.20, connectrpc-auth 0.0.3, Cloudflare deployment 0.4.0, jwt-simple 0.15.3, p256 0.14.0 and crypto-bigint 0.7.12. Therefore #2317 is integrated but not verified on master; keep open. #447 remains open: latest documented workspace and linked-operator Dependabot runs (48774793265 / 48774793081, 11 Dec) fail. No later Dependabot workflow result appears in live Actions listing. Remaining workspace upstream constraints include Deno/Hickory, libSQL TLS/parser, and rand; task 06 documents these. Integration audit run 49562444273 is pending, so no fresh release/audit result yet. Primary .agents/AGENTS.md is absent in assigned worktree.

Evidence: git show master and origin/integration/sandbox-agent-closure for both Cargo.lock files; gh issue view 447/2317; gh run view 48774793265; gh run list --workflow 220862022
