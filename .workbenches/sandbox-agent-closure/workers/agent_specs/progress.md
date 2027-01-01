# agent_specs progress

Use `.worktrees/sandbox-workstream` on `integration/sandbox-agent-closure` for [#2492](https://github.com/ewe-studios/ewe_platform/pull/2492).

## Direct and project deployment verification on 15 December 2026

The [personal deployment checks](../../../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#personal-deployment-checks-for-2462) pass on Apple Silicon macOS.
The first run passed 38 of 39 tests. The corrected request reader fixture passes the focused test and the full 39-test run.
The demo checks the derived Worker name offline. Its cleanup accepts only a test plane with the expected random suffix.
Live acceptance, simultaneous creation and separate bearer values remain open under #2462.

13 December 2026 · 88 issues · 30 open · 58 closed · [Shared backlog](../../../../.workbenches/resumables/sandbox-ai-rpc.progress.md)

The following evidence predates the shared checkout.
The tables use original issue titles from GitHub.

## Earlier work

Apple Silicon installs signed firmware from an operator-only fixture.
Repeat installation reuses the generation and Alpine boots.
The installer selected a compatible older archive when the latest archive used an unsupported firmware format.
A corrupted signature left the active runtime usable. Offline repair restored firmware and a fresh guest boot passed.
The expanded Apple Silicon fixture passed, including an interrupted archive download.
The previous generation still booted.
A separate Apple Silicon check made both release services unavailable.
Install repaired the firmware, reused verified guest archives, and booted Alpine.
The branch contains the signed downloader and self-execution changes at `978046a77` and `6cbd2e4ec`.

Check the current pull request 2177 jobs before repeating previous checks.
Master `f8b59f815` passes the focused Cloudflare zones check. GitHub closed #1702 and #1802. After merge, verify master before closing #802, #2174, #2175, #2183, and #2193.
Dark Tower passes `rustup run nightly-2026-09-20 cargo check --locked --offline --profile uat -p foundation_deployment_cloudflare --no-default-features --features zones` at draft `511340bb8` and master `f8b59f815`. Generated verification confirms exact hashes for both files. `DnsRecordsAddressOnlyPatch` remains at `zones/mod.rs:3528`. The initial internal `cloudflare_zones` flag missed bundled dependencies. This focused check does not replace wider Clippy checks. GitHub closes #1702 and #1802 after master verification.
Use the approved [Cloudflare capability checks](../../tasks/05-cloudflare/task.md#capability-checks) and [cloud key lifecycle](../../tasks/06-release-and-safety/task.md) for independent work.

## December 13 hosted demo check

The owner deliberately deleted the original demo and approved one temporary restoration.
The pinned Worker build passed with the injected timer fix in draft commit `defa5b847`.
The hosted smoke passed the homepage, probe, Linux sandbox create and execute, file round trip, Workers AI chat, and scoped stop.
The temporary Worker version was `58cfac7b-98e8-442f-8f4e-2d6fb35a6814`.

The temporary Worker and its run-owned container app had to be deleted after the smoke.
Provider readback confirms both deletions. The public probe returns status 404 and error 1042.
The later Task 05 cleanup removes all four remaining container applications. Provider readback confirms an empty inventory.
[Cleanup receipt](../../tasks/05-cloudflare/task.md#cleanup-receipt)
See [the sandbox demo guide](../../../../backends/foundation_sandbox/examples/cf-sandbox-demo/README.md).

## Master issue review

Master at `00b57f359` contains the verified owner reset and Access dispatch changes from pull request 2172.
Issue #1004 is closed. Issue #2167 needs an actual Access organization and two authorized owners.
The native tests and local Worker checks passed. The hosted acceptance remains open.

Master at `7342c64b8` also contains the donor layer record, Cloud Key Management Service (KMS) method correction, and native test feature requirements.
GitHub closed #959, #1119, and #1901 after the master check.
The Apple Silicon receipt compiled both native KMS test targets with their required features.

GitHub also closed #888, #890, #924, and #1628 after the master check.
The ten container tests cover remote command input and signals. The client and service carry the configured command timeout.
The four transport tests cover the documented private port client path.
Docker and Cloudflare use their own provider identifiers. Standalone Cloudflare builds use the Cargo development profile.

GitHub closed #1499 and #1592 after the Windows Server 2022 checkout.
Git 2.56.0 with automatic line-ending conversion preserved all ten exact master protocol checksums.
The Apple Silicon Rust manifest test also passed. The Windows fixture was removed.
The locked metadata gives an acyclic order for the Cloud KMS types, deployment, Auth, and backend. GitHub closed #1586.

GitHub closed #1847 after review of the two live timeout cleanup receipts and the native overlap regression.
The authority removed all candidate scripts and staging for both projects. The overlap regression passed 25 consecutive runs.
The paired winner proof stays open under #1873.
GitHub closed #1656 and #1573 after checking the feature gates and regression receipts.
The focused Apple Silicon harness passes without the reported warnings. The equivalent helper gate passed Linux strict lint.

GitHub reports 30 open issues and 58 closed issues across these 88 assignments.
Pull request 2177 contains the verified migration and key enrollment changes for #1005 and #802.
Both issues stay open until master contains those changes.

The owner approves the breaking #191 public tool interface in Task 04. Pass Valtron context through every tool call. Read process controls and timers from context. Use the existing cross-platform runner. Kill only the timed-out command tree and return one timeout result. The agentic and tool suites pass on macOS and Dark Tower Linux. All four isolated deterministic tests pass. The updated native runner passes all 10 focused Apple Silicon Bash tests. The [first Windows run](https://github.com/ewe-studios/ewe_platform/actions/runs/49183702867) passes 10 of 11 tests. PowerShell starts after the deadline in the remaining test. The test now observes both running children before it permits the deadline to end. All 10 focused Apple Silicon tests pass again. Windows Server 2025 passes all 11 focused Bash tests. [Windows rerun](https://github.com/ewe-studios/ewe_platform/actions/runs/49186095056)
Owner decision for #931 is recorded in [Task 04](../../tasks/04-agent-lifecycle/task.md#model-secret-references-for-issue-931). Use typed `SecretRef` objects with `worker_secret` names or `secrets_store` bindings. Reject strings and migrate callers and fixtures. `agent_specs` owns implementation and verification in specification 83, before specification 92.
[#2264](https://github.com/ewe-studios/ewe_platform/issues/2264) checks the instance delivery column before adding it. The fresh and older table migration tests pass on macOS.
[#2197](https://github.com/ewe-studios/ewe_platform/issues/2197) checks all index column names before it selects a migration. Three local tests pass on macOS.
[#2196](https://github.com/ewe-studios/ewe_platform/issues/2196) makes the scope limit and name claim atomic. Index version two adds an optional claim token.
Master `c090346bc` passes the original index migration and restart fixture with Wrangler 4.170.0. GitHub confirms #1005 is complete. [Master proof](https://github.com/ewe-studios/ewe_platform/issues/1005#issuecomment-7682473421)

The old guard reports 25 violations after it reads the pinned Firecracker submodule.
The updated guard passes with 17 allowlisted reads and zero violations in that prepared checkout.
The new integration fixture also tests an empty submodule and rejects a direct read in the first-party linked host.
Issue #2174 stays open until the verified code reaches master.
The executor wake and entropy guards also pass.
The clock parameter guard rejected a stale allowlist entry on master and the candidate.
Removing the entry makes the clock guard pass. Issue #2183 waits for the fix on master.


## Evidence log

Record the issue, machine, revision, check, result and next action after each batch.
Link the user guide for each sandbox workflow. Report any shared file before you change it.
Keep blocked issues open. Confirm the remote change and GitHub state before you mark an issue complete.

### December 12. Enrollment, model catalog, and hosted streams

| Scope | Evidence | Next action |
| --- | --- | --- |
| [#905](https://github.com/ewe-studios/ewe_platform/issues/905) | The native enrollment code calls the seeded certificate request generator. The same-seed regression compares both request and key bytes. It passed on Apple Silicon. | Review the issue for closure. |
| [#906](https://github.com/ewe-studios/ewe_platform/issues/906) | The native bearer test enrolls and calls health without a client certificate. The signing rotation test rejects a bearer from an untrusted issuer. Both tests passed on Apple Silicon. | Review the issue for closure. |
| [#907](https://github.com/ewe-studios/ewe_platform/issues/907) | The new test verifies the reported failed state after a model load error. All three catalog tests passed on Apple Silicon. | Verify the remote coverage commit before closure. |
| [#1517](https://github.com/ewe-studios/ewe_platform/issues/1517) | The hosted Linux runner passed the unary JSON test at `9aee08fbe`. The fixture runs the local Worker path and checks status 200 before parsing. | Closed after confirming the archived test result and the unchanged test on master. |
| [#1559](https://github.com/ewe-studios/ewe_platform/issues/1559) | The same runner passed the Create and Exec JSON stream test. The log shows neither test-specific skip. | Closed after confirming the archived test result and the unchanged test on master. |

The default native test batch passed nine checks.
It ran the native configuration, access secret, and model catalog test targets.

[Hosted runner receipt](https://github.com/ewe-studios/ewe_platform/actions/runs/48936866223/job/150512265136).
[Sandbox usage guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-local-sandboxes.md).


### December 12. Compatibility and documentation checks

| Scope | Evidence | Next action |
| --- | --- | --- |
| [#2100](https://github.com/ewe-studios/ewe_platform/issues/2100) | Both Git trees contain one specification 83 learnings file. Commit `c54d97aaa` removes the case duplicate on master. | Review the issue for closure. |
| [#802](https://github.com/ewe-studios/ewe_platform/issues/802) | Seven legacy certificate tests and eleven current enrollment and host tests pass. The operator guide directs client-key refresh to the current native service. | The guide is in pull request 2177. Verify master after merge. |
| [#682](https://github.com/ewe-studios/ewe_platform/issues/682) | The current native host records authenticated certificate calls. Its 60-second interval test preserves the first value at 59 seconds and updates it at 60 seconds. | Closed after master verification. |
| [#930](https://github.com/ewe-studios/ewe_platform/issues/930) | The public key type exposes `list_from_json`. The existing RSA key-list regression passed on Apple Silicon. | Review the issue for closure. |
| [#1002](https://github.com/ewe-studios/ewe_platform/issues/1002) | The exact master Worker at `11ac769c1` keeps its D1 client registration and credential revocation after a Miniflare restart. Master already documents the thin and durable modes. | Closed after master verification. |
| [#1004](https://github.com/ewe-studios/ewe_platform/issues/1004) | The Apple Silicon Miniflare check resets the exact signed fixture owner when both owners hold the same instance name. Both instances survive their resets and are removed independently. | Pull request 2172 merged the verified fix. GitHub closed the issue. |
| [#1005](https://github.com/ewe-studios/ewe_platform/issues/1005) | The candidate migrates the composite and scoped layouts in one D1 batch. The restart test verifies owner records, old object addresses and scoped recreation. | The exact master fixture passes at `c090346bc`. GitHub closed the issue. |
| [#1232](https://github.com/ewe-studios/ewe_platform/issues/1232) | The deployed Worker used the real Workers AI binding over both client protocols. The receipt records the Worker version, module digest, terminal events, and cleanup. | Closed on master and hosted evidence. |
| [#1271](https://github.com/ewe-studios/ewe_platform/issues/1271) | The Linux container ran the pinned local language model. A later Cloudflare deployment returned 19 model text events and one completion. | Closed on master and hosted evidence. |

The combined source in [draft #2177](https://github.com/ewe-studios/ewe_platform/pull/2177) passes the local scoped reset and index migration checks.
The Apple Silicon run passes five native configuration checks and one connection revocation check.

[Workers AI and container receipts](../../../../specifications/completed/83-agent-rpc-serving-system/progress.md#feature-06-acceptance-receipts).
[Hosted Linux model guest check](https://github.com/ewe-studios/ewe_platform/actions/runs/47992915759/job/147229210854).

### December 12. Agent operator and build profiles

| Scope | Evidence | Next action |
| --- | --- | --- |
| [#1684](https://github.com/ewe-studios/ewe_platform/issues/1684) | On Apple Silicon, two reconnect tests passed ten runs with default threads and one serial run. All 108 event-source tests passed together. | Closed with the bounded fixture commit, the prior Linux receipt, and the macOS runs. |
| [#1671](https://github.com/ewe-studios/ewe_platform/issues/1671), [#1906](https://github.com/ewe-studios/ewe_platform/issues/1906) | Strict lint passed in the minimal profile. It rejected a 23,144-byte future in the personal Worker proof in the default profile. The default profile passed after boxing that future. | The exact master package passes default, GGUF and no-default all-target Clippy on Apple Silicon. The GGUF run uses the pinned llama.cpp sources and the installed compiler cache executable. Both issues are closed. |
| [#1643](https://github.com/ewe-studios/ewe_platform/issues/1643) | The original operator returned status 2 for top-level help. The new operator accepts both help flags. All five native configuration tests passed on Apple Silicon. | Verify the remote fix and review the issue for closure. |
| [#1652](https://github.com/ewe-studios/ewe_platform/issues/1652) | The dependency graph now excludes the Quick Response (QR) code crate from the deployment profile. The native host graph still includes it. Both Apple Silicon build profiles passed. | Verify the remote dependency change. |
| [#1007](https://github.com/ewe-studios/ewe_platform/issues/1007) | The standalone WebAssembly consumer compiles both dependencies without the reported warnings. Its locked offline all-target Clippy check passes. | Closed on master evidence. |
| [#1843](https://github.com/ewe-studios/ewe_platform/issues/1843) | Standalone strict WebAssembly (Wasm) Clippy reproduced two thread-local initializer errors. It passed after both initializers became constant. | Verify the remote example fix. |
| [#626](https://github.com/ewe-studios/ewe_platform/issues/626) | `cargo build --locked -p gemm-f16` compiled the vendored kernels on Apple Silicon. | Review the original assembly error for closure. |
| [#931](https://github.com/ewe-studios/ewe_platform/issues/931) | The existing plan test maps a structured model reference to a Cloudflare Secrets Store binding. It passed on Apple Silicon. The Worker resolves the binding through its Secrets Store API. | Owner approved typed `SecretRef` objects and a breaking migration. Specification 83 must reject string inputs and update callers and fixtures. The shared parser and caller migration pass 39 local tests on macOS. The WebAssembly check and local Worker migration and model turn pass. The deployment plan source conflict is tracked in [#2262](https://github.com/ewe-studios/ewe_platform/issues/2262). |
| [#1656](https://github.com/ewe-studios/ewe_platform/issues/1656) | The focused installer build reports no warnings after the last file probe becomes Linux Firecracker only. Three retry tests passed on Apple Silicon. | Closed after the native warning check. The file probe remains available to its Linux Firecracker callers. |
| [#1635](https://github.com/ewe-studios/ewe_platform/issues/1635), [#1584](https://github.com/ewe-studios/ewe_platform/issues/1584) | The remote-only native package passes strict Clippy without warnings on Apple Silicon. | Both issues are closed. |

### December 12. Key and service records

| Scope | Evidence | Next action |
| --- | --- | --- |
| [#1901](https://github.com/ewe-studios/ewe_platform/issues/1901) | Cargo gives a missing-feature error when the KMS test target excludes `secret`. Both native test targets compile with `secret` on Apple Silicon. | Closed after the master declaration and native compile checks. |
| [#1119](https://github.com/ewe-studios/ewe_platform/issues/1119) | Feature 03 now matches the method names in the vendored Cloud Key Management Service (KMS) protocol and the official reference. | Closed after the master Feature 03 text check. |
| [#888](https://github.com/ewe-studios/ewe_platform/issues/888) | The internal client sends command input, signals, and the timeout field. Ten container tests passed on Apple Silicon, including input and signal. | Closed. The service applies the timeout the client supplies. |
| [#405](https://github.com/ewe-studios/ewe_platform/issues/405) | Strict Clippy reports 51 build-script problems on the old source. The Apple Silicon check for all crate targets passes with the pinned native source after the cleanup. | Check the consolidated strict Continuous Integration (CI) run. |
| [#1582](https://github.com/ewe-studios/ewe_platform/issues/1582) | Live creation uses the `cryptoKeys` collection. Spec 92 records two new versions, successful encryption and decryption, and independent cleanup readback. | Review the issue for closure. |
| [#1499](https://github.com/ewe-studios/ewe_platform/issues/1499), [#1592](https://github.com/ewe-studios/ewe_platform/issues/1592) | A Git checkout with automatic line ending conversion preserves all ten vendored protocol digests. The Git attribute disables text conversion for those files. | Closed. The native Windows checkout preserves all ten SHA-256 digests. |
| [#989](https://github.com/ewe-studios/ewe_platform/issues/989) | The router extracts paths from absolute URLs. The existing test checks HTTP and HTTPS URLs, query strings, and root paths. | All four extraction tests passed on Apple Silicon. Review closure. |
| [#1180](https://github.com/ewe-studios/ewe_platform/issues/1180) | Commit `1e2548a80` records the process shutdown exception in the time-source guard. | The clean master snapshot has 17 allowlisted reads and zero violations. Closed. [#2174](https://github.com/ewe-studios/ewe_platform/issues/2174) tracks the separate scan of prepared upstream Firecracker sources. |

### December 12. Key service gaps

| Scope | Evidence | Next action |
| --- | --- | --- |
| [#1564](https://github.com/ewe-studios/ewe_platform/issues/1564) | Apple Silicon passes the unary cancellation regression for GET and POST. It checks the unopened transport and the closed response pipe. The deadline and server cancellation suites also pass. | Closed on master. |
| [#1586](https://github.com/ewe-studios/ewe_platform/issues/1586) | The release graph orders the shared types before the deployment and gRPC crates. The registry holds the shared types at 0.0.1 and the old gRPC crate at 0.0.1. | Closed for the graph repair. Registry publication is a separate release step. |
| [#1483](https://github.com/ewe-studios/ewe_platform/issues/1483) | The live key service task still uses AWS and Google Cloud command-line clients for resource management. | The live workflow already uses typed test deployments. Use the approved Task 06 lifecycle. Select tests before provisioning and check one cleanup per resource. See [#2133](https://github.com/ewe-studios/ewe_platform/issues/2133). |
| [#1484](https://github.com/ewe-studios/ewe_platform/issues/1484) | Both backends can take supplied credentials. Both still look up credentials in the process environment as a fallback. | Trace all callers before moving fallback resolution to the host. |
| [#1485](https://github.com/ewe-studios/ewe_platform/issues/1485) | The current planner includes deployment, the Google Cloud key service, and its types crate in all three operating system matrices. | Review closure. A package can inherit the default test settings. |
| [#1487](https://github.com/ewe-studios/ewe_platform/issues/1487) | On Apple Silicon, the second default localgcp process exited at port 4443. With unused ports assigned by the operating system, the provider started two instances, provisioned their keys, and removed them independently. | Verify the topic on the consolidated branch. |
| [#1122](https://github.com/ewe-studios/ewe_platform/issues/1122) | The backend uses the injected HTTP/2 TLS endpoint for its secure origin. The local certificate fixture uses a dummy token. | Verify the integrated candidate. The live provider proof remains separate. |
| [#1117](https://github.com/ewe-studios/ewe_platform/issues/1117) | The emulator test proves wrong-key refusal at the envelope authentication layer. That fixture does not prove the emulator rejects the decrypt request. | The December 13 check uses localgcp 0.6.0. Track the upstream defect and retain the envelope regression as Task 06 approves. |
| [#1114](https://github.com/ewe-studios/ewe_platform/issues/1114) | The live task still sends the Google Cloud teardown version-list command once. | Defer legacy retry until the manual command has one provisioning owner. Enabling its missing test features can create duplicate keys. See [#2133](https://github.com/ewe-studios/ewe_platform/issues/2133). |
| [#1110](https://github.com/ewe-studios/ewe_platform/issues/1110) | On Apple Silicon, Docker selects OrbStack. Its socket is absent and both the Docker command and socket ping fail. | Keep the historical issue open. Use Kiri for new Mac container checks. |

### December 12. Cloudflare deployment and generated APIs

| Scope | Evidence | Next action |
| --- | --- | --- |
| [#1659](https://github.com/ewe-studios/ewe_platform/issues/1659) | A local socket fixture reproduced an early Create. The corrected runner waits for List and issues Create once. A hung List ends within ten seconds. | Repeat on the physical guest workflow when its build bundle is available. |
| [#1647](https://github.com/ewe-studios/ewe_platform/issues/1647) | Local Workerd reproduced a hang on an error stream whose first chunk exceeded its configured limit. The fixed demo returns the 32-byte prefix, decodes a small JSON reply, and rejects an oversized success. | Review closure after integration. |
| [#1937](https://github.com/ewe-studios/ewe_platform/issues/1937) | The local Docker fixture reproduced the general push error. The corrected publisher reports a retryable layer commit timeout and excludes the fixture credentials. All seven preset-engine tests passed. | Review closure with the tested adapter change. |
| [#1482](https://github.com/ewe-studios/ewe_platform/issues/1482) | The owner deliberately deleted the original Worker. The probe returned status 404 and error 1042 after deletion. GitHub workflows contain no scheduled check. | The owner retires the persistent demo. Task 05 requires a health probe during temporary demonstrations. |
| [#961](https://github.com/ewe-studios/ewe_platform/issues/961) | The job allows 90 minutes and uses a Cargo cache. Hosted Linux job 150512265136 passed in 24 minutes and 41 seconds. | Review closure against a passing hosted run. |
| [#960](https://github.com/ewe-studios/ewe_platform/issues/960), [#959](https://github.com/ewe-studios/ewe_platform/issues/959) | The product test reads `/proc/1/cmdline` directly and the exact test target compiles. The donor proof and Spec 77 both inspect the saved image layer. | Verify the process assertion in the hosted product fixture. |
| [#890](https://github.com/ewe-studios/ewe_platform/issues/890) | The private port client documents the four unsupported methods. Its only consumer calls open_exchange. Four transport tests passed on Apple Silicon. | Closed. The documented private client has one consumer. |
| [#997](https://github.com/ewe-studios/ewe_platform/issues/997) | The operator dispatch test imports, lists, runs, and removes an image with fake Docker and sandbox services. | The combined operator build passes all three command tests and importer cleanup. |
| [#1266](https://github.com/ewe-studios/ewe_platform/issues/1266) | The local Wrangler stub reproduced the persistent target with a supplied demo name. The patched task passes named, default, and failed-deploy cases. Each named call targets the separate Worker, container, and agent address. | Review closure after integration. |
| [#924](https://github.com/ewe-studios/ewe_platform/issues/924), [#913](https://github.com/ewe-studios/ewe_platform/issues/913) | The Docker and Cloudflare driver identities map to their provider identities. Spec 77 names the generated deployment crate. | Review closure. |
| [#1628](https://github.com/ewe-studios/ewe_platform/issues/1628) | The independent examples use the `dev` feature-check profile. Workspace members still receive the workspace profile. | Closed after checking the standalone Cargo development profile on master. |
| [#1632](https://github.com/ewe-studios/ewe_platform/issues/1632) | This report lists the same three warnings as issue 1007. The standalone strict WebAssembly Clippy check passes after the two dependency changes. | Closed both issues after the standalone locked offline check passed. |
| [#1802](https://github.com/ewe-studios/ewe_platform/issues/1802) | The pinned Cloudflare generator checked the public import file during a fresh Apple Silicon deployment build. No regeneration warning or generated-file change occurred. | Confirm the independent Linux check before closure. |
| [#1695](https://github.com/ewe-studios/ewe_platform/issues/1695), [#1702](https://github.com/ewe-studios/ewe_platform/issues/1702) | The local deployment crate build checks regenerated bytes without rewriting the typed individual Domain Name System (DNS) patch. The offline batch request first sent empty items. After regeneration, it preserved identifiers, address fields, and structured data. All 23 macOS address reporter tests passed. | The pinned offline zones check preserves the typed patch on master. |

### December 13. Queued regression checks

| Scope | Evidence | Next action |
| --- | --- | --- |
| [#866](https://github.com/ewe-studios/ewe_platform/issues/866) | Dark Tower rebuilds master `c090346bcc`. All 75 native slave tests pass in three runs, including both reported cases. | The new reactor test forces a missing edge. Keep the issue open for the shared response transport timing. |
| [#1573](https://github.com/ewe-studios/ewe_platform/issues/1573) | Master gates the port-limit and retry helpers with their Cloudflare callers. Strict Apple Silicon Docker/testing lint reports no helper warnings when the known #2128 constant assertion lint is allowed. | Closed after checking the master gates and the equivalent strict Docker lint receipt. |

### December 13. Temporary demo restoration and teardown

The owner confirmed the initial deletion was deliberate. The owner authorized one temporary restoration and requested teardown after testing.
The demo release build initially fails because it calls the timer method on an optional value.
The scoped repair uses `Ctx::try_timer`. The pinned Worker build passes after the repair.
The compiled bundle uses the dependency graph without the unused QR code package.

The surviving container app refers to a removed Durable Object namespace.
Cloudflare refuses to reuse that application name with the new namespace.
The temporary config uses a run-owned app and the exact existing image digest. No image is built or removed.

Deployment `0db1b355-342e-49da-8455-0065240303b5` serves version `58cfac7b-98e8-442f-8f4e-2d6fb35a6814`.
The public homepage and probe return status 200. The probe reports version `0.0.9`.
A Linux AMD64 container executes `uname -a`, returns the saved file text, and streams a Workers AI reply.
The owned sandbox stops and the list shows zero sandboxes.
The OpenRouter secret is set privately. This run does not exercise an OpenRouter turn.

The Worker and run-owned application are deleted. Independent readback returns HTTP 404 for both.
The public probe returns HTTP 404 and error 1042 after teardown, as expected.
At the end of this run, the pre-existing application remains. The later Task 05 cleanup deletes it and verifies absence.
The owner does not require the persistent monitoring proposal for the retired demo.
[Worker build issue](https://github.com/ewe-studios/ewe_platform/issues/2125)

### December 13. Runtime release fixture

The filesystem check reproduced the direct file read for the loopback public key.
The corrected signed Apple Silicon operator passed the full local release fixture.
It passed install, reuse, interrupted update, bad signature rejection, offline repair, and repeated guest boot.

[#2136](https://github.com/ewe-studios/ewe_platform/issues/2136)

### December 13. Model tool and image acceptance checks

| Scope | Evidence | Next action |
| --- | --- | --- |
| [#191](https://github.com/ewe-studios/ewe_platform/issues/191) | The shell tool returns on timeout while a detached thread still owns the process. The shared task runner manages process trees on Unix and Windows. | Owner approved a breaking interface. Pass Valtron context through every call. Read process controls and timers from context. Kill only the timed-out command tree. Return one timeout result. Implement and verify on three native platforms and with deterministic tests. |
| [#405](https://github.com/ewe-studios/ewe_platform/issues/405) | The build script passes strict Clippy. The package inherits the strict default. The separate Windows build opt-out remains under #526. | Keep the Windows build receipt separate from this lint fix. |

### December 13. Verified reset check for issue 1004

1. Read the existing scope key from a test reset request.
2. Use both scope and name to find the record. Keep the unique-name path for the existing test client.
3. In Miniflare, create the same instance name for two signed fixture owners.
4. Reset each owner with its scope key. Verify both records remain available and each owner can remove its own instance.
5. Verify a scope without that instance cannot reset the instance for a different owner.


### Agent enrollment and access

| Issue | Severity | GitHub | Work state | Source title |
| --- | --- | --- | --- | --- |
| [#905](https://github.com/ewe-studios/ewe_platform/issues/905) | medium | Closed | Closed on master | foundation_agent_rpc: the enroll CSR comes from OS entropy, so a DST run is not replayable |
| [#906](https://github.com/ewe-studios/ewe_platform/issues/906) | medium | Closed | Closed on master | foundation_agent_rpc: accept_access_secrets has no test |
| [#802](https://github.com/ewe-studios/ewe_platform/issues/802) | medium | Open | Compatibility guide and credential checks are in draft #2177. | foundation_agent_rpc: the legacy certificate service refuses RefreshAccess |
| [#682](https://github.com/ewe-studios/ewe_platform/issues/682) | low | Closed | GitHub closed this issue. See the report for its disposition. | foundation_agent_rpc no longer records a client's last-seen time |
| [#930](https://github.com/ewe-studios/ewe_platform/issues/930) | medium | Closed | Closed on master | foundation_auth hides the key-list parser that a Worker needs for AGENT_RPC_SECRET_PUBLIC_KEYS |
| [#1002](https://github.com/ewe-studios/ewe_platform/issues/1002) | medium | Closed | GitHub closed this issue. See the report for its disposition. | foundation_agent_rpc: the thin orchestrator keeps instances per isolate |
| [#1005](https://github.com/ewe-studios/ewe_platform/issues/1005) | low | Closed | Master `c090346bc` passes fresh, composite, scoped, and restart checks. Existing object addresses remain. | foundation_agent_rpc: the D1 object_key index needs a migration note |
| [#1004](https://github.com/ewe-studios/ewe_platform/issues/1004) | low | Closed | Completed on master #2172. Combined registry migration and scoped reset pass in local Miniflare. | foundation_agent_rpc: the test reset hook needs one owner |

### Model catalog and inference

| Issue | Severity | GitHub | Work state | Source title |
| --- | --- | --- | --- | --- |
| [#907](https://github.com/ewe-studios/ewe_platform/issues/907) | low | Closed | Closed on master | foundation_agent_rpc: LocalCatalog and BackgroundLoader have no test |
| [#1232](https://github.com/ewe-studios/ewe_platform/issues/1232) | medium | Closed | GitHub closed this issue. See the report for its disposition. | agent-rpc: the remote catalog cannot serve Workers AI through the Worker AI binding |
| [#1271](https://github.com/ewe-studios/ewe_platform/issues/1271) | medium | Closed | GitHub closed this issue. See the report for its disposition. | cf-sandbox-demo: the third model path is a deterministic echo, not a model |
| [#931](https://github.com/ewe-studios/ewe_platform/issues/931) | medium | Open | Owner decision is recorded in Task 04. Use typed `SecretRef` objects, reject string forms, and migrate callers and fixtures in specification 83. | ApiModelConfig.api_key_secret is a String and cannot name a Secrets Store binding |
| [#677](https://github.com/ewe-studios/ewe_platform/issues/677) | medium | Open | Gap confirmed | foundation_ai: provider backends still mint IDs from the global scru128 generator |
| [#191](https://github.com/ewe-studios/ewe_platform/issues/191) | low | Open | Owner approved the breaking public tool interface. macOS and Linux each pass 343 agentic tests and 154 tool tests. Four isolated deterministic tests pass. Windows passes 11 focused Bash tests. | foundation_ai: BashTool timeout stops waiting but never kills the child process |
| [#470](https://github.com/ewe-studios/ewe_platform/issues/470) | low | Open | Gap confirmed | foundation_ai keeps two #[deprecated] builder shims |
| [#626](https://github.com/ewe-studios/ewe_platform/issues/626) | medium | Closed | Closed on master | gemm-f16 inline assembly fails on macOS arm64: instruction requires fullfp16 |
| [#405](https://github.com/ewe-studios/ewe_platform/issues/405) | low | Closed | Closed on master | infrastructure_llama_bindings: build.rs produces 51 clippy warnings under -D warnings |

### Agent builds and tests

| Issue | Severity | GitHub | Work state | Source title |
| --- | --- | --- | --- | --- |
| [#2155](https://github.com/ewe-studios/ewe_platform/issues/2155) | medium | Closed | Draft standalone locks pass | Refresh the AgentRPC WebAssembly integration lockfile |
| [#2100](https://github.com/ewe-studios/ewe_platform/issues/2100) | medium | Closed | Closed on master | Case-duplicate spec 83 learnings files break checkouts on macOS |
| [#1906](https://github.com/ewe-studios/ewe_platform/issues/1906) | medium | Closed | GitHub closed this issue. See the report for its disposition. | Restore the strict AgentRPC package check |
| [#1843](https://github.com/ewe-studios/ewe_platform/issues/1843) | low | Closed | GitHub closed this issue. See the report for its disposition. | Make cf-agent-loop pass standalone strict Wasm Clippy |
| [#1684](https://github.com/ewe-studios/ewe_platform/issues/1684) | low | Closed | GitHub closed this issue. See the report for its disposition. | macOS native SSE reconnect fixture can stall with default test threads |
| [#1671](https://github.com/ewe-studios/ewe_platform/issues/1671) | medium | Closed | GitHub closed this issue. See the report for its disposition. | Agent RPC strict lint fails for default and minimal features |
| [#1652](https://github.com/ewe-studios/ewe_platform/issues/1652) | low | Closed | GitHub closed this issue. See the report for its disposition. | Gate the agent RPC QR code dependency with its host feature |
| [#1643](https://github.com/ewe-studios/ewe_platform/issues/1643) | low | Closed | GitHub closed this issue. See the report for its disposition. | ai_agentrpc exits with an error for top-level help |
| [#1635](https://github.com/ewe-studios/ewe_platform/issues/1635) | low | Closed | GitHub closed this issue. See the report for its disposition. | Agent RPC API-only build warns about disabled local models |
| [#1584](https://github.com/ewe-studios/ewe_platform/issues/1584) | low | Closed | GitHub closed this issue. See the report for its disposition. | Remote-only native agent build emits local model warnings |
| [#1180](https://github.com/ewe-studios/ewe_platform/issues/1180) | medium | Closed | GitHub closed this issue. See the report for its disposition. | Time-source guard rejects the documented agent shutdown clock |
| [#1007](https://github.com/ewe-studios/ewe_platform/issues/1007) | low | Closed | GitHub closed this issue. See the report for its disposition. | foundation_db: pre-existing wasm warnings break a strict consumer |
| [#2175](https://github.com/ewe-studios/ewe_platform/issues/2175) | low | Open | Fixture catalog repair in draft #2177. Five native configuration and six bootstrap checks pass. | Native key diagnostic test requires a local model in the remote-only profile |
| [#2174](https://github.com/ewe-studios/ewe_platform/issues/2174) | low | Open | Guard fix in draft #2177. Prepared upstream paths are excluded. The linked host remains checked. | The runtime ownership guard scans the prepared Firecracker submodule |
| [#2183](https://github.com/ewe-studios/ewe_platform/issues/2183) | low | Open | The stale clock allowlist repair passes on the guard topic in draft #2177. | Clock parameter guard retains a stale environment example entry |
| [#2193](https://github.com/ewe-studios/ewe_platform/issues/2193) | low | Open | Pinned Rust formatter repair verified in draft #2177. | Deployment platform imports fail pinned CI formatting |
| [#2196](https://github.com/ewe-studios/ewe_platform/issues/2196) | medium | Open | Assigned to `agent_specs`. Build the client before reservation, preserve storage errors, and test rollback and metadata failures. | AgentRPC Worker create can leave a stale name reservation and hide storage errors |
| [#2197](https://github.com/ewe-studios/ewe_platform/issues/2197) | low | Open | Assigned to `agent_specs`. Decode column names before choosing a migration and return decode errors without changing the schema. | AgentRPC Worker migration ignores schema metadata decoding errors |

### Hosted streams and connections

| Issue | Severity | GitHub | Work state | Source title |
| --- | --- | --- | --- | --- |
| [#1517](https://github.com/ewe-studios/ewe_platform/issues/1517) | high | Closed | GitHub closed this issue. See the report for its disposition. | sandbox-cloudflare: e2e_cf_json_unary fails on master with a non-JSON answer |
| [#1559](https://github.com/ewe-studios/ewe_platform/issues/1559) | high | Closed | GitHub closed this issue. See the report for its disposition. | Cloudflare product stream test times out during the sandbox proof |
| [#866](https://github.com/ewe-studios/ewe_platform/issues/866) | medium | Open | Three current Linux runs pass. The missing edge test covers the direct pipe check. | The original shared response transport timing remains open. |
| [#989](https://github.com/ewe-studios/ewe_platform/issues/989) | low | Closed | Closed on master | foundation_connectrpc: the router treats request_url.url as a path and answers an empty 404 |
| [#1564](https://github.com/ewe-studios/ewe_platform/issues/1564) | medium | Closed | Verified unary transport cancellation on master through #2169. Accepted background work is separate. | Stop pending ConnectRPC unary calls when the caller cancels |
| [#890](https://github.com/ewe-studios/ewe_platform/issues/890) | medium | Closed | GitHub closed the issue. See the linked report for its disposition. | foundation_sandbox: the port client send and send_sse methods return unsupported |
| [#888](https://github.com/ewe-studios/ewe_platform/issues/888) | medium | Closed | GitHub closed the issue. See the linked report for its disposition. | foundation_sandbox: the internal ContainerService cannot feed or signal a remote command |

### Worker deployment and routes

| Issue | Severity | GitHub | Work state | Source title |
| --- | --- | --- | --- | --- |
| [#2167](https://github.com/ewe-studios/ewe_platform/issues/2167) | high | Open | Authority handoff is on master #2172. Local two-project tests pass. Hosted Access returns HTTP 403 and has no identity providers. | Pass the verified Access principal to named Cloudflare workload handlers |
| [#1784](https://github.com/ewe-studios/ewe_platform/issues/1784) | high | Open | Needs hosted proof | Connect named sandbox deploy to Cloudflare workload formats |
| [#1881](https://github.com/ewe-studios/ewe_platform/issues/1881) | medium | Open | Provider retry, timeout and cancellation pass. Task 05 still requires two hosted owners. | Handle initial Workers route propagation after named deployment |
| [#1847](https://github.com/ewe-studios/ewe_platform/issues/1847) | high | Closed | GitHub closed the issue. See the linked report for its disposition. | Order Worker publication cleanup after the receipt settles |
| [#1937](https://github.com/ewe-studios/ewe_platform/issues/1937) | medium | Closed | Closed on master | Report the registry stage when a Cloudflare image push times out |
| [#1659](https://github.com/ewe-studios/ewe_platform/issues/1659) | low | Closed | Closed on master | Two-agent demo can call Create before its control socket accepts requests |
| [#1647](https://github.com/ewe-studios/ewe_platform/issues/1647) | low | Closed | Closed on master | The Cloudflare demo buffers a control error before applying its limit |
| [#1482](https://github.com/ewe-studios/ewe_platform/issues/1482) | medium | Closed, retired | Closed as obsolete | The persistent Cloudflare demo has no scheduled probe |
| [#1266](https://github.com/ewe-studios/ewe_platform/issues/1266) | medium | Closed | Closed on master | cf-sandbox-demo: mise run deploy ignores EWE_DEMO_NAME and overwrites the persistent demo |
| [#997](https://github.com/ewe-studios/ewe_platform/issues/997) | medium | Closed | Operator flow verified on Apple Silicon | All three command tests and importer cleanup pass. |
| [#924](https://github.com/ewe-studios/ewe_platform/issues/924) | medium | Closed | GitHub closed the issue. See the linked report for its disposition. | foundation_sandbox: the provider id maps Docker and Cloudflare drivers to Firecracker |
| [#913](https://github.com/ewe-studios/ewe_platform/issues/913) | medium | Closed | Closed on master | spec77: the plans name ewe_deployables::cloudflare, which spec 70 deleted |

### Cloudflare builds and generation

| Issue | Severity | GitHub | Work state | Source title |
| --- | --- | --- | --- | --- |
| [#524](https://github.com/ewe-studios/ewe_platform/issues/524) | low | Closed | Native Windows verified 155 generated files and all four generator tests. The repair is on master. GitHub closed the issue. | foundation_codegentools: generated Cloudflare types look stale on Windows |
| [#2125](https://github.com/ewe-studios/ewe_platform/issues/2125) | high | Closed | Closed on master | Fix the missing timer build error in the Cloudflare demo |
| [#1802](https://github.com/ewe-studios/ewe_platform/issues/1802) | low | Closed | Focused zones generation passes on master `f8b59f815`. Both generated hashes match. | Synchronize the generated Cloudflare public import order |
| [#1702](https://github.com/ewe-studios/ewe_platform/issues/1702) | medium | Closed | Focused zones check passes on master `f8b59f815`. Both generated hashes match and the typed patch remains at `zones/mod.rs:3528`. | Cloudflare generation removes the typed DNS patch |
| [#1695](https://github.com/ewe-studios/ewe_platform/issues/1695) | medium | Closed | Closed on master | Generate a usable Cloudflare DNS batch patch item |
| [#1656](https://github.com/ewe-studios/ewe_platform/issues/1656) | low | Closed | GitHub closed the issue. See the linked report for its disposition. | Focused macOS sandbox tests report unused Cloudflare helpers |
| [#1632](https://github.com/ewe-studios/ewe_platform/issues/1632) | low | Closed | GitHub closed this issue. See the report for its disposition. | Remove WebAssembly warnings surfaced by the sandbox Worker build |
| [#1628](https://github.com/ewe-studios/ewe_platform/issues/1628) | medium | Closed | GitHub closed the issue. See the linked report for its disposition. | Standalone Cloudflare examples use a missing Cargo profile |
| [#1573](https://github.com/ewe-studios/ewe_platform/issues/1573) | medium | Closed | GitHub closed the issue. See the linked report for its disposition. | Gate Cloudflare test helpers by their sandbox consumers |
| [#961](https://github.com/ewe-studios/ewe_platform/issues/961) | low | Closed | Closed on master | ci: the sandbox-cloudflare job may need more than 60 minutes |
| [#960](https://github.com/ewe-studios/ewe_platform/issues/960) | low | Closed | Draft test compiles | foundation_sandbox: the product PID 1 test depends on /bin/ps, which ubuntu:24.04 may omit |
| [#959](https://github.com/ewe-studios/ewe_platform/issues/959) | low | Closed | GitHub closed the issue. See the linked report for its disposition. | foundation_sandbox: the product donor check uses the image layer, not docker export |

### Cloudflare capabilities

| Issue | Severity | GitHub | Work state | Source title |
| --- | --- | --- | --- | --- |
| [#952](https://github.com/ewe-studios/ewe_platform/issues/952) | low | Open | [Scope approved](../../tasks/05-cloudflare/task.md) | Cloudflare product: one image for each container class is not supported |
| [#953](https://github.com/ewe-studios/ewe_platform/issues/953) | low | Open | [Scope approved](../../tasks/05-cloudflare/task.md) | Cloudflare product: an exec with a terminal (pty) is not supported |
| [#954](https://github.com/ewe-studios/ewe_platform/issues/954) | low | Open | [Scope approved](../../tasks/05-cloudflare/task.md) | Cloudflare product: a caller cannot fetch a TCP port inside a sandbox |
| [#955](https://github.com/ewe-studios/ewe_platform/issues/955) | low | Open | [Scope approved](../../tasks/05-cloudflare/task.md) | Cloudflare product: container snapshots are not supported |
| [#956](https://github.com/ewe-studios/ewe_platform/issues/956) | low | Open | [Scope approved](../../tasks/05-cloudflare/task.md) | Cloudflare product: an outbound HTTP allow list is not supported |
| [#957](https://github.com/ewe-studios/ewe_platform/issues/957) | low | Open | [Scope approved](../../tasks/05-cloudflare/task.md) | Cloudflare product: bucket mounts and directory backups are not supported |

### Key services and cloud dependencies

| Issue | Severity | GitHub | Work state | Source title |
| --- | --- | --- | --- | --- |
| [#1592](https://github.com/ewe-studios/ewe_platform/issues/1592) | medium | Closed | GitHub closed the issue. See the linked report for its disposition. | Windows checkout changes vendored Cloud KMS protocol hashes |
| [#1586](https://github.com/ewe-studios/ewe_platform/issues/1586) | high | Closed | GitHub closed the issue. See the linked report for its disposition. | Shared Cloud KMS bindings create a package publishing cycle |
| [#1582](https://github.com/ewe-studios/ewe_platform/issues/1582) | high | Closed | Closed on master | Live Google key creation omits the cryptoKeys collection path |
| [#1499](https://github.com/ewe-studios/ewe_platform/issues/1499) | medium | Closed | GitHub closed the issue. See the linked report for its disposition. | foundation_gcp_kms proto_manifest test fails on Windows |
| [#1487](https://github.com/ewe-studios/ewe_platform/issues/1487) | low | Closed | Closed on master | The localgcp provider cannot run two deployments in one process |
| [#1485](https://github.com/ewe-studios/ewe_platform/issues/1485) | medium | Closed | Closed on master | foundation_deployment and foundation_gcp_kms are absent from the CI matrix |
| [#1484](https://github.com/ewe-studios/ewe_platform/issues/1484) | medium | Open | Gap confirmed | The AWS and GCP KMS backends read credentials from global variables |
| [#1483](https://github.com/ewe-studios/ewe_platform/issues/1483) | medium | Open | Task 06 decision 22 approves one resource lifecycle. Select tests before provisioning and verify one cleanup per resource. | foundation-ci live-kms duplicates the KMS test-resource deployment |
| [#2133](https://github.com/ewe-studios/ewe_platform/issues/2133) | medium | Open | [Lifecycle repair approved](../../tasks/06-release-and-safety/task.md) | Manual live KMS task provisions keys before selecting disabled tests |
| [#2136](https://github.com/ewe-studios/ewe_platform/issues/2136) | medium | Closed | Closed on master | Keep the runtime release fixture key at the test boundary |
| [#1122](https://github.com/ewe-studios/ewe_platform/issues/1122) | medium | Open | Local TLS fixture passes. Integration verification remains open. | Cloud KMS gRPC requires an injected secure transport for a remote endpoint. |
| [#1119](https://github.com/ewe-studios/ewe_platform/issues/1119) | low | Closed | GitHub closed the issue. See the linked report for its disposition. | Spec 92 feature 03: the task table names GenerateDataKey and ScheduleKeyDeletion, which Cloud KMS v1 does not define |
| [#1117](https://github.com/ewe-studios/ewe_platform/issues/1117) | low | Open | Task 06 decision 23 approves upstream defect tracking and retaining the regression. | localgcp Cloud KMS: Encrypt ignores additional_authenticated_data and Decrypt returns garbage instead of an error for a wrong key |
| [#1114](https://github.com/ewe-studios/ewe_platform/issues/1114) | low | Open | Gap confirmed | live-kms teardown fails on a transient GCP error right after the billing link |
| [#1110](https://github.com/ewe-studios/ewe_platform/issues/1110) | medium | Open | The historical OrbStack report remains open. Use the approved Kiri runtime for new Mac checks. | foundation_deployment_docker: the Docker probe cannot reach the OrbStack daemon that the CLI reaches |
| [#1901](https://github.com/ewe-studios/ewe_platform/issues/1901) | medium | Closed | GitHub closed the issue. See the linked report for its disposition. | Declare secret as a required feature for native KMS test targets |

### Hosted Worker route and owner prerequisites

The temporary Worker reached HTTP 200 after a first post-deploy 404 with provider code 1042.
The application returned its own distinct 404 after the route became ready.
Provider readback confirms empty script, Access application, and container application lists after cleanup.
Pinned Wrangler publishes both prepared WebAssembly and Rust artifacts. Each returns its expected marker and is removed.
Two native authority scopes publish distinct hosted replies for the same workload name.
An unapproved replacement and a foreign cleanup leave both replies available.
Both authority cleanup calls pass. The private stage and the provider inventories are empty.
The account has no prepared named control plane projects.
The Access organization returns HTTP 403. No independent approved owner sign-ins are available.
The upstream localgcp 0.6.0 release and main branch still omit additional authenticated data in symmetric calls.
The existing Apple Silicon wrong-key regression passes and stops the emulator.

[Worker route receipt](../../../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#hosted-worker-route-response) · [Personal Worker prerequisites](../../../../specifications/completed/83-agent-rpc-serving-system/progress.md#personal-worker-prerequisites) · [#1117](https://github.com/ewe-studios/ewe_platform/issues/1117)

A direct localgcp check confirms that changed authenticated data returns the original plaintext.
The wrong key returns different bytes with a successful status. The envelope still rejects those bytes.
The preview operator reports zero Cloudflare registrations. The saved Tower endpoint reports no route.
The refreshed account inventory shows zero Worker scripts, Access applications, and container applications.
The Access organization still returns HTTP 403 with provider error 10000.

### Master closure and Plan audit

Master `89f1b1a30` contains the seeded enrollment, bearer enrollment, and failed model load tests.
Apple Silicon checks pass for those paths. The repository closes #905, #906, and #907.
The master tree has no case collision in specification 83. Its path extraction tests pass.
The CI planner includes the cloud key service and deployment packages in all three operating system matrices.
The repository closes #2100, #989, #913, and #1485.
The permanent Cloudflare demo is retired. The repository closes its monitoring request #1482 as obsolete.

The generated Cloudflare groups now have separate packages. Strict lint passes for their shared types.
The repository closes #325 and #323.
The initial Windows line-ending conversion reproduces the #524 assertion. The subsequent native Windows check confirms the fix.
The login example issue #1469 and Foundation DB issue #1076 belong to separate package scopes.
The Cloudflare test file still holds inline modules under #457. The original #1421 lint findings have both been corrected in master.

The three failed Plan jobs for #2121, #2123, and #2143 stop at the same stale AgentRPC lockfile.
The standalone lock fixes contain no version upgrades.
The online check passes across all nested lockfiles on #2157 after the linked Firecracker source preparation.
The same check passes on #2143 with ten minimal lock changes and no version upgrades.
The disk-image branch merges latest master, keeps both guide entries, and passes all ten local acceptance tests.

[AgentRPC lock issue](https://github.com/ewe-studios/ewe_platform/issues/2155)

Master exposes and tests the public key list parser. Apple Silicon builds the patched half-precision kernels.
The sandbox Cloudflare job has a 90-minute budget. The repository closes #930, #626, and #961.
The three local Google Cloud ownership and cleanup scenarios pass against the required collection request.
The repository closes #1582 and the exact historical strict lint finding in #1421.

### December 13. Hosted Python deployment and current acceptance

The earlier signed preview provisions an actual Python control plane and registers its bearer endpoint.
Ordinary named deployment refuses legacy bearer credentials. Scoped Worker, container, and registry cleanup passes.
Master carries the verified Access principal into private stage and activation dispatch. Hosted acceptance requires an authorized Access organization, two approved identities, and two reachable HTTPS control planes.
The personal Worker turn also requires separate model routes.

[Remote workload guide](../../../../backends/foundation_sandbox/docs/guides/hosts/how-to-deploy-a-remote-workload.md#register-an-access-control-plane)


### December 13. Native Windows generator proof

Automatic checkout conversion reproduced the original generated-types assertion.
The corrected checkout preserves all 155 Cloudflare source and manifest files byte for byte.
Windows Server 2022 with Git 2.56.0 preserves all 155 files. All four native generator tests pass.
GitHub closes #524 after master verification.

### Remote-only native configuration test

The key diagnostic test on master `11ac769c1` fails before it reads the signing key.
The test omits the catalog. The remote-only profile has no local backend.
The corrected test supplies an empty remote catalog and checks the original key diagnostic.
All five native configuration tests and all six bootstrap tests pass on Apple Silicon.
[#2175](https://github.com/ewe-studios/ewe_platform/issues/2175)
### Deployment platform formatting
The deployment platform job stops at the pinned Rust formatter before it builds the package.
Master and the exact pull request snapshot both reproduce seven import-order differences.
The full package formatting check passes on Apple Silicon.
The pinned formatter on Dark Tower Linux rejects the seven old files and accepts their replacements.
[Issue 2193](https://github.com/ewe-studios/ewe_platform/issues/2193) · [Failed job](https://github.com/ewe-studios/ewe_platform/actions/runs/49070681107/job/151006213480)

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

[Issue 1117](https://github.com/ewe-studios/ewe_platform/issues/1117) · [Draft report](../../tasks/06-release-and-safety/localgcp-kms-compatibility.md)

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

### Secure Google Cloud key service transport

The backend uses the origin and certificate name from the injected HTTP/2 endpoint.
The backend requires a host-resolved token and restricts cleartext to loopback.
Six transport tests and five secure key service fixture tests pass on Apple Silicon.
The pinned localgcp emulator regression passes and checks that the service stops.
The tests send no live key service requests. Integration verification remains open.

[Issue 1122](https://github.com/ewe-studios/ewe_platform/issues/1122) · [IPv6 follow-up](https://github.com/ewe-studios/ewe_platform/issues/1577)

### Numeric HTTP/2 loopback addresses

The cleartext socket uses the parsed numeric address.
Both request paths use the bracket-aware host display form for the wire authority.
The IPv4 and IPv6 server fixtures check the exact authority and unary result.
All 20 locked HTTP/2 streaming tests pass on Apple Silicon, including six secure tests.

[Issue 1577](https://github.com/ewe-studios/ewe_platform/issues/1577)

### Native slave streaming readiness

Dark Tower runs the Linux slave suite with default test threads on master `c090346bcc`.
All 75 tests pass in three runs. Both reported streaming cases run each time.
Three socket wake source tests and the separate request body regression also pass.
A new public reactor test confirms direct pipe readiness after the recorded edge is cleared.
The test runs in a locked local Cargo fixture with the unchanged master reactor as its dependency.
The original shared response transport wake has no deterministic reproduction.

The prior reactor fix `aa0a28389` checks the descriptor directly while the slave waits.
The request body fix in `7342c64b8` checks readiness after the socket registers its waker.
They protect different waits. Keep the streaming issue open.

[Issue 866](https://github.com/ewe-studios/ewe_platform/issues/866) · [Issue 1637](https://github.com/ewe-studios/ewe_platform/issues/1637) · [Local sandbox guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-local-sandboxes.md)

### Operator image commands

The current dispatcher uses the local sandbox provider from the host context.
The image import command opens Docker only for its Docker source.
The test exercises import, list, run, and removal with a fake Docker Engine.
All 18 import tests and two run routing tests pass with locked inputs on Apple Silicon.

On Dark Tower, master `c090346bcc` passes the local run routing test.
Its operator reports a missing image key with status 125 without a remote address.
The Firecracker candidate boot prints Alpine 3.22.8.
The candidate and master have identical run command code.

[Issue 997](https://github.com/ewe-studios/ewe_platform/issues/997) · [Issue 1572](https://github.com/ewe-studios/ewe_platform/issues/1572) · [Issue 2287](https://github.com/ewe-studios/ewe_platform/issues/2287)

### Sandbox registry dependencies

Rust 1.98 verifies the release archives with the locked dependency resolution.
The package sources match master `bbaa439b5` or the catalog version commit.
Each downloaded crate matches its reviewed package and registry SHA-256 digest.

| Package and version | Exact test evidence | Registry SHA-256 |
|---|---|---|
| [foundation_api_common 0.0.2](https://crates.io/crates/foundation_api_common/0.0.2) | 13 deployment body tests | `d89f00da16153405d66039991084ac71ab7def97f0f414875a04ed1081f19d84` |
| [foundation_codegentools 0.1.10](https://crates.io/crates/foundation_codegentools/0.1.10) | 51 generator and command tests | `cae7b5a50524189c312dad82ee4f9611ad8b58aa732fa039f72fc66095fc9372` |
| [foundation_deployment 0.0.8](https://crates.io/crates/foundation_deployment/0.0.8) | 36 deployment tests | `dc5d6a9f7721783fdfb9292add0759e5f7fb968147568b91c0747f83b0badd22` |
| [foundation_sandbox_release 0.1.1](https://crates.io/crates/foundation_sandbox_release/0.1.1) | 22 catalog tests and five lock checks | `f3098532b088bea760cab83e5ffae269ad2ad64e5e0086a80075594a07c8c7f7` |
| [foundation_cloudflare_zones 0.1.4](https://crates.io/crates/foundation_cloudflare_zones/0.1.4) | Seven simulated Domain Name System (DNS) and zone type tests | `b5149fe25f7d36105f94e6ce255bd31d6d4f62a75732cb7c7c55a53e99038df3` |
| [foundation_auth 0.0.18](https://crates.io/crates/foundation_auth/0.0.18) | Six simulated key lifecycle tests and one registry consumer test | `c35d0fe52c56a7859a3b568ca934130e6018f97abc4c67852917269f59c96ab3` |
| [foundation_i18n 0.0.1](https://crates.io/crates/foundation_i18n/0.0.1) | 10 message resolution tests | `c7cb734647ffd2368a2071ec160ec507c2267aa2b54f7e7ee7b5249199860cf0` |
| [foundation_ui_traits 0.0.8](https://crates.io/crates/foundation_ui_traits/0.0.8) | 16 markup tests | `8041ec63ff67e38168fc474deec03e348cfd587c60d817b6a6e53e4e4baf375e` |
| [foundation_ui_template 0.0.1](https://crates.io/crates/foundation_ui_template/0.0.1) | 15 translation package consumer tests | `703ddbcbf61e805c10383ce3d82038c85dcfa65cce2fce4113c4641bfaf9f738` |
| [foundation_context 0.0.6](https://crates.io/crates/foundation_context/0.0.6) | 70 context and environment tests | `aee5583825b53543066428929a46c751cf34aaa0e46e5841ad7ca8d1ca812ddd` |
| [foundation_macros 0.0.28](https://crates.io/crates/foundation_macros/0.0.28) | 10 macro hash tests and paired archive verification | `2b96274eca6efd87fac53b7f718578b00ce05230d3bee3963f632b66b98614a4` |
| [foundation_core 0.0.28](https://crates.io/crates/foundation_core/0.0.28) | Host context test and paired archive verification | `10f4518572ab8f01e48224688f21bda81f2c3693ff57182ff6152bf2b77cf54d` |
| [foundation_reactor 0.0.8](https://crates.io/crates/foundation_reactor/0.0.8) | 22 readiness and configuration tests | `69abf73d9cdbbf53656514ac31858143fbffd2644c002fb3651e1822d9a8000e` |
| [foundation_vfs 0.0.3](https://crates.io/crates/foundation_vfs/0.0.3) | 88 file system consumer tests | `98d3df435883dd992b45fa4214212545f173fa76c7da57b49f68440c674fa147` |
| [foundation_nativeapis 0.0.19](https://crates.io/crates/foundation_nativeapis/0.0.19) | 95 file system and network stack tests | `fc26d08e92e61c0a121e4ff9373adcdeee72c229931577cf2b20367da762e700` |
| [foundation_wireguard 0.0.11](https://crates.io/crates/foundation_wireguard/0.0.11) | Unprivileged network data plane test | `15d3559c63fa851e71884434010a947106f631f0a7970863a2f4561ff6454a3a` |
| [foundation_tasks 0.1.2](https://crates.io/crates/foundation_tasks/0.1.2) | 21 task integration tests, including external task discovery | `355582fd47c7d10a9018b4ef4ba4fb1faa781a4227b82ea4ffb2ad8d20411500` |
| [foundation_connectrpc_codegen 0.0.8](https://crates.io/crates/foundation_connectrpc_codegen/0.0.8) | Eight generator tests and ten lock checks | `a8fd229a0799752b582db4b0cea235241e153960f1df4f73f24494a2b2ac2b56` |
| [foundation_netio 0.0.21](https://crates.io/crates/foundation_netio/0.0.21) | Four TLS connector and readiness tests | `813bb80967ed8461f5ef88030ed5e9101f7eba91063fcb6738fbeb90f03bc232` |
| [foundation_iogate 0.0.9](https://crates.io/crates/foundation_iogate/0.0.9) | Eight loopback connection tests | `a15231edcc20d9ba0da76d0cd61830bc58be274aa65ad5f719f5c8f1f7ebe382` |
| [foundation_http 0.0.20](https://crates.io/crates/foundation_http/0.0.20) | Two HTTP acceptor and overlay tests | `88c5c77a69387f1e1e0c47c5936202077cdd86381a184117817deb16c4e60859` |
| [foundation_api_common 0.0.3](https://crates.io/crates/foundation_api_common/0.0.3) | 14 body stream and re-export tests | `7a769d6190796cbdfeb76e0d96f6f6f0c29574155d429f648da0d092786b65e9` |
| [foundation_db 0.0.15](https://crates.io/crates/foundation_db/0.0.15) | Nine local storage tests | `9cf5ef91fb6d8040526ab1385befc2d262ab81106e68141edc57d829865ff1e3` |
| [foundation_deployment 0.0.9](https://crates.io/crates/foundation_deployment/0.0.9) | 34 deployment tests and generated consumer archive checks | `13a73848231f6fa562599916a405bccb7b8dd47c37da5780940c0aa1c94ab297` |
| [foundation_auth 0.0.19](https://crates.io/crates/foundation_auth/0.0.19) | Six authentication lifecycle tests | `d531ced50ca0e2545ec87bd0f85fac2d15d2c5245700ac13ea161c7b559e9341` |
| [foundation_connectrpc 0.0.20](https://crates.io/crates/foundation_connectrpc/0.0.20) | Four transport dial tests and one overlay test | `07fd2f4ed5aeddf12155cdd55abc5afe95ad55382455dc12a8dbb54390bdb9d7` |
| [foundation_connectrpc_auth 0.0.2](https://crates.io/crates/foundation_connectrpc_auth/0.0.2) | 30 authentication adapter tests | `1024453508b2a0ed3e5edffac33d51112378cc537b005a3409bb0e641425c5be` |
| [foundation_tasks 0.2.0](https://crates.io/crates/foundation_tasks/0.2.0) | 21 integration tests and independent Context consumer | `01c511c8feca02ce3c0795dd3e0423580a75a59fac98083fa025119b39b560ab` |
| [foundation_sandbox_release 0.2.0](https://crates.io/crates/foundation_sandbox_release/0.2.0) | 22 tests and exact legacy document rejection | `35de95250438062d51b1098e998e27bd91406970c5d8462eb6c5652704e0923f` |
| [foundation_deployment_docker 0.2.0](https://crates.io/crates/foundation_deployment_docker/0.2.0) | 15 decoder and mock daemon tests | `d5f77a597843732eae5fb8e06fa8291b22889938b57d3e72c61bb0fbd0605c8d` |
| [foundation_deployment_platform 0.2.0](https://crates.io/crates/foundation_deployment_platform/0.2.0) | Six simulated Sandbox provider tests | `072a5410269d47d0c1d3dd0026d0f0e85aac7793584659b4efea2fd06f306bdc` |

The code generation tests use a nested crate in the workspace.
Cargo excludes that fixture from the registry package.
The published code and its command feature pass the Cargo archive build.

Catalog commit `f4a5195f` changes two manifest pins and five lock entries.
The scope leaves the signed binary release candidate on its separate revision.
The signed assets are staged in private draft release 481109904. The updated workflow still needs to produce and verify a complete version 6 catalog.

[Catalog version commit](https://github.com/ewe-studios/ewe_platform/commit/f4a5195f5ea146399718f05b8d3435e51a5af64b) · [Sandbox asset work](https://github.com/ewe-studios/ewe_platform/issues/2076) · [Signed publication gate](https://github.com/ewe-studios/ewe_platform/issues/2102)

### Registry release follow-up

| Issue | Owner | Current state |
|---|---|---|
| [#2286](https://github.com/ewe-studios/ewe_platform/issues/2286) | Agent specifications | The reactor package passes with the fix in `1422e3ed4`. Await merge of #2544. |
| [#2287](https://github.com/ewe-studios/ewe_platform/issues/2287) | Agent specifications | Verify local image command fallback and cleanup with the operator fixture. |
| [#2288](https://github.com/ewe-studios/ewe_platform/issues/2288) | Tower checks | Verify the published disk packages and the public signed timestamp reader with the sandbox consumer. |
| [#2289](https://github.com/ewe-studios/ewe_platform/issues/2289) | Agent specifications | Verify core and macros together at 0.0.28, and native APIs at 0.0.19. |
| [#2290](https://github.com/ewe-studios/ewe_platform/issues/2290) | Agent specifications | Keep workspace tests and repair their package dependency declarations. |
| [#2292](https://github.com/ewe-studios/ewe_platform/issues/2292) | Agent specifications | Track the three withdrawn Serde 1.0.229 pins with resolver issue #447. |

The core release must expose `env::try_host` before the task package can build.
The native application programming interface (API) release must expose
`NetStack::new_seeded` before the WireGuard package can build.
The core and macros packages use one release group.

The AWS and Google Cloud test crates have no registry versions.
Keep their path dependencies in the authentication workspace tests.
The deployment platform and Sandbox packages have a versioned test cycle.
Keep the platform test dependency as a path.
Keep the ConnectRPC versioned WireGuard test requirement when WireGuard publishes.


### Authentication registry package

Authentication version 0.0.18 passes the locked Cargo upload dry run.
Six simulated key lifecycle tests pass with both workspace deployment fixtures.
An independent consumer builds the normalized archive and verifies the bearer token parser.
It uses the same public authentication imports as the ConnectRPC adapter.

[Issue #2290](https://github.com/ewe-studios/ewe_platform/issues/2290)

### Deployment platform registry dependencies

The deployment platform keeps Sandbox as a path-only test dependency.
The versioned test edge creates a registry cycle.
The platform provider suite passes all six tests on Apple Silicon.
The unsupported root test uses a valid virtual processor count.
The package dry run still needs the deployment Docker crate.

[Issue #2290](https://github.com/ewe-studios/ewe_platform/issues/2290) · [Issue #2294](https://github.com/ewe-studios/ewe_platform/issues/2294)


### Context registry dependency

The Core package needs seven environment builders from Context.
Version 0.0.6 contains the same code as master and uses a new registry version.
All 70 Context tests pass on Apple Silicon.
The locked Cargo archive dry run passes.
All 32 changed lock files pass locked Cargo metadata checks.

[Issue #2296](https://github.com/ewe-studios/ewe_platform/issues/2296)

### Template registry dependencies

The template package requires the public text check from UI traits.
The UI traits patch needs the internationalization package.
Cargo verifies all three packages together with the locked dependency set.
The internationalization suite passes 10 tests.
The UI traits suite passes 16 tests.
The template consumer suite passes 15 tests.
All 37 affected lock files pass Cargo metadata checks.

[Issue #2295](https://github.com/ewe-studios/ewe_platform/issues/2295)

### Core and macros registry versions

Core and macros use version 0.0.28 in the same release group.
Cargo verifies both archives with the public template and Context packages.
Ten macro hash tests and the host context test pass on Apple Silicon.
Native API package verification still needs the matching Reactor version.

[Issue #2289](https://github.com/ewe-studios/ewe_platform/issues/2289) · [Issue #2298](https://github.com/ewe-studios/ewe_platform/issues/2298)

### Reactor registry dependency

Reactor version 0.0.8 uses Core 0.0.28 and Context 0.0.6.
The locked Cargo archive compiles with the published dependencies.
The Apple Silicon Reactor suite passes 22 tests.
Its existing documentation example remains ignored.
All 24 changed lock files pass locked Cargo metadata checks.

[Issue #2298](https://github.com/ewe-studios/ewe_platform/issues/2298)

### Virtual file system registry dependency

The virtual file system (VFS) package version 0.0.3 uses Context 0.0.6.
All 88 Native APIs memory and scheduler file system tests pass on Apple Silicon.
The grouped Cargo dry run verifies VFS, Native APIs, and the Tasks filesystem dependency.
All 17 changed lock files pass locked Cargo metadata checks.

[Issue #2299](https://github.com/ewe-studios/ewe_platform/issues/2299)

### Task discovery test toolchain

The task discovery fixture runs child Cargo from the crate directory.
The child uses the repository toolchain even when the parent Cargo uses stable.
The initial discovery, addition, rename, removal, and collision checks all pass.
The complete fixture passes with both stable and pinned nightly as the parent.

[Issue #2297](https://github.com/ewe-studios/ewe_platform/issues/2297)

### Native APIs and WireGuard registry packages

Native APIs version 0.0.19 includes the seeded network constructor.
The virtual file system and network stack feature checks pass in the registry archive.
The Native APIs test binaries pass 95 tests on Apple Silicon.
All 17 affected locks pass locked Cargo metadata checks.
The WireGuard package uses the new Native APIs version.

[Issue #2289](https://github.com/ewe-studios/ewe_platform/issues/2289)

### ConnectRPC code generator package

Generator version 0.0.8 uses Prost 0.14.
The ConnectRPC build script uses the same descriptor version.
All eight generator tests pass on Apple Silicon.
Cargo verifies the locked generator archive.
All ten changed lock files pass Cargo metadata checks.

[Issue #2300](https://github.com/ewe-studios/ewe_platform/issues/2300)

### Authentication and platform release records

The zones archive matches the reviewed source from master `bbaa439b5`.
The authentication archive matches source commit `959511230`.
The release evidence and archive digests are in the table above.
The platform dependency change is commit `073c8e3cd`.

[Authentication package source](https://github.com/ewe-studios/ewe_platform/commit/95951123093a47ef50589b2f6faa1e6c73ead43e) · [Platform dependency source](https://github.com/ewe-studios/ewe_platform/commit/073c8e3cdb04557acc7adde724cf16007c561349)

| Issue | Owner | Current state |
|---|---|---|
| [#2293](https://github.com/ewe-studios/ewe_platform/issues/2293) | Agent specifications | The Amazon Web Services (AWS) package needs the key reservation application programming interface (API). |
| [#2294](https://github.com/ewe-studios/ewe_platform/issues/2294) | Agent specifications | The provider root error fixture passes. The platform package still needs the Docker deployment dependency. |
| [#2295](https://github.com/ewe-studios/ewe_platform/issues/2295) | Agent specifications | Published internationalization, user interface (UI) traits, and the template in dependency order. |


The three template prerequisite packages come from version commit `38e71c5d`.
All 37 affected lock files pass locked Cargo metadata checks.
Each published archive is identical to its reviewed archive.

[Template prerequisite source](https://github.com/ewe-studios/ewe_platform/commit/38e71c5d4e272723c5e417ae87c6ddc02b03cc5a)


Context version 0.0.6 comes from commit `16d4bda2`.
Core and macros version 0.0.28 come from commit `efd1563e`.
The registry archives match the reviewed packages.
The Core and macros commit combines the previously verified Context and template pins.

[Context source](https://github.com/ewe-studios/ewe_platform/commit/16d4bda2bdf624a5879f3d441ef196a783709a01) · [Core and macros source](https://github.com/ewe-studios/ewe_platform/commit/efd1563eedce3867d262366f2a9e6403b058c0c0)

| Issue | Owner | Current state |
|---|---|---|
| [#2296](https://github.com/ewe-studios/ewe_platform/issues/2296) | Agent specifications | Published Context with the required environment builders. |
| [#2297](https://github.com/ewe-studios/ewe_platform/issues/2297) | Agent specifications | The corrected child Cargo command passes discovery with stable and nightly parents. |
| [#2298](https://github.com/ewe-studios/ewe_platform/issues/2298) | Agent specifications | Published Reactor with matching Core and Context versions. The default Native APIs archive now builds. |


Reactor version 0.0.8 comes from commit `ac9a4d08`.
The registry archive matches the reviewed package.
Tasks activates the virtual file system (VFS) feature in Native APIs.
That package check requires the VFS package to use Context 0.0.6.

[Reactor source](https://github.com/ewe-studios/ewe_platform/commit/ac9a4d0870b5f2b6ee05b3d32c641dd62e685b53) · [Issue #2299](https://github.com/ewe-studios/ewe_platform/issues/2299)


VFS version 0.0.3 comes from commit `b4f2aae70`.
Its registry archive matches the reviewed package.
Cargo verifies the Tasks filesystem feature with that package.

[File system source](https://github.com/ewe-studios/ewe_platform/commit/b4f2aae70b2820ffd2318fe81d3b3385f40d66d9)


Native APIs 0.0.19 and WireGuard 0.0.11 come from commit `33db3356`.
Their registry archives match the reviewed packages.
Native APIs verifies with the file system and network stack features.
WireGuard uses the previously published network transport dependency.
The task discovery test change is an ancestor of the release commit.

[Native and WireGuard source](https://github.com/ewe-studios/ewe_platform/commit/33db3356ff49aa8ef1e2d711617fa083e7fb2726) · [Task discovery fixture](https://github.com/ewe-studios/ewe_platform/commit/3e444672d3b57620c21b165853ef7a424729f123)


Tasks version 0.1.2 comes from the same source commit as Native APIs and WireGuard.
All 21 tests pass with the corrected child Cargo command.
The downloaded registry package exactly matches the reviewed archive.

[Tasks package source](https://github.com/ewe-studios/ewe_platform/commit/33db3356ff49aa8ef1e2d711617fa083e7fb2726) · [Issue #2300](https://github.com/ewe-studios/ewe_platform/issues/2300)


ConnectRPC generator version 0.0.8 comes from commit `c4dccaefa`.
Its registry archive matches the reviewed package.
The generator and consumer use the same Prost descriptor version.

[Generator package source](https://github.com/ewe-studios/ewe_platform/commit/c4dccaefaa6c0e893244dd755c14ec41d33b1d6a)

The Cloudflare deployment package resolves 44 Cloudflare package names even with default features disabled.
The types and zones versions are public.
The other 42 generated clients need the required patch version.
The package verification uses batches of seven generated clients and the deployment fixture tests.

[Issue #2301](https://github.com/ewe-studios/ewe_platform/issues/2301)

### Registry transport dependency group

The stable Cargo archive checks pass for the network transport and its I/O gate.
The HTTP and ConnectRPC packages build with those versions.
The common application programming interface (API) helpers use the new transport version.
Deployment and the generated Access and Workers packages build with those helpers.
The transport fixture tests cover certificate loading, readiness, and loopback connections.
The API helper fixture tests cover bounded body streams and exported types.
All affected locks pass locked Cargo metadata checks.

[Issue #2302](https://github.com/ewe-studios/ewe_platform/issues/2302) · [Issue #2303](https://github.com/ewe-studios/ewe_platform/issues/2303) · [Issue #2307](https://github.com/ewe-studios/ewe_platform/issues/2307)

### Registry storage and service packages

The Database package uses the same Context version as Authentication.
Authentication and Deployment use the same transport and helper versions as their consumers.
The ten-package archive dry run verifies the connected chain.
Storage passes nine local tests.
Authentication fixtures pass six lifecycle tests.
The ConnectRPC transport and adapter pass 35 tests.
The Docker client decoder and mock daemon pass 15 tests.
All affected locks pass locked Cargo metadata checks.

[Issue #2304](https://github.com/ewe-studios/ewe_platform/issues/2304) · [Issue #2306](https://github.com/ewe-studios/ewe_platform/issues/2306) · [Issue #2308](https://github.com/ewe-studios/ewe_platform/issues/2308)

### Task registry compatibility version

Tasks 0.1.1 accepts Context 0.0.5 from a direct consumer.
Its caret requirement can select 0.1.2, which accepts Context 0.0.6.
Consumers that keep the old Context can pin Tasks to 0.1.1.
Tasks 0.2.0 passes all 21 integration tests and locked package verification.
An independent consumer builds the normalized archive with Context 0.0.6.

[Issue #2310](https://github.com/ewe-studios/ewe_platform/issues/2310)

### Catalog registry compatibility version

The catalog reader keeps the strict version 4 gate on the 0.2 line.
The old registry fixture migrates a version 4 flat list with version 0.1.0.
The same list returns the expected version error with the normalized 0.2.0 archive.
Keep version 0.1.0 for consumers that require the old migration.
All 22 catalog tests and five changed lock checks pass.

[Issue #2311](https://github.com/ewe-studios/ewe_platform/issues/2311)

### Docker and platform registry compatibility versions

Docker and platform use version 0.2.0 for their new public transport types.
Cargo verifies both archives with the Docker feature enabled.
All 15 Docker decoder and mock daemon tests pass.
The six Sandbox provider tests pass with simulated guests.
The platform keeps Sandbox as a local test dependency.

[Issue #2290](https://github.com/ewe-studios/ewe_platform/issues/2290) · [Issue #2294](https://github.com/ewe-studios/ewe_platform/issues/2294)


The four transport packages come from commit `54b61234`.
Each downloaded registry archive matches its reviewed package.
The normalized Access and Workers packages build with the new common API helpers.
API common 0.0.2 remains compatible with packages built against NetIO 0.0.20.

[Transport package source](https://github.com/ewe-studios/ewe_platform/commit/54b6123487535de56373fc3e026953c78127782b) · [Issue #2302](https://github.com/ewe-studios/ewe_platform/issues/2302) · [Issue #2303](https://github.com/ewe-studios/ewe_platform/issues/2303) · [Issue #2307](https://github.com/ewe-studios/ewe_platform/issues/2307)


The five service package releases come from commit `71f614b5`.
Database and Deployment archives match the reviewed bytes.
The other payloads match and their locks contain the final public dependency checksums.
Docker version 0.1.9 remains unpublished because its public transport types changed.

[Service package source](https://github.com/ewe-studios/ewe_platform/commit/71f614b5cca2a5e1bc0b960e9863c5dacd6e21d3)

### Registry compatibility checks

A caret requirement can select a newer package in the same compatible range.
A change to a public dependency type can make that newer package incompatible.
These consumer checks use registry versions and a locked dependency graph.

| Package | Old consumer result | Verified compatible pin | Corrected version in progress |
|---|---|---|---|
| Cloudflare Zones | NetIO 0.0.17 compiles with Zones 0.1.3 and fails with 0.1.4 | `=0.1.3` | 0.2.0 with NetIO 0.0.21 |
| Tasks | Context 0.0.5 compiles with Tasks 0.1.1 and fails with 0.1.2 | `=0.1.1` | Published 0.2.0 with Context 0.0.6 |
| Sandbox catalog | The version 4 migration fixture passes with 0.1.0 and fails with 0.1.1 | `=0.1.0` | Published 0.2.0 with the strict reader |

The registry lists one direct reverse consumer for Zones.
Cloudflare deployment 0.2.4 requires Zones in the `^0.1.3` range.
The registry lists three direct reverse consumers for Tasks.
UI Native 0.1.5, WebAssembly UI 0.1.13 and CI 0.1.1 require `^0.1.1`.
The registry lists no direct reverse consumer for the catalog crate.

The corrected Docker and platform packages use version 0.2.0.
The corrected generated Cloudflare clients use version 0.2.0.
The Cloudflare deployment package uses version 0.3.0.
All existing packages remain available while the owner reviews registry treatment.

[Zone compatibility issue](https://github.com/ewe-studios/ewe_platform/issues/2309) · [Task compatibility issue](https://github.com/ewe-studios/ewe_platform/issues/2310) · [Catalog compatibility issue](https://github.com/ewe-studios/ewe_platform/issues/2311)


Tasks and the strict catalog now have public 0.2.0 versions.
Each archive matches the reviewed bytes.
The Codegentools 0.1.8 generation fixture passes unchanged on 0.1.10.
The registry audit finds no direct published dependency floor on Tasks 0.1.2 or Zones 0.1.4.

[Tasks 0.2 source](https://github.com/ewe-studios/ewe_platform/commit/2581435f0ebbef1b69008f0b45b41ae8455d7cea) · [Catalog 0.2 source](https://github.com/ewe-studios/ewe_platform/commit/16d3f6ed19c2874c6116427c9799b4128bf40b6e)


Docker and platform version 0.2.0 come from commit `a9128b5d`.
Both archive checksums match the downloaded registry packages.
The old 0.1 line remains available for consumers of its public transport types.
The platform package uses the Docker feature in verification.

[Docker and platform package source](https://github.com/ewe-studios/ewe_platform/commit/a9128b5d792d7a511a358321745a1b2fd66bca1b)

## Verify local image commands

Apple Silicon passes two command-line cases on unmodified master `673cf2719`.
They verify image import, listing, local command execution and removal.
They also verify a tar import with no available Docker client.

The same check with the #2287 patch passes all three cases.
It verifies the stored command, explicit override and cleanup after a missing command.
The probe uses a simulated guest and fake Docker services.

[Issue #997](https://github.com/ewe-studios/ewe_platform/issues/997) · [Issue #1572](https://github.com/ewe-studios/ewe_platform/issues/1572) · [Issue #2287](https://github.com/ewe-studios/ewe_platform/issues/2287)

## Publish Sandbox 0.0.10

The registry archive matches the reviewed package from the consolidated source.
The archive contains 445 files.

- [Consolidated package source](https://github.com/ewe-studios/ewe_platform/commit/08011897d7e08ca01e809fb296574e36dee972f5)
- [Sandbox 0.0.10](https://crates.io/crates/foundation_sandbox/0.0.10)
- SHA-256 `4b689160a1305f3765fa4bfd103fbc373937951ff0c12ff08e729a5b9681b194`

## Cloudflare accepted creation

The local Worker starts the accepted operation independently of the caller.
An identical retry uses the same owner, identifier, and container class.
The caller can request a caller-owned creation when the operation must follow its stream.
The Worker returns the identifier in the accepted response metadata.

Seven native tests pass. The Worker WebAssembly package builds.
The Kiri fixture drops the accepted response, retries twice, and rejects a changed class.
The fixture also cancels one pending launch and checks a separate ready sandbox.
The checks use local fake credentials. The fixture removes its temporary containers and images.

[Issue #2324](https://github.com/ewe-studios/ewe_platform/issues/2324)

[Issue #2327](https://github.com/ewe-studios/ewe_platform/issues/2327) tracks Durable Object restart recovery.
The current acceptance proof keeps the Durable Object alive across caller reconnects.
The slot still needs terminal reconciliation when the runtime loses its host task.

The repeat Kiri run removes its four guest proxies, all fixture containers, and both image tags.
The post-run inventory contains none of the fixture's resources.
[Issue #2329](https://github.com/ewe-studios/ewe_platform/issues/2329)

On Apple Silicon with macOS 27.2.1, all six focused lifecycle tests pass.
The locked, offline run uses unmodified [master ff0e58a2](https://github.com/ewe-studios/ewe_platform/commit/ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868).
The tests use fake resources and check retained state after failure or cancellation.
They also check that cleanup runs once and preserves the original failure.
[#2278](https://github.com/ewe-studios/ewe_platform/issues/2278) stays open for the recovery command.

## Master proof for Amazon Web Services key cleanup

All eleven fake Key Management Service tests pass on Apple Silicon with macOS 27.2.1.
The locked, offline run uses unmodified [master ff0e58a2](https://github.com/ewe-studios/ewe_platform/commit/ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868).
The tests check both owned keys, replay after partial cleanup, and rejection of invalid ownership.
They also check failed record writes, uncertain creation, and rollback that keeps known keys.
The pinned provider model check passes. No live requests or emulator startup occur.
GitHub closes [#2279](https://github.com/ewe-studios/ewe_platform/issues/2279) and [#2281](https://github.com/ewe-studios/ewe_platform/issues/2281).

## Master proof for live key test selection

The manual and hosted commands use the same provider test selection.
The obsolete shell runner and mise task are absent.
Five selector tests and six fake lifecycle tests pass on Apple Silicon with macOS 27.2.1.
The locked, offline runs use unmodified [master ff0e58a2](https://github.com/ewe-studios/ewe_platform/commit/ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868).
The checks cover independent selection, preflight before provisioning, skipped proof, and one cleanup per test.
They use fake credentials and resources.
GitHub closes [#1483](https://github.com/ewe-studios/ewe_platform/issues/1483) and [#2133](https://github.com/ewe-studios/ewe_platform/issues/2133).

## Master transport and feature acceptance

All 20 locked native HTTP/2 streaming tests pass on Apple Silicon with macOS 27.2.1.
The exact-master hosted Google Cloud job passes five TLS fixtures and one emulator regression.
[#1577](https://github.com/ewe-studios/ewe_platform/issues/1577) and [#1122](https://github.com/ewe-studios/ewe_platform/issues/1122) close.
The Google Cloud live gRPC acceptance remains open. No live credential is used in this verification.

[Master ff0e58a2](https://github.com/ewe-studios/ewe_platform/commit/ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868) · [Hosted Google Cloud tests](https://github.com/ewe-studios/ewe_platform/actions/runs/49325908069)

## Real Google Cloud gRPC acceptance gate

Agent Specs owns [#2362](https://github.com/ewe-studios/ewe_platform/issues/2362).
The live workflow uses REST. The local gRPC tests use an emulator and fake credentials.
The owner must confirm the test identity, project, location, ring, permissions, and destruction window before a real run.
No live credential lookup or provider operation occurs during preflight.

## Exact-master simulation and key ownership follow-up

Both locked simulation runs pass all four tests on macOS 27.2.1.
The independent workspace matches both traces for each of 32 seeds.
Agent Specs tracks the Google Cloud failed state write and rollback gap in [#2363](https://github.com/ewe-studios/ewe_platform/issues/2363).

## Exact-master native compatibility and archive checks

All 22 native tests pass on macOS 27.2.1 with fake or loopback resources.
The suites cover archive, native bearer access, enrollment, migration, revocation, and manifest listeners.
The exact-master normal sandbox operator dependency graph contains no AgentRPC or model crate.

## Exact-master credential and enrollment acceptance

Four backend credential tests, 12 native key selection tests and three Google Cloud cleanup fakes pass.
The master source also passes seven legacy certificate tests and seven current enrollment tests.
[#1484](https://github.com/ewe-studios/ewe_platform/issues/1484) closes as complete.
[#1114](https://github.com/ewe-studios/ewe_platform/issues/1114) closes as obsolete after the old command-line teardown is removed.
Spec 83 and Spec 92 retain the hosted acceptance gates.

## Published Firecracker control recovery for issue 1580

The control manager keeps the public state in Creating while it saves Ready and commits the guest supervisor.
The published path writes Creating and Ready directly under one record lock.
A deferred Creating write previously replaced Ready after the helper committed.
The create regression proves the durable Ready state and the public state during the write.

Recovery leaves a verified guest alive when the control service is unavailable.
A failed cleanup retains the stored record and its ownership data.
An explicit Stop or Kill retries the failed attempt and leaves its result with the original callers.

Apple Silicon macOS passes all 114 filtered control tests using the locked disconnected build.
Three added regressions cover create ordering, failed reattachment, and cleanup retry.
The test snapshot uses the matching driver interface.
The recovery worker owns the Linux process, socket, and port-release proof.
[#1580](https://github.com/ewe-studios/ewe_platform/issues/1580)

## Google Cloud recovery on 16 December 2026

The [full suite](../../../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#google-cloud-ownership-recovery-on-16-december-2026) passes all eight tests on macOS at `640170dce`.
The emulator stops both instances. The simulated provider retains confirmed ownership after a failed write and rollback.
Issue #2363 awaits the merge of #2544. The separate live check in #2362 remains open.

## Pinned formatter on 16 December 2026

The pinned formatter from 20 September 2026 passes the package checks for #2273, #2283 and #2286 at `640170dce`.
On master `8c1d9cbe6`, the reactor check rejects the completion match and test import order.
The other checks reject the wire adapter and Worker storage imports outside the original reports.
