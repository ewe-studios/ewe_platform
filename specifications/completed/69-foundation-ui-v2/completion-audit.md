# Specification 69 completion audit

## Delivery review, 29 November 2026

The review uses merged master `f7bd8ffa3eaec713a0bbfe9057b7201005bc8c39`.
The index has 36 feature documents. Number 18 is reserved.
The review checks each feature's front matter or prose status and the linked acceptance evidence.
The owner closes all 36 features. The current delivery scope is complete.
Features 12, 14, and 16 record reviewer signoff. Feature 19 completes its release command checklist after the protected public rerun passes.

| Check | Evidence and disposition |
| --- | --- |
| Release package consumers | PortNotebook verifies public Cargo, Maven, and Swift inputs. Android and iPhone render the independent endpoint response. The public browser install and generated application pass. [Public build record](../../90-foundation-tasks/progress.md#clean-public-applications) |
| Hosted release commands | The protected rerun passes both jobs. The Apple job resolves the public package and runs the starter. The Android job runs the public starter. [Merged repair](https://github.com/ewe-studios/ewe_platform/pull/1362) · [Public run](https://github.com/ewe-studios/ewe_platform/actions/runs/46265566561) |
| Warning-free Rust commands | The owner transfers the unfinished full-spec audit to [Specification 95](../../95-foundation-ui-rust-audit/requirements.md). The scoped results below remain valid. The Reactor correction passes strict lint and its tests. The full audit remains open. [Tracking issue 1389](https://github.com/ewe-studios/ewe_platform/issues/1389) |
| Swift distribution trial | Clean command-line Xcode resolves the trial with default Git settings, builds the starter, and launches on the simulator. The owner accepts this as the package integration check. The graphical menu path was outside the recorded execution. [Trial evidence](features/19-native-package-releases/feature.md#trial-result) |
| Physical iPhone audio | The owner hears the game on iPhone and Samsung. Samsung also has measured route, cue, mute, interruption, and resume results. The owner removes those detailed iPhone measurements from delivery scope. [Physical audio evidence](features/36-mathalley-game-view/feature.md#physical-phone-sound-observation-on-2026-11-28) |
| Physical iPhone accessibility | The owner removes physical VoiceOver Delete activation, countdown speech, and focus checks from delivery scope. The checks were not run. [Issue 1168](https://github.com/ewe-studios/ewe_platform/issues/1168) |

## Current signoff against sections 8 and 9

This table supersedes the earlier pending rows for the same checks.
The historical sections retain their original source revisions and results.
The [evidence index](#specification-wide-verification-index) covers all 36 feature documents.
The two package tables contain 33 feature rows. Features 14, 16, and 37 have separate acceptance records.
The feature index and directory both reserve number 18.

### Section 8 feature verification

| Gate | Evidence and disposition |
| --- | --- |
| Workspace format and continuous integration plan | Pinned rustfmt passes on the Spec 69 follow-up after `e8c3b599e`. The Reactor change also passes scoped formatting. The current workspace command reports seven inherited paths in Agent RPC, AI, and NetIO from the deployment and event-stream work. These paths match master. The current planner selects 117 affected packages and passes its guards. An earlier full plan selects 139 packages. [Format correction](https://github.com/ewe-studios/ewe_platform/commit/e8c3b599e) · [Workspace drift issue 455](https://github.com/ewe-studios/ewe_platform/issues/455) |
| Local package checks | All 12 Feature 12 packages pass the macOS test loop without warnings after `9670a461e`. The production build and strict lint pass on the same package set. The diagnostic fixtures preserve their original snapshots. [Feature 12 verification](features/12-legacy-wire-retirement/feature.md#verification-record) · [Diagnostic workspace change](https://github.com/ewe-studios/ewe_platform/commit/9670a461e) |
| Pinned tools and Linux test image | All three hosted tool checks exit zero at source `1f499f18c`. The scoped package revisions and counts appear below. The older two-package Linux run passes at `e76ccf1d5`. Linux at `05efba335` passes both strict HTTP lint recipes. The default recipe passes 251 tests. The `multi,quic` recipe passes 254 tests. Each has one ignored documentation example. The named route and security header tests pass. [Hosted HTTP job](https://github.com/ewe-studios/ewe_platform/actions/runs/46233967989/job/141256737147) Local macOS verifies both full HTTP recipes. [Hosted tool checks](#exact-pinned-tool-checks) · [Earlier passing package jobs](https://github.com/ewe-studios/ewe_platform/actions/runs/46166268661) |
| Examples and behavior commands | The Feature 12 map verifies 40 historical scenarios and records two approved removals. Commit `bf37295f3` replaces 23 ignored historical fragments with runnable links. Commit `1b541d6a9` verifies default application and mount routing. Feature 16 runs 203 JavaScript checks and 12 TypeScript checks. The schema drift, Android host, and 32 macOS Swift tests pass. The reviewer signs off the Feature 12 and 16 story checklists. [Feature 12 review](features/12-legacy-wire-retirement/feature.md#reviewer-story-check) · [Feature 16 review](features/16-behaviour-matrix/feature.md#reviewer-story-check) |
| Current Apple candidate and simulator recipe | On the follow-up branch, 42 native task tests pass. Published `0.1.2` and local candidate `0.1.5` have separate version roles. The candidate at `74d042bd` builds both archives, passes 32 Swift tests, and builds both starters. The corrected TodoOnDevice suite passes five tests with one separate theme case. TodoServer at `2f0a26288` builds without compiler warnings and passes the fresh-store Add, data-service, and offline audio tests. The server frame contains the remote task and excludes the local-only task. The reviewer signs off the Feature 14 story checklist. [TodoServer warning fix](https://github.com/ewe-studios/ewe_platform/commit/2f0a26288) · [Feature 14 review](features/14-native-ios-renderer/feature.md#reviewer-story-check) · [Rotation issue 1339](https://github.com/ewe-studios/ewe_platform/issues/1339) |
| Native compiler and packaging checks | Kotlin host checks pass without the former callback and list item warnings at `6afbd734c`. Starter and Todo targets preserve bundle metadata after the Xcode correction at `a0f65568f`. Both default native lint and strict release task lint pass. The platform evidence records the exact recipe and revision. [Kotlin fix](https://github.com/ewe-studios/ewe_platform/commit/6afbd734c) · [Xcode fix](https://github.com/ewe-studios/ewe_platform/commit/a0f65568f) |

### Section 9 specification-wide criteria

| Criterion | Evidence and disposition |
| --- | --- |
| Feature coverage and runnable guides | The index accounts for all 36 features. Runnable guides, executable fixtures, and feature reports provide the evidence. All 36 feature statuses are complete. [Feature index](requirements.md#7-feature-index) · [Evidence index](#specification-wide-verification-index) |
| Independent iOS and Android Todo examples | The two examples in each native package pass the recorded remote-server and offline-local mutations at the native tag `b00b5e70c`. Current rotation replay remains separate from this architecture check. [Tagged Apple](https://github.com/ewe-studios/ewe_platform/actions/runs/46121293056/job/140922065108) · [Tagged Android](https://github.com/ewe-studios/ewe_platform/actions/runs/46121293056/job/140922065283) |
| Decision D48 action scope | Feature 37 uses a remote action and shared filter across three hosts. The browser alone runs the web page script. Its twelve checks pass across the recorded source revisions. The seven native host tests verify that the web script and its binding stay absent. [Todo acceptance](#feature-37-acceptance-ledger) |
| Shared wire fixture | Rust, TypeScript, Swift, and Kotlin read the shared frame and validate their expected results. Feature 32 also checks named placement from the same frame inputs on four runtimes. [Shared frame checks](#features-14-16-and-32) · [Wire fixtures](features/01-wire-schema-and-codegen/feature.md) |
| Native mount gate | The wire checks exclude both `HtmlMorph` and `ScriptNode` from native delivery. Browser-only operations remain available at the web gate. [Writer gate tests](../../../backends/foundation_ui_wire/tests/writer_gate_tests.rs) |
| Stream and data mounts | The current JavaScript run includes the live frame stream and data transport tests on the new wire. [Stream fixture](../../../backends/foundation_wasm_ui/integration/test/live-frames.test.js) · [Data fixture](../../../backends/foundation_wasm_ui/integration/test/components.test.js) |
| Retired wire | The Rust compile-fail fixture rejects the retired interface. Current frames match the recorded output for all 19 prior operations. The browser tests report zero skips. [Retirement and equivalence](features/12-legacy-wire-retirement/example-scenarios.md#retired-operation-fixture-equivalence) |
| Warning-free checks | The feature-level format, lint and build results above remain recorded. The owner transfers the full warning-free Rust audit to [Specification 95](../../95-foundation-ui-rust-audit/requirements.md). [Tracking issue 1389](https://github.com/ewe-studios/ewe_platform/issues/1389) |

### Publication and owner scope

| Gate | Evidence and disposition |
| --- | --- |
| Public native release | Native `0.1.2` is public at `b00b5e70c`. Its exact Swift tag resolves to `8f8a11572`. Both published tags match the signed record. The public verifier builds the device and simulator starters. The historical source keeps its Xcode diagnostics. The local candidate and signed workflow use separate version roles at `6fbe90945`. The native 0.1.5 candidate remains local. The published native and Swift tags keep their recorded revisions. [Public release](https://github.com/ewe-studios/ewe_platform/releases/tag/native-ui-v0.1.2) |
| Clean generated public starters | The published generator `foundation_ui_project 0.1.0` creates PortNotebook outside the repository. Direct Gradle and Xcode builds resolve `foundation_resources 0.1.4` from crates.io and the public native packages at `0.1.2`. The two builds package matching title and version files. The Android emulator and iPhone 17 simulator render the reply from an independent endpoint. The generated Apple target emits an App Intents warning. [Closed starter issue 845](https://github.com/ewe-studios/ewe_platform/issues/845) · [Public build record](../../90-foundation-tasks/progress.md#clean-public-applications) · [Generated target issue 1371](https://github.com/ewe-studios/ewe_platform/issues/1371) |
| Published browser resource dependency | The public npm archive matches the starter lock. An empty-cache install passes. The generated ReefJournal builds with public Cargo and npm packages. Chromium loads its WebAssembly module and Increment changes the count from zero to one. [Closed browser archive issue 1315](https://github.com/ewe-studios/ewe_platform/issues/1315) |
| Todo resource staging and public Cargo archives | Both native packages contain the exact resource bytes during overlapping builds. The web files retain their digests. The hosted dry run at `2a018df01` packages the four previously failing manifests. [Resource verification](../../90-foundation-tasks/progress.md#platform-resource-preparation) · [Hosted packaging job](https://github.com/ewe-studios/ewe_platform/actions/runs/46215874804/job/141200786940) |
| Removed physical checks | The owner removes detailed iPhone audio measurements and physical VoiceOver checks. Physical launch, graphics, and audible sound observations remain recorded. [Issue 1168](https://github.com/ewe-studios/ewe_platform/issues/1168) |

## Historical closure ledger, 28 November 2026

This review records the state of `resume/combined` at `67e2c59e0`. It is superseded wherever the current tables give a newer result.
Use the [specification-wide criteria](requirements.md#9-success-criteria-spec-wide) and the evidence below.
The 36 indexed features and their verified scenarios remain in the checkpoints.

### Software and hosted results

| Gate | Remaining proof |
|---|---|
| Affected platform recipes and pinned tools | The pinned tool check passes on Linux, macOS, and Windows. All nine database recipes pass. Five Linux baseline packages pass on the replay. The current Linux HTTP and Todo run stops at a stale sandbox demo lock. See the [exact source revisions and test counts](#exact-pinned-tool-checks). |
| macOS Hypertext Transfer Protocol (HTTP) | The hosted package recipes pass 248 default and 251 `multi,quic` tests. The slow event-stream case passes in both recipes. Each recipe has one existing ignored documentation test. [Hosted job](https://github.com/ewe-studios/ewe_platform/actions/runs/46122965004/job/140911712754) · [Issue 546](https://github.com/ewe-studios/ewe_platform/issues/546) |
| Windows HTTP and browser | Windows HTTP passes both portable recipes with 82 tests each. The plan now enables those recipes. Unix serves HTTP with the existing server tests. The portable browser recipe passes on Windows. The combined plan still needs that recipe. [Issue 531](https://github.com/ewe-studios/ewe_platform/issues/531) · [Portable recipes](https://github.com/ewe-studios/ewe_platform/issues/1203) · [Browser fixture](https://github.com/ewe-studios/ewe_platform/issues/1210) |
| Windows database and Todo server | The current Windows tests pass 13 libSQL and 44 file-store checks. The production Todo binary binds, writes, restarts, and reads its saved record. Issues 519 and 1194 close. The full package recipes have a separate run. [Current coverage](#current-storage-and-todo-platform-checks) |
| Windows differential | The run at `8829fde10` passes the HTTP and generator shards. The database repair passes its separate path shard. The packager and browser pass their separate Windows recipes. The Windows HTTP dependency build retains the NetIO warnings in issue 489. [Current run](https://github.com/ewe-studios/ewe_platform/actions/runs/46086332741) |
| Hosted setup | The pinned Android sample passes compile, archive, and signature checks on macOS. Verify the Todo test shard prerequisites at the corrected revision. [Android sample issue 1185](https://github.com/ewe-studios/ewe_platform/issues/1185) · [Todo setup issue 1195](https://github.com/ewe-studios/ewe_platform/issues/1195) |

### Owner and external gates

| Gate | Remaining action |
|---|---|
| Public native release and starters, Features 19, 21, 22, and 24 | The owner approves 0.1.2 at the exact candidate revision after credential setup. The release administrator must configure the protected environment and credentials. Name an authorized release reviewer or team. The unsigned preview passes. After publication, verify the public checksums and resolve both clean starters using public sources. [Release prerequisites](features/19-native-package-releases/release-prerequisites.md) · [Issue 845](https://github.com/ewe-studios/ewe_platform/issues/845) |

### Completed physical device checks

The iPhone 13 Pro launches signed Todo On Device and Todo Server applications.
Todo Server connects to the Mac loopback server through the wired relay and shows its live controls.
The launch comparison records the static launch image and the live Todos screen after continuation.
[Todo Server check](https://github.com/ewe-studios/ewe_platform/commit/d449584a6) · [Launch comparison](https://github.com/ewe-studios/ewe_platform/commit/98c4ec2b2)

The iPhone Metal test passes on the original host device and checks the presented pixel.
The Samsung test passes its Vulkan texture handoff and checks the blue pixel in the host window.
Three Samsung replays return from the landscape game to Todos.
The Samsung audio probe checks the speaker route, separate audio cues, mute, and an interruption.
The owner confirms hearing Mathalley on the iPhone and Samsung.
[iPhone Metal check](https://github.com/ewe-studios/ewe_platform/commit/823a77789) · [Samsung checks](https://github.com/ewe-studios/ewe_platform/commit/6f647a125)

### Recorded historical clauses and decisions

| Clause | Evidence and decision |
|---|---|
| Feature 12 section 10 requires four commits and no skipped or weakened tests. | The dated record shows more than four commits and 42 ignored tests. The original HTTP verification was focused. The owner accepts the extra commits. The later case map verifies 40 examples. The owner approves removal of two obsolete examples. The current command gate remains open. [Feature 12 criteria](features/12-legacy-wire-retirement/feature.md#10-done-when) |
| Feature 14 section 10 leaves the command, per-scenario, and story checklist unsigned. | Feature 21 supersedes the sibling Swift package path. The integrated command mapping and exact simulator cases appear below. [Feature 14 criteria](features/14-native-ios-renderer/feature.md#10-done-when) |
| Feature 16 section 10 requires identical behavior logic and a marker-only source diff. | All 14 JavaScript bodies match across `dd15675cf`. The change also updates imports, string delimiters, and scope. The owner accepts those additional edits. The scenario and command evidence appears below. [Feature 16 criteria](features/16-behaviour-matrix/feature.md#10-done-when) |
| D48 and the older mobile features describe a rejected second Delete. | Feature 32 makes repeat requests for the same deletion safe. The current browser and Android checks require successful repeat deletion. An unknown record still returns an error. The earlier decision row stays as a historical record. [D48](requirements.md#2-decisions) · [Feature 32 deletion](features/32-portable-view-targets/feature.md#optimistic-deletion) |

Use the [scenario records](#earlier-feature-12-14-and-16-checks) with the Story-Driven Specification checklist.
The checklist requires a test with a named observable result for each invariant and scenario.

### Follow-ups recorded in the historical review

- This review leaves physical VoiceOver checks open. The final delivery decision removes them. See [issue 1168](https://github.com/ewe-studios/ewe_platform/issues/1168).
- Feature 11 defers general snapshot replacement. The Todo replay window is bounded and verified. [Replay scope](#replay-backlog-scope) · [Issue 548](https://github.com/ewe-studios/ewe_platform/issues/548)
- The approved mobile release uses the versioned Git source. Clean public checkout still needs verification. Track the large nested checkout, raw template discovery diagnostic, and composed Android output warning during that proof. [Issue 1200](https://github.com/ewe-studios/ewe_platform/issues/1200) · [Issue 1201](https://github.com/ewe-studios/ewe_platform/issues/1201) · [Issue 1178](https://github.com/ewe-studios/ewe_platform/issues/1178)
- The platform command registry lock and workspace crate publication retain separate gates. The native starter uses the approved Git, Maven, and Swift inputs. [Issue 672](https://github.com/ewe-studios/ewe_platform/issues/672) · [Issue 883](https://github.com/ewe-studios/ewe_platform/issues/883)
- Keep the explicit public-directory handler override and focused Chromium Enter replay follow-ups open. Feature 37 proves the generated asset override and direct browser interaction. [Issue 1156](https://github.com/ewe-studios/ewe_platform/issues/1156) · [Issue 1192](https://github.com/ewe-studios/ewe_platform/issues/1192)
- The strict Foundation WebAssembly default and web gates cover the fixed warnings. The broader embedded runtime testbed matrix belongs to the follow-up. The repository time-source guard has its separate continuous integration issue. [Issue 598](https://github.com/ewe-studios/ewe_platform/issues/598) · [Issue 1094](https://github.com/ewe-studios/ewe_platform/issues/1094) · [Issue 1180](https://github.com/ewe-studios/ewe_platform/issues/1180)
- The workspace dependency check passes without warnings. The manifest removed `reqwest` and `fs_extra` in `4098f8259`. The code generator inherits `anyhow` from the workspace. [Issue 596](https://github.com/ewe-studios/ewe_platform/issues/596)

## Acceptance reconciliation, 28 November 2026

This checkpoint records earlier status. Use the current signoff table for open gates.
The owner accepts the extra Feature 12 commits and the Feature 16 import, delimiter, and scope changes.
Both decisions retain the required behavior and passing tests.
The records below distinguish what the tests prove from the remaining checks.

### Feature 12 ignored cases

The final record at `04561dcdd` gives an aggregate of 42 ignored tests.
The source at that revision contains 41 ignored Rust documentation examples in the macro crate and one in signals.
The same 42 fences precede retirement in the parent of `dd15675cf`.
The original record has no per-test output. Matching the aggregate to these source fences is an inference.

| Source in the recorded revision | Cases | Verification or missing proof |
| --- | ---: | --- |
| `foundation_macros/src/lib.rs` | 30 | Public macro examples. Named integration fixtures cover schema, embedding, state tasks, service declarations, and the WebAssembly entry point. The exact snippets still need an executable check or an individual equivalent. |
| `foundation_macros/src/html_macro/mod.rs` | 1 | The shared Todo layouts and WebAssembly frame fixtures exercise HTML lowering. The documentation snippet remains ignored. |
| `foundation_macros/src/platform_test.rs` | 1 | The example declares a platform test. The aggregate provides no separate result for this snippet. |
| `foundation_macros/src/theme_tokens.rs` | 1 | The themed package and example checks exercise generated tokens. The documentation snippet remains ignored. |
| `foundation_macros/src/type_uuid.rs` | 2 | Both examples illustrate type attributes. The aggregate provides no results for the exact forms. |
| `foundation_macros/src/valtron_entry.rs` | 3 | The examples use Valtron entry points. The aggregate provides no results for the three exact forms. |
| `foundation_macros/src/wasm_logs.rs` | 1 | The example documents WebAssembly log setup. The aggregate provides no separate result for this snippet. |
| `foundation_macros/src/wasm_test.rs` | 2 | Both examples document WebAssembly test setup. The aggregate provides no results for the two exact forms. |
| `foundation_signals/src/context.rs` | 1 | The macro and signal fixtures exercise callback dispatch. The ignored example still needs an exact test for its HTML button and state update. |

The [case map](features/12-legacy-wire-retirement/example-scenarios.md) resolves each historical example.
Forty examples pass. The owner approves removal of two obsolete examples.
Two additional WebAssembly user interface (UI) fixtures pass the theme and mount scenarios.
The retired 19 operations match their recorded document and registry effects on current frames.
The table above records the gaps before that verification. The current command and specification checklist remain separate.
[Historical source](https://github.com/ewe-studios/ewe_platform/tree/04561dcddab7c78a91180378e0cc8d65fc4e02db) · [Final migration record](progress.md#feature-12-final-verification-and-feature-19-local-candidate)

### Features 14, 16, and 32

| Requirement | Verified result | Remaining proof |
| --- | --- | --- |
| Feature 14 integrated command path | The tag preview uses `native:bindings:sync-ios --check`, `native:release:prepare`, `native:release:verify`, and `native:todo:test-ios`. These perform the checks that the former sibling package commands described. The Swift package passes 30 tests. The iPhone Todo suites pass 11 and skip six. | Keep the original warning-free clause open for the remaining command and dependency checks. Public resolution belongs to Feature 19. |
| Feature 14 stored frames and channel lifecycle | `ConformanceTests` checks tree, column, replacement, known behavior, and native snapshots. `RendererTests` checks malformed input, row continuation, one capabilities callback, observation, and channel resume. `MobileOperationTests` checks mount and command handling. | Use the separate fixture results below for the six tagged skips. |
| Feature 14 event state | `testEventUsesStateOnControlAndReportsFailure` checks the control state, the parent identity, and an unbound tap. `testCustomSignedStateSurvivesWireAndAction` checks the signed bytes in a fixed frame and request. | `testTapReadsFreshAttachmentAndLaterChannelFrame` passes on the simulator. It covers changed attachment, empty sibling state, and a later frame after a nil reply. |
| Feature 16 shared dispatch | The targeted browser and component suites pass 176 tests with one legacy fixture skipped at `9b18cf155`. The earlier source comparison records all 14 matching bodies. The current browser integration and component suites pass 199 tests with zero skips. | The dispatch tests cover cleanup, remount, unknown identities, and continuation. The Rust regression covers rejection of an unknown name during lowering. The warning-free command gate remains open. |
| Feature 32 named placement | Rust `portable_targets_use_the_same_frames_on_each_platform`, Swift `testPortableTargets`, Kotlin `portableTargets`, and the browser placement fixture use the shared inputs. They cover validation, sibling isolation, replacement, and name reuse. | The three-platform run displays one count from one server. All full applications load the same initial route. |
| Feature 32 Delete and countdown | The current `server_owns_mutations_and_replays_confirmed_deletions` contract accepts an already confirmed deletion and rejects an unknown identifier. The feature records separate web, iPhone simulator, and Android countdown checks. | Keep the original second-delete rejection as historical wording. The physical iPhone speech and focus checks stay in issue 1168 as a deferred follow-up. |

[Tagged macOS tests](https://github.com/ewe-studios/ewe_platform/actions/runs/46121293056/job/140922065108) · [Tagged Android tests](https://github.com/ewe-studios/ewe_platform/actions/runs/46121293056/job/140922065283) · [Feature 32](features/32-portable-view-targets/feature.md) · [Issue 1168](https://github.com/ewe-studios/ewe_platform/issues/1168)

### Tagged Apple cases with separate fixtures

The [tagged macOS test job](https://github.com/ewe-studios/ewe_platform/actions/runs/46121293056/job/140922065108) skips six tests that need extra inputs.
The tag still records 11 passing Todo tests. The separate runs below supply the additional evidence.

| Test | Required input | Recorded result |
| --- | --- | --- |
| `testThemeReviewScreens` | Turn on the theme review flag. | The iPhone simulator passes all three theme reviews. [Theme record](features/31-explicit-control-tags/feature.md#verification) |
| `testInstalledBundleReader` | Supply the installed bundle path and the expected digest. | Chrome, iPhone, and Android read the same icon bytes. [Resource record](../../90-foundation-tasks/progress.md#feature-3-resource-staging-and-reads) |
| `testBrowserPeerUpdatesRowsWithoutReplacingFilterOrDraft` | Start the isolated server and the browser peer driver. | The iPhone receives the peer update and retains the filter and draft. [Peer check](progress.md#feature-37-three-host-verification) |
| `testCountPublishedToOpenMobileAndWebViews` | Start a browser and a second native peer. | All three platforms display the shared count update. [Count check](progress.md#feature-32-portable-view-targets) |
| `testIndependentWebSocket` | Supply a WebSocket echo endpoint and a Todo server. | iPhone and Android exchange text and binary data. Each then receives a count on the action socket. [Socket check](progress.md#independent-native-websocket-service) |
| `testMathalleyKeepsTheServerSubscription` | Supply an isolated server and a second Todo client. | The iPhone receives a peer update during play and restores the rows, filter, and count. [Game check](features/36-mathalley-game-view/feature.md) |

The [renderer regression commit](https://github.com/ewe-studios/ewe_platform/commit/829a36947) records the fresh action state and behavior dispatch tests.
The owner-deferred physical VoiceOver checks remain in issue 1168.

### Platform evidence scope

| Recipe | Source and result | Scope limit |
| --- | --- | --- |
| macOS HTTP default and multi-protocol | `6372419795` passes 248 and 251 tests, with one ignored documentation example per recipe. The HTTP and NetIO source, workspace manifests, lock file, toolchain, and package plan match `9b18cf155`. The workflow file differs. | The result proves these two package recipes at their matching source inputs. It does not prove a warning-free workspace run. |
| Windows browser and packager | `9ece9f5c8` passes 19 portable browser tests and 12 packager tests. Both package directories match `9b18cf155`. | The workspace manifest, lock file, package plan, and workflow differ. Verify the selected dependency graph before reusing the shard as current proof. |
| Windows database | `8829fde10` passes 14 selected local libSQL tests with the 0.10 candidate. | `9b18cf155` pins 0.6 and still excludes Windows database tests. Issue 519 covers file names and runtime behavior. Issue 1194 covers the Todo dependency and native server. |
| Native Swift and Android | `b00b5e70c` passes the tagged package and device checks. Swift package and tests match `9b18cf155`. | Android Gradle properties differ. The tag proves the approved release revision. Keep later Android settings and the public registry checks separate. |
| Linux and macOS scoped package follow-up | `b8e78be38` passes Linux runtime and resources and two macOS shards. The Linux Todo and first macOS shard fail. | Review asset and setup changes. These jobs cannot supply a complete current Linux or macOS gate. |

[macOS HTTP](https://github.com/ewe-studios/ewe_platform/actions/runs/46122965004/job/140911712754) · [Windows browser and packager](https://github.com/ewe-studios/ewe_platform/actions/runs/46090234572) · [Windows database](https://github.com/ewe-studios/ewe_platform/actions/runs/46086332741/job/140804306826) · [Linux and macOS follow-up](https://github.com/ewe-studios/ewe_platform/actions/runs/46088801494)

## Earlier closure gates, 28 November 2026

The review covers all 36 features. The package and mobile tables cover 33.
The separate acceptance ledgers cover 14, 16, and 37. Number 18 is reserved.
The review uses the [specification-wide criteria](requirements.md#9-success-criteria-spec-wide).
The checkpoints below this section retain the results and assignments at their recorded revisions.

| Gate | Current evidence and remaining action |
|---|---|
| Todo action examples | Feature 37 passes its twelve checks at `b22d81cd0`. The packaged browser runs the D48 host page script and the shared filter with no server request. Seven native host tests verify the shared filter and exclude the web script and its binding. [Issue 1190](https://github.com/ewe-studios/ewe_platform/issues/1190) |
| Hosted platform and toolchain checks | Collect actual test results and the pinned toolchain check for all supported operating systems. The scoped run uses `89fde9934`. The revision coverage table identifies which recipes need a later result. The older macOS build job failed, and the older Windows check skipped. Track the actual package shards and their setup. [Scoped run](https://github.com/ewe-studios/ewe_platform/actions/runs/46063284113) [Runner issue 1185](https://github.com/ewe-studios/ewe_platform/issues/1185) |
| Configured test exclusions | Keep excluded recipes visible until their issues close and tests pass. The current plan excludes macOS HTTP, Windows browser and HTTP recipes, and Windows database tests. [Issue 546](https://github.com/ewe-studios/ewe_platform/issues/546) [Issue 531](https://github.com/ewe-studios/ewe_platform/issues/531) [Issue 519](https://github.com/ewe-studios/ewe_platform/issues/519) |
| Workspace-wide checks | The workspace formatter passes at `d735d249a`. The local UI lint variants pass at `673e2a7ef`. The repository time-source guard fails in the Linux `foundation_core` build recipe. That recipe is outside the scoped Specification 69 gate. [Formatting issue 1189](https://github.com/ewe-studios/ewe_platform/issues/1189) [Time-source issue 1180](https://github.com/ewe-studios/ewe_platform/issues/1180) |
| Historical criteria | Feature 12 records more than four commits, 42 ignored tests, and reduced HTTP coverage. Feature 16 preserves all 14 logic bodies across `dd15675cf`, with other source edits in the same change. The original commit, no-skip, and marker-only clauses remain unsigned. Record an explicit owner decision before marking those clauses complete. Finish the specification checklist review against the linked scenario ledgers. |
| Apple renderer package | Feature 21 replaces the sibling package path in Feature 14 with the integrated package. The earlier Mac host suite passes 25 tests. The simulator runs both Todo applications. Use the clean starter preview and then verify the approved public package route. |
| Native publication and public starters | Features 19, 21, 22, and 24 share this dependency. The version 0.1.2 preview stages both starters and both Android applications. Release approval and the public artifacts are still required. Resolve clean consumers from public inputs, check versions and digests, and run both generated host modes. Local release tests cover partial publication and conflict handling against a test registry. [Issue 845](https://github.com/ewe-studios/ewe_platform/issues/845) [Candidate run](https://github.com/ewe-studios/ewe_platform/actions/runs/46067419598) |
| Physical iPhone checks | The simulator records speech and first-launch results. Confirm first launch, VoiceOver Delete activation, and countdown cadence on a phone. [Issue 831](https://github.com/ewe-studios/ewe_platform/issues/831) [Issue 1168](https://github.com/ewe-studios/ewe_platform/issues/1168) |
| Native graphics and Mathalley | Features 34 and 35 record simulator, emulator, and desktop hardware results. The mobile records identify the limits of that coverage. The owner hears game sound on both physical phones. Feature 36 still needs separate cue, route, mute, and interruption checks. Android digital output records the game notes and about 40 decibels of mute attenuation. The old blank surface is fixed. Two full-resolution landscape runs score and return. The original intermittent focus timeout stays under observation. [Surface issue 1078](https://github.com/ewe-studios/ewe_platform/issues/1078) [Focus issue 1146](https://github.com/ewe-studios/ewe_platform/issues/1146) |

The portable-target fixture has results in Rust, TypeScript, Swift, and Kotlin.
The native writer tests cover web message filtering. Live mount tests cover stream and typed data updates.
Swift and Kotlin recover a failed native send and confirm its retry with a correlated reply.
The integrated native socket contract confirms from the server reply after a socket write.

## Earlier closure checkpoint, 27 November 2026

The audit uses `resume/combined` at `71466b255`. The specification contains 36 feature documents. Number 18 is reserved.
Use this checklist before the older findings below. Start no new feature until Specification 69 closes.
An open issue can describe a fix already present on this branch. Check the code and test before assigning implementation.
The status below uses source inspection, existing test records, and the open GitHub issues. This audit does not repeat the platform suites.

### Work order

#### Current assignments and next checks

The following checkpoint includes the native recovery evidence at `2045268eb`.

| Assignment | Current evidence | Next check |
|---|---|---|
| Todo and server | Feature 37 completes all twelve acceptance checks at `b22d81cd0`. Chrome, iPhone, and Android each send four mutations. Both peers receive each change. | Remove server-only build warnings (#789). Check the replay backlog requirement (#548). |
| Browser and Apple | Commit `474404fc2` fixes navigation across attached tabs. Commit `03e5a536f` fixes dedicated native connections. Apple and Android recover a pending change after a dropped socket. | Verify public release consumers (#845). Complete renderer, behavior, and supported operating system checks. |
| Android graphics and sound | The host captures three game notes. Mute reduces the signal by about 40 decibels. The replay confirms a landscape answer at 1560 by 720 and 2400 by 1080. | Monitor the original focus timeout (#1146). Physical speaker output remains unverified. |

The earlier Android surface repair passes two scored game visits on the emulator.
The separate flash report still lacks a confirmed cause.
The browser publication repair passes both build orders and preserves the served files after a rejected build.
Commit `64f5f4fb7` keeps the first socket event during reactor registration. The browser driver has separate verification.
The owner approves Feature 37 steps 3 and 4. Use `pkg/` relative to the application mount for public assets.
Use `public/` on disk. Test the default mount, a prefix-only proxy, a project override, and relocation.
Use each released worker for the next independent check. Record the commit, result, and remaining exceptions at each handoff.
Keep the release consumer checks and all final gates in the work order below.

| Order | Features | Work and exit condition |
|---|---|---|
| 1. Keep Android Mathalley visible and interactive | 34–36 | The owner reports that the game flashes, then disappears. Identify the installed build. Distinguish a process crash, unexpected navigation, and a blank surface. Verify sustained visible play and input on first and repeat launch. This check is incomplete. [#1078](https://github.com/ewe-studios/ewe_platform/issues/1078): retire the old drawing surface in the shared host. Test a second consumer and two game visits in one process. Score on both visits and return to the original list. [#1083](https://github.com/ewe-studios/ewe_platform/issues/1083): test sound enabled and explicitly muted with the shared launcher. Check landscape input with side insets (#843). The earlier startup crash (#1074) has a separate verified fix. |
| 2. Stabilize the browser package | 27, 37 | Fix subdirectory requests (#839). Check the staging collision when a mobile build follows a browser build (#1060). Diagnose the navigation stall (#784). Verify installation under a subdirectory before testing all hosts together. See the two-script decision below. |
| 3. Close delivery and display defects | 11, 23, 25, 32, 33, 37 | Respect explicit dedicated native connections during replay (#1062). Verify failed asynchronous sends (#727), bounded pending reads (#726), and concurrent pending records (#728). Fix unreadable dark rows (#1069) and check the Android failure banner (#849). Reproduce the Android Back timeout (#692) and partial title (#737) before trusting those checks. |
| 4. Verify public consumers | 17, 19, 21, 22, 24 | Check public release inputs (#845) now, while local repairs run. Verify matching Rust and Android packages. Build and run independent Apple and Android starters using published inputs. Record versions and the source commit. Local packages only prove local consumption. Variant isolation (#800) and the pinned Android tool check (#615) pass locally. |
| 5. Complete acceptance evidence | 12, 14, 16, 20, 23, 32, 34–37 | Reconcile the unsigned Feature 12, 14 and 16 checks with tests and documented historical exceptions. Verify browser behavior parity and migration fixtures. Check spoken VoiceOver and TalkBack feedback. Record emulator, simulator and physical device coverage separately. Finish the Feature 37 table below. |
| 6. Close the specification | All | Run affected package tests, strict lint, formatting, generation, toolchain checks, and documented examples. Record results for each required operating system. Check the shared frame fixture on Rust, TypeScript, Swift and Kotlin. Reconcile open issues with fixes. Update the feature index and reports before closing. |

**Feature coverage.** The earlier audit records implementation or tests for 01–11, 13, 15, 20–22 and 24–31.
It also records working paths for 17, 23, and 32–35. The table above identifies the remaining checks and shared dependencies.
Feature 18 requires no work. Feature 19 has an external release dependency. Feature 36 remains open. The Feature 37 ledger below records its verification.
Feature 32's named-target migration and countdown have later verification. Do not reopen the entire migration from the older audit.
Use the [specification-wide gates](requirements.md#9-success-criteria-spec-wide) for final sign-off.

### Feature 37 acceptance ledger

Numbers follow the [acceptance contract](features/37-todo-server-build-and-state/feature.md#required-verification).

| Check | Evidence | Result |
|---|---|---|
| 1. Start and reopen the store | The moved development program opens a new database, adds a record, and opens the same file in a second process. | Pass |
| 2. Lookup and initial page | The server store test checks the key-value lookup and list. The Chromium fixture checks the saved record on the initial page. | Pass |
| 3. Deletion and original retry | The server store test reopens the database after deletion. A retry of the original Add does not recreate the record. | Pass |
| 4. Storage errors and independent updates | The server tests preserve corrupt inputs and survive failed writes. Seven native host tests and the current two-tab test cover separate pending keys. | Pass |
| 5. Bounded replay and concurrent snapshots | The recovery fixture controls the history size. Store and channel tests check concurrent writers and the matching snapshot position. | Pass |
| 6. Independent typed data | Swift on the iPhone simulator and Kotlin on the Android emulator received the fixture record and its typed NotFound error. | Pass |
| 7. Move both package forms | Cargo creates a development executable with its public tree and a standalone release. Both run in scratch directories outside the checkout. | Pass |
| 8. Resources and failure cases | Chromium checks media, one script, Connect, local actions and named resources. Native bundles open the same icon. Missing inputs preserve the public tree. | Pass |
| 9. Pending and retry behavior | Chromium checks reload, independent retries, and countdown. Both native apps show pending and retry for held or failed adds. Peer filter and draft state stay intact. | Pass |
| 10. Three-host mutations | Chrome, the iPhone simulator, and the Android emulator each add, complete, reopen, and delete. Both peers verify each change. | Pass |
| 11. Retired mechanisms | Production source uses one live server, a shared resource mount, and framework browser setup. Seed and replay fixtures remain in tests. | Pass |
| 12. Record and captures | See the [commands and tested revisions](progress.md#feature-37-three-host-verification) and [Feature 32 captures](features/32-portable-view-targets/feature.md). | Pass |

See the [confirmed record tests](progress.md#confirmed-todo-records) and the [mounted package results](progress.md#mounted-todo-package).

The approved browser build emits one bundle. A page mounted at `/todo/` requests `/todo/pkg/bundle.js`.
The browser also supports a different asset directory and a separate service address.
See the [asset path contract](features/37-todo-server-build-and-state/feature.md#standard-paths-and-project-overrides).


### Issue reconciliation

- [Issue 837](https://github.com/ewe-studios/ewe_platform/issues/837) is closed. Commit `74202df65` selects the requested library for both Android architectures.
  The [native package preview](https://github.com/ewe-studios/ewe_platform/actions/runs/46060536936/job/140713453224) builds both architectures, assembles the applications, installs them and passes both initial screen replays.
  [Issue 1181](https://github.com/ewe-studios/ewe_platform/issues/1181) tracks the later instrumentation result check.
- [Issue 879](https://github.com/ewe-studios/ewe_platform/issues/879) is closed. Commit `1a10ee15a` restores Android compilation. The full build stages both libraries. See the [Android build record](progress.md#android-client-continuation-compiles).
- [Issue 722](https://github.com/ewe-studios/ewe_platform/issues/722) is closed. Commit `eee45d716` fixes the graphics extent check.
  The macOS Metal test presents a 1206 by 2241 surface, rejects an oversized resize, and presents again on the same owner.
- Issues #715, #828, #782, #732, and #714 are closed. Preserve their evidence for relocation, fixture removal, host restart, and native delivery.
- Issues #696, #700, and #701 are closed. The Linux graphics process exits cleanly at default concurrency, and strict Clippy passes.
  The browser graphics test drains the shared and canvas queues on the Apple Metal adapter.
- [Issue 691](https://github.com/ewe-studios/ewe_platform/issues/691) is closed. The Android emulator and Linux fixtures accept Vulkan aggregate records and reject a missing feature.
  These fixtures use device creation records without creating a physical device grant.
- [Issue 713](https://github.com/ewe-studios/ewe_platform/issues/713) is closed. The current Linux native package passes strict Clippy and all 11 default integration tests.
- The external Cargo target fixture reports the exact missing migration number. [Issue 712](https://github.com/ewe-studios/ewe_platform/issues/712)
- The subscription constructors pass strict Clippy. All 96 wire tests pass. [Issue 846](https://github.com/ewe-studios/ewe_platform/issues/846)
- The old failure limiter is absent from the active runtime. The signer reports missing host services through typed errors. [Issue 619](https://github.com/ewe-studios/ewe_platform/issues/619)
- The pinned Android sample compiles Kotlin, builds the debug package, and passes manifest, archive, and signature checks. [Issue 615](https://github.com/ewe-studios/ewe_platform/issues/615)
- A fresh simulator install shows the launch artwork under debugger pause and the ready Todo view on normal launch.
  Issue 831 stays open for a physical iPhone repeat. No physical iPhone is available to this check. [Issue 831](https://github.com/ewe-studios/ewe_platform/issues/831)
- The HTTP server closes an idle connection when the peer closes input. The real server stays idle after a starter Refresh.
  The server-only Todo build now has no compiler warnings. [Issue 673](https://github.com/ewe-studios/ewe_platform/issues/673) [Issue 789](https://github.com/ewe-studios/ewe_platform/issues/789)
- The [replay backlog scope](#replay-backlog-scope) explains the deferred general snapshot requirement.
- Keep unrelated task commands and dependency cleanup outside this queue. Record an external dependency only when a named acceptance check needs it.

## Earlier Feature 12, 14, and 16 checks

This table records the checks before the [acceptance reconciliation](#acceptance-reconciliation-28-november-2026).

| Feature and requirement | Evidence | Remaining check |
|---|---|---|
| [12](features/12-legacy-wire-retirement/feature.md#10-done-when). Run all section 9 commands without warnings. | The seven gate checks precede retirement. The current browser suite passes 40 tests on macOS and serial Linux. | The workspace formatter passes at `d735d249a`. The hosted package checks continue. [Issue 1189](https://github.com/ewe-studios/ewe_platform/issues/1189) |
| 12. Four commits and no skipped tests. | The historical record gives more than four commits, 42 ignored tests, and a focused macOS Hypertext Transfer Protocol (HTTP) run. | Keep these as historical exceptions. The original commit count cannot change through another test run. |
| 12. Removed names and specification checklist. | The scan finds a comment and the compile-fail test that names the retired type. The browser runtime scan has no retired parser names. | Record these two scan exceptions during the checklist review. |
| [14](features/14-native-ios-renderer/feature.md#10-done-when). Swift package commands and scenarios. | The integrated Swift host suite passes 25 tests on macOS. The suite checks fixtures, web-member reports, ordering, observation, live mounts, and native commands. | The focused host probe applies the next valid row after an unknown node and delivers the capabilities to the core once. Review the package commands and the specification checklist. |
| 14. Package build and specification checklist. | The iOS 27 simulator runs both current Todo applications through the integrated package. Feature 21 replaces the sibling package path. | Verify the clean starter with the pending candidate. Keep the public starter check under issue 845. |
| [16](features/16-behaviour-matrix/feature.md#10-done-when). All commands and scenarios. | Both platform matrix checkers and the Python test pass. The explicit Node test file patterns pass 175 tests and skip one legacy fixture. The Kotlin core suite passes 20 tests, including both unknown behaviour forms. | Repeat the applicable package checks in the release lane. |
| 16. JavaScript logic and specification checklist. | All 14 machinery script bodies match across `dd15675cf`. The browser tests compare the four shared behavior bodies with the machinery source. | The change includes marker imports, raw string delimiters, and scope cleanup. The original marker-only condition stays unsigned. |

The package plan records the Windows browser test exception under [issue 531](https://github.com/ewe-studios/ewe_platform/issues/531).
The Feature 12 record gives the macOS HTTP exception under [issue 546](https://github.com/ewe-studios/ewe_platform/issues/546).
Use the next available release-lane run for the remaining operating-system checks.
The Swift host tests run on macOS. Keep an iPhone simulator run separate from the host results.
The Rust reference suite passes 102 tests with the regenerated search input fixture.
The Swift fixture test and all six Kotlin conformance tests pass with the same files.
[Issue 1158](https://github.com/ewe-studios/ewe_platform/issues/1158) records the fixture repair.
The specification checklist stays unsigned while its scenario coverage review is open.

The retired API compile-fail test passes and reports three unused patch notices from its nested build.
The TypeScript wire reader passes 12 fixtures. The FlatBuffers generation check passes.
The runtime lowering suite passes seven tests. The component matrix suite passes three tests.
The CI planner selects the six requested crates after commit `6cde9ca0c`.
The scoped plan waits for hosted operating-system suites.

| Scenario group | Current checks |
|---|---|
| 14. Fixtures, columns, unsupported rows, and malformed frames | `ConformanceTests.testWireFixtures` compares the native snapshots. `testAllWebRowsAreReported` covers the web rows. `RendererTests.testMalformedFramesAndUnknownNode` covers rejected input and unknown nodes. The focused host probe checks the next valid row. |
| 14. Synchronous updates, ordering, observation, and live mounts | `RendererTests.testOrderingAndObservation` checks immediate answers and one observed record. `testGapReconnectsAndRemovalCloses` checks the resume cursor, channel removal and local mounts. |
| 14. Events, capabilities, native commands, behaviours, and view construction | `RendererTests.testEventUsesStateOnControlAndReportsFailure` checks event state and errors. The focused host probe checks one capabilities callback. `MobileOperationTests.testNativeCommandsWebViewAndCustomBehaviour`, `BehaviourTests.testUnknownBehaviourRetainsItsNumericID`, and `RendererTests.testEveryCoreViewLaysOut` cover native commands, behaviour reports and view layout. |
| 16. Matrix, identifiers, lowering, and version gate | `every_behaviour_and_component_matches_the_shipped_matrix`, `component_lists_match_machinery_calls`, `scoped_script_and_behaviours_belong_to_the_parent`, and `version_1_client_gets_no_behaviour` check the current declarations and wire output. |
| 16. Platform dispatch and known or unknown bindings | The writer checks native and web fields. The browser all-forms fixture reports all three mobile fields. The browser behaviour tests cover registry lookup and cleanup. Swift and Kotlin conformance fixtures store known behaviours. `testSharedBindingsAndSettings` and `standardBehavioursReachCompose` check the bindings. `RuntimeTest.unknownBehaviourReportsPreserveNamesAndApplyTheNextRow` checks both unknown forms in Kotlin. |

## Revision coverage after the scoped run

The scoped run uses commit `89fde9934`. This comparison uses commit `ed0b32817`.
[Scoped operating-system run](https://github.com/ewe-studios/ewe_platform/actions/runs/46063284113)

| Change after the tested revision | Coverage record |
|---|---|
| HTTP connection handling and wire subscription initialization | The affected Cargo recipes need results from the new source. Keep the HTTP platform exceptions. |
| Standalone browser runtime | The new runtime affects browser and resource consumers. The new testbed staging assertion has a focused two-test result. Windows testbed tests have exception 531. |
| iPhone keyboard and Android replay assertions | The targeted simulator and emulator checks pass. The native preview exercises both changes on hosted runners. |
| Documentation and the browser test task description | The test command and tool versions stay the same. The package tests can use earlier evidence. |

For each platform, check the configured recipe with the Cargo dependency tree.
Use its normal, build and development dependencies with that platform's target.
The compact and UI traits recipes have unchanged inputs. Reuse their successful test steps.
The macro changes now enter the configured database and reactor recipes.
The setup changes affect the Todo package shards and the separate macOS sample command.

The current changed package set adds macros, the project generator and the testbed.
Keep the platform exceptions in the package plan.
The follow-up applies only to missing test evidence after the first run reports its results.

The baseline macOS shards pass 11 packages. The runtime guide and Todo package fail.
Issue 1182 fixes the missing macro import. Issue 1195 adds the Todo binding program to the shard.
The Windows native task fails on the staged template path. Issue 1193 changes the path join.
The Windows Todo example fails in the old database dependency. Issue 1194 tracks the compatibility preview.
The first libSQL 0.10 preview stops at the generated bindings path. The corrected executor passes the selected database recipe. Todo and vector tests remain pending. [Issue 1205](https://github.com/ewe-studios/ewe_platform/issues/1205)
The follow-up stops before its four local libSQL test targets. Ordinary Cargo passes one Unicode reopen test in a scratch checkout. The full Windows database exclusion stays in effect under issue 519. [Windows diagnostic run](https://github.com/ewe-studios/ewe_platform/actions/runs/46080239956)

[Windows differential run](https://github.com/ewe-studios/ewe_platform/actions/runs/46086332741/job/140804306826)

## Completed baseline and scoped follow-up

The run at `89fde9934` completes with package and setup failures.
Linux runs tests for eight packages. Six packages stop before their tests.
macOS passes 11 packages and fails two. Windows passes six and fails five.
[Completed baseline](https://github.com/ewe-studios/ewe_platform/actions/runs/46063284113)

| Gate | Current evidence |
|---|---|
| Linux components and resource lint | The component fix passes strict Clippy and 56 tests on Linux. The resource repair passes both strict variants and the Cargo hook regressions. |
| Linux wire and browser UI package | The baseline stops at formatting and a panic documentation lint. The fixes are in `5ae7b4aa0` and `673e2a7ef`. Local Linux checks run the current formatting, Clippy, and test commands. |
| Linux and macOS Todo and runtime | The follow-up uses product revision `40a3f13a2`. It also selects Linux resource tests, macOS HTTP tests, and the macOS Android sample. |
| Windows native, runtime, and wire | The current Windows shards pass the 29 native integration tests, 82 runtime integration tests, and 12 runtime documentation tests. The wire default and reference runs pass 96 and 102 tests. |
| Windows database, HTTP, and generator | The current follow-up tests the corrected caller path, four local database targets, both HTTP recipes, and the application generator. Windows full server and vector tests remain separate. |

[Linux and macOS follow-up](https://github.com/ewe-studios/ewe_platform/actions/runs/46088801494) · [Windows native, runtime, and wire](https://github.com/ewe-studios/ewe_platform/actions/runs/46080239956) · [Windows database, HTTP, and generator](https://github.com/ewe-studios/ewe_platform/actions/runs/46086332741)

## Apple screen reader checks

The Todo app on the iOS 27 simulator uses VoiceOver speech through Xcode 27.2.
The result includes Add, selected filters, Complete, selected Reopen, and the Todo title.
VoiceOver reaches Delete in the row's Actions menu. The simulated double tap does not open the confirmation.
The pause test checks the title, remaining seconds, modal focus, and Input resumed.
The owner removes the additional physical Delete and countdown checks from the final delivery. [Issue 1168](https://github.com/ewe-studios/ewe_platform/issues/1168)


## Package examples and parity evidence

This table retains earlier package results. Use the current signoff above for the final disposition.

The [scoped hosted run](https://github.com/ewe-studios/ewe_platform/actions/runs/46063284113) is pinned to `89fde9934`.
The package names below identify its planned jobs.
The nightly configuration covers packages outside the scoped run.
The hosted plan passes. The example checks below include local results and earlier feature records.

| Feature | Example or parity evidence | Package gate |
|---|---|---|
| 01. Wire schema | The standalone text update runs. The generated bindings match. The TypeScript reader passes all 12 wire fixtures. | The scoped wire job covers the default and reference runs. |
| 02. Vocabulary | The wire guide's vocabulary example runs. The JavaScript vocabulary file passes its syntax check. | The scoped wire, browser UI, and component jobs cover the vocabulary consumers. |
| 03. Frame writer | The wire guide's writer example writes a text reply and an aligned batch of three rows. | The scoped wire job covers writer tests and the WebAssembly build. |
| 04. Signed state | The [runtime guide](../../../backends/foundation_ui_runtime/README.md) gives a readable counter and a private counter. Both counters pass. Both WebAssembly host probes pass. | The scoped runtime, wire, and compact jobs cover the signer and its host inputs. |
| 05. Action runtime | The runtime guide passes 12 documentation tests, including the search input change binding. The native integration run covers local and remote dispatch. | The scoped runtime, native, and Todo jobs cover those owners. |
| 06. Action macro | The renamed action fixture builds for native and WebAssembly. The macro tests check invalid declarations. | The scoped runtime suite covers its fixture. The macro crate uses the nightly job and has the Windows exception in issue 531. |
| 07. Dispatcher | The runtime and native suites cover capabilities, routing, action errors, and returned frames. The clock parameter guard reports zero violations. | The scoped runtime and native jobs cover dispatch. The repository time source guard reports two agent shutdown calls outside this specification. [Issue 1180](https://github.com/ewe-studios/ewe_platform/issues/1180) |
| 08. Markup | The runtime and component guides show shared controls, reactive conditions, and named placement. The retained component checks compare shared and browser behaviour calls. | The scoped runtime, browser UI, and component jobs cover their consumers. The macro package uses the nightly job. |
| 09. Browser frames | The current browser tests compare Rust row and column fixtures and read every supported message form. The standalone import and both testbed integration tests pass at `b6a9a4e78`. [Issue 1177](https://github.com/ewe-studios/ewe_platform/issues/1177) | The scoped browser UI and browser driver jobs cover the earlier pinned source. The testbed crate uses the nightly job. |
| 10. Browser actions | The browser UI guide shows manager setup and a local or remote action. The current JavaScript suite checks frame requests and explicit transport selection. | The scoped browser UI, runtime, browser driver, and Todo jobs cover the action paths. |
| 11. Live delivery | The browser UI guide shows a mount and its resume cursor. The live fixtures exercise independent subscriptions. Android and iPhone retain a pending action after a socket closes. | The scoped browser UI, browser driver, and Todo jobs cover live fixtures. The core Wasm package uses the nightly job. |
| 12. Legacy removal | The negative fixture rejects the retired API. The previous seven parity checks ran before removal. The guide links to that record and runs the retained fixtures. | The scoped run includes the main UI packages. The legacy retirement checklist keeps its recorded command and history exceptions. |
| 13. Native commands | The native guide covers local actions, a host request, and the core builder. The current Linux suite passes 11 tests, including command helpers. | The scoped native job uses default, app, and tasks runs. Android and iPhone evidence stays separate. |
| 17. Toolchain | The [current toolchain guide](../../../scripts/toolchain/README.md) invokes the Rust tasks. Local Apple and Android scope checks pass. | The hosted plan and platform setup run the pinned tools. The maintained shell fixtures invoke the current Rust tasks. |
| 20. Producer migration | The custom protocol example runs. The renamed reactive fixture builds. The wire suite passes 92 tests with default features disabled. Issue 629 covers detachment in the pre-switch Chrome record. | The scoped wire, runtime, browser UI, and browser driver jobs cover the current consumers. |
| 27. Single Todo package | The Todo guide records one package, its staged files, and native startup. Feature 37 proves browser, iPhone, and Android mutations on a shared server. | The scoped Todo, resource, native, and browser UI jobs cover those package owners. Public consumption remains under issue 845. |
| 28. Typed input | The native Linux suite forwards structured submission to local and remote handlers. Runtime and browser tests check rejected input and the selected encoding. | The scoped native, runtime, wire, and browser UI jobs cover those tests. |
| 29. Thread-safe signals | The [runtime selection guide](../../../backends/foundation_signals/README.md#choose-a-runtime) describes local and shared runtimes. The feature record covers all four macOS configurations. | The signals nightly job declares all four configurations. The scoped runtime and browser UI jobs cover their consumers. |
| 30. Readers and routes | The wire guide shows file and asynchronous readers. The route guides explain lazy render and streaming. The current Todo peer run exercises live replay. | The scoped wire, runtime and Todo jobs cover their owners. The direct UI HTTP route crate uses the nightly job. |
| 31. Explicit controls | The wire guide shows a complete form and a confirmation. The retained browser tests render the controls. The feature record keeps the approved device captures. | The scoped wire, browser UI, native, component, and Todo jobs cover their package tests. |

The exact retired wire comparisons stay in the historical feature records.
Physical device checks require their own results.


## Mobile, release, and graphics evidence

This table retains earlier platform results. Use the current signoff above for the final disposition.

| Feature | Evidence | Remaining gate |
|---|---|---|
| 15. Android renderer | The Kotlin conformance reader matches six shared fixtures. The Android 36 emulator verifies repeated delete, and Feature 37 verifies the live list and actions. | The native preview checks the packaged renderer. |
| 19. Native releases | The version 0.1.2 preview builds both starters on Apple and installs both Todo applications on Android. [Hosted preview](https://github.com/ewe-studios/ewe_platform/actions/runs/46060536936) | Public registry and release artifacts were absent at the dependency check. Publication requires release approval and the public consumer replay. [Issue 845](https://github.com/ewe-studios/ewe_platform/issues/845) |
| 21. Apple package | The Apple preview builds the staged package and independent starters. The iPhone simulator runs offline and server Todo paths. | Public package resolution still requires the release check. |
| 22. Android package | The preview uses native provider outputs for both Android architectures. It assembles, installs, and checks both Todo applications. [Issue 837](https://github.com/ewe-studios/ewe_platform/issues/837) | Resolve the starter from the public Maven package after publication. |
| 23. Themes | The feature record keeps the mobile theme captures. The Android recording checks Add, filters, Complete, Reopen, and Delete with TalkBack. The iPhone recording checks the spoken modal and resume controls. | The owner defers physical VoiceOver Delete activation and countdown cadence from this closeout. [Issue 1168](https://github.com/ewe-studios/ewe_platform/issues/1168) |
| 24. Templates | The platform generator produces four projects. Both generated on-device counters advance with networking disabled. The package-only starters run against the staged packages. | Verify a clean public install with the release packages. |
| 25. WebSocket actions | The independent native socket check exchanges text and binary messages and closes its socket. The action socket still receives the rendered count. Both native apps recover a dropped Add. | The preview checks the packaged native hosts. |
| 26. Connect transport | The transport tests check split exchanges and independent failures. The browser sends its remote call without a request for the local dialog. Both native Feature 37 fixtures receive the typed value and error. | The hosted native and browser UI jobs cover the consumers. The direct transport package uses its nightly job. |
| 32. Named targets | The Todo migration uses named targets. The Android test checks countdown focus, a live peer update during the pause, persistence across restart, and resumed input. [Issue 714](https://github.com/ewe-studios/ewe_platform/issues/714) | Physical VoiceOver speech and focus stay with deferred issue 1168. |
| 33. Replay recovery | Chrome, the iPhone simulator, and the Android emulator recover a discarded history with one replacement snapshot. All three apply the next committed update. The native apps also recover a live socket drop and confirm the pending action. | The hosted browser, native, and Todo package jobs cover their respective recovery tests. |
| 34. Rust-owned graphics | The Android emulator and iPhone simulator present two targets. The iPhone test rejects an oversized extent before the next valid presentation. Chrome verifies rendered pixels on the Apple Metal 3 adapter. | The physical texture and presentation results appear in the [completed checks](#completed-physical-device-checks). |
| 35. Host-owned graphics | The iPhone simulator and Android emulator process the host texture on its original device. Chrome delays the completion fence. The Linux graphics tests cover cancellation, lost devices, stale generations, and returned leases. | The physical iPhone Metal and Samsung Vulkan tests pass. |
| 36. Mathalley | Chrome, the iPhone simulator, and the Android emulator verify input and Todo updates during play. The Android digital output contains the game notes and measures about 40 decibels of attenuation when muted. The 2400 by 1080 replay scores and returns to Todos. | The physical Samsung speaker and interruption results pass. The intermittent emulator focus timeout stays in issue 1146. |

The mobile graphics rechecks each pass three tests. The Android recheck uses the previously built isolated framework package.
The iPhone simulator recheck uses the current Swift fixture and the staged native archive.
The [current preview](https://github.com/ewe-studios/ewe_platform/actions/runs/46067419598) covers the next native candidate.

## Historical audit

## Scope

The review covers all 35 feature documents in the combined worktree at base commit `279a5fa2b`, including local changes.
Feature 18 reserves a number. Feature 36 implementation uses the Mathalley worktree.
A past result identifies an earlier run. A source check identifies code or a test that exists today.
A passing suite supports only the behavior that its assertions exercise.

## Feature findings

| Feature | Evidence and finding |
|---|---|
| 01. Wire schema | Six schemas, generated bindings, aligned reads, and fixture tests exist in `backends/foundation_ui_wire`. The regenerated files match. |
| 02. Vocabulary | The wire vocabulary has tests for forms, properties, tokens, versions, and behaviors. Browser tests cover control and property mapping. |
| 03. Frame writer | Writer and sequencer tests cover table and column output, order, rejection, and round trips. |
| 04. Signed state | Runtime signer tests cover context binding, expiry, and both signers. The later signer design supersedes the prototype envelope. |
| 05. Action runtime | Runtime registry, manager, receiver, and action flow tests exist. The later context access methods implement the revised design. |
| 06. Action macro | Macro tests include invalid declarations and a consumer with a renamed dependency. |
| 07. Dispatcher | Dispatch tests cover delivery, negotiation, errors, and local dispatch. The repository clock check finds zero violations. The old open-check note is stale. |
| 08. Markup | View lowering and compile-failure tests exercise the shared vocabulary. Feature 32 owns the remaining application target migration. |
| 09. Browser frames | The JavaScript suite exercises frame application, vocabulary mapping, and disposal of a mounted Rust scope. |
| 10. Browser actions | The obsolete Todo browser wrapper is removed. Manager and transport tests exercise scope selection, structured events, and remote requests. The Todo browser test also exercises user input. |
| 11. Live delivery | Live channel tests and Todo routes exist. The fresh shared-connection test exercises replay and independent subscriptions. |
| 12. Legacy removal | The retired Rust operation appears only in an intentional compile-failure fixture. Historical process exceptions remain in the verification record. |
| 13. Native commands | Native core, host, command code, and listener tests exist. Feature 34 adds approved platform graphics bridges. Earlier native tests cover action dispatch. |
| 14. Apple renderer | The integrated Swift package has conformance and behavior tests. Feature 21 supersedes the sibling package path. Section 10 leaves three checks unsigned. |
| 15. Android renderer | The integrated Kotlin packages contain the renderer and tests. Historical emulator checks cover repeated deletion and live counts. Feature 22 changes the location. |
| 16. Behavior matrix | Both native matrix checkers and the Python checker test pass. Section 10 leaves four checks unsigned, including scenario coverage and JavaScript parity. |
| 17. Toolchain checks | The Android version check silently skipped the moved package. Issue 720 tracks the defect. The local correction checks the integrated project and rejects invalid inputs. |
| 18. Reserved | The requirements reserve this number for a later web view control. The count excludes this number. |
| 19. Native releases | Open. The repository has local candidate checks. The public release lookup for `native-ui-v0.1.1` returned no release. Issue 719 tracks version alignment. |
| 20. Producer migration | The specified Rust search finds only the intentional negative fixture. Frame application tests pass. The audit does not repeat all 19 historical browser comparisons. |
| 21. Apple package | The root Swift manifest, integrated renderer, independent starter, and two Todo hosts exist. Earlier simulator runs cover isolated stores and starter refresh. |
| 22. Android package | The Kotlin library, independent starter, and both Todo hosts exist. Earlier emulator and staged repository checks cover consumption. Public publication belongs to Feature 19. |
| 23. Themes | Swift and Kotlin theme tests exist. The feature has 18 mobile captures across two platforms. This audit has no fresh assistive technology walkthrough. |
| 24. Templates | The local platform executable generated all four projects in a fresh directory. Only on-device projects contain a Rust manifest. Public installation still depends on Feature 19. |
| 25. Shared connections | Browser connection tests and the live Todo server test pass. The latter checks shared socket actions and replay through two delivery transports. |
| 26. Connect transport | Exchange tests cover split messages and independent failures. The browser test checks a remote call and zero additional requests when opening a local dialog. Earlier mobile runs cover typed data. |
| 27. Single Todo package | One Cargo package supplies server, browser, and native entry points. Provider tests check service lookup. Feature 32 revises ownership of offline mutations. |
| 28. Typed action input | Browser structured event checks pass. Rust tests cover negotiation and rejection. Swift and Kotlin have structured input senders and tests. |
| 29. Thread-safe signals | Local and shared runtime tests exist. The fresh macOS run includes shared writer, replay, disposal, and concurrency cases. |
| 30. Frame readers and routes | Wire reader tests cover fragmented frames. Response tests exercise lazy encoding, short writes, and sink failures. Todo screen routes call the view helpers. |
| 31. Explicit controls | Browser control tests pass. The document writer checks explicit controls. Earlier Swift and Kotlin checks include keyboard placement and theme captures. |
| 32. Named targets | Partial. The count uses a name. Twelve application constants still assign numeric targets. Issue 714 covers the remaining migration and renderer checks. |
| 33. Replay recovery | Browser tests cover stale deliveries, retry, and two views sharing a connection. The server snapshot race passes. Both native platforms have recovery tests and earlier simulator results. |
| 34. Host graphics | Historical Chrome, iPhone simulator, and Android emulator checks exercise presented pixels, resize, and stale handles. Physical phone coverage remains unverified. |
| 35. Host device handoff | Native lease code and both mobile host graphics suites exist. Earlier three-host runs exercise device handoff. This audit does not repeat every race or physical device check. |
| 36. Mathalley | Active in its own worktree. Chrome opened the game, drew the Train scene, and returned to Todos. Native playback and view isolation checks remain open. |

## Checks from this review

- The JavaScript integration directory passed 157 tests. One optional legacy fixture was absent.
- Both Todo server integration tests passed against a local binary with an explicit browser module.
- Each server test started its own server and store.
- The template smoke check used an existing local executable. It did not rebuild or install the generated applications.
- Android drift checks passed for Gradle 9.9.1 and Kotlin 2.4.21 after the fix.
- Missing files and incorrect Gradle or Kotlin versions each failed the corrected gate.
- The native matrix checkers used the integrated packages. Both checks and the Python checker test passed.

Consult the feature documents and the dated progress entries for earlier platform runs.

The generated wire file check passes with the pinned compiler and frozen JavaScript dependencies.
The combined local and shared signal run passes 49 tests on macOS.

Feature 27 excludes the browser entry module from native builds through an explicit compiler condition.
Feature 06 emits action scope for dispatch. Its macro copies explicit compiler conditions onto the implementation.
A web scope alone leaves the shared handler body available for native compilation.
A native server can implement an action restricted to browser callers.

A fresh Chrome check also found an obsolete cursor lookup in the Feature 12 parity fixture.
Issue 721 tracks that fixture and its browser verification.

### Replay backlog scope

Feature 11 permits a configured frame limit and keeps an unbounded default.
Section 4.3 defers snapshot replacement for streams that build a page from all received frames.
Invariant I9 keeps the previous Broadcaster behavior.
[Feature 11 requirements](features/11-live-mounts-and-server-streams/feature.md#43-must-have)

The Todo replay fixture injects a frame limit.
The live channel tests exercise typed expiry and replay after a new snapshot.
Feature 37 repeats synchronized delivery with a bounded channel.
[Todo acceptance](#feature-37-acceptance-ledger)

The legacy stream still retains all frames.
Issue 548 remains open for general snapshot replacement.
[Issue 548](https://github.com/ewe-studios/ewe_platform/issues/548)

### Strict Todo lint

The Feature 37 server and nested browser builds pass strict Clippy on macOS.
The same application changes pass 14 server, seven native, and three Chromium tests.
The native tests use the host core. The Chromium tests use the running Todo server.
The three-operating-system package test run has its own pinned revision in this audit.
[Todo lint results](progress.md#strict-todo-lint-check)


### Android template variant isolation

The generated on-device counter packages debug and release in both Gradle task orders.
Each package contains the x86-64 library for its own build type.
The native provider fixture also passes for the legacy path and preserves outputs after a failed rebuild.
The Android library inputs come from a scratch publication of the current source.
Feature 19 retains the public package installation gate.
[Android variant results](progress.md#android-template-build-variants)


### Physical device checklist for Todo

The [completed physical checks](#completed-physical-device-checks) record launch, server access, graphics, rotation, and audio.
The removed VoiceOver procedures remain in the [Todo handoff](features/23-native-design-and-themes/feature.md#physical-iphone-todo-handoff) and [countdown handoff](features/32-portable-view-targets/feature.md#physical-iphone-countdown-handoff).

### Candidate and local package coverage

The native preview at `8ce2352b9` builds candidate starters and the separate Todo applications.
It precedes the current Android template split and the Todo lint and header changes.
The local Android package test covers both build orders with the updated template and provider.
The local Todo checks cover the lint and header changes.
The public package gate remains in Feature 19.
[Native preview](https://github.com/ewe-studios/ewe_platform/actions/runs/46067419598)

### Native release prerequisites

The generated mobile application now uses one native release Git source.
The scratch resolver checks the native and mixed browser locks and their feature sets.
A normal clone produces all 26 archives in the former registry resource graph.
The archive consumer stages Android launch and application assets.

The 0.1.2 publication approval, protected environment, and public starter checks remain pending.
The scratch mirror shows source resolution. The full checkout cost and public tags have separate evidence.
[Exact crate inventory and release steps](features/19-native-package-releases/release-prerequisites.md)

### Native release workflow identity

The current native workflow uses repository-scoped registrar App tokens for signing and publication.
The credential names exist. The protected publication environment and its required reviewer remain pending.
Preview the release revision that includes this workflow and obtain approval for that revision.
The earlier preview and approval apply to the earlier source only.
[Release prerequisites](features/19-native-package-releases/release-prerequisites.md#release-prerequisites-for-the-updated-workflow)

## Current storage and Todo platform checks

The current workspace locks one libSQL version at 0.10.0.
The database file-store repair preserves reads and updates of legacy resource files.
The Todo server test starts its production binary and reads a persisted Todo after restart.

| Check | Exact input and result |
| --- | --- |
| libSQL, macOS | `e21414550` passes the four locked user acceptance test (UAT) targets with 13 tests and zero ignores. |
| libSQL, Windows | `d596fb59d` passes all 13 tests with zero ignores. It uses the same libSQL implementation and lock file. It runs only the libSQL feature. [Job](https://github.com/ewe-studios/ewe_platform/actions/runs/46146043319/job/140982229052) |
| File store, Windows | `30dadd7f8` passes 44 tests with zero ignores across all six targets. The tests check names, legacy data, atomic writes, and the callers that failed before. [Job](https://github.com/ewe-studios/ewe_platform/actions/runs/46147156038/job/140985627441) |
| File store, macOS | The six compiled targets pass 43 tests. The atomic write test passes on retry with its temporary directory on a volume with free space. |
| Todo server, macOS | The local process test passes with the production binary. It sends a mutation over a loopback connection and checks the saved record after restart. |
| Todo server, Windows | `30dadd7f8` passes the process test with the normal binary. It binds, writes, reads, restarts, and reads the saved record. [Job](https://github.com/ewe-studios/ewe_platform/actions/runs/46147156038/job/140985627669) |
| Current package and toolchain jobs | The first run stops at the nested lock check. The local project lock check passes all 37 tracked locks after the repair. Hosted Plan passes the same 37 checks. The package and toolchain results appear below. [Plan failure](https://github.com/ewe-studios/ewe_platform/actions/runs/46147420114/job/140986436958) · [Retry](https://github.com/ewe-studios/ewe_platform/actions/runs/46149350659) |

The preview commits change the workflow only after the listed source commits.
The Windows workflow uses a short Cargo home and keeps the pinned Durable Streams Git revision.

[Feature 37 plan](features/37-todo-server-build-and-state/feature.md#windows-storage-and-server-completion)

## Specification-wide verification index

The two evidence tables account for 33 indexed features.
The separate acceptance records account for Features 14, 16, and 37.
Number 18 is reserved. The combined count is 36.

| Indexed features | Current evidence and gap |
| --- | --- |
| 01–13, 17, 20, and 27–31 | The package table identifies an example or test for each feature and its package job. Some older jobs cover earlier source. Read the exact results in the revision table before reusing them. Feature 12 records its 40 passing documentation cases and two owner-approved removals. Feature 17 uses the host checks below. [Package evidence](#package-examples-and-parity-evidence) · [Revision coverage](#completed-baseline-and-scoped-follow-up) |
| 15, 19, 21–26, and 32–36 | The mobile table identifies the native package, screen, or device proof. The approved public consumers and physical device steps have separate check records. [Mobile evidence](#mobile-release-and-graphics-evidence) · [Release prerequisites](features/19-native-package-releases/release-prerequisites.md) |
| 14, 16, and 37 | The renderer and behavior records give the focused regression checks. The Todo acceptance record gives the shared action checks. The current platform table gives the added Windows server result. [Acceptance reconciliation](#acceptance-reconciliation-28-november-2026) · [Todo acceptance](features/37-todo-server-build-and-state/feature.md) · [Current platform evidence](#current-storage-and-todo-platform-checks) |

### Exact pinned tool checks

Commit `8dc5ed53b` replaces the shell checker with the Rust task.
Run `mise run toolchain:check` on each hosted operating system.
The current rerun uses source revision `1f499f18c` and a workflow-only preview commit.
The Plan fixture verifies checker behavior. The host jobs verify the installed tools.

| Operating system | Actual check in the current rerun |
| --- | --- |
| Linux | The pinned image runs `cargo run --locked --profile uat -p foundation_ci -- toolchain-check` and exits zero. Both host-only checks skip as configured. A later lint step fails. [Linux job](https://github.com/ewe-studios/ewe_platform/actions/runs/46149350659/job/140997373844) |
| macOS | `mise run toolchain:check` exits zero after Android setup. It checks Xcode 26.2, Android command-line tools 23.0, and all five package entries. [macOS job](https://github.com/ewe-studios/ewe_platform/actions/runs/46149350659/job/140992328824) |
| Windows | `mise run toolchain:check` exits zero with the pinned tools. Both host-only checks skip as configured. [Windows job](https://github.com/ewe-studios/ewe_platform/actions/runs/46149350659/job/140992328899) |

All three checks report FlatBuffers 25.9.23, Temurin 25.0.5+8, and the Java compiler 25.0.5.
They also report Gradle 9.9.1, Kotlin 2.4.21, and `cargo-ndk` 4.1.2.
The Linux and Windows checks follow the approved scope for those hosts.

The Linux follow-up selects all six packages that failed in the baseline.
It includes the current Todo request logger and action test fixes.
Its source revision is `0b81fc978`. The workflow-only commit is `732efd12c`.
Five package jobs pass. The Todo job passes strict Clippy and fails the server restart test.
That run precedes the bootstrap fix in `c7ab4d38f`.

| Linux package | Tests passed by recipe | Ignored by recipe |
| --- | --- | --- |
| `foundation_ui_wire` | 96 default, 102 reference | 0, 0 |
| `foundation_wasm_ui` | 116 default, 118 tasks and build hook | 2, 2 |
| `foundation_ui_components` | 56 | 2 |
| `foundation_resources` | 12 mobile launch, 10 browser package | 0, 0 |
| `foundation_ui_runtime` | 94 | 2 |

The ignored cases in these jobs are documentation tests. Keep them visible in the recipe totals.
The current master changes the workspace lock and the runtime development dependency on `foundation_auth`.
The five passing jobs apply to their recorded source revision.

The database reruns use source revision `fb52b6178`.
The object store race sends 20 writes and checks the saved winner.
Its fixture waits for two conditional requests before either write can proceed.

| Database host | Default | libSQL | Testing |
| --- | --- | --- | --- |
| Linux | 268 | 297 | 268 |
| macOS | 268 | 297 | 268 |
| Windows | 256 | 275 | 256 |

All nine database recipes pass with zero ignored tests.
[Linux and macOS database](https://github.com/ewe-studios/ewe_platform/actions/runs/46153479222) · [Windows database](https://github.com/ewe-studios/ewe_platform/actions/runs/46152582208)

The earlier Linux HTTP rerun passes both strict lint recipes.
Both test recipes fail while waiting for a delayed request body.
The current run tests HTTP and Todo at master revision `2568886b0`.
It includes the Linux descriptor registration fix and the Todo server bootstrap fix.
The delayed request body test passes locally on macOS and Linux at this revision.
The Linux result uses the pinned compiler in the cached continuous integration image.
The two local macOS Todo process tests also pass.
They check safe request logging and recovery of a saved record after a restart.
The hosted Plan fails before the Linux package jobs.
Its sandbox demo lock lists the local database crate at 0.0.11. The resolved version is 0.0.13.
[Earlier Linux HTTP result](https://github.com/ewe-studios/ewe_platform/actions/runs/46152954791) · [Current Linux Plan failure](https://github.com/ewe-studios/ewe_platform/actions/runs/46159917683/job/141024735362)

[Current package and toolchain run](https://github.com/ewe-studios/ewe_platform/actions/runs/46149350659) · [Linux baseline replay](https://github.com/ewe-studios/ewe_platform/actions/runs/46150406097)
