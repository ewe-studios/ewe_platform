# Sandbox, artificial intelligence (AI) and agent remote procedure call (RPC) backlog

13 December 2026 · [Draft pull request 2157](https://github.com/ewe-studios/ewe_platform/pull/2157) · `consolidation/sandbox-release-and-security-followup`

The initial review covers 149 open GitHub issues. The platform checks add #2116, #2118, #2120, #2125, and #2128 through #2139. The guest, package, storage, and lockfile checks add #2141, #2144 through #2146, #2154, #2155, and #2167. The Windows generator audit adds #524. The Docker build audit adds #2168. The total is 174. Each issue has one owner.
The table uses original GitHub titles. Each link opens the source report.
A report can describe an old failure. Check the current code before a repair.

## Resume on either machine

1. Open `.workbenches/resumables/sandbox-ai-rpc.progress.md` in the main checkout.
2. Check local changes and the current branch before you resume work.
3. Fetch master and the assigned branch. Read the latest worker record and check its evidence.
4. Use the assigned worktree. Keep the current Cargo storage and its locks.
5. Record the machine, revision, test, result, blocker and next check after each batch.
6. Submit the backlog and worker records in a separate pull request to master. Verify the remote files.
7. Refresh both machine copies. Preserve any newer local evidence.

The Mac uses `.worktrees/closure-integration` for integration. The table lists worker directories under `.worktrees`.
Dark Tower uses `~/Dev/ewe_platform` for the main checkout and `~/Dev/ewe-worktrees/release-producer` for package checks.
Use Dark Tower for Linux and Windows checks. Windows covers the client and installation. Native Windows libkrun stays outside this scope.
Use the latest committed copy at `.workbenches/resumables/sandbox-ai-rpc.progress.md` if a local copy is missing.
Read the shared backlog from the master branch.

```sh
git fetch origin master
git show origin/master:.workbenches/resumables/sandbox-ai-rpc.progress.md
```

## Evidence on 12 December 2026

- The [Linux run](https://github.com/ewe-studios/ewe_platform/actions/runs/48936866223/job/150512265136) passes #1517 and #1559 with a local Worker. Separate live deployment checks remain open.
- Dark Tower boots Firecracker and libkrun with the same static operator. Two clients enroll while the listener runs.
- Dark Tower passes concurrent enrollment, strict certificate verification, and three Firecracker startup sweep tests. The affected code is on master. Issues #1704, #1705, and #1707 are ready for closure review.
- Apple Silicon verifies signed offline firmware repair and guest boot with both release services unavailable. The offline repair change is in #2121.
- The full Apple Silicon package smoke and eight Dark Tower release tool tests pass. The package fixes for #2118 and #2120 are in #2121. Hosted signed release verification remains open.
- The integrated Dark Tower regression verifies a 1024-processor libkrun probe and retains the configured scheduling limit for #2116.
- The owner deliberately deleted the original Cloudflare demo. The authorized temporary restoration passed the #2125 hosted smoke. The worker verified deletion of the temporary Worker and its run-owned app. The older app remains for an owner decision.
- The #1637 patch checks socket readiness after notification registration. Three signed Apple Silicon package checks imported all 150,026,240 bytes at the existing five-second deadline.

## Approved follow-up plans

- [Image verification](../sandbox-agent-closure/tasks/02-image-verification/task.md) sets the default and explicit integrity checks.
- [Operator and runtime](../sandbox-agent-closure/tasks/03-operator-and-runtime/task.md) records capacity, version, inspection, restart, and blob storage outcomes.
- [Agent lifecycle](../sandbox-agent-closure/tasks/04-agent-lifecycle/task.md) keeps an accepted Cloudflare creation under its owner when the waiting client disconnects.

The owner can see the same sandbox identity and its creation progress through `ewe_sandbox list`.
A client wait deadline does not stop an accepted creation. Execution deadlines and explicit owner cancellation stay separate.
Keep cancellation guards for operations that require a live caller.

## Ownership

| Worker | Mac directory | Branch | Issues |
| --- | --- | --- | --- |
| [agent_specs](../sandbox-agent-closure/workers/agent_specs/progress.md) | `fix-personal-grants` | `fix/standalone-locks-followup` | 82 |
| [host_specs](../sandbox-agent-closure/workers/host_specs/progress.md) | `release-producer` | `fix/447-sandbox-dependency-maintenance` | 62 |
| [tower_checks](../sandbox-agent-closure/workers/import_1637/progress.md) | `foundation-diskimage` | `fix/sandbox-release-install-2145-2146` | 30 |

## Completion rules

- Work only in the assigned worktree. Keep the main checkout free of worker edits.
- Use a separate branch for handoff changes. Never push directly to master.
- Keep follow-up product changes in pull request 2157. Wait for owner approval before any merge.

- Check high severity issues first within each related group. Use the current worker queues after the verified #1637 fix.
- Coordinate shared source files before edits. Only the integration owner updates the shared branch.
- Record test evidence and the remote revision for each fix. Link a guide for each sandbox workflow.
- For duplicates, link the surviving issue. For obsolete reports, give evidence and the decision.
- Keep blocked issues visible. Name the missing condition and next check.
- Confirm GitHub closure before marking an issue complete. Keep every row for future checks.
- Run the outside-network WireGuard handshake and authenticated request last. Continue local checks now.


## Acceptance checks outside the issue queues

| Check | State |
| --- | --- |
| Linux Arm64 execution | The owner accepts Debian Arm64 with nested virtualization on Apple M5. The staged GNU Arm64 package boots both drivers. [Boot evidence](../../specifications/100-sandbox-hosts-and-deployment/progress.md#feature-06-ordinary-arm64-activation-on-apple-m5) |
| Current staged release | Verify the exact signed candidate, catalog, installation and clean boot. The prior Debian boot validates the host path. [Rehearsal](https://github.com/ewe-studios/ewe_platform/actions/runs/49004728114) |
| Sandbox consolidation | Check Plan, sandbox end-to-end and aggregate status at the latest revision. [Draft #2157](https://github.com/ewe-studios/ewe_platform/pull/2157/checks) |
| Offline disk builder | Keep this prototype on its draft. Check containment, correctness, resource use, performance and hosted status. [Draft #2143](https://github.com/ewe-studios/ewe_platform/pull/2143/checks) |
| External WireGuard | Run the outside-network handshake and authenticated request after the other checks. |
| Packaging hygiene triage | #116 overlaps the WireGuard dependency and warning items only. Its separate macro, packager and filesystem work remains open. [Issue #116](https://github.com/ewe-studios/ewe_platform/issues/116) |

## agent_specs

The Mac passes installation, repeat installation, update and offline repair with a signed test archive.

Mac enrollment and bearer tests pass for the code on master. The new model catalog failure regression passes on #2121. Continue live access separation checks with two owners.

### Agent enrollment and access

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#905](https://github.com/ewe-studios/ewe_platform/issues/905) | medium | Closed on master | foundation_agent_rpc: the enroll CSR comes from OS entropy, so a DST run is not replayable |
| [#906](https://github.com/ewe-studios/ewe_platform/issues/906) | medium | Closed on master | foundation_agent_rpc: accept_access_secrets has no test |
| [#802](https://github.com/ewe-studios/ewe_platform/issues/802) | medium | Certificate compatibility approved | foundation_agent_rpc: the legacy certificate service refuses RefreshAccess |
| [#682](https://github.com/ewe-studios/ewe_platform/issues/682) | low | Activity recording approved | foundation_agent_rpc no longer records a client's last-seen time |
| [#930](https://github.com/ewe-studios/ewe_platform/issues/930) | medium | Closed on master | foundation_auth hides the key-list parser that a Worker needs for AGENT_RPC_SECRET_PUBLIC_KEYS |
| [#1002](https://github.com/ewe-studios/ewe_platform/issues/1002) | medium | Draft verification passed | foundation_agent_rpc: the thin orchestrator keeps instances per isolate |
| [#1005](https://github.com/ewe-studios/ewe_platform/issues/1005) | low | Gap confirmed | foundation_agent_rpc: the D1 object_key index needs a migration note |
| [#1004](https://github.com/ewe-studios/ewe_platform/issues/1004) | low | Explicit owner selection approved | foundation_agent_rpc: the test reset hook needs one owner |

### Model catalog and inference

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#907](https://github.com/ewe-studios/ewe_platform/issues/907) | low | Closed on master | foundation_agent_rpc: LocalCatalog and BackgroundLoader have no test |
| [#1232](https://github.com/ewe-studios/ewe_platform/issues/1232) | medium | Hosted evidence verified | agent-rpc: the remote catalog cannot serve Workers AI through the Worker AI binding |
| [#1271](https://github.com/ewe-studios/ewe_platform/issues/1271) | medium | Hosted evidence verified | cf-sandbox-demo: the third model path is a deterministic echo, not a model |
| [#931](https://github.com/ewe-studios/ewe_platform/issues/931) | medium | Existing evidence verified | ApiModelConfig.api_key_secret is a String and cannot name a Secrets Store binding |
| [#677](https://github.com/ewe-studios/ewe_platform/issues/677) | medium | Gap confirmed | foundation_ai: provider backends still mint IDs from the global scru128 generator |
| [#191](https://github.com/ewe-studios/ewe_platform/issues/191) | low | Gap confirmed | foundation_ai: BashTool timeout stops waiting but never kills the child process |
| [#470](https://github.com/ewe-studios/ewe_platform/issues/470) | low | Gap confirmed | foundation_ai keeps two #[deprecated] builder shims |
| [#626](https://github.com/ewe-studios/ewe_platform/issues/626) | medium | Closed on master | gemm-f16 inline assembly fails on macOS arm64: instruction requires fullfp16 |
| [#405](https://github.com/ewe-studios/ewe_platform/issues/405) | low | Closed on master | infrastructure_llama_bindings: build.rs produces 51 clippy warnings under -D warnings |

### Agent builds and tests

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#2155](https://github.com/ewe-studios/ewe_platform/issues/2155) | medium | Draft standalone locks pass | Refresh the AgentRPC WebAssembly integration lockfile |
| [#2100](https://github.com/ewe-studios/ewe_platform/issues/2100) | medium | Closed on master | Case-duplicate spec 83 learnings files break checkouts on macOS |
| [#1906](https://github.com/ewe-studios/ewe_platform/issues/1906) | medium | Draft Mac lint passed | Restore the strict AgentRPC package check |
| [#1843](https://github.com/ewe-studios/ewe_platform/issues/1843) | low | Draft verification passed | Make cf-agent-loop pass standalone strict Wasm Clippy |
| [#1684](https://github.com/ewe-studios/ewe_platform/issues/1684) | low | Existing evidence verified | macOS native SSE reconnect fixture can stall with default test threads |
| [#1671](https://github.com/ewe-studios/ewe_platform/issues/1671) | medium | Draft Mac lint passed | Agent RPC strict lint fails for default and minimal features |
| [#1652](https://github.com/ewe-studios/ewe_platform/issues/1652) | low | Draft verification passed | Gate the agent RPC QR code dependency with its host feature |
| [#1643](https://github.com/ewe-studios/ewe_platform/issues/1643) | low | Draft verification passed | ai_agentrpc exits with an error for top-level help |
| [#1635](https://github.com/ewe-studios/ewe_platform/issues/1635) | low | Native profile verified | Agent RPC API-only build warns about disabled local models |
| [#1584](https://github.com/ewe-studios/ewe_platform/issues/1584) | low | Native profile verified | Remote-only native agent build emits local model warnings |
| [#1180](https://github.com/ewe-studios/ewe_platform/issues/1180) | medium | Existing evidence verified | Time-source guard rejects the documented agent shutdown clock |
| [#1007](https://github.com/ewe-studios/ewe_platform/issues/1007) | low | Draft verification passed | foundation_db: pre-existing wasm warnings break a strict consumer |

### Hosted streams and connections

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#1517](https://github.com/ewe-studios/ewe_platform/issues/1517) | high | Local Worker verified | sandbox-cloudflare: e2e_cf_json_unary fails on master with a non-JSON answer |
| [#1559](https://github.com/ewe-studios/ewe_platform/issues/1559) | high | Local Worker verified | Cloudflare product stream test times out during the sandbox proof |
| [#866](https://github.com/ewe-studios/ewe_platform/issues/866) | medium | Needs current Linux proof | HTTP/1.1 streaming path loses a wake: frames wait while the connection stays parked |
| [#989](https://github.com/ewe-studios/ewe_platform/issues/989) | low | Closed on master | foundation_connectrpc: the router treats request_url.url as a path and answers an empty 404 |
| [#1564](https://github.com/ewe-studios/ewe_platform/issues/1564) | medium | [Cancellation policy approved](../sandbox-agent-closure/tasks/04-agent-lifecycle/task.md#approved-cancellation-policy) | Stop pending ConnectRPC unary calls when the caller cancels |
| [#890](https://github.com/ewe-studios/ewe_platform/issues/890) | medium | Existing proof | foundation_sandbox: the port client send and send_sse methods return unsupported |
| [#888](https://github.com/ewe-studios/ewe_platform/issues/888) | medium | Existing evidence verified | foundation_sandbox: the internal ContainerService cannot feed or signal a remote command |

### Worker deployment and routes

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#2167](https://github.com/ewe-studios/ewe_platform/issues/2167) | high | Hosted reproduction verified; plan pending | Pass the verified Access principal to named Cloudflare workload handlers |
| [#1784](https://github.com/ewe-studios/ewe_platform/issues/1784) | high | Needs hosted proof | Connect named sandbox deploy to Cloudflare workload formats |
| [#1881](https://github.com/ewe-studios/ewe_platform/issues/1881) | medium | Check evidence | Handle initial Workers route propagation after named deployment |
| [#1847](https://github.com/ewe-studios/ewe_platform/issues/1847) | high | Check evidence | Order Worker publication cleanup after the receipt settles |
| [#1937](https://github.com/ewe-studios/ewe_platform/issues/1937) | medium | Closed on master | Report the registry stage when a Cloudflare image push times out |
| [#1659](https://github.com/ewe-studios/ewe_platform/issues/1659) | low | Closed on master | Two-agent demo can call Create before its control socket accepts requests |
| [#1647](https://github.com/ewe-studios/ewe_platform/issues/1647) | low | Closed on master | The Cloudflare demo buffers a control error before applying its limit |
| [#1482](https://github.com/ewe-studios/ewe_platform/issues/1482) | medium | Closed as obsolete | The persistent Cloudflare demo has no scheduled probe |
| [#1266](https://github.com/ewe-studios/ewe_platform/issues/1266) | medium | Closed on master | cf-sandbox-demo: mise run deploy ignores EWE_DEMO_NAME and overwrites the persistent demo |
| [#997](https://github.com/ewe-studios/ewe_platform/issues/997) | medium | Needs platform proof | foundation_deployment_platform: the CLI image flow test is missing |
| [#924](https://github.com/ewe-studios/ewe_platform/issues/924) | medium | Existing evidence verified | foundation_sandbox: the provider id maps Docker and Cloudflare drivers to Firecracker |
| [#913](https://github.com/ewe-studios/ewe_platform/issues/913) | medium | Closed on master | spec77: the plans name ewe_deployables::cloudflare, which spec 70 deleted |

### Cloudflare builds and generation

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#524](https://github.com/ewe-studios/ewe_platform/issues/524) | low | Draft checkout simulation passes; Windows run open | foundation_codegentools: generated Cloudflare types look stale on Windows |
| [#2125](https://github.com/ewe-studios/ewe_platform/issues/2125) | high | Closed on master | Fix the missing timer build error in the Cloudflare demo |
| [#1802](https://github.com/ewe-studios/ewe_platform/issues/1802) | low | Needs platform proof | Synchronize the generated Cloudflare public import order |
| [#1702](https://github.com/ewe-studios/ewe_platform/issues/1702) | medium | Needs platform proof | Cloudflare generation removes the typed DNS patch |
| [#1695](https://github.com/ewe-studios/ewe_platform/issues/1695) | medium | Closed on master | Generate a usable Cloudflare DNS batch patch item |
| [#1656](https://github.com/ewe-studios/ewe_platform/issues/1656) | low | Draft Mac verification passed | Focused macOS sandbox tests report unused Cloudflare helpers |
| [#1632](https://github.com/ewe-studios/ewe_platform/issues/1632) | low | Draft verification passed | Remove WebAssembly warnings surfaced by the sandbox Worker build |
| [#1628](https://github.com/ewe-studios/ewe_platform/issues/1628) | medium | Needs platform proof | Standalone Cloudflare examples use a missing Cargo profile |
| [#1573](https://github.com/ewe-studios/ewe_platform/issues/1573) | medium | Needs Linux profile proof | Gate Cloudflare test helpers by their sandbox consumers |
| [#961](https://github.com/ewe-studios/ewe_platform/issues/961) | low | Closed on master | ci: the sandbox-cloudflare job may need more than 60 minutes |
| [#960](https://github.com/ewe-studios/ewe_platform/issues/960) | low | Draft test compiles | foundation_sandbox: the product PID 1 test depends on /bin/ps, which ubuntu:24.04 may omit |
| [#959](https://github.com/ewe-studios/ewe_platform/issues/959) | low | Draft documentation verified | foundation_sandbox: the product donor check uses the image layer, not docker export |

### Cloudflare capabilities

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#952](https://github.com/ewe-studios/ewe_platform/issues/952) | low | [Scope approved](../sandbox-agent-closure/tasks/05-cloudflare/task.md) | Cloudflare product: one image for each container class is not supported |
| [#953](https://github.com/ewe-studios/ewe_platform/issues/953) | low | [Scope approved](../sandbox-agent-closure/tasks/05-cloudflare/task.md) | Cloudflare product: an exec with a terminal (pty) is not supported |
| [#954](https://github.com/ewe-studios/ewe_platform/issues/954) | low | [Scope approved](../sandbox-agent-closure/tasks/05-cloudflare/task.md) | Cloudflare product: a caller cannot fetch a TCP port inside a sandbox |
| [#955](https://github.com/ewe-studios/ewe_platform/issues/955) | low | [Scope approved](../sandbox-agent-closure/tasks/05-cloudflare/task.md) | Cloudflare product: container snapshots are not supported |
| [#956](https://github.com/ewe-studios/ewe_platform/issues/956) | low | [Scope approved](../sandbox-agent-closure/tasks/05-cloudflare/task.md) | Cloudflare product: an outbound HTTP allow list is not supported |
| [#957](https://github.com/ewe-studios/ewe_platform/issues/957) | low | [Scope approved](../sandbox-agent-closure/tasks/05-cloudflare/task.md) | Cloudflare product: bucket mounts and directory backups are not supported |

### Key services and cloud dependencies

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#1592](https://github.com/ewe-studios/ewe_platform/issues/1592) | medium | Line-ending fixture verified | Windows checkout changes vendored Cloud KMS protocol hashes |
| [#1586](https://github.com/ewe-studios/ewe_platform/issues/1586) | high | Needs platform proof | Shared Cloud KMS bindings create a package publishing cycle |
| [#1582](https://github.com/ewe-studios/ewe_platform/issues/1582) | high | Closed on master | Live Google key creation omits the cryptoKeys collection path |
| [#1499](https://github.com/ewe-studios/ewe_platform/issues/1499) | medium | Manifest verified on Mac | foundation_gcp_kms proto_manifest test fails on Windows |
| [#1487](https://github.com/ewe-studios/ewe_platform/issues/1487) | low | Closed on master | The localgcp provider cannot run two deployments in one process |
| [#1485](https://github.com/ewe-studios/ewe_platform/issues/1485) | medium | Closed on master | foundation_deployment and foundation_gcp_kms are absent from the CI matrix |
| [#1484](https://github.com/ewe-studios/ewe_platform/issues/1484) | medium | Gap confirmed | The AWS and GCP KMS backends read credentials from global variables |
| [#1483](https://github.com/ewe-studios/ewe_platform/issues/1483) | medium | Gap confirmed | foundation-ci live-kms duplicates the KMS test-resource deployment |
| [#2133](https://github.com/ewe-studios/ewe_platform/issues/2133) | medium | [Lifecycle repair approved](../sandbox-agent-closure/tasks/06-release-and-safety/task.md) | Manual live KMS task provisions keys before selecting disabled tests |
| [#2136](https://github.com/ewe-studios/ewe_platform/issues/2136) | medium | Closed on master | Keep the runtime release fixture key at the test boundary |
| [#1122](https://github.com/ewe-studios/ewe_platform/issues/1122) | medium | Gap confirmed | Cloud KMS gRPC path: H2Transport is h2c only, so the real Cloud KMS endpoint (TLS) is unreachable |
| [#1119](https://github.com/ewe-studios/ewe_platform/issues/1119) | low | Draft documentation verified | Spec 92 feature 03: the task table names GenerateDataKey and ScheduleKeyDeletion, which Cloud KMS v1 does not define |
| [#1117](https://github.com/ewe-studios/ewe_platform/issues/1117) | low | Needs platform proof | localgcp Cloud KMS: Encrypt ignores additional_authenticated_data and Decrypt returns garbage instead of an error for a wrong key |
| [#1114](https://github.com/ewe-studios/ewe_platform/issues/1114) | low | Gap confirmed | live-kms teardown fails on a transient GCP error right after the billing link |
| [#1110](https://github.com/ewe-studios/ewe_platform/issues/1110) | medium | Needs platform proof | foundation_deployment_docker: the Docker probe cannot reach the OrbStack daemon that the CLI reaches |
| [#1901](https://github.com/ewe-studios/ewe_platform/issues/1901) | medium | Draft compile check passed | Declare secret as a required feature for native KMS test targets |

## host_specs

Dark Tower boots both guest types and verifies firmware repair. Three startup tests pass for #1707.

The master evidence closes #1704, #1705, and #1707. The staged Arm64 package passes checksum and firmware checks. The owner accepts the Debian Arm64 nested boot on Apple M5. The staged GNU Arm64 archive boots both drivers. Hosted signed release checks remain open.

### Operator and release packages

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#2120](https://github.com/ewe-studios/ewe_platform/issues/2120) | high | Draft verification passed | Include Cloudflare administration in the sandbox package smoke check |
| [#2118](https://github.com/ewe-studios/ewe_platform/issues/2118) | high | Draft verification passed | Accept the canonical sandbox guest asset in the signed release gate |
| [#2116](https://github.com/ewe-studios/ewe_platform/issues/2116) | low | Draft verification passed | Report the native libkrun virtual processor limit on Linux |
| [#2102](https://github.com/ewe-studios/ewe_platform/issues/2102) | high | Signing and install fixtures pass | Keep Sandbox releases private until signature verification passes |
| [#2076](https://github.com/ewe-studios/ewe_platform/issues/2076) | high | Local version 6 verified; hosted producer open | Hosted preset catalog and worker archive do not match the version 6 catalog contract |
| [#2058](https://github.com/ewe-studios/ewe_platform/issues/2058) | low | Draft dependency graph passed | Windows operator profile reports libloading as an unused dependency |
| [#1848](https://github.com/ewe-studios/ewe_platform/issues/1848) | low | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/1848#issuecomment-7663928142) | Expose the installed sandbox operator version |
| [#1845](https://github.com/ewe-studios/ewe_platform/issues/1845) | high | Staged package and Arm64 boot pass | Install the required LLVM linker for static sandbox packages |
| [#1842](https://github.com/ewe-studios/ewe_platform/issues/1842) | high | Staged package and Arm64 boot pass | Supply Linux UAPI headers for the static sandbox release operator |
| [#1840](https://github.com/ewe-studios/ewe_platform/issues/1840) | medium | Public endpoint absent | Public Sandbox Pages installer still serves the old sample-script path |
| [#1828](https://github.com/ewe-studios/ewe_platform/issues/1828) | high | Draft offline repair verified | Use the trusted private libkrun library directory during the host probe |
| [#1666](https://github.com/ewe-studios/ewe_platform/issues/1666) | medium | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/1666#issuecomment-7663539915) | Released v0.0.8 guest rejects Sandboxfile ADD |
| [#1665](https://github.com/ewe-studios/ewe_platform/issues/1665) | medium | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/1665#issuecomment-7663539176) | Let automated sandbox installs authenticate release metadata |
| [#1663](https://github.com/ewe-studios/ewe_platform/issues/1663) | low | Unused helper absent | Firecracker build reports an unused network error helper |
| [#1660](https://github.com/ewe-studios/ewe_platform/issues/1660) | low | Import warning absent | Gate the SandboxHost CLI import for macOS installer builds |
| [#1701](https://github.com/ewe-studios/ewe_platform/issues/1701) | low | Import warning absent | Gate the sandbox host import by its command users |

### Firecracker startup and recovery

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#1598](https://github.com/ewe-studios/ewe_platform/issues/1598) | Unspecified | Local linked boot passed | Build a self-contained sandbox host with vendored Firecracker source |
| [#1580](https://github.com/ewe-studios/ewe_platform/issues/1580) | low | Reattachment still absent | Firecracker cannot reattach an existing guest after a daemon restart |
| [#1430](https://github.com/ewe-studios/ewe_platform/issues/1430) | medium | Linked route supersedes helper | foundation_sandbox: the test host cannot find the agent-fc-net binary |
| [#981](https://github.com/ewe-studios/ewe_platform/issues/981) | low | Tower kernel tests passed | foundation_sandbox: the kernel name resolves only the pinned Firecracker name |
| [#1792](https://github.com/ewe-studios/ewe_platform/issues/1792) | medium | Historical package passed | Keep the Firecracker demo build usable when a runner has no Ubuntu package sources |
| [#1686](https://github.com/ewe-studios/ewe_platform/issues/1686) | medium | Rule present; hosted replay pending | Keep KVM permissions during the hosted sandbox agent demo build |
| [#1707](https://github.com/ewe-studios/ewe_platform/issues/1707) | high | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/1707#issuecomment-7657764916) | Preserve durable sandbox state during the Firecracker startup sweep |

### Enrollment and readiness

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#1704](https://github.com/ewe-studios/ewe_platform/issues/1704) | high | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/1704#issuecomment-7657763123) | Issue sandbox invites while the service runs |
| [#1705](https://github.com/ewe-studios/ewe_platform/issues/1705) | high | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/1705#issuecomment-7657764047) | Set the issuer key identifier on managed enrollment certificates |
| [#1594](https://github.com/ewe-studios/ewe_platform/issues/1594) | medium | Legacy gap confirmed | Legacy native enrollment helper omits the required nonce |
| [#1967](https://github.com/ewe-studios/ewe_platform/issues/1967) | low | Gap confirmed | Host credentials reuse the error-message size limit |
| [#1808](https://github.com/ewe-studios/ewe_platform/issues/1808) | medium | Check evidence | WireGuard Create stream can miss the ready guest update |
| [#1250](https://github.com/ewe-studios/ewe_platform/issues/1250) | medium | Mac readiness tests passed | create_with_progress has no readiness, so the create stream waits on a timer |
| [#1794](https://github.com/ewe-studios/ewe_platform/issues/1794) | medium | Check evidence | Diagnose intermittent saved WireGuard probe timeout |

### WireGuard transport

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#2095](https://github.com/ewe-studios/ewe_platform/issues/2095) | low | Draft profiles passed | foundation_wireguard reports unused native dependencies without features |
| [#1249](https://github.com/ewe-studios/ewe_platform/issues/1249) | low | Tower musl build passed | foundation_nativeapis: the TUN data plane does not build for musl (ioctl request type) |
| [#529](https://github.com/ewe-studios/ewe_platform/issues/529) | medium | Native Windows failure reproduced | foundation_wireguard: does not compile on Windows (Unix-only fd and socket paths) |
| [#331](https://github.com/ewe-studios/ewe_platform/issues/331) | low | Mac data-plane check passed | foundation_wireguard dataplane_tests has unused imports on non-Linux hosts |
| [#225](https://github.com/ewe-studios/ewe_platform/issues/225) | low | Gap confirmed | wireguard poll timeouts are constants instead of configuration |
| [#224](https://github.com/ewe-studios/ewe_platform/issues/224) | low | Gap confirmed | wireguard RelayFrame encode panics on a payload over 2048 bytes |
| [#222](https://github.com/ewe-studios/ewe_platform/issues/222) | low | Warning absent on Mac | foundation_wireguard build reports an irrefutable if let warning in netio |
| [#115](https://github.com/ewe-studios/ewe_platform/issues/115) | medium | Partly fixed; gaps remain | foundation_wireguard + netstack: tunnel flapping, misrouting, dead endpoint discovery, socket lifetime, const limits |

### Host creation and builds

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#2154](https://github.com/ewe-studios/ewe_platform/issues/2154) | medium | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/2154#issuecomment-7663574156) | Keep image verification metadata inside the native file boundary |
| [#2144](https://github.com/ewe-studios/ewe_platform/issues/2144) | high | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/2144#issuecomment-7663573457) | Preserve guest-root path containment under Linux emulation |
| [#980](https://github.com/ewe-studios/ewe_platform/issues/980) | low | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/980#issuecomment-7663928823) | foundation_sandbox: ImageStore::resolve does not re-check the root image digest |
| [#1736](https://github.com/ewe-studios/ewe_platform/issues/1736) | high | Mac Create tests passed | macOS sandbox Create tests hang in the CLI profile |
| [#1629](https://github.com/ewe-studios/ewe_platform/issues/1629) | high | Mac downstream check passed | Malformed sandbox create arguments break dependent package builds |
| [#1626](https://github.com/ewe-studios/ewe_platform/issues/1626) | medium | Draft runner Clippy passed | Sandbox Clippy fails in feature combinations without the CLI |
| [#1581](https://github.com/ewe-studios/ewe_platform/issues/1581) | high | Draft minimal Clippy passed | Sandbox finite feature profiles expose strict Clippy failures |
| [#2128](https://github.com/ewe-studios/ewe_platform/issues/2128) | high | Draft Clippy passed | Check the static libkrun archive request without a constant assertion |
| [#2129](https://github.com/ewe-studios/ewe_platform/issues/2129) | high | Draft Clippy passed | Remove redundant must-use from the pinned sandbox image result |
| [#2130](https://github.com/ewe-studios/ewe_platform/issues/2130) | high | Draft Clippy passed | Document the errors from the no-TLS HTTPS fallback methods |
| [#2131](https://github.com/ewe-studios/ewe_platform/issues/2131) | high | Draft Clippy passed | Initialize the retained libkrun firmware handle |
| [#2132](https://github.com/ewe-studios/ewe_platform/issues/2132) | high | Gap reproduced | Restore strict lint checks for two sandbox CLI profiles |
| [#2134](https://github.com/ewe-studios/ewe_platform/issues/2134) | high | Draft profile checks passed | Gate the guest download fixture by the image installer |
| [#2135](https://github.com/ewe-studios/ewe_platform/issues/2135) | high | Draft physical verification passed | Lease the private writable disk for a jailed Firecracker image import |
| [#2137](https://github.com/ewe-studios/ewe_platform/issues/2137) | high | Draft boundary check passed | Keep Cloudflare browser timeout construction out of the CLI boundary |
| [#2138](https://github.com/ewe-studios/ewe_platform/issues/2138) | low | Draft Windows cross-check passed | Keep the reactor out of the native VFS-only dependency graph |
| [#2139](https://github.com/ewe-studios/ewe_platform/issues/2139) | medium | Published issue reproduced | Published Linux Firecracker installer can stay running after success |
| [#1572](https://github.com/ewe-studios/ewe_platform/issues/1572) | medium | Mac dispatch tests passed | Local sandbox run requires a remote address |

### Platform dependencies

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#447](https://github.com/ewe-studios/ewe_platform/issues/447) | high | Compatible dependency updates pass in draft | Dependencies: a stale rust-version makes the resolver hold back security fixes, so Dependabot fails on every run |
| [#2056](https://github.com/ewe-studios/ewe_platform/issues/2056) | low | Draft Windows cross-check passed | Windows build reports an unused mut in the native staging directory helper |
| [#2057](https://github.com/ewe-studios/ewe_platform/issues/2057) | low | Draft Windows cross-check passed | Windows build leaves ShutdownRequested unused in the HTTP server |
| [#1820](https://github.com/ewe-studios/ewe_platform/issues/1820) | low | Isolated targets in use | Investigate Cargo dependency metadata mismatches between shared target snapshots |
| [#1693](https://github.com/ewe-studios/ewe_platform/issues/1693) | medium | Hosted and Tower checks passed | Install the Protocol Buffers compiler for Linux diagnostic tests |
| [#1588](https://github.com/ewe-studios/ewe_platform/issues/1588) | medium | Tower strict check passed | Installer Linux test helpers fail the strict lint gate |

## tower_checks

Complete the release installation fixes before taking over the 26 inherited guest and image issues.

The Mac reproduces #1637 with 150,026,240 bytes. A fresh two-mebibyte control succeeds. The failure offset varies.

Trace transfer and unpack operations. Repeat the original import and both controls with fresh stores before starting the next issue.

### Active release and storage follow-ups

| Issue | Severity | State | Source title |
| --- | --- | --- |
| [#2145](https://github.com/ewe-studios/ewe_platform/issues/2145) | high | Static signed install and guest boot pass in draft | Staged AMD64 operator crashes in host name resolution on Arch Linux |
| [#2146](https://github.com/ewe-studios/ewe_platform/issues/2146) | high | Signed staged archive installs in draft | Sandbox installer rejects the packaged archive root directory |
| [#2168](https://github.com/ewe-studios/ewe_platform/issues/2168) | low | Reproduced; output path repair open | Sandboxfile export fails when the context differs from the working directory |
| [#2141](https://github.com/ewe-studios/ewe_platform/issues/2141) | medium | Storage repair and memory proof open | Bound memory use in BlobDelta file operations |

### Image import and storage

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#1637](https://github.com/ewe-studios/ewe_platform/issues/1637) | high | Draft package verification passed | Native libkrun image tar import times out during transfer |
| [#1685](https://github.com/ewe-studios/ewe_platform/issues/1685) | medium | Closed after native cold build and cleanup | Profile the slow Sandboxfile import of a local Docker image |
| [#1799](https://github.com/ewe-studios/ewe_platform/issues/1799) | medium | Queued | Measure slow macOS image commit fallback on external HFS Plus |
| [#999](https://github.com/ewe-studios/ewe_platform/issues/999) | low | Formatter setup documented | foundation_sandbox: a real image import needs mkfs.ext4, which a macOS host lacks |
| [#998](https://github.com/ewe-studios/ewe_platform/issues/998) | low | Fix verified | foundation_sandbox: ImageSource::Alpine accepts only two pinned versions |
| [#995](https://github.com/ewe-studios/ewe_platform/issues/995) | medium | Key contract verified | foundation_sandbox: the image key derivation differs between feature 12 and the code |
| [#979](https://github.com/ewe-studios/ewe_platform/issues/979) | low | Closed on master | foundation_sandbox: create_blank borrows the artifact idle timeout for mkfs |
| [#855](https://github.com/ewe-studios/ewe_platform/issues/855) | low | Stream example updated | spec 77 feature 03: the download example points at a curl caller |
| [#854](https://github.com/ewe-studios/ewe_platform/issues/854) | low | Closed on master | sandbox: HostFs has no set_mode or remove_file for the artifact unpack |

### Image builds and nested guests

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#1631](https://github.com/ewe-studios/ewe_platform/issues/1631) | medium | Draft native verification passed | Metadata-only Sandboxfile builds require a runnable VM driver |
| [#1016](https://github.com/ewe-studios/ewe_platform/issues/1016) | low | Draft Linux and Mac tests passed | foundation_sandbox: the build cache eviction uses wall time |
| [#1015](https://github.com/ewe-studios/ewe_platform/issues/1015) | low | Draft cancellation tests passed | foundation_sandbox: dropping a BuildStream cancels only between steps |
| [#1014](https://github.com/ewe-studios/ewe_platform/issues/1014) | low | Verified error format | foundation_sandbox: the build errors carry the line only as an attachment |
| [#1616](https://github.com/ewe-studios/ewe_platform/issues/1616) | medium | [Closed as retired](https://github.com/ewe-studios/ewe_platform/issues/1616#issuecomment-7663540591) | Nested host image selects x86-64 artifacts on ARM64 |
| [#1667](https://github.com/ewe-studios/ewe_platform/issues/1667) | medium | [Closed as retired](https://github.com/ewe-studios/ewe_platform/issues/1667#issuecomment-7663541226) | Nested sandbox acceptance times out starting the parent container |

### Guest control and execution

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#1498](https://github.com/ewe-studios/ewe_platform/issues/1498) | medium | Closed after native Linux parallel tests | foundation_sandbox: the serve and slave tests fail intermittently under the parallel CI test step |
| [#1137](https://github.com/ewe-studios/ewe_platform/issues/1137) | low | Test deadline configurable; emulation gap open | sandbox slave tests fail under emulation on a fixed 5 s call deadline |
| [#945](https://github.com/ewe-studios/ewe_platform/issues/945) | low | Refresh interface review | foundation_sandbox: DockerHandle::container() reports stale creation time and state |
| [#944](https://github.com/ewe-studios/ewe_platform/issues/944) | low | Process identifier verified. [Cancellation approved](../sandbox-agent-closure/tasks/03-operator-and-runtime/task.md#approved-command-cancellation) | foundation_sandbox: DockerContainerOps::exec reports pid 0 and refuses signal |
| [#923](https://github.com/ewe-studios/ewe_platform/issues/923) | low | Draft grace tests passed | foundation_sandbox: the terminate grace is a fixed 1 second in two drivers |
| [#902](https://github.com/ewe-studios/ewe_platform/issues/902) | low | Pin contract verified | foundation_sandbox: SendStream uses unsafe pin projection with a safety comment about boxing |
| [#900](https://github.com/ewe-studios/ewe_platform/issues/900) | low | Draft ARM64 verification passed | foundation_sandbox: the slave ignores the timeout_ms of an exec request |
| [#891](https://github.com/ewe-studios/ewe_platform/issues/891) | low | Existing fix verified | foundation_sandbox: ContainerControlService::exec rebuilds the Command and discards exec_id |
| [#884](https://github.com/ewe-studios/ewe_platform/issues/884) | low | Closed on master | foundation_sandbox: the Unix socket bind deletes the socket file on any connect error |
| [#872](https://github.com/ewe-studios/ewe_platform/issues/872) | medium | Fix verified | foundation_sandbox: SandboxSpec::validate does not enforce Capabilities::max_vcpus |
| [#867](https://github.com/ewe-studios/ewe_platform/issues/867) | medium | Closed after native Linux serial tests | The Linux test run with --test-threads=1 hangs at the first slave test |
