# Closure progress

## Acceptance operations on 21 December 2026

| Assignment | Operation | Result | Next check |
| --- | --- | --- | --- |
| [92, Feature 11](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#master-audit-queue-repair) | Preserve pending master audits for [issue 2891](https://github.com/ewe-studios/ewe_platform/issues/2891). | Seven event checks and 80 project tests pass. | Confirm that a later push preserves a pending full audit on GitHub. |
| [92, Feature 17](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#local-readiness-repairs) | Check the default driver and Windows guidance for #2825 and #2826. | Nine macOS tests pass. The packaging script passes the Bash syntax check. | The owner defers [hosted package verification](../sandbox-external-verification/tasks/03-hosted-package-checks/task.md). No owner decision remains open. |
| [92, Feature 17](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#feature-17-public-guide-review) | Review the [merged setup and recovery guide](https://github.com/ewe-studios/ewe-sandbox/pull/3). | All 106 local references across seven pages pass. Browser checks pass at widths of 375 and 1280 pixels. | [Deployment](https://github.com/ewe-studios/ewe-sandbox/actions/runs/50750201352) succeeds. Live navigation and task recovery guidance pass at both widths. All four installer files remain unchanged. |
| [Archive review](closure-checklist.md#current-acceptance-on-21-december-2026) | Compare the acceptance records with the signed release and owner decisions. | Move specifications 77, 83, 99 and 100 to the completed directory. Feature 08 of specification 100 stays deferred. | Keep specification 92 open for Features 11 and 15. |
| [92](../../.agentbench/sandbox-agent-closure/workers/acceptance_92.md) | Check the Windows guest at `018ff716b`. | The [hosted Windows guest](https://github.com/ewe-studios/ewe_platform/actions/runs/50675851496/job/156387638608) passes. | Keep physical client verification separate. |
| [92](../../.agentbench/sandbox-agent-closure/workers/acceptance_92.md) | Check nested lock files at `ebcc2d45f`. | The [planning job](https://github.com/ewe-studios/ewe_platform/actions/runs/50678769709/job/156394466991) stops at the Cloudflare sandbox example. | All 46 local checks and the [hosted planning job](https://github.com/ewe-studios/ewe_platform/actions/runs/50716375098/job/156498371042) pass at `dacd8047d`. |
| [100](../../.agentbench/sandbox-agent-closure/workers/acceptance_100.md) | List both hosted projects with their saved registrations. | Both lists succeed without another sign-in. | [Both protected updates](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#hosted-alias-only-project-update-on-21-december-2026) pass. Both projects retain the previous version. |
| [92](../../.agentbench/sandbox-agent-closure/workers/acceptance_92.md) | Confirm Feature 15 scope with the owner. | Sixteen of the 17 original issues are closed. Additional high-severity defects require demonstrated sandbox or agent-serving impact. | Resolve [#447](https://github.com/ewe-studios/ewe_platform/issues/447) and verify any other in-scope defects. Keep the full master gate for Feature 11. |
| [92](../../.agentbench/sandbox-agent-closure/workers/acceptance_92.md) | Accept the local clock and firmware repair checks. | GitHub closes #2641 and #2456 as completed. | [Feature 15](../../specifications/92-sandbox-and-agent-rpc-closure/features/15-open-high-issues/feature.md#current-sandbox-verification-records) retains #447 and the local release reviews. |
| [92](../../.agentbench/sandbox-agent-closure/workers/acceptance_92.md) | Trace two earlier lint failures and the image disconnect test. | Master `7f0275cff` contains all three repairs. | [Release plan and repairs](RELEASE.md#confirmed-repairs-on-master) retain the full master gate. |
| [92](../../.agentbench/sandbox-agent-closure/workers/acceptance_92.md) | Verify candidate archives and compile the [consumer](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#cloudflare-consumer-check-on-21-december-2026). | Five candidates pass after NetIO. The consumer reports 240 errors in 40 groups. | Verify [eight batches](RELEASE.md#generated-client-batches) and repeat all 40 calls. |
| [92](../../.agentbench/sandbox-agent-closure/workers/acceptance_92.md) | Download and verify the first six releases. | [All six checksums and source revisions](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#first-six-public-archives-on-21-december-2026) match. | Verify the remaining clients before the final Deployment archive. |
| [92](../../.agentbench/sandbox-agent-closure/workers/acceptance_92.md) | Verify the [first client batch](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-client-batch-1). | All five public downloads match. The first 11 of 47 packages pass. | Continue with batch 2. |
| [92](../../.agentbench/sandbox-agent-closure/workers/acceptance_92.md) | Verify [client batch 2](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-client-batch-2). | All five archives match. Total verified releases reach 16 of 47. | Check batch 3. |
| [92](../../.agentbench/sandbox-agent-closure/workers/acceptance_92.md) | Verify [client batch 3](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-client-batch-3). | All five archives match. Total verified releases reach 21 of 47. | Check batch 4. |
| [92](../../.agentbench/sandbox-agent-closure/workers/acceptance_92.md) | Verify [client batch 4](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-client-batch-4). | All five archives match. Total verified releases reach 26 of 47. | Check batch 5. |
| [92](../../.agentbench/sandbox-agent-closure/workers/acceptance_92.md) | Verify [client batch 5](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-client-batch-5). | All five archives match. Total verified releases reach 31 of 47. | Check batch 6. |
| [92](../../.agentbench/sandbox-agent-closure/workers/acceptance_92.md) | Verify [client batch 6](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-client-batch-6). | All five archives match. Total verified releases reach 36 of 47. | Check batch 7. |
| [92](../../.agentbench/sandbox-agent-closure/workers/acceptance_92.md) | Verify [client batch 7](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-client-batch-7). | All five archives match. Total verified releases reach 41 of 47. | Check batch 8. |
| [92](../../.agentbench/sandbox-agent-closure/workers/acceptance_92.md) | Verify [client batch 8](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-client-batch-8). | All five archives match. Total verified releases reach 46 of 47. | Verify the default Cloudflare Deployment archive and consumer. |
| [92](../../.agentbench/sandbox-agent-closure/workers/acceptance_92.md) | Verify the [default Deployment archive](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#verified-default-deployment-archive). | All 46 dependency checksums match. GitHub marks #2586 and #2792 complete. | Check the public consumer. |
| [92](../../.agentbench/sandbox-agent-closure/workers/acceptance_92.md) | Verify [Deployment 0.5.0](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-cloudflare-deployment-050). | All 47 public archives match the registry. | Check the public client calls. |
| [92](../../.agentbench/sandbox-agent-closure/workers/acceptance_92.md) | Compile the [public consumer](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#final-public-consumer-check). | All 40 calls compile. Issues #2810 and #2301 close. | Keep #447 and the full master run open. |
| [Host availability](../../.agentbench/sandbox-agent-closure/workers/host_availability.md) | Check access to Dark Tower and the existing offsite client. | Dark Tower times out on its management and container connections. | Physical Windows and an enrolled offsite client remain unavailable. |

### Independent platform checks

[Pull request #2761](https://github.com/ewe-studios/ewe_platform/pull/2761) merges at `e13b25c6f`. All 88 files match the reviewed source.
[Hosted operator check](https://github.com/ewe-studios/ewe_platform/actions/runs/50722186837) passes on master. Both Linux graphs resolve before and after the registry update.
The [Operator lock patch](https://github.com/ewe-studios/ewe_platform/actions/runs/50722186837/artifacts/17405344151) meets the approved review requirement for #2577. [Issue #447](https://github.com/ewe-studios/ewe_platform/issues/447) remains open.
The [acceptance record](../../specifications/92-sandbox-and-agent-rpc-closure/acceptance.md) verifies 16 of 18 original feature conditions.
The owner accepts the [four live local key service tests](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#feature-04-result-2026-11-28) from 28 November for Feature 00.
The [hosted key service check](tasks/06-release-and-safety/task.md#optional-hosted-key-service-check) is optional.
Feature 11 needs a successful full master run. The previous full run ends before any job starts.
Feature 15 includes all 17 original issues. Sixteen are closed. Issue #447 remains open.
The owner limits additional high-severity issue closures to defects with demonstrated sandbox or agent-serving impact.
Unrelated desktop and mobile work, including unrelated `foundation_ui` defects, stays outside Feature 15.
The clarification does not change the full master requirement for Feature 11.

### Independent deployment checks

The [owner identity review](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#owner-identity-acceptance-review-on-21-december-2026) verifies the four identity combinations locally.
Two hosted projects verify owner isolation and deployment. Both use saved registrations.
The local Worker verifies competing server claims. Two hosted commands verify the client write lock.
The [Spec 100 closure record](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#current-scope-closure-on-21-december-2026) closes Features 01 through 07 in the current scope. Feature 08 stays deferred.
The owner transfers physical Windows installation and authenticated outside-network access to the [pending external verification workbench](../sandbox-external-verification/WORKBENCH.md).
72 assignments are complete. The specification 92 acceptance assignment remains blocked on Features 11 and 15.

### Hosted recovery after publication

The first disposable deployment confirms publication. Resume then fails because the control plane lacks a verified workload name.
The worker removes that candidate after its receipt expires. The fixed Worker verifies the pending receipt before it returns the name.
The second task resumes from the confirmed publication. The client records nine events. The control plane records five events.
One selection completes the task. The service returns the expected text. A second read preserves both event lists.
The provider confirms removal of both temporary workloads.
[Hosted task recovery](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#hosted-task-recovery-on-21-december-2026) · [Issue #2791](https://github.com/ewe-studios/ewe_platform/issues/2791)

### Hosted cancellation and simultaneous recovery

| Check | Client events | Control plane events | Result |
| --- | ---: | ---: | --- |
| Cancel after confirmed publication | 11 | 5 | Both histories show cancellation. The control plane never selects the workload. |
| Resume from two processes on one client | 9 | 5 | One process holds the write lock. One recovery claim and one selection complete the task. |

Both checks use separate temporary workloads. The service returns the expected reply after recovery.
The local Worker test covers competing claims. A hosted check with independent clients needs a second registration for the same owner.
[Recovery guide](../../backends/foundation_sandbox/docs/guides/local/how-to-recover-a-sandbox-task.md)

### Cloudflare release packages

The owner approves the dependencies that the consumer build requires.
The [NetIO 0.0.22 receipt](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-netio-0022-on-21-december-2026) confirms public availability.
The next five packages pass archive checks and reach the public registry. The Mac runs 88 focused tests and verifies 24 lock files.
The original consumer fails at all 40 calls to older generated clients.
The Mac verifies 40 updated clients across 8 batches.
The [consumer record](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#cloudflare-consumer-check-on-21-december-2026) separates the first Workers failure from this later result.
The [release plan](RELEASE.md#generated-client-batches) lists each affected group and its publication order.
The default archive check closes #2586 and #2792. The public release and consumer checks close #2301 and #2810.

### Earlier matrix repair trace

[Issue #2668](https://github.com/ewe-studios/ewe_platform/issues/2668) closes after the guest-services lint repair.
[Pull request #2667](https://github.com/ewe-studios/ewe_platform/pull/2667) merges at `644b6e844`.
The repair keeps caller metadata in control builds. The Linux guest check passes.
The unused `Ctx` import in the native file-system shim has a feature condition on master.
[Pull request #2673](https://github.com/ewe-studios/ewe_platform/pull/2673) merges that repair at `0297a5a86`.
The same merge closes [#2683](https://github.com/ewe-studios/ewe_platform/issues/2683).
The image disconnect test waits for publication after cleanup. Twenty Mac repetition checks pass.
[Original guest lint](https://github.com/ewe-studios/ewe_platform/actions/runs/50495426874/job/155812216916) · [Original native import lint](https://github.com/ewe-studios/ewe_platform/actions/runs/50495426874/job/155812215484) · [Original image test](https://github.com/ewe-studios/ewe_platform/actions/runs/50591506715/job/156116522326)

Current master `7f0275cff` contains the three fixes.
The full master run still requires a successful result.

### Public Windows package

On the Mac, OpenSSL 4.1.1 verifies the [published 0.0.10 release](https://github.com/ewe-studios/ewe_platform/releases/tag/agent_sandbox-v0.0.10) with the repository release key.
The archive contains one `ewe_sandbox.exe` file. The executable has 87,920,128 bytes.
The 25,625,088-byte archive matches the signed checksum.
The checksum value is `b7104f77a5de84d8a0557f3838babe11fcbfe12e98f2a19eeefb659b63d04349`.
This check covers package integrity. The physical Windows execution check remains open.
The worker removes the temporary download.

## Acceptance operations on 20 December 2026

Pull requests [#2722](https://github.com/ewe-studios/ewe_platform/pull/2722) and [#2753](https://github.com/ewe-studios/ewe_platform/pull/2753) merge into master.
The review starts with the master tree at `f1a744278`. Each assignment keeps its own history.

| Assignment | Worker | Operation | Result and next check |
| --- | --- | --- | --- |
| [77](../../.agentbench/sandbox-agent-closure/workers/acceptance_77.md) | local_deployer | Verify installation and container isolation. | [All 23 active features pass](../../specifications/completed/77-foundation-platform-sandbox/acceptance.md). The signed Mac candidate and both local containers pass. |
| [83](../../.agentbench/sandbox-agent-closure/workers/acceptance_83.md) | local_deployer | Compare the service requirements with native and hosted results. | [All nine features pass](../../specifications/completed/83-agent-rpc-serving-system/acceptance.md). Hosted checks cover both owners. Local tests cover denial. |
| [92](../../.agentbench/sandbox-agent-closure/workers/acceptance_92.md) | provider | Check the release dependencies and run all packages on master. | [Run 50673423818](https://github.com/ewe-studios/ewe_platform/actions/runs/50673423818) and the [Windows guest run](https://github.com/ewe-studios/ewe_platform/actions/runs/50675851496) await execution. Local checks pass. The [acceptance record](../../specifications/92-sandbox-and-agent-rpc-closure/acceptance.md) lists each remaining check. |
| [100](../../.agentbench/sandbox-agent-closure/workers/acceptance_100.md) | named_workloads | Check deployment, identity and route readiness. | Four hosted formats pass. Local Workerd verifies routing and cleanup. [Remaining checks](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#specification-100-acceptance-on-20-december-2026) require hosted projects, Windows and offsite access. |

## Delivery on 16 December 2026 at revision e24ee841d

The active branch tracks `origin/fix/sandbox-release-verification` for [pull request #2544](https://github.com/ewe-studios/ewe_platform/pull/2544).
[Pull request #2492](https://github.com/ewe-studios/ewe_platform/pull/2492) merges on 15 December. Earlier branch references below describe that checkpoint.
The [release record](RELEASE.md) identifies the published version and the newer storage changes.
The [Cloudflare activation checks](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#cloudflare-activation-on-16-december-2026) pass on Apple Silicon.
Both caller timeout and disconnect preserve accepted deployments. Reading the saved result after stop leaves the deployment stopped.

## Verification on 15 December 2026

Pull request #2497 brings the agentbench tools to master. The merge at `786ecc19f` keeps the latest sandbox records.
Pull requests #2487 and #2496 contain no changes against master at `54707d037`.
GitHub reports no merge conflicts for these requests or #2492.

The personal sandbox and agent services each use the verified control-plane key for records and files.
On the Mac, all 131 Cloudflare checks and five agent storage tests pass.
Dark Tower checks `e71e2848d` on both systems. Linux passes 45 focused tests and Windows passes seven.
Both systems reuse cached Rust compilations. The Windows guest returns to its stopped state.
[Issue #2511](https://github.com/ewe-studios/ewe_platform/issues/2511) records the Windows command length limit and the temporary build setting.

## Current delivery on 15 December 2026

All Sandbox workers use `.worktrees/sandbox-workstream` on local branch `sandbox-workstream`.
The branch tracks `origin/integration/sandbox-agent-closure` for [pull request #2492](https://github.com/ewe-studios/ewe_platform/pull/2492).
The integration owner publishes verified changes with `git push origin HEAD:refs/heads/integration/sandbox-agent-closure`.
The [assignment register](../../.agentbench/sandbox-agent-closure/agents.json) supersedes the historical worktree tables.
The authentication update at `5e810cc12` and nested lock corrections at `a10e1050b` pass 17 locked metadata checks.
The [personal deployment checks](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#personal-deployment-checks-for-2462) pass all 39 tests on macOS.

GitHub confirms the signed merge `f683d88bf` on the remote integration branch.
Pull request #2492 is open without a merge conflict. Its merge state is blocked.
At `f683d88bf`, the pull request comparison contains 98 files, 3,056 insertions, and 2,936 deletions.
The whitespace check passes for that revision.
[Merge delivery record](../../.agentbench/sandbox-agent-closure/workers/merge_delivery.md)

The 238-issue register contains 70 open and 168 closed issues.
The open issues include 5 high, 37 medium, 27 low, and 1 with no severity label.
The five open high-severity issues are [#447](https://github.com/ewe-studios/ewe_platform/issues/447),
[#1784](https://github.com/ewe-studios/ewe_platform/issues/1784),
[#2076](https://github.com/ewe-studios/ewe_platform/issues/2076),
[#2167](https://github.com/ewe-studios/ewe_platform/issues/2167), and
[#2317](https://github.com/ewe-studios/ewe_platform/issues/2317).
[#1598](https://github.com/ewe-studios/ewe_platform/issues/1598) has no severity label.
[#2462](https://github.com/ewe-studios/ewe_platform/issues/2462) is a separate open high-severity issue for personal Cloudflare identity.

### Remaining acceptance

- **Private runtime.** Complete the clean Linux and macOS installation checks and the Windows capability checks for Task 01.
  The recorded Arm64 Firecracker boot completes the four driver and processor combinations for specification 92 feature 16.
  [Runtime proof](../../.agentbench/sandbox-agent-closure/workers/runtime_proof.md)
- **Agent lifecycle.** All seven Task 04 issues and #931 are closed. Accepted creation issues #2324 and #2327 are also closed.
  The macOS receipt covers three cleanup tests, three deployment-name tests, and three syntax checks.
  All seven streaming tests and 343 agent loop tests pass on the Mac. Service-owned continuation still needs a retrieval contract.
  The standalone Worker build is absent from the checkout. The independent hosted proof remains open.
  [Agent lifecycle record](../../.agentbench/sandbox-agent-closure/workers/agent_lifecycle.md)
- **Named workloads.** At `f683d88bf`, six workload tests, four signed publication tests, and two named route tests pass locally.
  The last Access preflight returned HTTP 403 and provider error 10000. The identity provider list was empty.
  After two approved users can sign in, register two disposable projects with separate clients.
  Verify four workload formats, ownership denials, and provider readback after cleanup.
  [Named workload record](../../.agentbench/sandbox-agent-closure/workers/named_workloads.md)
- **Personal owner identity.** The local reservation tests cover concurrent creation and retry with a saved identifier.
  Live acceptance for #2462 remains open.
  [Specification 100 progress](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#personal-deployment-checks-for-2462)
- **Dependencies.** Both integration locks have the new authentication and cryptography packages. Master retains the older versions.
  GitHub cancels integration audit run 49562444273. Both recorded Dependabot runs failed on 11 December.
  Check the completed integration audit and verify master before closing #2317. Continue the resolver checks under #447.
  [Dependency record](../../.agentbench/sandbox-agent-closure/workers/dependency_status.md)
- **Dark Tower.** The worker removed 720 inactive Cargo output directories. A second inspection found no eligible paths.
  The shared target, active service, Windows disk, and signed rehearsal evidence remain.
  [Cleanup record](../../.agentbench/sandbox-agent-closure/workers/tower_cleanup.md)


### Task 06 preset catalog for #2076

The release workflow stages four disk archives and their checksums separately from the Worker archive.
It uses both Docker build digests and checks the source revision and release tag.
The catalog job rebuilds the seven preset entries and compares them with the producer manifest.
On macOS, 12 focused Python tests, Bash syntax and Actionlint pass.
The handoff tests simulate the build commands.

[Run 49345326158](https://github.com/ewe-studios/ewe_platform/actions/runs/49345326158) uses `b9b978b8c`.
It lacks `sandbox-preset-inputs`. The reviewed draft version 0.0.10 has 36 assets and lacks a preset catalog and manifest signature.
The worker found no newer Release binaries run. [Preset catalog record](../../.agentbench/sandbox-agent-closure/workers/preset_catalog.md)
Keep [#2076](https://github.com/ewe-studios/ewe_platform/issues/2076) open.
One revision must supply the following files and evidence.

- Firecracker and libkrun disks and kernels for x86_64 and aarch64, with checksums.
- Both Docker platform digests, the combined Docker digest and the Cloudflare image digest.
- The Worker archive and checksum, source record, native manifest and seven preset entries.
- The verified version 6 catalog, signatures, packages and [installation checks](../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md).
- A clean installation with the cached catalog, guest startup and an agent reply.

### Task 06 sandbox dependency review

The Worker and Cloudflare demo locks select `serde_json` 1.0.157 for [#2437](https://github.com/ewe-studios/ewe_platform/issues/2437).
Both audits clear three vulnerability reports.
The earlier master review at `b22af4aa4` found that master still needed the published authentication upgrades for [#2317](https://github.com/ewe-studios/ewe_platform/issues/2317).
Both Linux operator graphs in that review retained the affected cryptography package.
The [dependency audit](tasks/06-release-and-safety/dependency-audit.md#master-and-worker-verification-on-15-december-2026) records the remaining conditions for [#447](https://github.com/ewe-studios/ewe_platform/issues/447).

### Task 01 private libkrun follow-up

The approved #1828 change adds a bounded, signed inventory for private shared dependencies.
Static packages remain first. The runner opens the firmware, listed dependencies, and library by absolute path.
It retains every handle. Diagnosis and launch use the same inventory.
The explicit external library override remains available and receives no private dependency list.

The current `fix/1828-private-libkrun` worktree passes `ci/package_sandbox.sh task1828-review` on Apple Silicon.
The package check verifies its checksums, static libkrun probe, runner entitlement, and guest.
Its archive digest is `72b22b8031043bccfb16d707cf526f2aea5b0328fc424f8f5e7686980a122238`.
The signed download fixture passes install, reuse, upgrade, interrupted download, rollback, and offline repair.
It skips a newer package with firmware ABI 999 and selects the compatible package.
It rejects an invalid signature and keeps the active package. It installs and verifies a shared dependency inventory.
The fixture reports a missing private dependency, restores it offline, and passes diagnosis after repair.
It boots the Alpine guest after static installation and repair.
The new [private libkrun guide](../../backends/foundation_sandbox/docs/guides/release/how-to-install-private-libkrun.md) covers prerequisites, commands, repair, and cleanup.
The guide index and signed fixture link to it. The local sandbox guide also links to this workflow guide.

Issue [#2305](https://github.com/ewe-studios/ewe_platform/issues/2305) is closed on master `673cf2719`.
The merged fix treats an unsupported ABI as incompatible during release selection.
Issue [#1828](https://github.com/ewe-studios/ewe_platform/issues/1828) is closed after exact-master Linux AMD64 diagnosis and guest boot.
The signed fixture verifies private sibling loading, missing-file failure, and offline repair.
Windows capability checks remain separate Task 01 acceptance work.
The [verification record](tasks/01-private-libkrun/task.md#dark-tower-shared-runtime-verification) lists source and checksums.

### Release integrity review on 14 December 2026

The current sandbox release step stages package assets before it signs the manifest.
The publish command verifies the local signature and uploaded package digests before it promotes a draft.
Local release fixtures cover invalid signatures, failed uploads, retries, and idempotent promotion.
No real key service or public release was used in this review.
Issue [#2102](https://github.com/ewe-studios/ewe_platform/issues/2102) is closed after master and draft verification.

The #2076 producer now builds the Worker image without registry credentials.
A separate tag-only job pushes it through the owner-reviewed `sandbox-image-push` environment.
The environment has reviewer `influx6` and allows only `agent_sandbox-v*` tags.
The offline release-tool fixture passes 1 of 1. It creates seven preset entries and validates a version 6 catalog with fixture inputs.
Current-source manual run [49345326158](https://github.com/ewe-studios/ewe_platform/actions/runs/49345326158) passes all four package jobs, both Linux native preset jobs, and version 3 catalog assembly.
It uses `sandbox_only=true`, so private version 6 preset inputs and the Worker image push skip.
The catalog digest is `b53767bc375accc10b1987bd6ef32368a455790c2013f3b63d9185385ff95986`.
The installed cache stores this catalog at `config/ewe_sandbox/cache/verified-release/sandbox-release-catalog.json`.
The local Apple Silicon install verifies the staged aarch64 guest and libkrun kernel. Doctor passes and Alpine 3.22.8 boots and prints `ready`.
Hosted installed-artifact boot job `151910553191` passes both driver installs and guest boots. It also runs the guide Sandboxfile and prints the expected greeting.
The Worker archive checksum passes at `4e7e8567483a2fab49864f82cd8188918c2a4b8e117eeec858e7ed5501f9372f`; version 3 does not record it as a preset digest.
The credential helper now checks login at the fixed registry root. This proves authentication only. It does not prove the granted permission or provider expiry.
The Cloudflare API documents only account, host, username, and password in its credential response. The owner requests push permission and a 90-day lifetime. The helper applies a local deadline.
An anonymous `GET https://registry.cloudflare.com/v2/` returned the expected Basic challenge. Synthetic checker tests pass 18 of 18. No live credential or authenticated request was used for these tests.
Two earlier owner-approved issuance attempts were not confirmed stored. Their permissions and expiry remain unknown. No request followed the second attempt until the later successful staging request recorded here.
One staging image push succeeded from the local Kiri build. The destination is `registry.cloudflare.com/88ed2dbb1a668225d78a1fac7fc34d40/agent-rpc-worker:staging-2321-570a25b7c9de-20261214`, with registry digest `sha256:f56dc61b86e9fc25c13c65dce3bc7e54bb6c66df95675cf6cc24c526d962f9b0`.
The temporary login is stored in the protected environment. Its local deadline is 14 March 2027. No secret value is recorded.
This was a staging upload only. No stable release tag, hosted release, or Worker deployment ran.
The hosted stable-tag producer and version 6 catalog still need eligible registry inputs and a successful run.
The current run has no version 6 catalog, no stable tag, and no public release.
The exact `570a25b7c` source has a verified local `linux/amd64` Worker image. Its non-production tag is `ewe-agent-rpc-worker:staging-2321-570a25b7c9de-20261214`.
The guest verifier and image startup check passed. The BuildKit image digest is `sha256:c02e0b2ac2a3a422f466a05862c776540e6d07b9cb9cd57d7764f67818644b07`.
Tower completed the one approved staging push recorded above. No deployment was run.
Issue [#2076](https://github.com/ewe-studios/ewe_platform/issues/2076) stays open.

### Local version 6 installer checks on 15 December 2026

The exact version 6 catalog fixture passes its focused offline test, 1/1. It emits seven preset entries from fixture archives and digest-pinned image references.
The fixture does not prove production inputs or registry uploads.
The release installer suite passes 7/7 with `installer`, `images`, `testing`, and `libkrun` enabled. This includes three version 6 catalog and installer cases.
The first run exposed a test-server socket mode error. The accept loop is nonblocking, so the fixture now sets each accepted stream to blocking mode before reading its request.
The focused regression and full release suite pass after this fix. Formatting and `git diff --check` pass.
No real version 6 catalog was generated. The approved local fixture run had no source-matched Docker and Cloudflare image inputs. No credential, upload, stable tag, or deployment was used.
Issue [#2076](https://github.com/ewe-studios/ewe_platform/issues/2076) remains open until one source revision produces and verifies the real version 6 inputs and installer catalog.

Master still has an older Cloudflare image job that reads `SANDBOX_PRESET_CLOUDFLARE_STAGING_REPOSITORY` and `CLOUDFLARE_API_TOKEN` without the protected release environment.
The follow-up uses the isolated variable `SANDBOX_RELEASE_CLOUDFLARE_IMAGE_REPOSITORY` only in the protected release path.
Master `673cf2719` has no reference to this new name.
The configured target is `registry.cloudflare.com/88ed2dbb1a668225d78a1fac7fc34d40/agent-rpc-worker`.
At this readback, the protected environment had no secret and no workflow run had started for this configuration change. The later approved staging push is recorded above.

### Follow-up after merged #2291

The next draft starts from master `673cf2719` in `fix/2291-consolidated-follow-up`.
Run [49230574615](https://github.com/ewe-studios/ewe_platform/actions/runs/49230574615) failed in both Linux preset jobs because `protoc` was missing.
The follow-up installs the pinned compiler before the package build.
The x86-64 and Arm64 checksums come from `mise.lock`.
The next hosted check must use `sandbox_only=true`. It must not push an image or release.
Cloudflare clients 0.2.0 and deployment 0.3.0 are published from `f4d8254c0`.
The Cloudflare receipt is `bb2a6ea85`. The normalized umbrella archive digest is `321e0081b3803c3d7af4f300d77e1a0a3e4d337551fbb7fd53e47398f0bf4ae0`.
The disk builder 0.0.1 and ext4 reader 1.0.1 are published from verified source commit [`251e9a48b`](https://github.com/ewe-studios/ewe_platform/commit/251e9a48b633e0a9f8816f361ef02a12debecbe1).
Their downloaded archives match clean committed-source repacks.
The four locked metadata checks pass after removing the stale Firecracker ext4 path patch.
The full lockfile checker stops on `backends/foundation_ui/examples/component_explorer/web/Cargo.lock`.
That failure is outside the Sandbox scope and remains unchanged.
Issue [#2320](https://github.com/ewe-studios/ewe_platform/issues/2320) blocks the registry-backed operator package check.
Published WireGuard 0.0.11 uses NetIO 0.0.20 while the sandbox uses NetIO 0.0.21.
Agent_specs reports a green grouped dry run with WireGuard 0.0.12 and four native tests.
The new WireGuard package, lock pins, and final registry-backed check remain pending.
At this readback, the protected environment had reviewer `influx6`, tag policy `agent_sandbox-v*`, no bypass, and no secret. The later approved staging push is recorded above.
No further credential request or staging upload is authorized in this follow-up.
WireGuard 0.0.12 is now published. Its registry checksum matches the reviewed archive.
Pin integration `2e7137776` passes the offline `foundation_sandbox` operator CLI check.
The final independent registry-backed consumer check remains pending under #2320.
Run [49248867751](https://github.com/ewe-studios/ewe_platform/actions/runs/49248867751) succeeds for the package matrix, both Linux preset builds, and boot proof.
It uses `sandbox_only=true`, so it skips registry inputs and version 6 catalog assembly.

### Follow-up after merged #2291

The next draft starts from master `673cf2719` in `fix/2291-consolidated-follow-up`.
Run [49230574615](https://github.com/ewe-studios/ewe_platform/actions/runs/49230574615) failed in both Linux preset jobs because `protoc` was missing.
The follow-up installs the pinned compiler before the package build.
The x86-64 and Arm64 checksums come from `mise.lock`.
The next hosted check must use `sandbox_only=true`. It must not push an image or release.
Cloudflare clients 0.2.0 and deployment 0.3.0 are published from `f4d8254c0`.
The Cloudflare receipt is `bb2a6ea85`. The normalized umbrella archive digest is `321e0081b3803c3d7af4f300d77e1a0a3e4d337551fbb7fd53e47398f0bf4ae0`.
The disk builder 0.0.1 and ext4 reader 1.0.1 are published from the verified #2288 source.
Their downloaded archives match clean committed-source repacks.
The four locked metadata checks pass after removing the stale Firecracker ext4 path patch.
The full lockfile checker stops on `backends/foundation_ui/examples/component_explorer/web/Cargo.lock`.
That failure is outside the Sandbox scope and remains unchanged.
At this readback, the protected environment had reviewer `influx6`, tag policy `agent_sandbox-v*`, no bypass, and no secret. The later approved staging push is recorded above.
No further credential request or staging upload is authorized in this follow-up.

### Historical assignments from the [earlier handoff](../resumables/sandbox-ai-rpc.progress.md)
At that checkpoint, the register listed 84 open and 154 closed issues.

| Worker | Worktree | Responsibility |
|---|---|---|
| `host_specs` | `closure-integration` | Release workflow, Windows and WireGuard checks, #2076, #2102, #2317, and #447 |
| `agent_specs` | `fix-personal-grants` | AgentRPC, Cargo publication, hosted Access checks, #2167, #1784, and #2294 |
| `tower_checks` | `foundation-diskimage` | Disk packages, #2288, and #1137 |
| `sandbox-audit` | `sandbox-audit` | Dependency security audit |
| `sandbox-recovery` | `sandbox-recovery` | Firecracker restart recovery, including #1580, and completed Linux verification for #1828 |
| `sandbox-cloudflare` | `sandbox-cloudflare` | Cloudflare capabilities #952 through #957 |

Master `673cf2719` includes merged [#2291](https://github.com/ewe-studios/ewe_platform/pull/2291), #2240, #2177, and #2176.
The nested Firecracker manifest uses the versioned ext4-view workspace dependency. It has no local path patch.
Four locked metadata checks pass on the follow-up branch. The combined lockfile check stops on an unrelated Foundation UI example lockfile.
The merged sandbox run passed 453 tests and failed the boundary scan because the importer used `block_on`. Candidate `446535b36` removes that wait and passes the boundary, importer, and registry tests. Keep #2260 open until the consolidated master gate passes.
Agent commits `63af37471`, `8946beef5`, and `1b23e14ea` cover #931, #2262, #2264, and #2197. Windows run [49186095056](https://github.com/ewe-studios/ewe_platform/actions/runs/49186095056) passes 11 tests for #191. Issues #931, #191, #2006, #2196, #2197, #2262, and #2264 are closed on current master. #2131 is closed after exact master verification. #2132 remains open. #2226 passes its Android and Worker provider checks. Hosted two-owner acceptance remains open for #2167. Release `agent_sandbox-v0.0.10` remains a private draft.

`host_specs` integrated in the former Mac `closure-integration` worktree on `fix/2291-consolidated-follow-up`. The topic starts from master `673cf2719`.
The shared handoff owns the current assignment and issue state. This workbench keeps the lockfile cause and verification evidence.

The owner orders `host_specs` to finish specification 77 before specification 99. `agent_specs` handles specification 83 before specification 92. `tower_checks` handles disk builder Task 02 before Task 100. These are ordered assignments, not active implementation claims.

### Integration checks on 14 December 2026

Issue #2132 now has narrow cfg gates for helpers used only by `native-lan` and `images`.
Both strict Apple Silicon profiles pass on the integrated branch.
The image importer passes 15 tests, and the image registry passes 7 tests.
Exact master `c090346bc` passes the runner-only #2131 Clippy profile. Cargo reports one existing unused optional dependency warning.
Commits `0242ad2e1` and `04818cba3` add the #2198 receipt limit and #2168 context export fix.
Both issues stay open until master verification.
Issues #2145, #2146, and #2194 are closed with Tower evidence.

### Strict profiles and master closures on 14 December 2026

Draft #2268 passes Linux strict all-targets Clippy for `cloudflare,testing`, `slave,cli,testing`, and `images,docker,testing,slave`.
The image importer passes 15 of 15 tests on Dark Tower.
The Mac master check passes all 30 Create tests for `cli,testing`.
Issue #1736 is closed after this master check. Issues #1660 and #1701 are also closed after their exact master profiles pass.
Issue #1581 stays open until the draft fix reaches master. Issues #1626 and #1629 are closed after their exact profile and package checks pass.
Issues #2281 and #2283 are open under `agent_specs`. Their fixes await consolidation and master verification.
[Sandbox end-to-end run](https://github.com/ewe-studios/ewe_platform/actions/runs/49116859306) · [Audit run](https://github.com/ewe-studios/ewe_platform/actions/runs/49116859324) · [Release rehearsal](https://github.com/ewe-studios/ewe_platform/actions/runs/49106191533)

### Strict lint follow-up on 15 December 2026

Draft PR [#2361](https://github.com/ewe-studios/ewe_platform/pull/2361) contains the #1581 and #2132 lint repairs.
The #1581 topic passes seven strict Linux profiles and 16 focused tests.
The #2132 patch `5d6cc0f9` passes both strict Apple Silicon profiles.
The dynamic private-libkrun smoke test passes 1/1 on Apple Silicon and Linux AMD64.
Keep #1581 and #2132 open until exact master verification.
Issue #1588 is closed after the exact master installer profile passes.
The current Plan blocker remains the unrelated Component Explorer lockfile under #2318.

### PR 2438 lint repair on 15 December 2026

Sandbox run [49446927823](https://github.com/ewe-studios/ewe_platform/actions/runs/49446927823) passes. Its published-service recovery test passes, and the downloaded Firecracker demo passes DNS, certificate, and HTTPS checks for both guests.
Audit run [49446927960](https://github.com/ewe-studios/ewe_platform/actions/runs/49446927960) fails strict checks in deployment platform, proxy, sandbox, and sandbox Worker packages. Issues [#1574](https://github.com/ewe-studios/ewe_platform/issues/1574), [#2439](https://github.com/ewe-studios/ewe_platform/issues/2439), [#2440](https://github.com/ewe-studios/ewe_platform/issues/2440), [#2442](https://github.com/ewe-studios/ewe_platform/issues/2442), [#2443](https://github.com/ewe-studios/ewe_platform/issues/2443), [#2448](https://github.com/ewe-studios/ewe_platform/issues/2448), and [#2455](https://github.com/ewe-studios/ewe_platform/issues/2455) track this repair.
Commit `5f1d30e93` fixes the reported future size, closure, Worker enum, Firecracker test, and test-module gate findings. Audit run [49457246470](https://github.com/ewe-studios/ewe_platform/actions/runs/49457246470) confirms the Docker feature combination now passes. The next `cli` combination fails on 129 separate findings in [#2454](https://github.com/ewe-studios/ewe_platform/issues/2454). The `cloudflare` combination fails on the gated accepted-create label in #2455. The local feature gate passes both strict Cloudflare profiles.
Audit job [152272531161](https://github.com/ewe-studios/ewe_platform/actions/runs/49461136394/job/152272531161) finds `private_firmware` fallible in the `libkrun`-only profile, where its error branch is absent. Issue [#2456](https://github.com/ewe-studios/ewe_platform/issues/2456) tracks the finding. The scoped fix compiles the helper only with `control` and a runtime feature. Strict Clippy passes for `libkrun` alone and for `control,libkrun,libkrun-runner,testing`. Keep #2456 open until hosted verification completes.
Commit `56de90f79` first removed a stalled Docker body that the image-import cancellation test still uses. Run [49457246490](https://github.com/ewe-studios/ewe_platform/actions/runs/49457246490) passes the sandbox suite but fails the demo artifact job during its CLI argument check. The local follow-up gates the fixture by `images`. Docker-only strict Clippy passes. The exact CLI tests pass 31/31, and the stalled-body test passes 1/1. The local feature-gate changes still need hosted verification. Keep the scoped issues open until master verification.

All four packages and catalog assembly pass in the [master rehearsal](https://github.com/ewe-studios/ewe_platform/actions/runs/49058127975).
The signed Tower replay verifies boot with a protected home. The #2194 [replacement rehearsal](https://github.com/ewe-studios/ewe_platform/actions/runs/49106191533) passes its plan and hosted boot.
The owner approved the automated #2076 version 6 preset producer in [Task 06](tasks/06-release-and-safety/task.md#automated-preset-production-for-issue-2076). `host_specs` owns production. `tower_checks` verifies the packages. Earlier, the macOS Arm64 0.0.10 package passed `ci/package_sandbox.sh` at `9d8169ee1`. Its first archive had SHA-256 `51fd658fe708311c11247b8380194376233a27000083e11b1e37ea078b9b9967`.
The Cloudflare producer builds an image without registry credentials and saves a short-retention workflow artifact. A separate job runs only for `agent_sandbox-v*` tag pushes. It needs owner approval through the `sandbox-image-push` environment before it reads the temporary login. The environment currently holds the temporary login used for the staging push recorded above. The job rejects branch and manual workflow runs, validates the fixed `agent-rpc-worker` destination, and records the pushed digest. The Worker archive remains separate. Stable release verification and deployment remain incomplete.

The later package run [49214751101](https://github.com/ewe-studios/ewe_platform/actions/runs/49214751101) passed for macOS Arm64, Linux AMD64, Linux Arm64, and Windows AMD64 at `a69e6e61e`. The Mac archive was replaced with the run output. All four package archives and their sidecars now match the run. The private draft release has 36 assets. Remote readback matches every GitHub digest and all 18 checksum sidecars. It contains no generated preset catalog or test key. No tag was pushed.

The local producer now builds the optimized Arm64 agent, pinned base image, and 384 MiB guest disk. The guest disk passes all five `e2fsck` stages. `debugfs` confirms the agent is a regular executable with mode 0755. The extracted disk binary matches the release binary at SHA-256 `00c088015ea392c62ce3153441263782d533dab42d7d2f7195e852ddce587c49`. Both Firecracker and libkrun archives pass their checksums. The hosted producer workflow and version 6 catalog still need a successful run. The local fixture results above do not satisfy the real input gate.

### Model secret references

[#931](https://github.com/ewe-studios/ewe_platform/issues/931) replaces model secret strings with typed objects in the agent configuration.
The native service, Cloudflare Worker, and sandbox preset use one parser. The example manifests and fixtures use the new form.
The deployment plan rejects conflicting sources for one binding name. [#2262](https://github.com/ewe-studios/ewe_platform/issues/2262)
On macOS, 39 local tests pass. The Worker WebAssembly check, development build, and local migration and model turn pass.
Three tests that require hosted credentials stay skipped.

### Instance table migration

The Worker reads the instance table column names before it adds `text_delivery`.
On macOS, both local migration and model-turn tests pass with the development WebAssembly build.
The tests start with a fresh or older table and restart the Worker. The logs show no duplicate-column error. [#2264](https://github.com/ewe-studios/ewe_platform/issues/2264)

### Worker index metadata

The Worker decodes all index column names before it selects a migration.
Twenty native tests pass on macOS. They include malformed metadata, supported layouts, and the current schema check.
The minimal library check and local Worker persistence fixture pass. The fixture uses Wrangler 4.170.0. [#2197](https://github.com/ewe-studios/ewe_platform/issues/2197)

### Worker create reservations

The Worker builds the object client before it reserves the name.
One SQL statement checks the scope limit and claims the name.
Index version two adds an optional token that ties cleanup and metadata updates to the original reservation.
A confirmed rejection can release its claim. A lost reply retains the same claim.
Thirty macOS tests pass. The local Worker fixture passes with Wrangler 4.170.0 and checks both failed cleanup and failed metadata writes. [#2196](https://github.com/ewe-studios/ewe_platform/issues/2196)

### Decisions and remaining gates

- [Task 01](tasks/01-private-libkrun/task.md) keeps two executable types. Signed standalone download, update, offline repair, and boot succeeded on supported hosts in the local proofs.
- [Task 02](tasks/02-image-verification/task.md) approves the three image verification modes. #980 is closed. The owner approved the separate [disk import integration plan](https://github.com/ewe-studios/ewe_platform/blob/6a835841f268de7a876a30ca029164f596a55f27/.workbenches/foundation-diskimage/tasks/02-integrate-sandbox-import/task.md) in commit `6a835841f`. `tower_checks` starts work on `feature/sandbox-diskimage-integration`.
- [Task 03](tasks/03-operator-and-runtime/task.md) approves inspection, managed command cancellation, and safe runtime recovery. Keep the remaining restart checks visible.
- [Task 04](tasks/04-agent-lifecycle/task.md) preserves accepted creation across disconnect. The owner approves the breaking #191 tool interface. The agentic and tool suites pass on macOS and Linux. Four isolated deterministic tests pass. The updated native runner passes all 10 focused Apple Silicon Bash tests. The first Windows run [49183702867](https://github.com/ewe-studios/ewe_platform/actions/runs/49183702867) passes 10 of 11 tests because PowerShell starts after the deadline. The marker-gated test now observes both children before the deadline. Windows Server 2025 rerun [49186095056](https://github.com/ewe-studios/ewe_platform/actions/runs/49186095056) passes all 11 focused Bash tests at `e339ba732`.
- [Task 05](tasks/05-cloudflare/task.md) records the authorized provider cleanup and its verified results.
- [Task 06](tasks/06-release-and-safety/task.md) records the approved key lifecycle, emulator, and dependency decisions. #447 retains residual updates after the compatible subset merged.
- Use Tower EweStore for Linux and Windows. Use native macOS and Kiri only for the appropriate Mac checks.
- Keep owner-assisted verification until the other gates finish. Run the external WireGuard handshake and authenticated request last.

The sections below preserve historical observations. Read current states from the shared restart handoff.

## Private libkrun baseline on version 0.0.9

The Mac M5 default install enters the Homebrew path and is blocked.
`ewe_sandbox install --driver libkrun` also exits 1 through the blocked Homebrew path.
After `libepoxy.0.dylib` is removed in the disposable Mac account, `ewe_sandbox doctor --driver libkrun` exits 1 with a generic dynamic-loader error.
The failed install does not restore the library. Restoring it by hand restores its recorded digest and makes the doctor pass.

An explicit `EWE_LIBKRUN` control installs and probes the external library on the Mac.
The Alpine guest reports `aarch64` and prints `ready`.
The child process still receives `DYLD_LIBRARY_PATH` when the parent starts without it.
This result does not verify a private installation.

On Dark Tower Linux, `ewe_sandbox install` exits 0 and selects Firecracker.
Two `ewe_sandbox install --driver libkrun` runs, the libkrun doctor, and the Alpine `ready` boot pass under the explicit `EWE_LIBKRUN` control.
System tracing shows libkrun and firmware load from the unpacked release archive.
No `~/.config/ewe_sandbox/infra/` directory is created.

In the isolated Linux repair check, moving `libkrun.so.1` aside makes doctor and install exit 125.
Install does not restore the missing file. Restoring the original file restores its digest and makes doctor pass.
The current path does not repair its private installation.

## Windows capability baseline on version 0.0.9

The Windows guest runs the verified public release archive `agent_sandbox-agent_sandbox-v0.0.9-x86_64-pc-windows-msvc.tar.gz`.
Its SHA-256 digest is `389e9bb41c287363ea5f1ea9225e87c7b7e37b3d086ed5c36ec3706b9aa48a7f`.
The guest is Windows Server 2022 on Dark Tower.
[Windows guest procedure](../../ci/platform-images/tower-windows-native.md)

`agent_sandbox.exe install` exits 1 and asks for a configured execution host.
`agent_sandbox.exe doctor` exits 0. Docker is not usable without `DOCKER_HOST`, and nested support is available.
`agent_sandbox.exe doctor --driver libkrun` exits 1 and reports that libkrun needs a Linux or macOS build.
`agent_sandbox.exe install --driver libkrun` exits 1 and asks for a configured execution host.
The explicit local libkrun check does not change the supported Windows behavior.
The isolated guest directory remains available for the candidate regression check.

## Private libkrun candidate checks on 12 December 2026

At this checkpoint, the Linux and macOS checks passed on the earlier static runner candidate.
The Windows observation in this section records version 0.0.9 capability behavior.

On Dark Tower Linux, the candidate uses a statically linked libkrun runner and private firmware.
Two default installs reuse the verified generation. The operator still boots after its source package moves.
The doctor reports the exact missing firmware path. Install repairs it without the source package.
The repaired runtime passes doctor and Alpine guest boot. Tracing shows no loader environment variables.
See the [local sandbox guide](../../backends/foundation_sandbox/docs/guides/local/how-to-run-local-sandboxes.md#libkrun-on-linux-and-apple-silicon-macos)
and [packaged runtime regression](../../backends/foundation_sandbox/tests/install/private_runtime.rs).

On an Apple M5 with macOS 27.2.1, the signed candidate install succeeds and reuses its generation.
The standalone operator works after its source package moves. The Alpine guest prints `ready`.
Doctor reports a missing firmware path with status 125. Install repairs the runtime without the source package.
Doctor and guest boot pass after repair. The process maps private firmware and has no loader variables.
See the [Apple Silicon guide](../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#apple-silicon-execution-host)
and [Spec 99 proof record](../../specifications/completed/99-vendored-firecracker-host/progress.md).

The earlier [workflow dispatch](https://github.com/ewe-studios/ewe_platform/actions/runs/48981815511) failed its plan and skipped the Windows matrix.
The later master release rehearsal passed the Windows archive job. Windows retains its client and configuration behavior.

The secure client, agent host separation, and Firecracker example have separate worker assignments.
The sections below record the Cloudflare stream repair and the current Firecracker proof.

| Check | Observation |
| --- | --- |
| Sandbox proof | The December 7 native sandbox job passes. The Cloudflare product stream test times out. [Run](https://github.com/ewe-studios/ewe_platform/actions/runs/47773457576) |
| Cloudflare failure | Seven product tests pass. The raw stream test fails at the client deadline. [Issue 1559](https://github.com/ewe-studios/ewe_platform/issues/1559) |
| Live key management | The December 6 workflow skips the live test step. Real-account verification remains open for this run. [Run](https://github.com/ewe-studios/ewe_platform/actions/runs/47647385909) |
| Firecracker networking | The required Linux test connects from the guest to the host. Issue 1095 closes with this evidence. [Issue 1095](https://github.com/ewe-studios/ewe_platform/issues/1095) |
| Container model host | The container model host depends on the serving command and service supervision. [Issue 1276](https://github.com/ewe-studios/ewe_platform/issues/1276) |

The workflow limits its token to repository read access. [Issue 1038](https://github.com/ewe-studios/ewe_platform/issues/1038)
The Worker readiness check uses a service probe. [Issue 1045](https://github.com/ewe-studios/ewe_platform/issues/1045)
The demo table matches the names and states of all six buttons. [Issue 1366](https://github.com/ewe-studios/ewe_platform/issues/1366)

## Earlier service and runner checks

| Item | Next proof |
| --- | --- |
| Firecracker command-line demo, commit `af4e4543c` | Both guests pass the clean build and runtime proof. [Hosted proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47819812113/job/146644561054) |
| Agent feature combinations | Compile the agent service with its optional model dependency disabled. [Issue 1560](https://github.com/ewe-studios/ewe_platform/issues/1560) |
| Sandbox feature combinations | Identify why the Linux runner terminates Clippy with signal 9. [Issue 1561](https://github.com/ewe-studios/ewe_platform/issues/1561) |
| Key service emulators | Verify workflow selection when a change touches only a provider crate. [Issue 1562](https://github.com/ewe-studios/ewe_platform/issues/1562) |

## Firecracker example

The earlier example proves startup, command output, file transfer, and graceful shutdown on the hosted Linux runner.
[Hosted proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47804407120/job/146578467011)

The two-guest command-line example replaces the earlier fixture-based example.
The build job makes and uploads the image and kernel. The Linux runtime job downloads and verifies them.
The runnable proof checks both Python services, guest Internet access, and independent cleanup.

The first two-job run builds a 536870912-byte ext4 image from an empty directory.
The build installs Python 3.12.3 and Ubuntu certificate package 20240203.
The runtime verifies the download and boots Linux 6.1.155 in both guests.
Both guests pass the Python file check, domain lookup, public certificate check, and Hypertext Transfer Protocol (HTTP) response check.
Host requests to the published ports fail during the TCP handshake.
TCP means Transmission Control Protocol.
[Two-job run](https://github.com/ewe-studios/ewe_platform/actions/runs/47815196750)
[Verified build artifact](https://github.com/ewe-studios/ewe_platform/actions/runs/47815196750/artifacts/16059731429)

The relay fix waits for the guest TCP handshake before sending data.
The runtime also checks each server inside its guest before testing its published port.
The diagnostic run uses the image and kernel from the verified build and compiles the current sandbox programs.
[Diagnostic run](https://github.com/ewe-studios/ewe_platform/actions/runs/47819503002)

The diagnostic verifies the artifact and passes all two-guest runtime checks.
Both services reply from both the guest and the host. The second service survives the first stop.
Both guests stop cleanly. Their published ports and run directories are gone.
[Hosted runtime proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47819503002/job/146633983907)
[Diagnostic artifact](https://github.com/ewe-studios/ewe_platform/actions/runs/47819503002/artifacts/16060162372)
The clean run builds the image and kernel from the example source on a Linux runner.
A second Linux runner downloads artifact `16061956828`, verifies its manifest, and passes all runtime checks.
The build verifies the pinned kernel source, guest Python 3.12.3, and the 536870912-byte image.
[Clean build job](https://github.com/ewe-studios/ewe_platform/actions/runs/47819812113/job/146634972462)
[Clean runtime job](https://github.com/ewe-studios/ewe_platform/actions/runs/47819812113/job/146644561054)
[Download the verified artifact](https://github.com/ewe-studios/ewe_platform/actions/runs/47819812113/artifacts/16061956828)

The artifact contains these SHA-256 (256-bit Secure Hash Algorithm) digests.

| File | Digest |
| --- | --- |
| `rootfs.ext4` | `971d33264273b709470eff4df139a3731e9293f897298776b2e8606fe82fb334` |
| `vmlinux` | `531115c9fee304f3a309109aaeab40c1482a83ba273125c4b6b4e7722ebfbccd` |

## Key management emulator filters

The emulator workflows select changes to their matching provider crates and shared dependencies.
All 17 scheduling cases pass, and both workflows pass syntax checks.

## Cloudflare product stream

The wire test uses the Worker boot limit for Create and the Worker call limit for Exec.
Each limit applies to response headers and body reads.
All eight product tests pass on the hosted runner, including the wire stream test. [Hosted proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47805838513/job/146583579771)

## Spec 77 acceptance audit

The combined pull request landed the feature code. This table preserves the earlier feature evidence and gaps.
This table reports the evidence and gaps for the required scenarios in each row. [Combined feature merge](https://github.com/ewe-studios/ewe_platform/pull/1009)

| Feature | State | Evidence or remaining check |
| --- | --- | --- |
| 00 Contract | Verified | Native tests and the recorded WebAssembly and musl checks cover the contract. |
| 01 Slave core | Verified | The Linux process suite checks execution, input, shutdown, and stream disconnect. Both musl builds pass. |
| 02 Control plane | Verified | Simulation checks create, restore, execution, and stop. The recorded WebAssembly check passes. |
| 03 Guest artifacts | Partial | The store and bounds tests pass. The latest Linux Alpine and Firecracker root download checks report network skips. An earlier Mac run verifies Alpine extraction. |
| 04 Firecracker client | Verified | The generator check is recorded and the Linux test matches a real Firecracker interface. |
| 05 Firecracker driver | Verified | Linux Firecracker 1.15.0 boots in 399 ms. The required guest, network, and cleanup tests pass. |
| 06 Programs and provider | Partial | The CLI and Unix domain socket regression pass, including the clean two-guest demo. Verify the real-socket dropped-create and invalid-input cases, and the deployment-provider end-to-end case. The token-log check has a source scan and no captured-log assertion. |
| 07 Cloudflare control | Partial | Native control tests cover the library. The local runtime skips cases that need container input and output across Durable Objects. Restart with the existing container also skips. |
| 08 Cloudflare Worker | Partial | The local Worker and the container route pass basic acceptance. The large stream, stop, two-guest, and restart cases skip. Verify the two deployment adapters against the required target. |
| 09 Libkrun driver | Partial | The macOS feature suite passes. Verify both physical guest hosts and record each runtime version and boot time. |
| 10 Docker driver | Partial | The latest Linux engine job skips the Alpine and nginx cases because the images are absent. Verify shared acceptance and container operations with the images loaded. |
| 11 Nested sandboxes | Partial | Linux runs real child acceptance, two children, and parent-stop checks. The Docker daemon with no KVM case needs a host with no KVM device. |
| 12 Sandbox images | Partial | Real Firecracker boots the ext4 image. Verify imported ownership and modes and the libkrun image path on a host with block support. |
| 13 Container import | Partial | The Docker import implementation and its tests are present. Verify the Python import, command, and cleanup on Linux with Docker and KVM. |
| 14 Sandboxfile builder | Partial | The builder and cache tests are present. Verify the Firecracker build, the libkrun networked build, and reuse of an unchanged image. Verify the historical unsupported-network case against current driver capabilities. |
| 15 Registry pull | Partial | The OCI registry and differential tests are present. Verify the daemon-free CLI import and the three-layer comparison with Docker export. |
| 16 Docker Sandboxes product | Rejected | The owner's decision D18 excludes the `sbx` driver. |
| 17 Cloudflare Sandbox product | Partial | The hosted wire stream and missing-slave checks pass. Full local product acceptance skips because of issue 1526. |
| 18 Lifetime and stream cost | Linux verified | The cap returns the deadline and removes the real slave process. The deployed Worker proof is pending. [Linux job](https://github.com/ewe-studios/ewe_platform/actions/runs/47831761745/job/146672349369) |

KVM means Kernel-based Virtual Machine. OCI means Open Container Initiative.
[Required Linux runtime](https://github.com/ewe-studios/ewe_platform/actions/runs/47812567426/job/146606495143)
[Clean Firecracker runtime](https://github.com/ewe-studios/ewe_platform/actions/runs/47819812113/job/146644561054)
[Cloudflare runtime](https://github.com/ewe-studios/ewe_platform/actions/runs/47805838513/job/146583579771)
[Cloudflare container input and output](https://github.com/ewe-studios/ewe_platform/issues/1526)
[Cloudflare restart](https://github.com/ewe-studios/ewe_platform/issues/1528)

### Outstanding checks by host

Start after the feature 18 deadline and process cleanup proof. Keep a result for every named test and fail if a required case skips.

- Use one hosted x86-64 Linux job with KVM and Docker for features 03, 06, and 10 to 15. Preload Alpine, nginx, and the Python image. Prepare the pinned OCI fixture. Run the real artifact and provider checks, Docker acceptance, nested guest checks, and image, builder, and registry cases. Run the daemon-free OCI import separately from the Docker export comparison within that job.
- Use a Linux daemon host without a KVM device for the feature 11 refusal case. Use a Linux host with a supported libkrun build for the Linux feature 09 guest case. Record whether the installed libkrun supports block images before selecting the feature 12 and 14 cases.
- Use a supervised Apple Silicon Mac for the feature 09 guest run. Record the libkrun version, actual guest startup time, and enabled capabilities. Run the feature 12 and 14 block cases there when the installed libkrun supports them.
- Use a deployed test Worker for features 07, 08, 17, and 18 cases that need real container port ownership, restart behavior, or the capped RPC path. Record each test outcome and remove the test guest and temporary deployment.

## Feature 12. Producer outcome conservation

The existing tests cover producer sequence state and a cancelled caller after batch completion.
The B3 check adds generated waiter actions and verifies the outcome count after every action.
The check includes a restored in-flight batch and a stopped producer.
The baseline retained one extra outcome after detach.
The fix keeps outcomes for live callers. The Cargo regression check passes on Linux.
[Linux regression and baseline](https://github.com/ewe-studios/ewe_platform/actions/runs/47840213202)

The owner approves spec 77 feature 23. The project template and injectable deployment registry follow the feature 22 deployment task.

## Live Google Cloud key cleanup

The provider records only versions of keys it creates in the live test.
The provider rejects existing key names and checks both versions during cleanup.
A failed cleanup keeps its local record for a retry.
The live test waits for the ownership checks before it creates resources.
[Issue 1566](https://github.com/ewe-studios/ewe_platform/issues/1566)

The pending provider revision must use generated key and version payloads.
The hosted package check also requires a shorter deployment function.
[Hosted package check](https://github.com/ewe-studios/ewe_platform/actions/runs/47808946439/job/146596733380)

The simulated requests found a missing `cryptoKeys` path segment in the create call.
[Issue 1582](https://github.com/ewe-studios/ewe_platform/issues/1582)
The repair adds that segment and reuses generated Cloud KMS message types for the REST body and version state.
The provider extracts emulator startup to keep live ownership checks separate from local process management.

The package audit detects a cycle through the emulator and deployment test dependencies.
Move the vendored protocol generator into a crate that has no backend or deployment dependencies.
Keep the existing generated module path as a public re-export. Run the unchanged package check.
[Issue 1586](https://github.com/ewe-studios/ewe_platform/issues/1586)

The generated types no longer introduce a package publishing cycle. The hosted publish dry run passes.
Windows converts the vendored source line endings during checkout and fails the exact-byte manifest check.
The Git attribute preserves the original protocol bytes on each host.
[Publish dry run](https://github.com/ewe-studios/ewe_platform/actions/runs/47826900947/job/146665708786)
[Issue 1592](https://github.com/ewe-studios/ewe_platform/issues/1592)

The consolidated candidate passes four local checks for Google Cloud Key Management Service (KMS).
These checks cover name collisions, partial creation, cleanup retries, and the emulator deployment.
Live Google Cloud verification of this candidate remains pending.

## Sandbox package feature powerset

The `powerset-depth` setting bounds the Cargo Hack combination list.
`foundation_sandbox` uses `powerset = true` with depth one and keeps its named profiles.
The depth-one powerset applies to the Clippy step only; the named runs keep the test coverage.
The sandbox Clippy step passes in the CI image with a 16 GB memory cap on Dark Tower.
The plan and the four powerset tests pass on Dark Tower.
[Pull request 1981](https://github.com/ewe-studios/ewe_platform/pull/1981)
The current hosted package and end-to-end checkpoints are listed above.

### Shared live key service test lifecycle

The manual command and hosted workflow use the same Key Management Service (KMS) test selector.
The selector lists each exact test before it permits any live test to start.
It rejects missing credentials, a missing test, and a skipped test with distinct results.
The five Apple Silicon selector tests pass with a fake Cargo executable.
Five checks of the hosted credential gate pass with fake values.
The three no-op lifecycle tests pass with both provider features.
Both provider test names are listed. Both test bodies skip with an empty environment.
No live provider verification runs in this check.

[#1483](https://github.com/ewe-studios/ewe_platform/issues/1483) · [#2133](https://github.com/ewe-studios/ewe_platform/issues/2133)

### Local emulator key service compatibility

The Apple Silicon envelope regression passes against the pinned localgcp 0.6.0 emulator.
The envelope rejects the wrong key, and cleanup closes the emulator listener.
The upstream release and main revision still have the reported behavior.
The draft report stays in the workbench. The issue stays open.

[Issue 1117](https://github.com/ewe-studios/ewe_platform/issues/1117) · [Draft report](tasks/06-release-and-safety/localgcp-kms-compatibility.md)

### Google Cloud test teardown

The shared selector removes the old cloud command that lists versions during teardown.
The typed provider checks only the key versions that the test owns.
Three locked Apple Silicon tests pass with fake provider responses.
The legacy issue stays open until master contains the shared selector.
The two recovery issues track separate verified gaps.

[#1114](https://github.com/ewe-studios/ewe_platform/issues/1114) · [#2278](https://github.com/ewe-studios/ewe_platform/issues/2278) · [#2279](https://github.com/ewe-studios/ewe_platform/issues/2279)

### Amazon Web Services key cleanup

Cleanup attempts both recorded Amazon Web Services (AWS) keys.
A later cleanup skips each confirmed deletion and keeps each unfinished record.
Five locked Apple Silicon tests pass against a fake provider.
The checks cover replay, exact invalid-state errors, malformed errors, and rejected ownership records.
The generated messages match the pinned model. The generator rejects a changed source file.

[#2279](https://github.com/ewe-studios/ewe_platform/issues/2279) · [#2281](https://github.com/ewe-studios/ewe_platform/issues/2281)

### Retain live key cleanup state

Live tests create provider state files with owner-only access before provisioning.
On Unix, the state directory also uses mode 0700.
Cleanup still runs once. Failure keeps the original state file and the original error.
Six locked Apple Silicon tests pass with fake resources.
The tests cover a dropped future and a failed write.
The retained record reopens through the owner-only file helper.
The 35 file store tests and the WebAssembly compile check also pass.

[#2278](https://github.com/ewe-studios/ewe_platform/issues/2278) · [#2281](https://github.com/ewe-studios/ewe_platform/issues/2281)

### AWS partial test deployment rollback

The Amazon Web Services (AWS) provider reserves state before provisioning.
It saves each known key before it starts another request.
Rollback reports the provisioning error and any cleanup failure.
Eleven locked Apple Silicon fake tests pass. They include existing records, invalid partial state, and failed writes.
The test does not contact AWS or start the emulator.

[Issue 2281](https://github.com/ewe-studios/ewe_platform/issues/2281)

### Native key service credential selection

The native host resolves the AWS and Google Cloud credential sources.
It also resolves the AWS endpoint override after the explicit endpoint choice.
The backend requires supplied credentials or an explicit metadata source.
Four locked transport fakes and 12 native key-selection tests pass on Apple Silicon.
The tests use fake credentials and send no requests to a live service.

[Issue 1484](https://github.com/ewe-studios/ewe_platform/issues/1484)

## Task 03 Firecracker recovery on 14 December 2026

[Issue #1580](https://github.com/ewe-studios/ewe_platform/issues/1580) now has a recovery path for a surviving direct monitor.
The [recovery checks](tasks/03-operator-and-runtime/task.md#firecracker-recovery-checks-for-1580) use the existing process file and saved guest endpoint.
The manager reopens the record, checks guest readiness and stops the selected guest.

Kiri on Linux Arm64 passes 33 Firecracker driver tests and seven manager restore tests.
The driver tests include a real socket ownership check and a simulated monitor with a file record store.
The published port test checks release on stop. It does not prove a live restart.
The container lacks `/dev/kvm`. Verify the [guide](../../backends/foundation_sandbox/docs/guides/release/how-to-run-linked-firecracker.md#recover-a-surviving-guest) on a host that preserves a guest.

A two-guest restart test now uses the existing Sandbox E2E workflow.
The replacement operator reads both original guest markers and stops one guest.
The test checks that the second monitor stays live and that its guest still accepts commands.
The local Linux Arm64 container lacks `/dev/kvm`. The hosted boot result remains open.

The Linux Arm64 test binary compiles. All 40 Firecracker driver and manager restore tests pass.
The required live check fails before boot in Kiri. The probe reports missing virtualization and guest tools.

### Task 06, decision 26, 14 December 2026

The [dependency audit](tasks/06-release-and-safety/dependency-audit.md) covers the workspace, linked operator and upstream Firecracker.
Current master already removes the duplicate linked Firecracker patch for #2314.
The lock refresh clears six unsoundness warnings across the two product locks.
Keep #447 open. Issue #2317 tracks the incompatible cryptography changes.

The follow-up for decision 26 confirms the old cryptography dependency on both Linux operator targets.
The audit record identifies the required upgrade for each product lock.

The direct P-256 update passes a macOS build check.
Both Linux operator trees resolve the new authentication dependency.
The older series remains through the public signing-key dependency.

The keychain moves to `age` 0.13.0.
All four macOS provisioning tests pass, including the legacy passphrase fixture.
The #2317 advisory stays open in both graphs through `jwt-simple`.

### Current follow-up verification on 15 December 2026

The hosted Firecracker run [49331097441](https://github.com/ewe-studios/ewe_platform/actions/runs/49331097441) completed successfully.
Its `sandbox-e2e` job runs `firecracker::e2e::e2e_recover_surviving_guests_after_operator_exit` and reports the named test as passed.
The job sets `EWE_SANDBOX_E2E_REQUIRED=1` and uses its built Linux guest and Firecracker binary.
The job reports 461 passed and no failures. This closes the hosted #1580 criterion for this source.

A current-source sandbox-only release rehearsal is next. It uses the manifest-matched candidate `agent_sandbox-v0.0.10`.
The run may build packages, assemble the available catalog, verify signatures, test installation, and boot guests.
It must not push a tag, publish a release, upload images, or deploy a Worker.
A manual sandbox-only run without private registry inputs cannot prove the version 6 catalog.
Keep #2076 open until one source revision produces and validates all required version 6 inputs.

The live restart passes on hosted Linux AMD64 and native Dark Tower at `ea2d46d9b`.
Both original guests accept commands after the old operator exits.

### Issue #1137 emulation acceptance on 15 December 2026

The exact master-equivalent Kiri QEMU run passes all 74 selected slave tests, including the configurable RPC deadline regression.
The guest uses its descriptor-based path walk when `openat2` returns `ENOSYS`. That fallback succeeds, so the unsupported syscall does not need a test skip.
The owner accepts this passing fallback as satisfying the reported failure. Issue [#1137](https://github.com/ewe-studios/ewe_platform/issues/1137) is closed.
The second guest accepts commands after the first guest stops.
The test ends with no Firecracker process or recovery run directory in its test lane.
[Hosted restart result](https://github.com/ewe-studios/ewe_platform/actions/runs/49331097441/job/151800186990)

## Task 01 shared libkrun on 15 December 2026

Dark Tower Linux AMD64 passes shared runtime diagnosis and guest launch at master `ff0e58a2b`.
The signed fixture loads a private sibling, rejects it when missing, and repairs it offline.
The real guest prints `ready` after the original package moves out of the input directory.
[Task 01 verification and checksums](tasks/01-private-libkrun/task.md#dark-tower-shared-runtime-verification)

## Feature 11 Linux lint checks on 15 December 2026

Dark Tower passes the exact installer Docker-test lint profile on master `ff0e58a2b`.
Issue [#1588](https://github.com/ewe-studios/ewe_platform/issues/1588) is closed.
The [strict Linux sandbox profiles](../../specifications/92-sandbox-and-agent-rpc-closure/features/11-green-the-landing/feature.md#strict-linux-package-checks-on-15-december-2026) pass with the #1581 repairs.
The topic uses integration base `295b5806f`. Repeat the checks on master before closing #1581.

## Published Firecracker recovery for issue 1580

The native topic adds a persistent operator child for direct Firecracker launches with published Transmission Control Protocol (TCP) ports.
The child keeps the listeners and a writable image lease until it collects the guest processes.
The manager must save the ready record before it commits publication.
The isolated Linux Arm64 run passes all 36 Firecracker driver tests.
It checks stale ownership, pre-commit death, a partial start request, and a lost acknowledgement.
The helper uses the remaining launch budget for the initial request.
The combined run passes 114 control checks with the manager source and tests from `6f2997491`.
The added cases cover ready-state visibility, uncertain reattachment, and cleanup retry.
Scoped Clippy passes on Linux Arm64 with invocation allowances for existing diagnostics and two lint names from the newer compiler.
The Linux two-guest service proof requires the manager changes and the live test topic.
The linked jail supervisor retains its existing exit policy.
Hosted run [49416144737](https://github.com/ewe-studios/ewe_platform/actions/runs/49416144737), job `152104084905`, reports 468 passed and one failed.
The new helper failed before guest boot because its specification omitted the Firecracker driver.
No published-service recovery assertion ran. The fixture now selects Firecracker explicitly before launch policy validation.
The corrected run [49419131195](https://github.com/ewe-studios/ewe_platform/actions/runs/49419131195), job `152114743209`, reports 468 passed and one failed before guest boot.
The test manager had no guest network configuration, so the driver rejected Host mode.
No recovery assertion ran. The retry adds the default network configuration and reads the monitor PID from the committed owner identity.
The next run [49422168986](https://github.com/ewe-studios/ewe_platform/actions/runs/49422168986), job `152125292672`, passed 468 tests and failed after guest boot.
The second published port accepted a connection but returned no data before the operator exit.
The initial test probes run before the hard kill. No operator-exit recovery assertion ran.

The readiness handshake fix passes in hosted run [49425286217](https://github.com/ewe-studios/ewe_platform/actions/runs/49425286217/job/152136094757) on source `dc27cde5182d2467da1f211872ab5bf4d7ffb612`.
The named test reports operator exit, reattachment to both guests, first guest stop, and success for the second service.
The sandbox step reports 469 passed and 0 failed.
This is automated Linux AMD64 verification. The guide's manual commands were not run separately.
Issue [#1580](https://github.com/ewe-studios/ewe_platform/issues/1580) remains open pending master verification.

## Native acceptance after pull request 2361

The [exact master sandbox job](https://github.com/ewe-studios/ewe_platform/actions/runs/49442566462/job/152195444757) passes both Firecracker restart tests and 469 tests in total.
GitHub closes [#1580](https://github.com/ewe-studios/ewe_platform/issues/1580). The downloaded demonstration still fails guest Domain Name System (DNS) under [#2428](https://github.com/ewe-studios/ewe_platform/issues/2428).

The existing Dark Tower Windows guest verifies the version 0.0.10 rehearsal package.
The Windows operator passes authenticated remote install check, signed enrollment, fresh List, Docker guest command, guest file check, and Stop.
The native disk image suite passes 14 acceptance tests at master `b22af4aa4`, including the fractional timestamp before the Unix epoch.
See the [Windows guide and evidence](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#native-windows-package-and-client-verification).
The public current-package and physical-client checks remain open. The owner defers the offsite WireGuard repeat.

### Authentication integration for issue 2317

All 11 locks select the patched authentication dependencies.
The linked operator, Worker, sandbox demo and remaining dependency tree checks pass.
OpenSSL verifies all three old signatures and three new signatures.
The Rust compatibility test verifies old tokens and signs and verifies new tokens with the same keys.
The combined patch includes the runtime test dependency and authentication update.
Keep issues #2317 and #447 open for master verification.

## Registry base and Linux guest verification

The #2459 fixture now serves a tar archive that matches its declared media type.
Both Apple Silicon image profiles pass the Sandboxfile test and seven registry tests per profile.
The focused Linux AMD64 Sandboxfile test also passes.
See the [registry verification record](../../specifications/completed/77-foundation-platform-sandbox/progress.md#registry-base-fixture-verification).

The [hosted Firecracker run](https://github.com/ewe-studios/ewe_platform/actions/runs/49477456051) passes on master `1b5ba1e85`.
It includes 469 sandbox tests, both operator-restart checks, and guest name resolution in the downloaded demo.
The seven named Linux lint checks on the same revision support the closure of [#1581](https://github.com/ewe-studios/ewe_platform/issues/1581).

GitHub now shows #2496 as merged. Dark Tower Linux also passes seven checks at `786ecc19f`.
Two tests cover image imports after disconnect. Five tests cover the agent storage provider.
The compiler cache reports 710 disk hits and zero errors in this run.

## Verification after the merge on 15 December 2026

GitHub shows [#2492](https://github.com/ewe-studios/ewe_platform/pull/2492) and [#2487](https://github.com/ewe-studios/ewe_platform/pull/2487) on master.
All 147 paths from #2492 match the tested branch at `43156c2d3`.
Master revision `c62768359` passes all 15 focused release tests on Apple Silicon.
The [producer digest checks](https://github.com/ewe-studios/ewe_platform/blob/c62768359/ci/test_sandbox_preset_handoff.py#L70-L126) close #2500.
The hosted release still needs the signed version 6 catalog and matching guest files.
The named workload check still needs two approved Cloudflare Access users.

## Native upgrade on 16 December 2026

[Pull request #2518](https://github.com/ewe-studios/ewe_platform/pull/2518) replaces path-only native sandbox storage.
The [upgrade guide](../../backends/foundation_sandbox/docs/guides/local/how-to-migrate-native-storage.md) covers existing hosts and new installations.
The [verification record](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#native-migration-verification-on-16-december-2026) covers Linux, Windows and macOS.

## Task 04 on 16 December 2026

The caller cancellation check passes on macOS.
[Issue 2527](https://github.com/ewe-studios/ewe_platform/issues/2527) tracks the missing service operation.
Both background command checks pass on Dark Tower Linux.

## Task 06 on 16 December 2026

The owner selects a separate Docker Hub repository under `ewestudios`.
Use `docker.io/ewestudios/agent-rpc-preset` for the private preset images.
Leave the existing build image unchanged.
The [candidate check](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#candidate-check-on-16-december-2026) records the catalog mismatch.

## Local Worker verification on 16 December 2026

The Mac prepares JavaScript, JavaScript with WebAssembly, and Rust with the installed Worker tools.
The local Kiri guest runs two different Python programs. Each owner receives the expected reply.
The Worker denies anonymous, foreign and cross-project calls. Both owners stop their own workloads.
The test removes its temporary image. The hosted two-project run remains open.

The [release checks](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#dependency-and-build-checks-on-16-december-2026) cover the private destination and package selection.

## Native migration for all enrolled hosts

The owner approves migration for all enrolled hosts.
The registry identity selects storage. The managed listener keeps the trusted enrollment identity.
[Verification](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#enrolled-host-verification) covers all three host systems.
[Issue 2529](https://github.com/ewe-studios/ewe_platform/issues/2529) tracks the separate transfer limit check.

## Task 07 transfer verification

The paired transfer checks pass on Linux and macOS. Both stores preserve earlier data after rejection.
The personal agent service has no persistent file command. The provider tests cover its paired filesystem.
The separate encrypted archive remains unchanged.

## Windows storage verification

The native store creates the private workload directory with owner-only access.
Dark Tower Windows passes the two upload checks and both directory access checks.
The [verification record](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#private-workload-staging-on-16-december-2026) covers issue 2534.

## Private Docker Hub upload

Both Linux builds pass the model check.
The [verified image index](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#private-multi-platform-image-on-16-december-2026) contains both tested images.
The protected Cloudflare upload and production release signature remain open.

## Production tag and storage merge on 16 December 2026

The owner authorizes production release `agent_sandbox-v0.0.10` from `4ccd0f2fd`.
The [rehearsal](https://github.com/ewe-studios/ewe_platform/actions/runs/49611141049) passes all package jobs, both native preset jobs and installed guest boot.
The [production run](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875) uses the signed tag.
The older draft stays private under a separate name. All 36 files retain their original digests.
The later [storage merge](https://github.com/ewe-studios/ewe_platform/pull/2518) uses `f12ea9fc9`.
The production tag excludes that merge.

## Downloaded demo repair

The [Firecracker replay](../../specifications/completed/77-foundation-platform-sandbox/progress.md#downloaded-firecracker-demo-on-16-december-2026) passes on Dark Tower.
The [follow-up pull request](https://github.com/ewe-studios/ewe_platform/pull/2544) includes the test discovery and demo repairs.

## Model continuation on 16 December 2026

The [agent service](../../backends/foundation_ai_agentrpc/README.md#continue-a-model-turn-after-disconnect) cancels on disconnect by default.
The optional continuation policy retains one answer in the same conversation.
The native tests verify deadlines, instance destruction and service shutdown. The Worker build check passes.

## Controlled recovery on 16 December 2026

All three [Task 04](tasks/) recovery checks pass locally.
The [agent test](../../backends/foundation_ai_agentrpc/examples/cf-agent-rpc/test/model-continuation.mjs) saves one answer after disconnect with a local model.
The [native operator and Worker](../../specifications/completed/77-foundation-platform-sandbox/progress.md) recover command output and exit code 19.
The image service accepts a complete context once. The original caller can read the result after the listener restarts.
Hosted checks and production release verification remain open.

Dark Tower passes the [Firecracker boot and both recovery tests](../../specifications/completed/77-foundation-platform-sandbox/progress.md#firecracker-storage-fixture-on-16-december-2026).

The [Linux regression run](../../specifications/completed/77-foundation-platform-sandbox/progress.md#recovery-regression-checks-on-16-december-2026) passes with three focused reruns.
Windows links the operator test target with the compiler cache enabled.

The [Linux installer](../../specifications/completed/77-foundation-platform-sandbox/progress.md#linux-installer-on-16-december-2026) passes 40 isolated tests on Dark Tower.
The current production tag predates this change.

The [native key service test](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#native-google-cloud-test-selection-on-16-december-2026) passes offline selection checks.
The live verification remains open. No billed resource starts during this check.

The [key service recovery checks](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#key-service-cleanup-recovery-on-16-december-2026) pass.
The selected cleanup command never starts a new deployment. The native provider still needs live verification.

The [native recovery lint check](../../specifications/completed/77-foundation-platform-sandbox/progress.md#native-recovery-lint-on-16-december-2026) passes for the reduced production build.
The broader test target still reports warnings.

Both [separate provider builds](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#separate-provider-builds) pass the recovery check on Linux and macOS.

The [sandbox regression checks](../../specifications/completed/77-foundation-platform-sandbox/progress.md#sandbox-test-checks-on-16-december-2026) pass 48 Linux tests.
The macOS run passes 17 offline container tests. Three cleanup checks pass.
Both Linux packages pass in [release run 49664915875](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875).

All eight [production Linux artifacts](../../specifications/completed/77-foundation-platform-sandbox/progress.md#production-linux-package-inspection-on-16-december-2026) pass offline inspection.
The release uses the approved tag at `4ccd0f2fd`. The separate storage and installer changes require a later release.

Four Linux checks pass for [stored image verification](../../specifications/completed/77-foundation-platform-sandbox/progress.md#stored-image-verification-on-16-december-2026).
The full offline Cloudflare selection passes 133 tests on macOS. Hosted checks remain separate.

[Automatic guest capacity](../../specifications/completed/77-foundation-platform-sandbox/progress.md#automatic-guest-disk-capacity-on-16-december-2026) passes 44 Linux checks and 24 macOS import checks.
The four production package jobs pass. The native preset jobs follow the package jobs.

The [command cancellation checks](../../specifications/completed/77-foundation-platform-sandbox/progress.md#command-cancellation-on-16-december-2026) pass all nine cases on Dark Tower.
The current macOS block storage suite passes 23 tests, including failed partial writes and cleanup retries.

The [tagged Windows checks](../../specifications/completed/77-foundation-platform-sandbox/progress.md#tagged-platform-checks-on-16-december-2026) pass on Dark Tower.
The macOS command and concurrent build rerun passes 59 checks.

The [full operator and guest checks](../../specifications/completed/77-foundation-platform-sandbox/progress.md#full-operator-and-guest-checks-on-16-december-2026) pass on Linux.
Both native preset jobs pass. GitHub accepts the environment review and queues the production image upload.

The [production kernel and preset checks](../../specifications/completed/77-foundation-platform-sandbox/progress.md#production-preset-verification-on-16-december-2026) pass for all four native entries.
The staged Mac operator boots before and after repair. The protected Worker image upload succeeds.

[All seven preset entries](../../specifications/completed/77-foundation-platform-sandbox/progress.md#version-6-preset-inputs-on-16-december-2026) match the production inputs.
The current [local Worker checks](../../specifications/completed/77-foundation-platform-sandbox/progress.md#local-cloudflare-checks-on-16-december-2026) cover both image classes and two private services.

[Feature 08 name verification](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#feature-08-name-verification-on-16-december-2026) confirms the new crate and executable names.
Scenario B6 again checks for the obsolete name from the original plan.

The [native activation checks](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#accepted-activation-on-16-december-2026) pass on macOS.
Seven transport cancellation tests pass. A pending information request stops when the caller leaves.

Dark Tower Linux passes the activation and receipt checks.
The [personal Agent](../../specifications/completed/83-agent-rpc-serving-system/progress.md#personal-agent-storage-on-16-december-2026) recovers the same session across restart.
The [staged version 6 installation](../../specifications/completed/77-foundation-platform-sandbox/progress.md#staged-version-6-installation-on-16-december-2026) passes on Apple M5.

The [installed agents](../../specifications/completed/77-foundation-platform-sandbox/progress.md#linux-version-6-installation-on-16-december-2026) answer the capability check on Linux and macOS.
The [updated creation fixture](../../specifications/completed/83-agent-rpc-serving-system/progress.md#local-creation-recovery-on-16-december-2026) passes the Kiri rerun without residual containers or tags.

The [native selection checks](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#native-deployment-selection-on-16-december-2026) reproduce both deadline races and pass after the fix.

The [build check review](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#build-checks-on-16-december-2026) confirms the merged test pool, Windows diagnosis and linked host.
Issues #2443, #2274 and #1598 close. Both pinned formatter commands pass on the candidate.

The [published release](RELEASE.md) passes independent signature and inventory checks. The Mac public installer caches the verified catalog.
The [issue register](../resumables/sandbox-ai-rpc.progress.md) contains 174 closed and 64 open issues after #2138 closes.
The register excludes newer reports, including #2462 and #2577.

The hosted Linux network test and linked operator builds close #1430 and #1663. The register now has 176 closed and 62 open issues.
The pinned reactor formatter passes for #2286. No assertion changes.

The unchanged provider suite passes all six tests on macOS. Issue #2294 closes. The register has 177 closed and 61 open issues.

The [native receipt tests](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#receipt-replay-on-16-december-2026) pass seven cases. Issue #2578 tracks identifier reuse across uploads.

On the local Worker, both termination commands now wait for accepted container activation. The name stays free after termination.

The [receipt storage checks](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#receipt-storage-checks-on-16-december-2026) pass 11 offline Cloudflare cases.

The [native process restart checks](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#native-receipt-restart-on-16-december-2026) pass all eight cases on macOS and Linux.

## Signed installation guide on 16 December 2026

[Website pull request 1](https://github.com/ewe-studios/ewe-sandbox/pull/1) updates the signed installer and sample for #1840.
The [operator instructions](../../docs/sandbox.md) correct the release tag and guest name for #2580.
The macOS installation and link checks pass. Publication and the hosted Linux guest check remain open.

[Master verification](../../specifications/completed/77-foundation-platform-sandbox/progress.md#master-verification-on-16-december-2026) closes #1572, #2168 and #2198. GitHub confirms 180 closed and 58 open entries.

Issue #2287 closes after all three image command tests pass on Dark Tower.

The [registry check](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#registry-package-verification-on-16-december-2026) closes #2292 and #2293. The register has 183 closed and 55 open entries.

The [live website](https://ewe-studios.github.io/ewe-sandbox/) passes installation on macOS. The Linux check needs #2583.
The [recovery guide](../../backends/foundation_sandbox/docs/guides/release/how-to-run-linked-firecracker.md) uses the verified private socket for #2582.

The [registry consumer review](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#registry-consumers-on-16-december-2026) closes eight issues. GitHub confirms 191 closed and 47 open register entries.

The [Cloudflare archive check](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#cloudflare-deployment-archive-on-16-december-2026) passes without default features. The default registry build still needs #2586.

The [transport archive checks](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#transport-archive-checks-on-16-december-2026) close #2298, #2304 and #2307. The register has 194 closed and 44 open entries.

## Public Linux sample on 16 December 2026

[Run 49704645862](https://github.com/ewe-studios/ewe-sandbox/actions/runs/49704645862) verifies the released guest and kernel.
Firecracker returns `Hello from the sandbox.`
Issue #1840 closes. The original register has 195 closed and 43 open entries.

## Two-agent Firecracker check on 16 December 2026

Dark Tower builds the linked operator and separate guest program from the preview source.
The jailed build adds all five files and exports a 384 mebibyte disk.
The check reuses a verified Linux 6.1.155 kernel.
Both Firecracker agents stream two text events each. The second agent answers again after the first stops.
Both run directories disappear. The disk checksum stays the same.
The hosted two-agent check for #1686 remains open.

[Agent guest guide](../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#start-an-agent-guest) · [Issue 2585](https://github.com/ewe-studios/ewe_platform/issues/2585)

## Linux libkrun and stable Cargo on 16 December 2026

Dark Tower verifies the same guest disk on Fedora 44 with libkrun 1.19.8 and Linux 6.12.62.
Both agents stream their own replies. The second responds after the first stops.
Both run directories disappear. The original disk checksum stays unchanged.
The hosted job now installs the pinned protocol compiler without the nightly Cargo environment.
The hosted kernel builds still need verification.

[Agent guest guide](../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#start-an-agent-guest) · [Issue 2587](https://github.com/ewe-studios/ewe_platform/issues/2587)

## Registry checks on 16 December 2026

The [catalog checks](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#catalog-registry-on-16-december-2026) close #2311.
The original register now has 196 closed and 42 open issues.
The [Cloudflare simulation](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#cloudflare-registry-simulation-on-16-december-2026) passes.
The public default package check still needs the corrected Workers dependency.

## Native verification on 16 December 2026

[Commit 2d8637f568](https://github.com/ewe-studios/ewe_platform/commit/2d8637f568) limits the three WireGuard imports to Linux.
The shared selection type stays available on macOS. The Mac check passes. Issue #331 closes.
The original register has 197 closed and 41 open entries.
Dark Tower passes five complete guest command suites. [Issue 866](https://github.com/ewe-studios/ewe_platform/issues/866) remains open for the transport wake race.

[Issue 981](https://github.com/ewe-studios/ewe_platform/issues/981) closes after nine Linux kernel checks.
The register has 198 closed and 40 open issues.
The Linux musl tunnel build passes. The automated guard for #1249 remains open.

The Ubuntu Sandbox job now checks the Linux musl tunnel feature for #1249.
The local compile, workflow lint and shell syntax checks pass. Hosted verification remains open.

## Rejected Worker uploads on 16 December 2026

The [local Worker check](../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-a-rejected-upload) accepts a 64 kibibyte part on macOS.
Oversized, corrupt and short uploads return one error and no receipt. The same name accepts a valid retry.
Dark Tower passes all 13 workload tests, including the paired storage tests for [issue 2590](https://github.com/ewe-studios/ewe_platform/issues/2590).
The first part reaches storage before the source supplies the next part.
The service removes rejected parts and receipts. A disconnected transfer cannot activate before or after expiry.

## Linked operator prerequisites on 16 December 2026

The [hosted build](https://github.com/ewe-studios/ewe_platform/actions/runs/49707957120) reaches Firecracker and fails to link the system call filter library.
The two-agent job now installs the release prerequisites and checks both library forms for [issue 2591](https://github.com/ewe-studios/ewe_platform/issues/2591).
Workflow and shell checks pass. The [operator guide](../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#start-an-agent-guest) lists the Ubuntu package. Hosted verification remains open.

## Native R2 on 16 December 2026

The [independent source check](tasks/07-deployment-storage/task.md#independent-native-r2-read-measurement) verifies the application read limit for #2589.
All 23 database contract tests pass on macOS and Dark Tower Linux.

## Cloudflare package evidence on 16 December 2026

The [feature checks](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#cloudflare-deployment-feature-checks-on-16-december-2026) pass 70 native tests and both WebAssembly builds.
The clean archive passes without default features. The default registry package still needs the Workers repair in #2586.

## Image and route checks on 16 December 2026

The [operator checks](../../specifications/completed/77-foundation-platform-sandbox/progress.md#operator-image-commands-on-16-december-2026) close #997.
The [initial route checks](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#initial-route-checks-on-16-december-2026) pass locally.
[Task 05](tasks/05-cloudflare/task.md#hosted-ownership-check-for-issues-2167-1784-and-1881) requires a hosted check with two owners.
Issue #1881 reopens for this check. The register contains 199 closed and 39 open issues.

The same 23 native R2 contract tests now pass on macOS, Linux and Windows.

The [Python image workflow](../../specifications/completed/77-foundation-platform-sandbox/progress.md#python-image-import-on-16-december-2026) also passes on a real Linux guest.
The 13 Worker workload tests pass again on macOS with the stable compiler.

## Full Docker export on 16 December 2026

All 21 Linux import tests pass. The [200 MiB export](../../specifications/completed/77-foundation-platform-sandbox/features/13-container-image-source/feature.md#export-and-archive-verification-on-16-december-2026) has at most 65,536 bytes awaiting a write.
All four signed operator checks pass on Dark Tower. Issue #2594 tracks the separate automated harness.

## Google Cloud cleanup on 16 December 2026

All seven [offline ownership tests](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#google-cloud-ownership-recovery-on-16-december-2026) pass on macOS for #2363.
The provider retains an uncertain request and retries cleanup only for confirmed versions.

The [owner image fixture](../../specifications/completed/77-foundation-platform-sandbox/progress.md#owner-image-isolation-on-16-december-2026) now passes on Dark Tower with separate source and sandbox storage.

## Cloud checks on 16 December 2026

The [Google Cloud package suite](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#google-cloud-ownership-recovery-on-16-december-2026) passes all eight tests, including the two local emulators.
The hosted client check also passes. The live account check remains separate.
The [four local Worker instances](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#local-token-isolation-on-16-december-2026) reject all 12 mismatched requests with distinct tokens.
Issue #2462 remains open for credential isolation and permission checks before deployment.

## Installation and dependency verification on 16 December 2026

Both [first installations](../../specifications/completed/77-foundation-platform-sandbox/progress.md#signed-installer-comparison-on-16-december-2026) exit successfully on Dark Tower.
The operator needs more than 150 seconds before it reports success. The intermittent shutdown issue #2139 remains open.
The [dependency check](tasks/06-release-and-safety/dependency-audit.md#clean-operator-resolution-on-16-december-2026) distinguishes a missing manifest in #2577 from the separate workspace update in #447.

The [required Linux operator check](../../specifications/completed/77-foundation-platform-sandbox/progress.md#required-linux-operator-check-on-16-december-2026) passes for #2594.
The test rejects missing prerequisites and verifies guest output byte for byte.

## Docker import on 16 December 2026

The [Linux and macOS checks](../../specifications/completed/77-foundation-platform-sandbox/progress.md#docker-imports-without-a-default-command-on-16-december-2026) pass for #2599.
The Linux size check rejects the oversized Docker image and leaves no temporary resources.
Issue #2602 tracks the separate cache behavior.

## Host permission checks on 16 December 2026

The [offline checks](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#cloudflare-permission-checks-on-16-december-2026) cover explicit provider denials and partial failures.
The owner approves separate host records for deployment progress and single-use receipts.

## Local image commands on 16 December 2026

The [Docker import check](../../specifications/completed/77-foundation-platform-sandbox/progress.md#local-image-tag-commands-on-16-december-2026) verifies separate startup commands for issue #2602.
Dark Tower verifies the tags across separate processes. The disk and manifest keep their original checksums.
A repeated import without a command keeps the saved command when the tag still selects the same disk.

## Read-only deployment status on 16 December 2026

The [receipt checks](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#permanent-receipt-history-on-16-december-2026) cover issue #2578.
Each host reserves the identifier before it issues a receipt. The owner can read the result after the workload stops.
The native restart test and the local Cloudflare container test verify that reads cannot start another workload.
The native program test on Apple silicon verifies that replacement in one sandbox leaves only the new receipt ready.
Dark Tower passes strict lint and 18 focused tests, including receipt recovery and the streamed image import.

## WireGuard coverage on 16 December 2026

The [five encrypted transport checks](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#wireguard-transport-checks-on-16-december-2026) pass on macOS and Linux.
The intermittent failures in #1794 and #1808 remain open.
The [parallel macOS run](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#workload-cancellation-watchdog-on-16-december-2026) passes all 17 cases after the watchdog fix for #2613.

## Docker push results on 16 December 2026

The [Docker stream tests](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#docker-push-verification-on-16-december-2026) verify both completion formats for #2615.
A deployment can save the returned manifest digest before the registry check.

## Personal provisioning recovery on 16 December 2026

The [macOS checks](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#personal-provisioning-recovery-on-16-december-2026) cover retries after a confirmed refusal.
A fresh client reuses its Worker and records the Access application before the next read.
The client refuses an ambiguous provider change or a stale registration. Hosted verification remains open under #2462.

## Release and host checks on 16 December 2026

The [public installation](https://github.com/ewe-studios/ewe-sandbox/actions/runs/49704645862/job/153110163774) passes on Linux.
The sandbox router and WireGuard checks pass on macOS and Linux.
The original intermittent reports remain open. Issue #2617 tracks a separate kernel file permission failure.

The [package checks](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#package-compatibility-on-16-december-2026) verify candidate Workers 0.3.0 with published Types 0.1.5.
Publication and the clean Firecracker dependency check remain open.

## Native agent lint on 16 December 2026

All five strict lint profiles and 19 focused tests pass on macOS for #2619.

## Installer and authentication checks on 16 December 2026

Dark Tower boots the linked Firecracker operator with both file creation masks for #2617.
The authentication lint profile for #2620 and all three standard route tests pass.
Issue #2622 tracks a separate native startup failure that also occurs on the original revision.

## Public installation on 16 December 2026

The owner requires one curl command piped to Bash. Site commit 7a9e44a and both platform guides use this command for #2621.
The installer retrieves the public key and checks the release automatically. Manual checks remain optional.
The full installation from the published source passes on Apple silicon macOS with version 0.0.10.

## Package verification on 19 December 2026

[Pull request #2644](https://github.com/ewe-studios/ewe_platform/pull/2644) contains the repairs for #2632 and #2633.
The [package evidence](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#final-mac-package-checks-on-19-december-2026) covers the Mac checks.
The [Worker preparation](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#personal-worker-preparation-on-19-december-2026) passes offline.
Issue #2636 still needs a working guest image service and two owner registrations.

## Operation history on 20 December 2026

The owner approves the common task model. [Task 08](tasks/08-operation-history/task.md) records the proposed fields, commands, recovery rules and acceptance examples.
The owner requires task storage on both the client and the control plane. Both stores synchronize progress. Work on named deployment continues separately.

## Verification on 20 December 2026

| Assignment | Worker | Result | Next check |
| --- | --- | --- | --- |
| [Signed package](../../specifications/completed/77-foundation-platform-sandbox/progress.md) | provider | The local 0.0.11 build verifies the static Linux guest. | Sign the package and test installation. |
| [Named deployment](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md) | named_workloads | Project A lists workloads. Its update stops at the first provider read. Project B lacks a callback. | Verify all four formats on both projects. |
| [Client history](tasks/08-operation-history/task.md) | local_deployer | The client stores operation events and recovery requests. | Verify interrupted uploads, cleanup and command coverage. |
| [Control plane history](tasks/08-operation-history/task.md) | named_workloads | The native and Worker builds pass. Three focused tests pass. | Check the complete contract and recovery across both stores. |

The [Linux routing check](https://github.com/ewe-studios/ewe_platform/actions/runs/50649758604) passes. Issue #2720 is closed.

## Specification status on 20 December 2026

The [closure checklist](closure-checklist.md) covers four specifications. Assignment counts do not show specification closure.

| Specification | Remaining evidence |
| --- | --- |
| 77 | Verify the package repairs in a signed release after 0.0.10. |
| 83 | Confirm both owners can run independent hosted workloads. Native lifecycle checks pass. |
| 92 | Complete the shared hosted check and confirm the hosted test matrix. The [dependency review](https://github.com/ewe-studios/ewe_platform/issues/447) remains open. |
| 100 | Verify all four formats and cleanup through the local Deployer on both projects. |

The shared check uses each owner's own project. It requires no cross-owner sign-in attempt.
[Task 08](tasks/08-operation-history/task.md) adds operation history to the workbench.

## Operation recovery checks on 20 December 2026

The [recovery guide](../../backends/foundation_sandbox/docs/guides/local/how-to-recover-a-sandbox-task.md) describes the new commands.
The Mac passes 214 tests. The run excludes four network tests.
A separate test confirms that a replacement client restores a cancellation request.
The local Worker retains its history after a restart. Two concurrent recovery requests produce one claim.
The client tests confirm activation after a lost upload response. Cleanup retries preserve the selected deployment.
Both owners can list workloads. Project A passes all four formats and cleanup. The two-project check continues.

## Project and fetch history

The Mac passes 217 tests. Four external network tests stay outside this run.
The focused project and fetch tests pass after the final fixture change. Strict lint passes.
The project test rejects a plan and confirms that the task store saves safe input details before provider changes.
The fetch test uses a simulated control plane. Recovery verifies the caller and selected deployment before it streams the response.
The [guide](../../backends/foundation_sandbox/docs/guides/local/how-to-recover-a-sandbox-task.md) lists the commands that need original inputs.

## Paired live deployment on 20 December 2026

Both owners pass the [four-format check](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#hosted-publication-check-on-20-december-2026).
The operator completes the Rust check with the saved registrations after a temporary error.
Both workload lists and both cleanup queues are empty. The provider confirms removal of all ten temporary Workers.
The [hosted agent check](../../specifications/completed/83-agent-rpc-serving-system/progress.md#hosted-personal-agent-prerequisites-on-20-december-2026) requires separate agent and model services.

## Signed local package verification

The [signed version 0.0.11 installation](../../specifications/completed/77-foundation-platform-sandbox/progress.md#local-version-0011-package-verification-on-20-december-2026) passes on Apple silicon.
The installer rejects a modified archive. The two signature checks use the committed release public key.
This result covers the local Mac package only. It excludes Linux and Windows packages and a new runtime catalog.

## Hosted agent results and task recovery on 20 December 2026

Both owners use the same agent name and get different replies. Each turn has one completion.
The [hosted agent check](../../specifications/completed/83-agent-rpc-serving-system/progress.md#hosted-positive-agent-check-on-20-december-2026) verifies independent histories and empty lists.
The provider confirms removal of four temporary Workers, two Access applications, two container applications, six namespaces and two image tags.
The original sandbox projects retain their registrations and policies. The owner excludes cross-owner sign-in tests.

The full Mac image suite passes 534 tests. Four external tests stay outside the run.
The restart test starts the ignored child helper twice. The helper has no separate test case.
The [image build guide](../../backends/foundation_sandbox/docs/guides/local/how-to-build-images-on-a-sandbox-host.md) covers recovery by receipt.
Task history still needs the remaining timing and tool version fields and hosted verification.

## Task timing after the master merge

[Pull request #2722](https://github.com/ewe-studios/ewe_platform/pull/2722) merges at `27d4eeb94`.
The follow-up records observed request deadlines, retry times and sandbox build versions.
The Mac passes 19 focused checks. A controlled clock confirms that reopening the store preserves the original retry time.
The [recovery guide](../../backends/foundation_sandbox/docs/guides/local/how-to-recover-a-sandbox-task.md) explains the two timing summaries.

## Final available checks on 20 December 2026

[Pull request #2753](https://github.com/ewe-studios/ewe_platform/pull/2753) adds the timing and version fields.
All 19 focused tests pass on both macOS and Linux. The Windows host does not respond.
The two original projects run matching Workers from `b701efb0d`.
The [hosted list check](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#hosted-list-task-history-on-20-december-2026) passes independently for both owners.
The second read changes only the local revision. Each history retains one server result.
Local fixtures cover interrupted publication, concurrent recovery and cancellation. These scenarios have no hosted result.
The [hosted matrix](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#hosted-matrix-checks-on-20-december-2026) and the dependency issues remain separate.
