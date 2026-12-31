# cf-live-deploy-runner

Worktree: .worktrees/ai-sdk-and-protocol-providers

Workbench: ai-sdk-and-protocol-providers

## Assignment

Build or locate ewe_sandbox, inspect existing registered Cloudflare hosts and exact CLI flags, deploy examples/cloudflare_worker live with Cloudflare Access (owner trinoxf@gmail.com, grantee alex.ewetumo@gmail.com), validate /health and /v1/stream, and update the Rule 20 guide if any command differs.

## 1 · completed

Built ewe_sandbox (--features operator-cli), verified registered hosts (no Cloudflare Access plane for trinoxf@gmail.com), uncovered five concrete blockers (including WorkerWorkloadDeployer dropping [vars]/secrets/workload Access, filed as #3084), and updated Rule 20 guide to match real ewe_sandbox behavior.

Evidence: cargo build -p foundation_sandbox --bin ewe_sandbox --features operator-cli exit 0; ewe_sandbox hosts exit 0; worker.test.mjs 9/9 pass; wrangler deploy --dry-run exit 0; git diff --check exit 0; filed #3084.
