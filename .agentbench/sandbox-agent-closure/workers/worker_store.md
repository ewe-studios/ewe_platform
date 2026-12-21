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

## 7 · verifying

The native sandbox tests now compile. The Worker rebuild includes the separate agent database fix. The local authentication and same-name staging fixture passes again on that build. Both locked compilation checks pass with the address and stored guest checks included. Both temporary launchers are gone.

Evidence: target/worker-store-rebuild.log, target/worker-store-miniflare-rebuilt.log, target/worker-store-verified.log and target/worker-store-entry-verified.log

## 8 · verifying

Confirmed the linked module includes the row count fix in foundation_ai_agentrpc/src/host/storage.rs at line 208. The source timestamp is 23:18:25 local. The build recompiles foundation_ai_agentrpc and sandbox_worker. It writes infrastructure/sandbox_worker/target/worker-store-build/index_bg.wasm at 23:21:41 local. I give agent_store that directory and confirm the fixture passes on this bundle. Native compilation runs.

Evidence: target/worker-store-rebuild.log and target/worker-store-miniflare-rebuilt.log

## 9 · completed

All 131 local Cloudflare tests pass on the Mac. They include nine new storage tests. Alarm recovery reopens the existing guest and file. A wrong host or exchanged file handle fails before any write. Four identities reopen isolated records and files. The Worker keeps the existing namespace, guest, receipt and part keys. Both Worker compilation modes, the full link and local Miniflare pass. The bundle includes the agent row count fix. No live provider runs. Final sandbox files under backends/foundation_sandbox are Cargo.toml, src/cloudflare/{grants,index_do,mod,sandbox_do}.rs, src/shared/cloudflare/{control,mod,storage}.rs and tests/cloudflare/{mod,storage,workload}.rs. Include both new storage.rs files. Worker files under infrastructure/sandbox_worker are Cargo.lock, README.md, src/{lib,sandbox_do}.rs and test/access-workload.mjs. The agent_store worker owns src/agent_do.rs. The shared database and portable filesystem changes are in b35d79af7.

Evidence: target/worker-store-{tests,suite,db,portable,metadata,verified,entry-verified,rebuild,miniflare-rebuilt}.log and infrastructure/sandbox_worker/target/worker-store-build/index_bg.wasm
