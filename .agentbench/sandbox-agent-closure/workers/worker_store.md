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

## 3 · verifying

The full Worker and the entry-only Worker both pass locked WebAssembly compilation. These checks include the new storage provider. The first Worker link cannot locate the toolchain library libLLVM.dylib. Retry with the local toolchain library path for this build only. The native sandbox suite waits for the normal build lock.

Evidence: target/worker-store-full.log, target/worker-store-entry.log, target/worker-store-link.log and target/worker-store-tests.log

## 4 · verifying

The pinned linker workaround for issue #2478 now runs in a temporary directory in the Worker target. The launcher uses the Rust toolchain library path and cleans itself after the build. The Worker also verifies the requested object address and saved guest identifier. A bound workload from another project fails before recovery. Added tests for this rejection and a file spanning two storage blocks. The native suite remains queued on the shared target.

Evidence: target/worker-store-pinned.log and target/worker-store-tests.log

## 5 · verifying

All five manifests that depend on foundation_sandbox pass locked offline metadata checks. The pinned Worker link now compiles foundation_sandbox. The native storage tests wait on the shared target for about 19 minutes. No separate target is in use. Formatting, whitespace and fixture syntax checks pass. Next run the local Worker fixture and report the native test result.

Evidence: target/worker-store-metadata.log, target/worker-store-pinned.log and target/worker-store-tests.log

## 6 · verifying

The Mac builds and links the full Worker with the pinned Rust linker. The temporary launcher is gone. The local Miniflare fixture passes token and Access checks, same-name staging, and rejection of cross-project requests. The verified full build passes again. The local Worker module is infrastructure/sandbox_worker/target/worker-store-build. The newest deployment suite binary ends in 9830a88c1bab03a8 and predates the latest tests by 23 seconds. Its test list has no cloudflare::storage cases. Wait for queued Cargo as requested.

Evidence: target/worker-store-pinned.log, target/worker-store-miniflare.log, target/worker-store-verified.log, target/worker-store-tests.log
