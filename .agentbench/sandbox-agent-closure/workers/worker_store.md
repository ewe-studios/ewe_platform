# worker_store

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Integrate Cloudflare Worker paired storage

## 1 · active

Trace recovery through the existing sandbox object and its sandbox and sandbox_id keys. Expose BlobDelta through the portable vfs-blob feature. Update the Worker lock for both services without version changes. Add ordered blob listing for the agent database. Check the shared target and Worker build. Next integrate the paired repository and files on the existing object.

## 2 · active

The portable WebAssembly check passes. All six database tests pass, including literal prefix, cursor and limit checks. The Worker verifies its provisioned fingerprint and all identity fields. Both handles share a private object and reject exchanged views before reading. Recovery checks the exact host storage, index and alarm. Workload staging uses the scoped file backend with its existing part keys. New tests cover mixed views, wrong hosts, restart and isolation. Native tests and Worker builds run on the Mac. The first full build finds a missing ResumeSignal import. The assigned worker fixes it. The full check is queued again.

Evidence: target/worker-store-portable.log and target/worker-store-db.log
