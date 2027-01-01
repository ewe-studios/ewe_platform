# Sandbox, artificial intelligence (AI) and agent remote procedure call (RPC) backlog

16 December 2026 · `sandbox-workstream` → `origin/fix/sandbox-release-verification` · [Pull request #2544](https://github.com/ewe-studios/ewe_platform/pull/2544)

Use `$HOME/Dev/ewe_platform/.worktrees/sandbox-workstream` for all Sandbox worker tasks.
The local branch tracks `origin/fix/sandbox-release-verification`.
The [current assignments](../../.agentbench/sandbox-agent-closure/agents.json) take precedence over old worktree names and issue owners below.
GitHub confirms 39 open and 199 closed issues in the 238-issue register.
The open issues include 3 high, 18 medium, and 18 low.
The closed issues include 49 high, 80 medium, 69 low, and 1 with no severity label.
[#2462](https://github.com/ewe-studios/ewe_platform/issues/2462) is a separate open high-severity issue for personal Cloudflare identity.
Each row names a workbench owner. This is separate from a GitHub assignee.
The table uses original GitHub titles. Each link opens the source report.
A report can describe an old failure. Check the current code before a repair.

## Resume on either machine

1. Read the project rules and the [workbench](../sandbox-agent-closure/WORKBENCH.md).
2. Check the current assignment, earlier checkpoints and pending files before editing.
3. Keep the existing checkout and branch. Coordinate independent files with the coordinator.
4. Use the configured Cargo storage and wait for its normal locks.
5. Record the machine, revision, tests, results, blockers and next check.
6. Send exact paths and evidence to the coordinator for review and delivery.

Use Dark Tower EweStore for Linux and Windows builds and tests. Windows covers the client and installation.
Use the Mac for native macOS, Apple Silicon, and required Mac container checks. Use Kiri only for Mac containers.
Verify the Kiri context before launch. Check Dark Tower free space before Docker writes.

```sh
cd "$HOME/Dev/ewe_platform/.worktrees/sandbox-workstream"
test "$(git branch --show-current)" = sandbox-workstream || exit 1
test "$(git rev-parse --abbrev-ref --symbolic-full-name '@{upstream}')" = origin/fix/sandbox-release-verification || exit 1
git fetch origin master fix/sandbox-release-verification
git show origin/fix/sandbox-release-verification:.workbenches/resumables/sandbox-ai-rpc.progress.md
```

## Shared delivery

Pull request #2544 targets master from `fix/sandbox-release-verification`.
GitHub reports no merge conflict at `4dbb34a87`. Hosted checks remain in progress.
Earlier pull request #2492 combines identity, storage, Worker reader, authentication, and coordination changes.
Its signed integration merge is `f683d88bf`.
See the [closure checklist](../sandbox-agent-closure/closure-checklist.md) for the remaining acceptance gates.
The native deployment suite passes all 39 tests on macOS. The 17 selected Cargo metadata checks pass.
See [current verification](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md) for the scope and open acceptance checks.

## Historical delivery before consolidation

[Master ff0e58a2](https://github.com/ewe-studios/ewe_platform/commit/ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868) contains merged [#2321](https://github.com/ewe-studios/ewe_platform/pull/2321).
Draft [#2361](https://github.com/ewe-studios/ewe_platform/pull/2361) contains accepted creation, restart recovery, and local named Cloudflare ownership checks.
The local proof covers 37 accepted-create, control, and lifetime checks and two Kiri guest runs.
The hosted Firecracker proof at `ea2d46d9b` passes 461 tests, including the named two-guest restart check. [Hosted run](https://github.com/ewe-studios/ewe_platform/actions/runs/49331097441).
Master passes 22 native AgentRPC checks, seven legacy and seven current enrollment cases, and two four-test simulation runs with 32 fixed seeds.
Master also passes the fake key cleanup, credential selection, and native transport tests.
The current sandbox-only rehearsal passes all four platform package jobs, both native preset builds, version 3 catalog assembly, and hosted installed-artifact boot. Private version 6 inputs were skipped. [Rehearsal](https://github.com/ewe-studios/ewe_platform/actions/runs/49345326158).

Plan run [49363989144](https://github.com/ewe-studios/ewe_platform/actions/runs/49363989144) fails on `backends/foundation_ui/examples/component_explorer/web/Cargo.lock`.
Issue #2318 is closed and tracks this Component Explorer lock. No UI change is in scope.
Both cf-agent-rpc example lock checks pass before the Component Explorer failure. At that checkpoint, issue #2330 awaited the merge.

### Independent release branch

[Sandbox registry dependencies, cef26a59d](https://github.com/ewe-studios/ewe_platform/commit/cef26a59d04a7a224a66419c871bd238f4acfe2c) is a separate release graph.
It publishes `foundation_auth` 0.0.20 from `0c58bb8e7`, with receipt `d80ccfb5`.
It publishes `foundation_connectrpc_auth` 0.0.3 and `foundation_deployment_cloudflare` 0.4.0 from `e7597fd3b`, with receipt `865093497`.
The downloaded archives and registry consumer checks pass. This branch is separate from master and draft #2361.
The release graph audit at `314ad416f` clears the targeted crypto-bigint advisory. It reports one Linux AMD64 operator advisory, zero Arm64 operator advisories, and 26 unfiltered workspace advisories. The 9 operator unsoundness warnings trace to [#2365](https://github.com/ewe-studios/ewe_platform/issues/2365). A `foundation_ui_runtime` development dependency pin is separate from the Component Explorer web lock and remains outside this pull request. The independent release source already has that pin.
[Audit and receipts](https://github.com/ewe-studios/ewe_platform/blob/cef26a59d04a7a224a66419c871bd238f4acfe2c/.workbenches/sandbox-agent-closure/tasks/06-release-and-safety/dependency-audit.md).

### Evidence matrices

- [Spec 77 sandbox acceptance](../sandbox-agent-closure/progress.md#spec-77-acceptance-audit)
- [Spec 83 AgentRPC acceptance](../../specifications/completed/83-agent-rpc-serving-system/progress.md#feature-acceptance-on-15-december-2026)
- [Spec 92 closure acceptance](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#feature-acceptance-on-15-december-2026)
- [Spec 99 Firecracker host acceptance](../../specifications/completed/99-vendored-firecracker-host/progress.md#current-acceptance-review-on-15-december-2026)
- [Spec 100 host and deployment acceptance](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#acceptance-review-on-15-december-2026)

## Historical baseline on 14 December 2026

Master `673cf2719` includes the verified changes from merged #2291.
The follow-up branch was `fix/2291-consolidated-follow-up` in `closure-integration`.
It carried the protected Cloudflare image upload path, pinned Protocol Buffers setup, disk packages, and dependency pins.
The first native preset run, [49230574615](https://github.com/ewe-studios/ewe_platform/actions/runs/49230574615), failed because Linux jobs could not find `protoc`.
The follow-up installs the pinned compiler before building. A retry and catalog check were pending at that checkpoint.
Candidate run [49232893067](https://github.com/ewe-studios/ewe_platform/actions/runs/49232893067) uses the older `fix/2268-consolidated-follow-up` head `67aca7e2`.
Its Linux and Windows package jobs passed. The macOS package job was still in progress at that checkpoint.
The consolidated lockfile check builds, then stops on an unrelated stale Foundation UI example lock.
Four targeted locked metadata checks pass, including Firecracker, Sandbox demo, and Worker workspaces.
Issues #1626 and #1629 are closed after exact master verification.
Keep branch fixes open until verification on master.

At this checkpoint, the workbench lacked a root goal and story files for stories 02 and 03.
The current workbench contains all three records.

## Earlier historical baseline

Master `e3772ac4d` includes [#2177](https://github.com/ewe-studios/ewe_platform/pull/2177), merged from head `f21b74625`. It also includes [#2176](https://github.com/ewe-studios/ewe_platform/pull/2176).
It contains [#2172](https://github.com/ewe-studios/ewe_platform/pull/2172), which merges #2141, #944, #1004, and #2167. It also contains the earlier disk builder [#2143](https://github.com/ewe-studios/ewe_platform/pull/2143), release follow-up [#2157](https://github.com/ewe-studios/ewe_platform/pull/2157), and unary cancellation [#2169](https://github.com/ewe-studios/ewe_platform/pull/2169).

Merged #2177 carried the Docker information snapshot and inspection, the Worker index migration, and the #2175 native key diagnostic fixture.
Kiri passed managed Docker acceptance on Apple Silicon. The same revision passed all 19 Docker simulation tests.
Local Miniflare passed the combined Worker migration and scoped reset.
The merged change includes master merge `b688bdd7d` and Tower records `511340bb8`.
End-to-end run `49116859306` passed at `f21b74625`, including the #2204 assertion, both Firecracker guest cases, and 454 tests. Its Firecracker artifact demo passed. Release rehearsal `49106191533` passed the protected-home boot.
Audit run `49116859324` was queued at that checkpoint. Its completed `foundation_ai` job failed on the Android feature set. The local #2226 gate passes that profile, the enabled Worker tests, multi-feature binding tests, and the WebAssembly Worker consumer check.
The verified Tower receipts contain 16 passing invalid-listener trials, one passing CLI argument check, and one passing normal command check.
Dark Tower passes the focused Cloudflare zones check at verified checkpoint `511340bb8` on master `f8b59f815`. Both generated hashes match, and the typed patch remains at `zones/mod.rs:3528`. Wider Clippy checks remain separate.
The owner approved automated version 6 preset production in Task 06. `host_specs` owns the producer. `tower_checks` verifies the packages.
An Arm64 macOS 0.0.10 package built at `9d8169ee1` and passed the pinned package script.
Draft release 481109904 holds its 58,520,507-byte archive and checksum file. The archive SHA-256 is `51fd658fe708311c11247b8380194376233a27000083e11b1e37ea078b9b9967`.
No Git tag was pushed. Linux and Windows packages, the producer artifact and approved run, and the pinned Docker and Worker image digests remain missing.

The Mac cleanup removed four completed checkouts and their empty MacSSD scaffolding.
It preserved branch refs, shared Cargo caches, and active proof outputs.
The cleanup checkpoint measures 35.9 GiB against the 80 GiB limit. All 15 target links pass inspection.
The Mac uses per-worktree Cargo homes and targets on MacSSD.

## Restart the coordinator

Read the live assignment register and current pull request before using the historical issue lists.
Worker records and previous workbenches retain detailed evidence. Their old totals and approval labels can be stale.
Read the [closure workbench](../sandbox-agent-closure/WORKBENCH.md), its goal and story records, and the relevant feature plan before work.

Load the project `AGENTS.md` before running tasks. If the worktree has no shared guide, read `$HOME/Dev/ewe_platform/.agents/AGENTS.md`. Use this tracked handoff path.
The coordinator and workers share the linked checkout below.

```sh
cd "$HOME/Dev/ewe_platform/.worktrees/sandbox-workstream"
test "$(git branch --show-current)" = sandbox-workstream || exit 1
test "$(git rev-parse --abbrev-ref --symbolic-full-name '@{upstream}')" = origin/fix/sandbox-release-verification || exit 1
handoff=.workbenches/resumables/sandbox-ai-rpc.progress.md
git status --short --branch
git diff -- "$handoff"
git diff --cached -- "$handoff"
git fetch origin master
gh pr view 2544 --json state,headRefName,headRefOid,baseRefOid,mergeable
git worktree list --porcelain
```

If the pull request is open, fetch its reported branch and compare the local and remote revisions.

```sh
branch=fix/sandbox-release-verification
git fetch origin "$branch"
git log --left-right --cherry-pick --oneline "origin/$branch...HEAD"
git diff "origin/$branch" -- "$handoff"
```

A difference is expected when someone has local notes. Inspect both versions and preserve unique changes.
Use local branch `sandbox-workstream` for every handoff. Do not switch branches or start another checkout.
The coordinator confirms approvals and assigns separate files. The coordinator pushes verified changes to `origin/fix/sandbox-release-verification`.
A listed role is an assignment and may have no running command or session.
After an interruption, check the local status, remote revision, job state, and the last worker receipt.
Ask each current worker for the exact source, tests, proof location, blocker, and next action.
Collect the reports before restarting any command or assigning the same work.
Push with `git push origin HEAD:refs/heads/integration/sandbox-agent-closure`.
Verify the remote revision, pull request scope, and relevant checks.
For a main checkout refresh, the owner can stage the remote text separately and combine it with the local file.
A remote read or background check does not authorize changing the main checkout or merging.

### Historical ownership before #2492

The following table records earlier assignments. Do not resume work in these directories.
Current remote references and readbacks take priority over the last known values in this table. The role records give detailed receipts for the same owner assignments.

| Lane | Worktree and last known branch or revision | Start here and stop condition |
| --- | --- | --- |
| Integration and release, `host_specs` | `closure-integration`, `fix/2324-2329-follow-up` from master `ff0e58a2`. | Verify version 6 catalog inputs for #2076 and track current CI. #2102 is closed. Own Windows, WireGuard, and residual #447 checks. |
| Agent, API, and Cloudflare, `agent_specs` | `fix-personal-grants`, `fix/931-typed-model-secret-ref` and its current release follow-up. | Own Cargo publication and compatibility, hosted Access for #2167 and #1784, and the assigned agent package issues. #931, #2262, #2264, #2196, and #2197 are closed on current master. |
| Disk and guest checks, `tower_checks` | `foundation-diskimage`, `fix/2288-publish-disk-crates`. | Verify #2288 packages and #1137 emulation. The prior emulation run lacks an exact source and raw log. |
| Dependency security, `sandbox-audit` | `sandbox-audit`, `fix/sandbox-audit-lane`. | Audit assigned dependencies and report package-level fixes. |
| Guest restart and private-runtime checks, `sandbox-recovery` | `sandbox-recovery`, `fix/sandbox-recovery-lane`. | #1828 Linux proof is complete. Verify the approved Firecracker restart path for #1580. |
| Cloudflare capabilities, `sandbox-cloudflare` | `sandbox-cloudflare`, `fix/sandbox-cloudflare-lane`. | Check approved capabilities #952 through #957. |
| Historical guest and image work, `import_1637` | `fix-stop-dropped-future`, `fix/sandbox-guest-followup` at local `92374f6d5`. Original #1637 fix `331b33e6d`. | `tower_checks` succeeds this worker. Preserve the local topic and ignored `.tmp/issue-1637/`, `.tmp/sandbox-guest-followup/`, and `.tmp/sandbox-image-followup/`. Consult the historical proof before replaying a guest change. |
| Historical disk builder, `diskimage` | Prototype [#2143](https://github.com/ewe-studios/ewe_platform/pull/2143) on master and separate [overlay repair #2142](https://github.com/ewe-studios/ewe_platform/pull/2142). | `tower_checks` succeeds the prototype owner. Use the same Mac worktree in the disk row for pending integration. Keep the overlay and BlobDelta receipts separate. |
| Historical signed bootstrap and integration, `lookup` | Historical `closure-integration` and `fix-stop-dropped-future` evidence, `consolidation/sandbox-agent-reliability`, and [merged #2108](https://github.com/ewe-studios/ewe_platform/pull/2108). Installer inventory references `20cac7479` and `0e3fa4f5a`. | `host_specs` succeeds integration ownership. `agent_specs` retains native installer and runtime compatibility evidence. `tower_checks` owns current signed release package checks. Reuse the recorded fixtures and guides. |
| Historical Firecracker documentation | `closure-firecracker`, `docs/sandbox-operator-guide` at `8bf61ca6e`. | Preserve the unique doctor source snapshot, patches, and fixtures. It is an archive lane. Use current assigned branches for new work. |

Preserve ignored proof files and check live users before any cleanup.
Four retired worktrees and their empty storage scaffolding are already removed. Their branch refs remain.
Keep the older preset and Spec 99 worktrees until an owner-approved equivalence and artifact check completes.
The historical Mac build scripts predate the current storage and Kiri rules.
Read their evidence and apply the current machine rules before reusing their commands.

### Build and proof commands

On Mac, run native checks from `.worktrees/sandbox-workstream`. Read [the MacSSD storage guide](../../docs/build-storage.md).
The setup command prints the worktree Cargo home and links its target.
The registry and Git caches are shared through symlinks. Each worktree keeps separate Cargo locks.
Allow ordinary lock contention. Do not override the target path or move data while a build uses it.

```sh
cd "$HOME/Dev/ewe_platform/.worktrees/sandbox-workstream"
test "$(mise exec -- printenv CARGO_HOME)" = /Volumes/MacSSD/worktrees/sandbox-workstream/cache
test "$(readlink target)" = /Volumes/MacSSD/worktrees/sandbox-workstream/target
readlink target
scripts/build-storage.sh status
docker --context kiri version --format '{{.Server.Os}} {{.Server.Arch}} {{.Server.Version}}'
```

Use Kiri only for Mac containers. Select its context explicitly for each test.
Use Dark Tower EweStore for general Linux and Windows work. Use a separate output directory for each test lane.
Verify free space before starting. Keep Tower Docker writes paused while its root volume is full.
Reuse only the approved disposable Windows guest. Check its owner and host-key pin. Never publish connection details or credentials.

| Proof | Command and evidence |
| --- | --- |
| Sandbox format and lint | `cargo +nightly-2026-09-20 fmt -p foundation_sandbox -- --check`. On Tower, use `cargo +nightly-2026-09-20 clippy --locked --profile uat -p foundation_sandbox --features operator-cli,testing,cloudflare,slave,docker,firecracker --all-targets --no-deps -- -D warnings`. The EweStore lane is recorded in `closure-integration/.tmp/2177-tower-lint-path`. |
| Physical Firecracker and guest CLI | Use the same Tower lane and follow its pinned Firecracker 1.18.0, Linux 6.1.155, and root filesystem artifacts. Confirm access to the Kernel-based Virtual Machine device, `/dev/kvm`. Set the verified guest and monitor paths from the lane. Run `cargo +nightly-2026-09-20 test --locked --profile uat -p foundation_sandbox --features cli,testing,slave,docker,firecracker --test mod firecracker::e2e::e2e_bad_listen_arg -- --exact`. Receipts are `e2e-drained.log`, `e2e-drained-*.log`, `slave-cli-invalid-listen.log`, and `e2e-command-normal.log`. |
| Kiri and local AgentRPC | Run `cargo +1.98.0 test --locked -p foundation_sandbox --features docker,testing --test mod docker::sim::` for simulation. The physical Docker test is `docker::e2e::e2e_docker_acceptance` in that target. Use Kiri, the verified stripped Arm64 guest, and the cached Ubuntu Arm64 image. The migration and reset checks are in the [Worker example guide](../../backends/foundation_ai_agentrpc/examples/cf-agent-rpc/README.md). Receipts and the stripped guest digest are under `closure-integration/.tmp/2172-checks/`. |
| Agent guard, formatter, and Worker lifecycle | Run `cargo +1.98.0 test --locked -p foundation_ci --test integration runtime_guards::time_guard_skips_firecracker_and_checks_the_linked_host -- --exact --nocapture` after preparing the pinned Firecracker tree. For platform formatting run `cargo +nightly-2026-09-20 fmt -p foundation_deployment_platform --check`. For the local reset run `cargo +1.98.0 test --locked -p foundation_toolings --features cf-worker-tests --test cf_examples cf_agent_rpc_serves_connect -- --exact --nocapture` with the pinned Worker tools. Guard logs are in `fix-personal-grants/.artefacts/agent-issue-checks/`. Worker lifecycle and private Access evidence are in `fix-personal-grants/.artefacts/hosted-agent-acceptance/`. |
| Original #1637 import | Preserve `fix-stop-dropped-future/.tmp/issue-1637/evidence/fixed-package-verification-commit-cap.log`. The signed Mac package imports 150,026,240 bytes and verifies all 143 files. For new checks use the [import guide](../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md) and an isolated image store. |
| Disk baseline and BlobDelta | On Tower, use `$HOME/EweStore/workspace-tests/foundation-diskimage.erRYisad/integration-baseline-00b57f359/source`. Run `cargo +1.98.0 test --locked --profile uat -p foundation_diskimage`, then the sandbox `images::` and `sandboxfile::` test groups with `images,testing`. The native Mac receipt uses `foundation-diskimage/.tmp/task02-mac-baseline.yQiJUoPj`. For the exact Mac BlobDelta regression use `cargo +1.98.0 test --locked --profile uat -p foundation_nativeapis --features vfs-native,vfs-d1,vfs-r2 --test blob_delta_vfs --test d1_delta_vfs --test r2_delta_vfs`. The three-host comparison is in the [disk verification record](https://github.com/ewe-studios/ewe_platform/blob/763f13e8f63dc69d67d8bf0aac5d4cfb5a65a8b8/.workbenches/foundation-diskimage/verification.md). |
| Protected release boot | Use the [staged release guide](../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md). Tower receipts are under `$HOME/EweStore/workspace-tests/foundation-diskimage.erRYisad/preset-v6/repair-2145/hosted-49058127975/`. Keep the archive checksums, isolated installation, and both guest boot receipts. The isolated comparison, the original import replay, and the Docker inspection records also remain in separate directories below the Tower work lane. Do not publish during the artifact-only rehearsal. |

For local AgentRPC migration and hosted identity fixtures, use the pinned Wrangler JavaScript entry.
The fixture credentials remain local. Provider deployment and account changes require the approved task.

```sh
export EWE_WRANGLER_BIN="$HOME/.local/share/mise/installs/wrangler/4.144.0/node_modules/.mise/wrangler@4.144.0/node_modules/wrangler/bin/wrangler.js"
RUSTUP_TOOLCHAIN=1.98.0 worker-build --release --no-opt backends/foundation_ai_agentrpc/examples/cf-agent-rpc
node backends/foundation_ai_agentrpc/examples/cf-agent-rpc/test/worker-persistence.mjs
RUSTUP_TOOLCHAIN=1.98.0 worker-build --release --no-opt infrastructure/sandbox_worker
node infrastructure/sandbox_worker/test/access-workload.mjs
```

For Windows disk verification, use the existing disposable guest and source at `C:/ewe-diskimage/integration00b57f359/source`.
The saved Tower lane has `windows/build-diskimage.ps1`. Run it with the existing `integration00b57f359` lane after confirming guest ownership.
Run the native disk tests with the pinned toolchain. Use the reader mode for native Windows verification.
Copy the generated disk to the assigned Tower EweStore fixture directory. Verify it with `e2fsck -f -n OUTPUT`.
Then use `.workbenches/foundation-diskimage/tools/verify_payload.py ARCHIVE OUTPUT SCRATCH` to check the 143-file payload independently.
Keep the original input archive, disk digest, and both test logs.

Check the existing workflows before any new dispatch.

```sh
gh pr checks fix/2006-nested-firecracker-lockfile
gh run view 49106191533 --json headSha,status,conclusion,jobs
gh run watch 49106191533 --interval 60 --exit-status
gh run view 49058127975 --json headSha,status,conclusion,jobs
```

A pending plan without a runner is still waiting for assignment. Record the observed state. Runner capacity can remain unconfirmed. A failed completed step is a code or fixture investigation.
Inspect its exact job log before a repair. Do not restart, cancel, or duplicate the current rehearsal.
Record the timestamp, run, job, revision, and conclusion. For #2076, retain the missing producer and approved pinned inputs as separate gates.
Keep owner-assisted checks until the other work finishes. Run the public-network WireGuard handshake and authenticated request last.

## Evidence on 12 December 2026

- The [Linux run](https://github.com/ewe-studios/ewe_platform/actions/runs/48936866223/job/150512265136) passes #1517 and #1559 with a local Worker. Separate live deployment checks remain open.
- Dark Tower boots Firecracker and libkrun with the same static operator. Two clients enroll while the listener runs.
- Dark Tower passes concurrent enrollment, strict certificate verification, and three Firecracker startup sweep tests. The affected code is on master. GitHub closes #1704, #1705, and #1707 after review.
- Apple Silicon verifies signed offline firmware repair and guest boot with both release services unavailable. The offline repair change is in #2121.
- The full Apple Silicon package smoke and eight Dark Tower release tool tests pass. The package fixes for #2118 and #2120 are in #2121. Hosted signed release verification remains open.
- The integrated Dark Tower regression verifies a 1024-processor libkrun probe and retains the configured scheduling limit for #2116.
- The owner deliberately deleted the original Cloudflare demo. The authorized temporary restoration passed the #2125 hosted smoke. The worker verified deletion of the temporary Worker and its run-owned app. The owner later authorizes the scoped cleanup. [Cleanup receipt](../sandbox-agent-closure/tasks/05-cloudflare/task.md#cleanup-receipt)
- The #1637 patch checks socket readiness after notification registration. Three signed Apple Silicon package checks imported all 150,026,240 bytes at the existing five-second deadline.

## Approved follow-up plans

- [Release and safety](../sandbox-agent-closure/tasks/06-release-and-safety/task.md) records the approved key lifecycle, emulator, dependency, and verification decisions.

- [Private libkrun package and install](../sandbox-agent-closure/tasks/01-private-libkrun/task.md) records the two executable boundary and signed runtime repair.
- [Cloudflare cleanup and proof](../sandbox-agent-closure/tasks/05-cloudflare/task.md) records the scoped cleanup and hosted conditions.
- [Image verification](../sandbox-agent-closure/tasks/02-image-verification/task.md) records the approved `on-change` default and the `always` and `manual` modes. #980 is complete.
- [Operator and runtime](../sandbox-agent-closure/tasks/03-operator-and-runtime/task.md) records capacity, version, inspection, restart, and blob storage outcomes.
- [Agent lifecycle](../sandbox-agent-closure/tasks/04-agent-lifecycle/task.md) keeps an accepted Cloudflare creation under its owner when the waiting client disconnects.

The owner can see the same sandbox identity and its creation progress through `ewe_sandbox list`.
A client wait deadline does not stop an accepted creation. Execution deadlines and explicit owner cancellation stay separate.
Keep cancellation guards for operations that require a live caller.
The owner approves a breaking public tool interface for #191. Pass Valtron context through every tool call. Read process controls and timers from context. Use the existing cross-platform runner. Kill only the timed-out command tree and return one timeout result. Verify native tests on three platforms and deterministic tests. The fix is on master. The Windows receipt passes 11 focused Bash tool tests and GitHub closes #191.
For #931, require typed `SecretRef` objects with `worker_secret` names or `secrets_store` bindings. Reject string inputs and migrate callers and fixtures. Specification 83 owns implementation and verification.
The sandbox image verification Task 02 is approved and complete. Master includes disk integration through #2240. The remaining checks cover cancellation and Windows output.

## Historical ownership of the 237-issue register

The earlier register covers 237 issues. GitHub lists 85 open and 152 closed.
The coordinator assigns work to the named worker. The host worker integrates reviewed changes.

| Worker | Worktree | Responsibility |
| --- | --- | --- |
| `host_specs` | `closure-integration` | Release workflow, Windows and WireGuard checks, #2076, #2102, and #447 |
| `agent_specs` | `fix-personal-grants` | AgentRPC, Cargo publication, hosted Access checks, #2167, #1784, and #2294 |
| `tower_checks` | `foundation-diskimage` | Disk packages, #2288, and #1137 |
| `sandbox-audit` | `sandbox-audit` | Dependency security audit |
| `sandbox-recovery` | `sandbox-recovery` | Firecracker restart recovery for #1580 and completed Linux private libkrun verification for #1828 |
| `sandbox-cloudflare` | `sandbox-cloudflare` | Cloudflare capabilities #952 through #957 |

### Earlier actions by worker

- `host_specs` completes the approved #2076 producer checks and monitors the current aggregate Plan run.
- `agent_specs` owns hosted Access for #2167 and #1784 and the Google Cloud gates #2362 and #2363.
- `tower_checks` verifies disk packages and records the assigned #1137 emulation lane status.
- `sandbox-audit` checks the assigned dependency security findings.
- `sandbox-recovery` verifies the approved guest restart path for #1580. Its exact-master Linux proof closed #1828.
- `sandbox-cloudflare` owns #952–#957, #2327, and #2364 through master verification.

## Completion rules

- Work only in the assigned worktree. Keep the main checkout free of worker edits.
- Keep all handoffs on local branch `sandbox-workstream`. Deliver to `origin/fix/sandbox-release-verification`.
- Submit verified changes through #2544. Wait for owner approval before any merge.

- Check high severity issues first within each related group. Use the current worker queues after the verified #1637 fix.
- Coordinate shared source files before edits. Only the integration owner updates the shared branch.
- Record test evidence and the remote revision for each fix. Link a guide for each sandbox workflow.
- For duplicates, link the surviving issue. For obsolete reports, give evidence and the decision.
- Keep blocked issues visible. Name the missing condition and next check.
- Confirm GitHub closure before marking an issue complete. Keep every row for future checks.
- Run the outside-network WireGuard handshake and authenticated request last. Continue local checks now.


## Historical acceptance checks outside the issue queues

| Check | State |
| --- | --- |
| Linux Arm64 execution | The owner accepts Debian Arm64 with nested virtualization on Apple M5. The staged GNU Arm64 package boots both drivers. [Boot evidence](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#feature-06-ordinary-arm64-activation-on-apple-m5) |
| Current staged release | Master rehearsal 49058127975 passes Plan, all four platform packages, and catalog assembly. The boot job fails when it installs libkrun under a shared temporary home. The assembled catalog is version 3 with four guest archives, four kernels, and no presets. [Master rehearsal](https://github.com/ewe-studios/ewe_platform/actions/runs/49058127975) |
| Release boot repair | Replacement rehearsal 49106191533 passes Plan, the signed hosted AMD64 package, all 19 checksums, both driver installations, both physical guest boots, and Sandboxfile. The protected fixture leaves no stale guest or jail. [Rehearsal](https://github.com/ewe-studios/ewe_platform/actions/runs/49106191533) |
| Preset release inputs | Run [49345326158](https://github.com/ewe-studios/ewe_platform/actions/runs/49345326158) passes the four package jobs, both native preset builds, version 3 catalog assembly, and hosted installed-artifact boot. The private version 6 inputs and Worker image push skip because registry inputs are absent. Local Apple Silicon installation from the staged catalog and Alpine guest boot pass. #2076 stays open until the same source run produces and verifies all version 6 inputs. |
| Sandbox consolidation | End-to-end run 49116859306 passes at `f21b74625`, including the standalone log-level test, both Firecracker guest cases, and 454 passing tests. The artifact demo passes. Audit run 49116859324 remains queued and its completed `foundation_ai` job fails on the Android feature set. The local cfg fix passes that Clippy profile, all three Worker REST tests, all three binding tests with `multi`, and the `foundation_ai_agentrpc` WebAssembly Worker check. [End-to-end run](https://github.com/ewe-studios/ewe_platform/actions/runs/49116859306) · [Audit run](https://github.com/ewe-studios/ewe_platform/actions/runs/49116859324) |
| Offline disk builder | The offline builder substrate is on master after #2143. All three operating systems pass 10 image tests and produce the same 143-file image. Linux passes 80 importer and 31 Sandboxfile tests. Apple Silicon boots the image with native libkrun. Master includes production imports through #2240. Check #2260 and verify Windows output. [Native Mac baseline](https://github.com/ewe-studios/ewe_platform/commit/763f13e8f63dc69d67d8bf0aac5d4cfb5a65a8b8) [Approved Task 02 plan](https://github.com/ewe-studios/ewe_platform/blob/6a835841f268de7a876a30ca029164f596a55f27/.workbenches/foundation-diskimage/tasks/02-integrate-sandbox-import/task.md) · [Plan branch](https://github.com/ewe-studios/ewe_platform/tree/feature/sandbox-diskimage-integration) |
| External WireGuard | Deferred until the other gates finish. Then check the external handshake and authenticated request. |
| Packaging hygiene triage | #116 overlaps the WireGuard dependency and warning items only. Its separate macro, packager and filesystem work remains open. [Issue #116](https://github.com/ewe-studios/ewe_platform/issues/116) |

## agent_specs

The Mac passes installation, repeat installation, update and offline repair with a signed test archive.

Mac enrollment and bearer tests pass for the code on master. The new model catalog failure regression passes on #2121. Continue live access separation checks with two owners.

### Agent enrollment and access

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#905](https://github.com/ewe-studios/ewe_platform/issues/905) | medium | Closed | `agent_specs` | Closed on master | foundation_agent_rpc: the enroll CSR comes from OS entropy, so a DST run is not replayable |
| [#906](https://github.com/ewe-studios/ewe_platform/issues/906) | medium | Closed | `agent_specs` | Closed on master | foundation_agent_rpc: accept_access_secrets has no test |
| [#802](https://github.com/ewe-studios/ewe_platform/issues/802) | medium | Closed | `agent_specs` | Compatibility guide and credential checks are in merged change #2177. | foundation_agent_rpc: the legacy certificate service refuses RefreshAccess |
| [#682](https://github.com/ewe-studios/ewe_platform/issues/682) | low | Closed | `agent_specs` | GitHub closed this issue. See the report for its disposition. | foundation_agent_rpc no longer records a client's last-seen time |
| [#930](https://github.com/ewe-studios/ewe_platform/issues/930) | medium | Closed | `agent_specs` | Closed on master | foundation_auth hides the key-list parser that a Worker needs for AGENT_RPC_SECRET_PUBLIC_KEYS |
| [#1002](https://github.com/ewe-studios/ewe_platform/issues/1002) | medium | Closed | `agent_specs` | GitHub closed this issue. See the report for its disposition. | foundation_agent_rpc: the thin orchestrator keeps instances per isolate |
| [#1005](https://github.com/ewe-studios/ewe_platform/issues/1005) | low | Closed | `agent_specs` | Verified on unmodified master `c090346bc`. The Worker persistence check passed with Wrangler 4.170.0. Composite and scoped index addresses stayed unchanged, a fresh database started at version one, and a second Worker kept the client while rejecting revoked credentials. [Evidence](https://github.com/ewe-studios/ewe_platform/issues/1005#issuecomment-7682473421). | foundation_agent_rpc: the D1 object_key index needs a migration note |
| [#1004](https://github.com/ewe-studios/ewe_platform/issues/1004) | low | Closed | `agent_specs` | Completed on master #2172. Combined registry migration and scoped reset pass in local Miniflare. | foundation_agent_rpc: the test reset hook needs one owner |

### Model catalog and inference

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#907](https://github.com/ewe-studios/ewe_platform/issues/907) | low | Closed | `agent_specs` | Closed on master | foundation_agent_rpc: LocalCatalog and BackgroundLoader have no test |
| [#1232](https://github.com/ewe-studios/ewe_platform/issues/1232) | medium | Closed | `agent_specs` | GitHub closed this issue. See the report for its disposition. | agent-rpc: the remote catalog cannot serve Workers AI through the Worker AI binding |
| [#1271](https://github.com/ewe-studios/ewe_platform/issues/1271) | medium | Closed | `agent_specs` | GitHub closed this issue. See the report for its disposition. | cf-sandbox-demo: the third model path is a deterministic echo, not a model |
| [#931](https://github.com/ewe-studios/ewe_platform/issues/931) | medium | Closed | `agent_specs` | Closed after the typed secret changes merged in #2291. | ApiModelConfig.api_key_secret is a String and cannot name a Secrets Store binding |
| [#2262](https://github.com/ewe-studios/ewe_platform/issues/2262) | medium | Closed | `agent_specs` | Closed after source conflict validation merged in #2291. The topic passed 39 local tests and Worker WebAssembly checks. | Reject conflicting sources for an agent model secret binding |
| [#2264](https://github.com/ewe-studios/ewe_platform/issues/2264) | medium | Closed | `agent_specs` | Closed after the instance table migration check merged in #2291. | Check the agent instance table before adding its delivery column |
| [#677](https://github.com/ewe-studios/ewe_platform/issues/677) | medium | Open | `agent_specs` | Gap confirmed | foundation_ai: provider backends still mint IDs from the global scru128 generator |
| [#191](https://github.com/ewe-studios/ewe_platform/issues/191) | low | Closed | `agent_specs` | Windows run [49186095056](https://github.com/ewe-studios/ewe_platform/actions/runs/49186095056) passes 11 tests. The fix is on master through #2291. | foundation_ai: BashTool timeout stops waiting but never kills the child process |
| [#470](https://github.com/ewe-studios/ewe_platform/issues/470) | low | Open | `agent_specs` | Gap confirmed | foundation_ai keeps two #[deprecated] builder shims |
| [#626](https://github.com/ewe-studios/ewe_platform/issues/626) | medium | Closed | `agent_specs` | Closed on master | gemm-f16 inline assembly fails on macOS arm64: instruction requires fullfp16 |
| [#405](https://github.com/ewe-studios/ewe_platform/issues/405) | low | Closed | `agent_specs` | Closed on master | infrastructure_llama_bindings: build.rs produces 51 clippy warnings under -D warnings |

### Agent builds and tests

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#2274](https://github.com/ewe-studios/ewe_platform/issues/2274) | medium | Closed | `agent_specs` | The fix is on [master](https://github.com/ewe-studios/ewe_platform/commit/bbaa439b5). A later [Windows diagnosis](https://github.com/ewe-studios/ewe_platform/actions/runs/49186095056/job/151314268462) matches 11 tests and passes. Earlier checkpoint · The Windows runner uses shorter paths and requires a matching test. [The first retry](https://github.com/ewe-studios/ewe_platform/actions/runs/49182122128) reaches all ten tests. | Windows single-test diagnosis cannot check out long Cargo Git paths |
| [#2273](https://github.com/ewe-studios/ewe_platform/issues/2273) | low | Open | `agent_specs` | The [candidate formatter fix](https://github.com/ewe-studios/ewe_platform/commit/fea285c4e) wraps the wire adapter method chain. Both pinned formatter checks pass. Await [#2544](https://github.com/ewe-studios/ewe_platform/pull/2544) and master verification. Earlier checkpoint · The agent worker corrects import order in `84b5564d0`. | Pinned formatter rejects imports in auth and CI packages |
| [#2155](https://github.com/ewe-studios/ewe_platform/issues/2155) | medium | Closed | `agent_specs` | Draft standalone locks pass | Refresh the AgentRPC WebAssembly integration lockfile |
| [#2100](https://github.com/ewe-studios/ewe_platform/issues/2100) | medium | Closed | `agent_specs` | Closed on master | Case-duplicate spec 83 learnings files break checkouts on macOS |
| [#1906](https://github.com/ewe-studios/ewe_platform/issues/1906) | medium | Closed | `agent_specs` | GitHub closed this issue. See the report for its disposition. | Restore the strict AgentRPC package check |
| [#1843](https://github.com/ewe-studios/ewe_platform/issues/1843) | low | Closed | `agent_specs` | GitHub closed this issue. See the report for its disposition. | Make cf-agent-loop pass standalone strict Wasm Clippy |
| [#1684](https://github.com/ewe-studios/ewe_platform/issues/1684) | low | Closed | `agent_specs` | GitHub closed this issue. See the report for its disposition. | macOS native SSE reconnect fixture can stall with default test threads |
| [#1671](https://github.com/ewe-studios/ewe_platform/issues/1671) | medium | Closed | `agent_specs` | GitHub closed this issue. See the report for its disposition. | Agent RPC strict lint fails for default and minimal features |
| [#1652](https://github.com/ewe-studios/ewe_platform/issues/1652) | low | Closed | `agent_specs` | GitHub closed this issue. See the report for its disposition. | Gate the agent RPC QR code dependency with its host feature |
| [#1643](https://github.com/ewe-studios/ewe_platform/issues/1643) | low | Closed | `agent_specs` | GitHub closed this issue. See the report for its disposition. | ai_agentrpc exits with an error for top-level help |
| [#1635](https://github.com/ewe-studios/ewe_platform/issues/1635) | low | Closed | `agent_specs` | GitHub closed this issue. See the report for its disposition. | Agent RPC API-only build warns about disabled local models |
| [#1584](https://github.com/ewe-studios/ewe_platform/issues/1584) | low | Closed | `agent_specs` | GitHub closed this issue. See the report for its disposition. | Remote-only native agent build emits local model warnings |
| [#1180](https://github.com/ewe-studios/ewe_platform/issues/1180) | medium | Closed | `agent_specs` | GitHub closed this issue. See the report for its disposition. | Time-source guard rejects the documented agent shutdown clock |
| [#1007](https://github.com/ewe-studios/ewe_platform/issues/1007) | low | Closed | `agent_specs` | GitHub closed this issue. See the report for its disposition. | foundation_db: pre-existing wasm warnings break a strict consumer |
| [#2175](https://github.com/ewe-studios/ewe_platform/issues/2175) | low | Closed | `agent_specs` | Fixture catalog repair in merged change #2177. Five native configuration and six bootstrap checks pass. | Native key diagnostic test requires a local model in the remote-only profile |
| [#2174](https://github.com/ewe-studios/ewe_platform/issues/2174) | low | Closed | `agent_specs` | Guard fix in merged change #2177. Prepared upstream paths are excluded. The linked host remains checked. | The runtime ownership guard scans the prepared Firecracker submodule |
| [#2183](https://github.com/ewe-studios/ewe_platform/issues/2183) | low | Closed | `agent_specs` | The stale clock allowlist repair passes on the guard topic in merged change #2177. | Clock parameter guard retains a stale environment example entry |
| [#2193](https://github.com/ewe-studios/ewe_platform/issues/2193) | low | Closed | `agent_specs` | Pinned Rust formatter repair verified in merged change #2177. | Deployment platform imports fail pinned CI formatting |
| [#2196](https://github.com/ewe-studios/ewe_platform/issues/2196) | medium | Closed | `agent_specs` | Closed after the reservation and rollback checks merged in #2291. The Worker fixture and 30 native tests pass. | AgentRPC Worker create can leave a stale name reservation and hide storage errors |
| [#2197](https://github.com/ewe-studios/ewe_platform/issues/2197) | low | Closed | `agent_specs` | Closed after index metadata validation merged in #2291. Twenty native tests and the pinned Worker database fixture pass. | AgentRPC Worker migration ignores schema metadata decoding errors |
### Hosted streams and connections

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#1517](https://github.com/ewe-studios/ewe_platform/issues/1517) | high | Closed | `agent_specs` | GitHub closed this issue. See the report for its disposition. | sandbox-cloudflare: e2e_cf_json_unary fails on master with a non-JSON answer |
| [#1559](https://github.com/ewe-studios/ewe_platform/issues/1559) | high | Closed | `agent_specs` | GitHub closed this issue. See the report for its disposition. | Cloudflare product stream test times out during the sandbox proof |
| [#866](https://github.com/ewe-studios/ewe_platform/issues/866) | medium | Open | `agent_specs` | All five Linux suites pass. The transport wake race still needs a targeted check. | HTTP/1.1 streaming path loses a wake: frames wait while the connection stays parked |
| [#989](https://github.com/ewe-studios/ewe_platform/issues/989) | low | Closed | `agent_specs` | Closed on master | foundation_connectrpc: the router treats request_url.url as a path and answers an empty 404 |
| [#1564](https://github.com/ewe-studios/ewe_platform/issues/1564) | medium | Closed | `agent_specs` | Verified unary transport cancellation on master through #2169. Accepted background work is separate. | Stop pending ConnectRPC unary calls when the caller cancels |
| [#890](https://github.com/ewe-studios/ewe_platform/issues/890) | medium | Closed | `agent_specs` | GitHub closed the issue. See the linked report for its disposition. | foundation_sandbox: the port client send and send_sse methods return unsupported |
| [#888](https://github.com/ewe-studios/ewe_platform/issues/888) | medium | Closed | `agent_specs` | GitHub closed the issue. See the linked report for its disposition. | foundation_sandbox: the internal ContainerService cannot feed or signal a remote command |

### Worker deployment and routes

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#2167](https://github.com/ewe-studios/ewe_platform/issues/2167) | high | Open | `agent_specs` | Authority handoff is on master through #2172. The integration branch passes two local named route tests. Two approved hosted sign-ins remain. | Pass the verified Access principal to named Cloudflare workload handlers |
| [#1784](https://github.com/ewe-studios/ewe_platform/issues/1784) | high | Open | `agent_specs` | The integration branch verifies local named host and Worker build paths. Hosted acceptance needs two approved Access identities. | Connect named sandbox deploy to Cloudflare workload formats |
| [#1881](https://github.com/ewe-studios/ewe_platform/issues/1881) | medium | Open | `agent_specs` | Route tests pass. [Task 05](../sandbox-agent-closure/tasks/05-cloudflare/task.md#hosted-ownership-check-for-issues-2167-1784-and-1881) requires the hosted two-owner check. | Handle initial Workers route propagation after named deployment |
| [#1847](https://github.com/ewe-studios/ewe_platform/issues/1847) | high | Closed | `agent_specs` | GitHub closed the issue. See the linked report for its disposition. | Order Worker publication cleanup after the receipt settles |
| [#1937](https://github.com/ewe-studios/ewe_platform/issues/1937) | medium | Closed | `agent_specs` | Closed on master | Report the registry stage when a Cloudflare image push times out |
| [#1659](https://github.com/ewe-studios/ewe_platform/issues/1659) | low | Closed | `agent_specs` | Closed on master | Two-agent demo can call Create before its control socket accepts requests |
| [#1647](https://github.com/ewe-studios/ewe_platform/issues/1647) | low | Closed | `agent_specs` | Closed on master | The Cloudflare demo buffers a control error before applying its limit |
| [#1482](https://github.com/ewe-studios/ewe_platform/issues/1482) | medium | Closed | `agent_specs` | Closed as obsolete | The persistent Cloudflare demo has no scheduled probe |
| [#1266](https://github.com/ewe-studios/ewe_platform/issues/1266) | medium | Closed | `agent_specs` | Closed on master | cf-sandbox-demo: mise run deploy ignores EWE_DEMO_NAME and overwrites the persistent demo |
| [#997](https://github.com/ewe-studios/ewe_platform/issues/997) | medium | Closed | `agent_specs` | [Operator command flow](../../backends/foundation_sandbox/tests/images/import/cli_flow.rs) passes on macOS. The test on master uses fake Docker and a simulated guest. | foundation_deployment_platform: the CLI image flow test is missing |
| [#924](https://github.com/ewe-studios/ewe_platform/issues/924) | medium | Closed | `agent_specs` | GitHub closed the issue. See the linked report for its disposition. | foundation_sandbox: the provider id maps Docker and Cloudflare drivers to Firecracker |
| [#913](https://github.com/ewe-studios/ewe_platform/issues/913) | medium | Closed | `agent_specs` | Closed on master | spec77: the plans name ewe_deployables::cloudflare, which spec 70 deleted |

### Cloudflare builds and generation

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#524](https://github.com/ewe-studios/ewe_platform/issues/524) | low | Closed | `agent_specs` | Native Windows verified 155 generated files and all four generator tests. The repair is on master. GitHub closed the issue. | foundation_codegentools: generated Cloudflare types look stale on Windows |
| [#2125](https://github.com/ewe-studios/ewe_platform/issues/2125) | high | Closed | `agent_specs` | Closed on master | Fix the missing timer build error in the Cloudflare demo |
| [#1802](https://github.com/ewe-studios/ewe_platform/issues/1802) | low | Closed | `agent_specs` | Focused zones generation passes on master `f8b59f815`. Both generated hashes match. | Synchronize the generated Cloudflare public import order |
| [#1702](https://github.com/ewe-studios/ewe_platform/issues/1702) | medium | Closed | `agent_specs` | Focused zones check passes on master `f8b59f815`. Both generated hashes match and the typed patch remains at `zones/mod.rs:3528`. | Cloudflare generation removes the typed DNS patch |
| [#1695](https://github.com/ewe-studios/ewe_platform/issues/1695) | medium | Closed | `agent_specs` | Closed on master | Generate a usable Cloudflare DNS batch patch item |
| [#1656](https://github.com/ewe-studios/ewe_platform/issues/1656) | low | Closed | `agent_specs` | GitHub closed the issue. See the linked report for its disposition. | Focused macOS sandbox tests report unused Cloudflare helpers |
| [#1632](https://github.com/ewe-studios/ewe_platform/issues/1632) | low | Closed | `agent_specs` | GitHub closed this issue. See the report for its disposition. | Remove WebAssembly warnings surfaced by the sandbox Worker build |
| [#1628](https://github.com/ewe-studios/ewe_platform/issues/1628) | medium | Closed | `agent_specs` | GitHub closed the issue. See the linked report for its disposition. | Standalone Cloudflare examples use a missing Cargo profile |
| [#1573](https://github.com/ewe-studios/ewe_platform/issues/1573) | medium | Closed | `agent_specs` | GitHub closed the issue. See the linked report for its disposition. | Gate Cloudflare test helpers by their sandbox consumers |
| [#961](https://github.com/ewe-studios/ewe_platform/issues/961) | low | Closed | `agent_specs` | Closed on master | ci: the sandbox-cloudflare job may need more than 60 minutes |
| [#960](https://github.com/ewe-studios/ewe_platform/issues/960) | low | Closed | `agent_specs` | Draft test compiles | foundation_sandbox: the product PID 1 test depends on /bin/ps, which ubuntu:24.04 may omit |
| [#959](https://github.com/ewe-studios/ewe_platform/issues/959) | low | Closed | `agent_specs` | GitHub closed the issue. See the linked report for its disposition. | foundation_sandbox: the product donor check uses the image layer, not docker export |

### Cloudflare capabilities

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#952](https://github.com/ewe-studios/ewe_platform/issues/952) | low | Open | `sandbox-cloudflare` | `sandbox-cloudflare` owns this approved capability check. | Cloudflare product: one image for each container class is not supported |
| [#953](https://github.com/ewe-studios/ewe_platform/issues/953) | low | Open | `sandbox-cloudflare` | `sandbox-cloudflare` owns this approved capability check. | Cloudflare product: an exec with a terminal (pty) is not supported |
| [#954](https://github.com/ewe-studios/ewe_platform/issues/954) | low | Open | `sandbox-cloudflare` | `sandbox-cloudflare` owns this approved capability check. | Cloudflare product: a caller cannot fetch a TCP port inside a sandbox |
| [#955](https://github.com/ewe-studios/ewe_platform/issues/955) | low | Open | `sandbox-cloudflare` | `sandbox-cloudflare` owns this approved capability check. | Cloudflare product: container snapshots are not supported |
| [#956](https://github.com/ewe-studios/ewe_platform/issues/956) | low | Open | `sandbox-cloudflare` | `sandbox-cloudflare` owns this approved capability check. | Cloudflare product: an outbound HTTP allow list is not supported |
| [#957](https://github.com/ewe-studios/ewe_platform/issues/957) | low | Open | `sandbox-cloudflare` | `sandbox-cloudflare` owns this approved capability check. | Cloudflare product: bucket mounts and directory backups are not supported |

### Key services and cloud dependencies

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#2279](https://github.com/ewe-studios/ewe_platform/issues/2279) | medium | Closed | `agent_specs` | Exact master ff0e58a2 passes the pinned provider model check and 11 AWS fake-provider tests of rollback, cleanup, and replay. | AWS key service test cleanup stops before the second key |
| [#2278](https://github.com/ewe-studios/ewe_platform/issues/2278) | medium | Open | `agent_specs` | Offline recovery passes on [the candidate](https://github.com/ewe-studios/ewe_platform/commit/757baa338). Await merge of #2544. | Live key service tests discard retained cleanup state after failure |
| [#2281](https://github.com/ewe-studios/ewe_platform/issues/2281) | medium | Closed | `agent_specs` | Exact master ff0e58a2 passes 11 AWS tests, including lost creation replies, failed state writes, and known-key rollback. | AWS key test deployment can lose ownership after partial creation |
| [#2283](https://github.com/ewe-studios/ewe_platform/issues/2283) | low | Open | `agent_specs` | The [candidate formatter fix](https://github.com/ewe-studios/ewe_platform/commit/fea285c4e) sorts the Worker storage imports. The original five files pass. Await [#2544](https://github.com/ewe-studios/ewe_platform/pull/2544) and master verification. Earlier checkpoint · Pin the formatter for five database and native filesystem files. Keep open until master verification. | Pinned formatter rejects database and native filesystem files |
| [#1592](https://github.com/ewe-studios/ewe_platform/issues/1592) | medium | Closed | `agent_specs` | GitHub closed the issue. See the linked report for its disposition. | Windows checkout changes vendored Cloud KMS protocol hashes |
| [#1586](https://github.com/ewe-studios/ewe_platform/issues/1586) | high | Closed | `agent_specs` | GitHub closed the issue. See the linked report for its disposition. | Shared Cloud KMS bindings create a package publishing cycle |
| [#1582](https://github.com/ewe-studios/ewe_platform/issues/1582) | high | Closed | `agent_specs` | Closed on master | Live Google key creation omits the cryptoKeys collection path |
| [#1499](https://github.com/ewe-studios/ewe_platform/issues/1499) | medium | Closed | `agent_specs` | GitHub closed the issue. See the linked report for its disposition. | foundation_gcp_kms proto_manifest test fails on Windows |
| [#1487](https://github.com/ewe-studios/ewe_platform/issues/1487) | low | Closed | `agent_specs` | Closed on master | The localgcp provider cannot run two deployments in one process |
| [#1485](https://github.com/ewe-studios/ewe_platform/issues/1485) | medium | Closed | `agent_specs` | Closed on master | foundation_deployment and foundation_gcp_kms are absent from the CI matrix |
| [#1484](https://github.com/ewe-studios/ewe_platform/issues/1484) | medium | Closed | `agent_specs` | Exact master ff0e58a2 passes four backend and 12 native credential selection tests with test inputs. | The AWS and GCP KMS backends read credentials from global variables |
| [#1577](https://github.com/ewe-studios/ewe_platform/issues/1577) | medium | Closed | `agent_specs` | Exact master ff0e58a2 passes all 20 native streaming tests, including IPv4 and bracketed IPv6 authorities. | Format IPv6 literals in native HTTP/2 requests |
| [#1483](https://github.com/ewe-studios/ewe_platform/issues/1483) | medium | Closed | `agent_specs` | Exact master ff0e58a2 passes five selector and six resource lifecycle checks. One typed provider owns cleanup. | foundation-ci live-kms duplicates the KMS test-resource deployment |
| [#2133](https://github.com/ewe-studios/ewe_platform/issues/2133) | medium | Closed | `agent_specs` | Exact master ff0e58a2 passes selection, missing credentials, and explicit opt-in checks before provisioning. | Manual live KMS task provisions keys before selecting disabled tests |
| [#2136](https://github.com/ewe-studios/ewe_platform/issues/2136) | medium | Closed | `agent_specs` | Closed on master | Keep the runtime release fixture key at the test boundary |
| [#1122](https://github.com/ewe-studios/ewe_platform/issues/1122) | medium | Closed | `agent_specs` | Exact master ff0e58a2 passes five secure transport cases and the emulator regression. Live gRPC proof remains #2362. | Cloud KMS gRPC path: H2Transport is h2c only, so the real Cloud KMS endpoint (TLS) is unreachable |
| [#1119](https://github.com/ewe-studios/ewe_platform/issues/1119) | low | Closed | `agent_specs` | GitHub closed the issue. See the linked report for its disposition. | Spec 92 feature 03: the task table names GenerateDataKey and ScheduleKeyDeletion, which Cloud KMS v1 does not define |
| [#1117](https://github.com/ewe-studios/ewe_platform/issues/1117) | low | Open | `agent_specs` | The local emulator test passes on version 0.6.0. The upstream report awaits permission for external publication. | localgcp Cloud KMS: Encrypt ignores additional_authenticated_data and Decrypt returns garbage instead of an error for a wrong key |
| [#1114](https://github.com/ewe-studios/ewe_platform/issues/1114) | low | Closed | `agent_specs` | Closed as obsolete. #2268 removes the old command-line teardown. Exact master ff0e58a2 passes three typed Google Cloud cleanup tests. | live-kms teardown fails on a transient GCP error right after the billing link |
| [#1110](https://github.com/ewe-studios/ewe_platform/issues/1110) | medium | Open | `agent_specs` | The historical OrbStack report remains open. Use the approved Kiri runtime for new Mac checks. | foundation_deployment_docker: the Docker probe cannot reach the OrbStack daemon that the CLI reaches |
| [#1901](https://github.com/ewe-studios/ewe_platform/issues/1901) | medium | Closed | `agent_specs` | GitHub closed the issue. See the linked report for its disposition. | Declare secret as a required feature for native KMS test targets |

## host_specs

Dark Tower boots both guest types and verifies firmware repair. Three startup tests pass for #1707.

The master evidence closes #1704, #1705, and #1707. The staged Arm64 package passes checksum and firmware checks. The owner accepts the Debian Arm64 nested boot on Apple M5. The staged GNU Arm64 archive boots both drivers. Hosted signed release checks remain open.

### Operator and release packages

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#2226](https://github.com/ewe-studios/ewe_platform/issues/2226) | high | Closed | `host_specs` | On unchanged master `c090346bc`, full Android all-targets Clippy passes with `no-default-features --features android,testing`. All three Worker REST tests pass without `multi`, and all three binding tests pass with `multi`. CI allows the existing warning debt under #441, including the `Instant::now` test timer. | Gate Worker AI binding tests behind provider feature support |
| [#2006](https://github.com/ewe-studios/ewe_platform/issues/2006) | high | Closed | `host_specs` | Closed on master after the nested Firecracker lock and product graph were verified. The product uses the versioned ext4-view dependency and no local patch. A later full check stops on the unrelated UI example lock. | Plan job fails on the nested sandbox_firecracker_host lockfile |
| [#2120](https://github.com/ewe-studios/ewe_platform/issues/2120) | high | Closed | `host_specs` | Completed after the package smoke included Cloudflare administration. Current staged release gates remain separate. | Include Cloudflare administration in the sandbox package smoke check |
| [#2118](https://github.com/ewe-studios/ewe_platform/issues/2118) | high | Closed | `host_specs` | Completed after the release gate accepts the canonical guest asset. | Accept the canonical sandbox guest asset in the signed release gate |
| [#2116](https://github.com/ewe-studios/ewe_platform/issues/2116) | low | Closed | `host_specs` | Completed after the Dark Tower probe reports 1024 virtual processors and preserves the configured scheduling limit. | Report the native libkrun virtual processor limit on Linux |
| [#2102](https://github.com/ewe-studios/ewe_platform/issues/2102) | high | Closed | `host_specs` | Closed after 8 release-tool and 9 signing-script fixture checks on matching master inputs. Stable publication remains separate. | Keep Sandbox releases private until signature verification passes |
| [#2076](https://github.com/ewe-studios/ewe_platform/issues/2076) | high | Closed | `host_specs` | The [tagged production run](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875) builds all seven catalog entries. The [public release](https://github.com/ewe-studios/ewe_platform/releases/tag/agent_sandbox-v0.0.10) passes signature, checksum, version 6 catalog, and Worker archive verification. Public macOS installation and hosted Firecracker boot pass. Earlier checkpoint · Run [49345326158](https://github.com/ewe-studios/ewe_platform/actions/runs/49345326158) passes package and native preset builds, assembles a version 3 catalog, and passes hosted installed-artifact boot. The exact version 6 producer fixture passes 1/1 with seven synthetic preset rows. The release installer suite passes 7/7 after fixing accepted test sockets to use blocking reads. These are fixture checks only. Real source-matched registry inputs, version 6 catalog generation, and installation remain unverified. | Hosted preset catalog and worker archive do not match the version 6 catalog contract |
| [#2421](https://github.com/ewe-studios/ewe_platform/issues/2421) | medium | Closed | `host_specs` | Fixed in [9e5786d0e](https://github.com/ewe-studios/ewe_platform/commit/9e5786d0e). Focused and full release installer tests pass. | Fix release installer fixture socket mode |
| [#2058](https://github.com/ewe-studios/ewe_platform/issues/2058) | low | Closed | `host_specs` | Draft dependency graph passed | Windows operator profile reports libloading as an unused dependency |
| [#1848](https://github.com/ewe-studios/ewe_platform/issues/1848) | low | Closed | `host_specs` | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/1848#issuecomment-7663928142) | Expose the installed sandbox operator version |
| [#1845](https://github.com/ewe-studios/ewe_platform/issues/1845) | high | Closed | `host_specs` | Staged package and Arm64 boot pass | Install the required LLVM linker for static sandbox packages |
| [#1842](https://github.com/ewe-studios/ewe_platform/issues/1842) | high | Closed | `host_specs` | Staged package and Arm64 boot pass | Supply Linux UAPI headers for the static sandbox release operator |
| [#1840](https://github.com/ewe-studios/ewe_platform/issues/1840) | medium | Closed | `host_specs` | [Linux installation and guest reply](https://github.com/ewe-studios/ewe-sandbox/actions/runs/49704645862) pass. | Public Sandbox Pages installer still serves the old sample-script path |
| [#1828](https://github.com/ewe-studios/ewe_platform/issues/1828) | high | Closed | `sandbox-recovery` | Closed after exact-master Linux AMD64 diagnosis and guest boot. A signed fixture proves the private transitive dependency loads by absolute path, fails on a missing sibling, and repairs offline. [Task 01 evidence](../../.workbenches/sandbox-agent-closure/tasks/01-private-libkrun/task.md#dark-tower-shared-runtime-verification) | Use the trusted private libkrun library directory during the host probe |
| [#1666](https://github.com/ewe-studios/ewe_platform/issues/1666) | medium | Closed | `host_specs` | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/1666#issuecomment-7663539915) | Released v0.0.8 guest rejects Sandboxfile ADD |
| [#1665](https://github.com/ewe-studios/ewe_platform/issues/1665) | medium | Closed | `host_specs` | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/1665#issuecomment-7663539176) | Let automated sandbox installs authenticate release metadata |
| [#1663](https://github.com/ewe-studios/ewe_platform/issues/1663) | low | Closed | `host_specs` | Unused helper absent | Firecracker build reports an unused network error helper |
| [#1660](https://github.com/ewe-studios/ewe_platform/issues/1660) | low | Closed | `host_specs` | Exact master installer profile passes. | Gate the SandboxHost CLI import for macOS installer builds |
| [#1701](https://github.com/ewe-studios/ewe_platform/issues/1701) | low | Closed | `host_specs` | Exact master native host profile passes. | Gate the sandbox host import by its command users |

### Firecracker startup and recovery

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#1598](https://github.com/ewe-studios/ewe_platform/issues/1598) | unspecified | Closed | `host_specs` | The [tagged release](https://github.com/ewe-studios/ewe_platform/releases/tag/agent_sandbox-v0.0.10) includes the linked host. The [installed Firecracker boot](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875/job/153053413688) passes and the guest answers the local capability request. Earlier checkpoint · Local linked boot passed | Build a self-contained sandbox host with vendored Firecracker source |
| [#1580](https://github.com/ewe-studios/ewe_platform/issues/1580) | low | Closed | `sandbox-recovery` | Dark Tower and hosted AMD64 pass the named restart test, including recovery of two guests. | Firecracker cannot reattach an existing guest after a daemon restart |
| [#1430](https://github.com/ewe-studios/ewe_platform/issues/1430) | medium | Closed | `host_specs` | Linked route supersedes helper | foundation_sandbox: the test host cannot find the agent-fc-net binary |
| [#981](https://github.com/ewe-studios/ewe_platform/issues/981) | low | Closed | `host_specs` | [Named kernels](https://github.com/ewe-studios/ewe_platform/commit/56cac7fd5) pass all nine Linux checks, including the pinned default and changed cache rejection. | foundation_sandbox: the kernel name resolves only the pinned Firecracker name |
| [#1792](https://github.com/ewe-studios/ewe_platform/issues/1792) | medium | Closed | `host_specs` | The [runner prerequisite fix](https://github.com/ewe-studios/ewe_platform/commit/c9be94f63) selects Ubuntu 24.04 and separate Linux header inputs. Tagged package builds pass on [x86-64](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875/job/152979769920) and [Arm64](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875/job/152979769884). Earlier checkpoint · Historical package passed | Keep the Firecracker demo build usable when a runner has no Ubuntu package sources |
| [#1686](https://github.com/ewe-studios/ewe_platform/issues/1686) | medium | Open | `host_specs` | Rule present; hosted replay pending | Keep KVM permissions during the hosted sandbox agent demo build |
| [#1707](https://github.com/ewe-studios/ewe_platform/issues/1707) | high | Closed | `host_specs` | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/1707#issuecomment-7657764916) | Preserve durable sandbox state during the Firecracker startup sweep |
| [#2195](https://github.com/ewe-studios/ewe_platform/issues/2195) | high | Closed | `host_specs` | Master run [49144444898](https://github.com/ewe-studios/ewe_platform/actions/runs/49144444898) on `c090346bc` passes `firecracker::e2e::e2e_bad_listen_arg`; the test asserts the serial console contains the listener diagnostic. Tower's physical receipts also verify guest power-off and console output. | Keep Firecracker guest listener errors visible during startup |
| [#2204](https://github.com/ewe-studios/ewe_platform/issues/2204) | high | Closed | `host_specs` | Master run [49144444898](https://github.com/ewe-studios/ewe_platform/actions/runs/49144444898) passes `standalone_slave_log_level_controls_only_standard_error`, `e2e_bad_listen_arg`, and `e2e_command`. | Restore standalone slave debug and trace output before listener parsing |
| [#2199](https://github.com/ewe-studios/ewe_platform/issues/2199) | low | Closed | `host_specs` | The test comment links to the guide, the guide links to `e2e_bad_listen_arg`, and the guide index links the Firecracker test directory to the guide. Master run [49144444898](https://github.com/ewe-studios/ewe_platform/actions/runs/49144444898) passes the Linux KVM test. | Link the Firecracker listener test to its usage guide |

### Enrollment and readiness

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#1704](https://github.com/ewe-studios/ewe_platform/issues/1704) | high | Closed | `host_specs` | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/1704#issuecomment-7657763123) | Issue sandbox invites while the service runs |
| [#1705](https://github.com/ewe-studios/ewe_platform/issues/1705) | high | Closed | `host_specs` | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/1705#issuecomment-7657764047) | Set the issuer key identifier on managed enrollment certificates |
| [#1594](https://github.com/ewe-studios/ewe_platform/issues/1594) | medium | Open | `host_specs` | Legacy gap confirmed | Legacy native enrollment helper omits the required nonce |
| [#1967](https://github.com/ewe-studios/ewe_platform/issues/1967) | low | Open | `host_specs` | Gap confirmed | Host credentials reuse the error-message size limit |
| [#1808](https://github.com/ewe-studios/ewe_platform/issues/1808) | medium | Open | `host_specs` | Check evidence | WireGuard Create stream can miss the ready guest update |
| [#1250](https://github.com/ewe-studios/ewe_platform/issues/1250) | medium | Open | `host_specs` | Two delayed wakes pass on Linux. A waiting custom source without wake support still polls immediately. | create_with_progress has no readiness, so the create stream waits on a timer |
| [#1794](https://github.com/ewe-studios/ewe_platform/issues/1794) | medium | Open | `host_specs` | Check evidence | Diagnose intermittent saved WireGuard probe timeout |

### WireGuard transport

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#2095](https://github.com/ewe-studios/ewe_platform/issues/2095) | low | Closed | `host_specs` | Draft profiles passed | foundation_wireguard reports unused native dependencies without features |
| [#1249](https://github.com/ewe-studios/ewe_platform/issues/1249) | low | Open | `host_specs` | Linux musl build passes. The automated tunnel check remains open. | foundation_nativeapis: the TUN data plane does not build for musl (ioctl request type) |
| [#529](https://github.com/ewe-studios/ewe_platform/issues/529) | medium | Open | `host_specs` | Native Windows failure reproduced | foundation_wireguard: does not compile on Windows (Unix-only fd and socket paths) |
| [#331](https://github.com/ewe-studios/ewe_platform/issues/331) | low | Closed | `host_specs` | [Merged import fix](https://github.com/ewe-studios/ewe_platform/commit/2d8637f568) gates all three Linux imports. The Mac data plane check passes. | foundation_wireguard dataplane_tests has unused imports on non-Linux hosts |
| [#225](https://github.com/ewe-studios/ewe_platform/issues/225) | low | Open | `host_specs` | Gap confirmed | wireguard poll timeouts are constants instead of configuration |
| [#224](https://github.com/ewe-studios/ewe_platform/issues/224) | low | Open | `host_specs` | Gap confirmed | wireguard RelayFrame encode panics on a payload over 2048 bytes |
| [#222](https://github.com/ewe-studios/ewe_platform/issues/222) | low | Open | `host_specs` | Warning absent on Mac | foundation_wireguard build reports an irrefutable if let warning in netio |
| [#115](https://github.com/ewe-studios/ewe_platform/issues/115) | medium | Open | `host_specs` | Partly fixed; gaps remain | foundation_wireguard + netstack: tunnel flapping, misrouting, dead endpoint discovery, socket lifetime, const limits |

### Host creation and builds

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#944](https://github.com/ewe-studios/ewe_platform/issues/944) | low | Closed | `host_specs` | Completed on master #2172. Dark Tower guest and Apple Silicon Kiri checks pass. | foundation_sandbox: DockerContainerOps::exec reports pid 0 and refuses signal |
| [#2154](https://github.com/ewe-studios/ewe_platform/issues/2154) | medium | Closed | `host_specs` | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/2154#issuecomment-7663574156) | Keep image verification metadata inside the native file boundary |
| [#2144](https://github.com/ewe-studios/ewe_platform/issues/2144) | high | Closed | `host_specs` | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/2144#issuecomment-7663573457) | Preserve guest-root path containment under Linux emulation |
| [#980](https://github.com/ewe-studios/ewe_platform/issues/980) | low | Closed | `host_specs` | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/980#issuecomment-7663928823) | foundation_sandbox: ImageStore::resolve does not re-check the root image digest |
| [#1736](https://github.com/ewe-studios/ewe_platform/issues/1736) | high | Closed | `host_specs` | Exact master `c090346bc` passes all 30 `cli,testing` Create tests, including all three reported cases. | macOS sandbox Create tests hang in the CLI profile |
| [#1629](https://github.com/ewe-studios/ewe_platform/issues/1629) | high | Closed | `host_specs` | Master package and CLI checks pass. Unrelated image import ordering remains outside this issue. | Malformed sandbox create arguments break dependent package builds |
| [#1626](https://github.com/ewe-studios/ewe_platform/issues/1626) | medium | Closed | `host_specs` | Both strict all-targets Clippy profiles pass on master and the integrated branch. | Sandbox Clippy fails in feature combinations without the CLI |
| [#1581](https://github.com/ewe-studios/ewe_platform/issues/1581) | high | Closed | `host_specs` | Seven strict Linux profiles and 16 focused tests pass on the reviewed topic. | Sandbox finite feature profiles expose strict Clippy failures |
| [#2128](https://github.com/ewe-studios/ewe_platform/issues/2128) | high | Closed | `host_specs` | Draft Clippy passed | Check the static libkrun archive request without a constant assertion |
| [#2129](https://github.com/ewe-studios/ewe_platform/issues/2129) | high | Closed | `host_specs` | Draft Clippy passed | Remove redundant must-use from the pinned sandbox image result |
| [#2130](https://github.com/ewe-studios/ewe_platform/issues/2130) | high | Closed | `host_specs` | Draft Clippy passed | Document the errors from the no-TLS HTTPS fallback methods |
| [#2131](https://github.com/ewe-studios/ewe_platform/issues/2131) | high | Closed | `host_specs` | The strict runner check passes on master `c090346bc` with `cli,libkrun-runner` and all targets. | Initialize the retained libkrun firmware handle |
| [#2132](https://github.com/ewe-studios/ewe_platform/issues/2132) | high | Closed | `host_specs` | Both Apple Silicon strict profiles pass. The dynamic private libkrun smoke test passes on Apple Silicon and Linux AMD64. | Restore strict lint checks for two sandbox CLI profiles |
| [#2134](https://github.com/ewe-studios/ewe_platform/issues/2134) | high | Closed | `host_specs` | Draft profile checks passed | Gate the guest download fixture by the image installer |
| [#2135](https://github.com/ewe-studios/ewe_platform/issues/2135) | high | Closed | `host_specs` | Draft physical verification passed | Lease the private writable disk for a jailed Firecracker image import |
| [#2137](https://github.com/ewe-studios/ewe_platform/issues/2137) | high | Closed | `host_specs` | Draft boundary check passed | Keep Cloudflare browser timeout construction out of the CLI boundary |
| [#2138](https://github.com/ewe-studios/ewe_platform/issues/2138) | low | Closed | `host_specs` | [Master](https://github.com/ewe-studios/ewe_platform/commit/8c1d9cbe6) passes the Windows GNU build, 31 native Windows tests and 12 Linux polling tests. | Keep the reactor out of the native VFS-only dependency graph |
| [#2139](https://github.com/ewe-studios/ewe_platform/issues/2139) | medium | Open | `host_specs` | Published issue reproduced | Published Linux Firecracker installer can stay running after success |
| [#1572](https://github.com/ewe-studios/ewe_platform/issues/1572) | medium | Closed | `host_specs` | Local dispatch passes on master. The signed release runs without a remote address. | Local sandbox run requires a remote address |

### Platform dependencies

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#447](https://github.com/ewe-studios/ewe_platform/issues/447) | high | Open | `host_specs` | The separate published graph clears the crypto-bigint advisory. The workspace and Linux AMD64 operator still report other advisories. Networking is #2365. | Dependencies: a stale rust-version makes the resolver hold back security fixes, so Dependabot fails on every run |
| [#2056](https://github.com/ewe-studios/ewe_platform/issues/2056) | low | Closed | `host_specs` | Draft Windows cross-check passed | Windows build reports an unused mut in the native staging directory helper |
| [#2057](https://github.com/ewe-studios/ewe_platform/issues/2057) | low | Closed | `host_specs` | Draft Windows cross-check passed | Windows build leaves ShutdownRequested unused in the HTTP server |
| [#1820](https://github.com/ewe-studios/ewe_platform/issues/1820) | low | Open | `host_specs` | Isolated targets in use | Investigate Cargo dependency metadata mismatches between shared target snapshots |
| [#1693](https://github.com/ewe-studios/ewe_platform/issues/1693) | medium | Closed | `host_specs` | Hosted and Tower checks passed | Install the Protocol Buffers compiler for Linux diagnostic tests |
| [#1588](https://github.com/ewe-studios/ewe_platform/issues/1588) | medium | Closed | `host_specs` | Exact master installer profile passes with `--no-default-features --features default,docker-tests`. | Installer Linux test helpers fail the strict lint gate |

## tower_checks

Task 02 master verification closes #2260. Continue the assigned private runtime and emulation checks.

The earlier Mac test reproduces #1637 with 150,026,240 bytes. A fresh two-mebibyte control succeeds. The failure offset varies.

The #1637 record retains the original controls.

### Active release and storage follow-ups

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#2275](https://github.com/ewe-studios/ewe_platform/issues/2275) | low | Closed | `tower_checks` | Closed on master after commit `65a3b1012` updated five relative paths to existing examples. | Repair spec 77 links to sandbox examples |
| [#2234](https://github.com/ewe-studios/ewe_platform/issues/2234) | high | Closed | `tower_checks` | Master run [49144444898](https://github.com/ewe-studios/ewe_platform/actions/runs/49144444898) passes the 15-test Linux importer suite and explicit release-layer compile check. | Linux release Python importer calls removed layer_reader |
| [#2260](https://github.com/ewe-studios/ewe_platform/issues/2260) | high | Closed | `tower_checks` | Closed after Task 02 master acceptance. The async importer retains the 15 importer and seven registry test receipts. | Keep the sandbox image importer async at the disk builder boundary |
| [#2145](https://github.com/ewe-studios/ewe_platform/issues/2145) | high | Closed | `tower_checks` | Tower verified the exact hosted package and static resolver test on Arch Linux with glibc 2.44. See [worker evidence](../sandbox-agent-closure/workers/import_1637/progress.md#arch-packaged-operator-and-resolver-verification-on-14-december-2026). | Staged AMD64 operator crashes in host name resolution on Arch Linux |
| [#2146](https://github.com/ewe-studios/ewe_platform/issues/2146) | high | Closed | `tower_checks` | Master #2157 accepts the archive root. The signed installer and packaged guest boot pass in run [49106191533](https://github.com/ewe-studios/ewe_platform/actions/runs/49106191533). | Sandbox installer rejects the packaged archive root directory |
| [#2168](https://github.com/ewe-studios/ewe_platform/issues/2168) | low | Closed | `tower_checks` | Commit [`04818cba3`](https://github.com/ewe-studios/ewe_platform/commit/04818cba3) fixes output placement. Relative and absolute context tests pass. Master contains the fix. The macOS regression passes. | Sandboxfile export fails when the context differs from the working directory |
| [#2198](https://github.com/ewe-studios/ewe_platform/issues/2198) | low | Closed | `tower_checks` | Commit [`0242ad2e1`](https://github.com/ewe-studios/ewe_platform/commit/0242ad2e1) adds the configured receipt limit. Focused and image store tests pass. Master contains the fix. The macOS regression passes. | Configure the image verification receipt size limit |
| [#2141](https://github.com/ewe-studios/ewe_platform/issues/2141) | medium | Closed | `tower_checks` | Completed on master #2172. Native macOS, Linux, and Windows each pass 41 checks. Measured peak is 128 KiB per operation. | Bound memory use in BlobDelta file operations |
| [#2194](https://github.com/ewe-studios/ewe_platform/issues/2194) | high | Closed | `tower_checks` | The protected-home workflow is on master. Replacement rehearsal [49106191533](https://github.com/ewe-studios/ewe_platform/actions/runs/49106191533) passes its plan and hosted boot. | Use a protected home in the privileged sandbox release proof |

### Image import and storage

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#1637](https://github.com/ewe-studios/ewe_platform/issues/1637) | high | Closed | `tower_checks` | Draft package verification passed | Native libkrun image tar import times out during transfer |
| [#1685](https://github.com/ewe-studios/ewe_platform/issues/1685) | medium | Closed | `tower_checks` | Closed after native cold build and cleanup | Profile the slow Sandboxfile import of a local Docker image |
| [#1799](https://github.com/ewe-studios/ewe_platform/issues/1799) | medium | Open | `tower_checks` | Queued | Measure slow macOS image commit fallback on external HFS Plus |
| [#2218](https://github.com/ewe-studios/ewe_platform/issues/2218) | medium | Closed | `tower_checks` | Master run [49144444898](https://github.com/ewe-studios/ewe_platform/actions/runs/49144444898) passes 15 importer tests, including signed and invalid timestamp cases. | ext4-view rejects valid pre-epoch inode timestamps during image verification |
| [#2228](https://github.com/ewe-studios/ewe_platform/issues/2228) | low | Closed | `tower_checks` | Master run [49144444898](https://github.com/ewe-studios/ewe_platform/actions/runs/49144444898) passes all 7 registry tests with the 16 MiB cache fixtures. | Bound registry blob cache tests to a small disk image |
| [#999](https://github.com/ewe-studios/ewe_platform/issues/999) | low | Closed | `tower_checks` | Formatter setup documented | foundation_sandbox: a real image import needs mkfs.ext4, which a macOS host lacks |
| [#998](https://github.com/ewe-studios/ewe_platform/issues/998) | low | Closed | `tower_checks` | Fix verified | foundation_sandbox: ImageSource::Alpine accepts only two pinned versions |
| [#995](https://github.com/ewe-studios/ewe_platform/issues/995) | medium | Closed | `tower_checks` | Key contract verified | foundation_sandbox: the image key derivation differs between feature 12 and the code |
| [#979](https://github.com/ewe-studios/ewe_platform/issues/979) | low | Closed | `tower_checks` | Closed on master | foundation_sandbox: create_blank borrows the artifact idle timeout for mkfs |
| [#855](https://github.com/ewe-studios/ewe_platform/issues/855) | low | Closed | `tower_checks` | Stream example updated | spec 77 feature 03: the download example points at a curl caller |
| [#854](https://github.com/ewe-studios/ewe_platform/issues/854) | low | Closed | `tower_checks` | Closed on master | sandbox: HostFs has no set_mode or remove_file for the artifact unpack |

### Image builds and nested guests

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#1631](https://github.com/ewe-studios/ewe_platform/issues/1631) | medium | Closed | `tower_checks` | Draft native verification passed | Metadata-only Sandboxfile builds require a runnable VM driver |
| [#1016](https://github.com/ewe-studios/ewe_platform/issues/1016) | low | Closed | `tower_checks` | Draft Linux and Mac tests passed | foundation_sandbox: the build cache eviction uses wall time |
| [#1015](https://github.com/ewe-studios/ewe_platform/issues/1015) | low | Closed | `tower_checks` | Draft cancellation tests passed | foundation_sandbox: dropping a BuildStream cancels only between steps |
| [#1014](https://github.com/ewe-studios/ewe_platform/issues/1014) | low | Closed | `tower_checks` | Verified error format | foundation_sandbox: the build errors carry the line only as an attachment |
| [#1616](https://github.com/ewe-studios/ewe_platform/issues/1616) | medium | Closed | `tower_checks` | [Closed as retired](https://github.com/ewe-studios/ewe_platform/issues/1616#issuecomment-7663540591) | Nested host image selects x86-64 artifacts on ARM64 |
| [#1667](https://github.com/ewe-studios/ewe_platform/issues/1667) | medium | Closed | `tower_checks` | [Closed as retired](https://github.com/ewe-studios/ewe_platform/issues/1667#issuecomment-7663541226) | Nested sandbox acceptance times out starting the parent container |

## Post-#2291 intake

This section preserves the intake group. The GitHub states are current as of 15 December 2026. Pull request #2291 is merged and is not an issue row.
Issue #2295 is outside this sandbox and dependency handoff.

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#2286](https://github.com/ewe-studios/ewe_platform/issues/2286) | low | Open | `agent_specs` | The [reactor fix](https://github.com/ewe-studios/ewe_platform/commit/1422e3ed4) passes the pinned package check. Await merge of #2544. | Pinned formatter rejects the reactor completion match |
| [#2287](https://github.com/ewe-studios/ewe_platform/issues/2287) | medium | Closed | `agent_specs` | Linux passes stored, explicit and missing command checks. | Use the image manifest command when sandbox run omits a program |
| [#2288](https://github.com/ewe-studios/ewe_platform/issues/2288) | high | Closed | `tower_checks` | Both disk packages are published and verified from the approved source. Clean offline consumer checks pass. | Sandbox Cargo package needs a public disk builder and signed timestamp reader |
| [#2289](https://github.com/ewe-studios/ewe_platform/issues/2289) | high | Closed | `agent_specs` | The package compatibility issue is closed in GitHub. | Published dependencies lack APIs required by task and WireGuard packages |
| [#2290](https://github.com/ewe-studios/ewe_platform/issues/2290) | high | Closed | `agent_specs` | The package test-dependency issue is closed in GitHub. | Unavailable versioned test dependencies block sandbox dependency packaging |
| [#2292](https://github.com/ewe-studios/ewe_platform/issues/2292) | low | Closed | `agent_specs` | Release locks select Serde 1.0.230. The stable dry run passes. See #2581 for nested fixtures. | Release lockfiles pin withdrawn Serde 1.0.229 packages |
| [#2293](https://github.com/ewe-studios/ewe_platform/issues/2293) | low | Closed | `agent_specs` | The registry package check and 12 key management tests pass. | AWS deployment package needs the published state reservation API |
| [#2294](https://github.com/ewe-studios/ewe_platform/issues/2294) | low | Closed | `agent_specs` | The original macOS test and all six provider tests pass at the merged fixture revision. | Sandbox provider fixture rejects virtual CPU count before root validation |
| [#2296](https://github.com/ewe-studios/ewe_platform/issues/2296) | medium | Closed | `agent_specs` | [Registry evidence](../sandbox-agent-closure/workers/agent_specs/progress.md) and package verification pass. | Foundation core requires context APIs absent from the registry release |
| [#2297](https://github.com/ewe-studios/ewe_platform/issues/2297) | medium | Closed | `agent_specs` | [Registry evidence](../sandbox-agent-closure/workers/agent_specs/progress.md) and package verification pass. | Task discovery consumer fails to resolve the signal task trait |
| [#2298](https://github.com/ewe-studios/ewe_platform/issues/2298) | medium | Closed | `agent_specs` | [Registry evidence](../sandbox-agent-closure/workers/agent_specs/progress.md) and package verification pass. | Native API registry package needs a Reactor built with the same Core version |
| [#2299](https://github.com/ewe-studios/ewe_platform/issues/2299) | medium | Closed | `agent_specs` | [Registry evidence](../sandbox-agent-closure/workers/agent_specs/progress.md) and package verification pass. | Virtual filesystem package needs the same Context version as Native APIs |
| [#2300](https://github.com/ewe-studios/ewe_platform/issues/2300) | medium | Closed | `agent_specs` | [Registry evidence](../sandbox-agent-closure/workers/agent_specs/progress.md) and package verification pass. | ConnectRPC release needs its generator built with Prost 0.14 |
| [#2301](https://github.com/ewe-studios/ewe_platform/issues/2301) | medium | Open | `agent_specs` | `agent_specs` owns the Cloudflare package compatibility check. | Cloudflare deployment package needs the remaining generated client versions |
| [#2302](https://github.com/ewe-studios/ewe_platform/issues/2302) | medium | Closed | `agent_specs` | [Registry evidence](../sandbox-agent-closure/workers/agent_specs/progress.md) and package verification pass. | ConnectRPC registry verification needs matching HTTP and network transport types |
| [#2303](https://github.com/ewe-studios/ewe_platform/issues/2303) | medium | Closed | `agent_specs` | [Registry evidence](../sandbox-agent-closure/workers/agent_specs/progress.md) and package verification pass. | HTTP registry package needs matching I/O gate connection and readiness types |
| [#2304](https://github.com/ewe-studios/ewe_platform/issues/2304) | medium | Closed | `agent_specs` | [Registry evidence](../sandbox-agent-closure/workers/agent_specs/progress.md) and package verification pass. | Generated Cloudflare clients need Deployment with the matching NetIO types |
| [#2305](https://github.com/ewe-studios/ewe_platform/issues/2305) | medium | Closed | `tower_checks` | Closed on master `673cf2719`; a newer package with an unsupported firmware ABI no longer blocks an older compatible package. | Skip incompatible libkrun firmware ABI during upgrade selection |
| [#2306](https://github.com/ewe-studios/ewe_platform/issues/2306) | medium | Closed | `agent_specs` | [Registry evidence](../sandbox-agent-closure/workers/agent_specs/progress.md) and package verification pass. | ConnectRPC auth adapter needs authentication built with matching NetIO |
| [#2307](https://github.com/ewe-studios/ewe_platform/issues/2307) | medium | Closed | `agent_specs` | [Registry evidence](../sandbox-agent-closure/workers/agent_specs/progress.md) and package verification pass. | API common registry helpers need the same NetIO version as generated clients |
| [#2308](https://github.com/ewe-studios/ewe_platform/issues/2308) | medium | Closed | `agent_specs` | [Registry evidence](../sandbox-agent-closure/workers/agent_specs/progress.md) and package verification pass. | Authentication package needs storage built with the same Context version |
| [#2309](https://github.com/ewe-studios/ewe_platform/issues/2309) | high | Closed | `agent_specs` | The Cloudflare package compatibility issue is closed in GitHub. | Cloudflare generated clients need a compatible version line for new NetIO types |
| [#2310](https://github.com/ewe-studios/ewe_platform/issues/2310) | high | Closed | `agent_specs` | The Tasks package compatibility issue is closed in GitHub. | Tasks 0.1.2 changes the public Context type under an existing caret pin |
| [#2311](https://github.com/ewe-studios/ewe_platform/issues/2311) | medium | Closed | `agent_specs` | The registry withdrew 0.1.1. The [strict reader](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#catalog-registry-on-16-december-2026) ships as 0.2.0. | Sandbox catalog 0.1.1 changes legacy catalog decoding under the same caret line |
| [#2320](https://github.com/ewe-studios/ewe_platform/issues/2320) | high | Closed | `agent_specs` | WireGuard 0.0.12 publication, the integrated operator pin, and the registry-backed Sandbox 0.0.10 package are verified. | Sandbox operator package needs WireGuard with matching NetIO traits |
| [#2314](https://github.com/ewe-studios/ewe_platform/issues/2314) | high | Closed | `tower_checks` | Exact master `ff0e58a2` resolves the versioned dependency and linked metadata. | Duplicate ext4-view patch blocks linked Firecracker dependency resolution |
| [#2317](https://github.com/ewe-studios/ewe_platform/issues/2317) | high | Closed | `host_specs` | GitHub now reports this issue closed. Earlier checkpoint · Both integration locks select the published authentication upgrades and crypto-bigint 0.7.12. Master verification and the integration audit remain pending. | Update the elliptic curve dependencies that retain crypto-bigint 0.5.5 in both sandbox graphs |
| [#2319](https://github.com/ewe-studios/ewe_platform/issues/2319) | high | Closed | `tower_checks` | The linked Firecracker patch issue is closed in GitHub. | Remove the duplicate ext4-view patch in the linked Firecracker manifest |

### Guest control and execution

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#1498](https://github.com/ewe-studios/ewe_platform/issues/1498) | medium | Closed | `tower_checks` | Closed after native Linux parallel tests | foundation_sandbox: the serve and slave tests fail intermittently under the parallel CI test step |
| [#1137](https://github.com/ewe-studios/ewe_platform/issues/1137) | low | Closed | `tower_checks` | Closed after the exact master-equivalent QEMU run passed 74/74 slave tests with no skips. The descriptor-based fallback handles `openat2` returning `ENOSYS`; the named skip request applied only while the syscall path failed. Receipt is in the Tower worker record. | sandbox slave tests fail under emulation on a fixed 5 s call deadline |
| [#945](https://github.com/ewe-studios/ewe_platform/issues/945) | low | Closed | `tower_checks` | Master run [49144444898](https://github.com/ewe-studios/ewe_platform/actions/runs/49144444898) passes Docker acceptance and snapshot, fresh-inspect, stopped-state, paused-state, and daemon-error checks. | foundation_sandbox: DockerHandle::container() reports stale creation time and state |
| [#923](https://github.com/ewe-studios/ewe_platform/issues/923) | low | Closed | `tower_checks` | Draft grace tests passed | foundation_sandbox: the terminate grace is a fixed 1 second in two drivers |
| [#902](https://github.com/ewe-studios/ewe_platform/issues/902) | low | Closed | `tower_checks` | Pin contract verified | foundation_sandbox: SendStream uses unsafe pin projection with a safety comment about boxing |
| [#900](https://github.com/ewe-studios/ewe_platform/issues/900) | low | Closed | `tower_checks` | Draft ARM64 verification passed | foundation_sandbox: the slave ignores the timeout_ms of an exec request |
| [#891](https://github.com/ewe-studios/ewe_platform/issues/891) | low | Open | `tower_checks` | Signals use the request identifier. The first event still lacks it. | foundation_sandbox: ContainerControlService::exec rebuilds the Command and discards exec_id |
| [#884](https://github.com/ewe-studios/ewe_platform/issues/884) | low | Closed | `tower_checks` | Closed on master | foundation_sandbox: the Unix socket bind deletes the socket file on any connect error |
| [#872](https://github.com/ewe-studios/ewe_platform/issues/872) | medium | Closed | `tower_checks` | Fix verified | foundation_sandbox: SandboxSpec::validate does not enforce Capabilities::max_vcpus |
| [#867](https://github.com/ewe-studios/ewe_platform/issues/867) | medium | Closed | `tower_checks` | Closed after native Linux serial tests | The Linux test run with --test-threads=1 hangs at the first slave test |

## Intake for draft #2361

| Issue | Severity | GitHub | Owner | Work state | Source title |
| --- | --- | --- | --- | --- | --- |
| [#2324](https://github.com/ewe-studios/ewe_platform/issues/2324) | high | Closed | `agent_specs` | The master Worker checks cover lost acknowledgement, repeat requests, and explicit cancellation. | Retain an accepted Cloudflare sandbox creation after caller disconnect |
| [#2327](https://github.com/ewe-studios/ewe_platform/issues/2327) | medium | Closed | `sandbox-cloudflare` | The recorded native restart checks cover failure, cleanup retry, and preservation of a ready guest. | Reconcile accepted sandbox creation after a Durable Object restart |
| [#2329](https://github.com/ewe-studios/ewe_platform/issues/2329) | low | Closed | `agent_specs` | Three local proxy cleanup tests and the fixture syntax check pass. The revised Kiri run remains pending. | Remove Miniflare proxies owned by the local container class fixture |
| [#2330](https://github.com/ewe-studios/ewe_platform/issues/2330) | high | Closed | `agent_specs` | Both example lock checks passed on draft #2361. The older aggregate Plan stopped on the separate Component Explorer lock. | Refresh cf-agent-rpc example lockfile |
| [#2362](https://github.com/ewe-studios/ewe_platform/issues/2362) | medium | Open | `agent_specs` | Local emulator and secure fixtures pass. Confirm the billed test project, dedicated key ring, permissions, and destruction window before live proof. | Verify the native Google Cloud KMS gRPC client against an approved test project |
| [#2363](https://github.com/ewe-studios/ewe_platform/issues/2363) | medium | Open | `agent_specs` | All eight tests pass on [the candidate](https://github.com/ewe-studios/ewe_platform/commit/640170dce). Await merge of #2544. | Keep Google Cloud KMS test ownership if the first save and rollback both fail |
| [#2364](https://github.com/ewe-studios/ewe_platform/issues/2364) | medium | Closed | `sandbox-cloudflare` | The earlier draft tests an accepted processor count and rejects an excessive count before container startup. | Cloudflare driver test expects more CPUs than the advertised limit |
| [#2365](https://github.com/ewe-studios/ewe_platform/issues/2365) | medium | Open | `sandbox-audit` | Evaluate the smoltcp update for the WireGuard and native networking graphs. The release audit traces both to heapless 0.8. | Update the sandbox networking dependency that retains heapless 0.8 |
