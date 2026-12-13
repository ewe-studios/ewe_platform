# Resume desktop, browser and mobile user interface work

13 December 2026. GPUI is the desktop renderer. The main branch now contains both user interface (UI) changes.

## Start here

Use one checkout for all user interface work. Open `.worktrees/foundation-ui-platforms` from the main repository.
Keep the three workbenches separate. Coordinate edits and use one consolidated pull request for shared changes.

- [Components, language and platform adapters](../foundation_ui_platforms/WORKBENCH.md)
- [Inspection rules and device evidence](../foundation_inspect/WORKBENCH.md)
- [Hello, Greeting and Gallery](../ewe_desktop_ui/WORKBENCH.md)

| Work | Checkout under `.worktrees/` | Merged pull request and master revision | Next check |
| --- | --- | --- | --- |
| Components, language support and native acceptance | `foundation-ui-platforms` | [#2151](https://github.com/ewe-studios/ewe_platform/pull/2151) · `5a206e2c5` | Check hosted results. Verify language changes and the setting switch on each host. |
| Inspection rules and replay | `foundation-ui-platforms` | [#2166](https://github.com/ewe-studios/ewe_platform/pull/2166) · `4c3d0fb43` | Check hosted results. Retain the two Apple mobile (iOS) reports for [#2164](https://github.com/ewe-studios/ewe_platform/issues/2164). |

Both pull requests now belong to the merged baseline. Check the latest runs on `master` before starting new work.
The coordinator owns the handoff. Check current assignments before editing shared files.
## Current assignments

Use `feature/ui-gallery-foundations` for [draft pull request 2178](https://github.com/ewe-studios/ewe_platform/pull/2178). See the [handoff](../foundation_ui_platforms/handoff.md#parallel-assignments) for scope and checks.

- `gallery_owner` finishes Gallery Story 03 and collects local and server evidence on each host.
- `ui_foundations` builds shared component infrastructure and consolidates the platform crates in parallel.
- Hold platform stories until both tracks pass review. Then `ui_foundations` owns the remaining stories, components and integration.

[Pull request 2086][pr] and [pull request 2123][followup-pr] already merge into `master` at `855ad2c6c` and `89f1b1a30`, respectively.
Do not push new work to any merged pull request.
The [planning job](https://github.com/ewe-studios/ewe_platform/actions/runs/49050798342) on 2123 fails on the guest lockfile. [Issue 2155](https://github.com/ewe-studios/ewe_platform/issues/2155) is closed.
The component workbench records a local pass for all 42 nested manifests. Check the current hosted runs separately.

## Work to resume

| Area | Verified scope | Remaining work |
| --- | --- | --- |
| [Components and Base][platform-catalog] | Eight stories cover 28 scenarios. The source map lists 81 Base modules and 86 Component modules. | Use the [nine feature plans][platform-work] and [evidence table][platform-evidence]. Stories 03 to 08 need implementation and host evidence. |
| Language | The extractor produces message tables in both locale files. The consumer checks source text against rendered operations. | Check mounted labels, focus, private values and the older receiver in local and server modes. |
| Choose | Chromium passes the server document and full frame switch check. | Run browser-local Rust, desktop and mobile input. Check assistive activation and speech. |
| [Gallery][gallery] | The latest import run passes 26 of 48 scenarios in both Chromium modes. Ten native service tests pass. | Cover the remaining 22 scenarios from that run. Verify desktop and mobile rendering, file selection and frame delivery. Verify hosted results after [the workflow change](https://github.com/ewe-studios/ewe_platform/pull/2173). |
| [Inspection][inspection-coverage] | The catalog lists 62 rules. Two have implementations. The [verification record][inspection-proof] reports 25 acceptance passes and nine browser replay examples. | Track the other 60 rules separately. Collect fresh device reports. Use an isolated desktop for live input. |
| Hello and Greeting | All 76 files match the former renderer checkout. The manifest, helpers and inspection suite match. | Preserve the [host evidence](#delivered-work-and-verification). Recheck affected scenarios after adapter changes. |

### Required browser migration

Read the [desktop workbench rules](../ewe_desktop_ui/WORKBENCH.md#required-foundation-architecture) and [Gallery migration table](../ewe_desktop_ui/stories/03-browse-image-gallery/plans/01-show-and-browse-the-gallery.md#required-browser-implementation) before resuming.
The previous browser counts describe the earlier implementation. Shared runtime coverage remains open.
Use the Hello and Greeting pattern. Extend Foundation inspection and browser libraries before adding host capabilities.
Remove the duplicate browser driver and Node.js server after equivalent checks pass.

### Verified checkpoints

- `7b8c9cf75` extracts checkbox, toggle group and range rules into `shared/ui_base`. Existing web controls use them.
- On macOS, 60 Rust tests pass. The browser suites pass 206 tests and skip one legacy fixture. Two documentation tests remain ignored.
- The native build, WebAssembly compile check, formatting and strict component lint checks pass.
- `4188018d9` adds six Gallery scenarios and the Chromium file chooser. All 32 browser cases and 19 browser driver checks pass.
- The later local run covers theme, selection recovery and file imports. It passes 26 local and 26 server cases.
- Read `.gallery-acceptance.local/gallery-browser-import.log` for that run. The earlier commit covers 16 shared scenarios.
- The Gallery scenario check remains incomplete. Verify host registration and each missing scenario before closing the story.

### Next work by owner

- `gallery_owner` verifies folder scanning next. The desktop renderer still needs ordinary image support. Mobile hosts need private image adapters.
- `ui_foundations` moves web controls into `foundation_ui` and keeps compatibility for current imports. Coordinate workspace manifest edits with Gallery tests.
- Keep the desktop inspection move separate from Gallery image rendering. Use Dark Tower for Linux and Windows.

### Architecture and ownership

The [runtime catalog][runtime-map] maps the libraries, native tooling and test responsibilities.
The plan evolves `foundation_ui_components` into `foundation_ui`. The shared core owns component rules.
The web, GPUI, iOS and Android modules own their inspection adapters. The GPUI core absorbs `foundation_gpui`.
The migration remains open. Verify the combined browser tools bundle on the merged revision. Keep `foundation_ui_native` and its existing application paths.
Reuse `foundation_browser`, `foundation_testbed` and `foundation_inspect`. Extend Swift and Kotlin libraries for device capabilities.

### Checkout inventory

- The [native acceptance directory][native-acceptance] contains Hello, Greeting and Choose. The merged work includes the former renderer research.
- The old `gpui-renderer` checkout and its build storage are gone. The local branch `docs/gpui-kit-research` remains.
- The platform checkout keeps six verified local backups under `.gallery-research-backup-303094074.local/`. Git ignores these files.
- MacMaster retains the original captures under `/Volumes/MacMaster/Dev/ewe_platform/.worktrees/gpui-renderer/.artefacts`. Keep that backup read-only.
- The [Greeting plan](../ewe_desktop_ui/stories/02-submit-greeting/greeting-test-plan.md) links to the [isolated input draft](../ewe_desktop_ui/stories/02-submit-greeting/design/isolated-input.md). The design still needs owner review.
- The five former checkouts have no separate development role. Keep their branch history.

### Local evidence in foundation-ui-platforms

| Former checkout | Preserved material |
| --- | --- |
| `consolidated-ui` | `.historical-ui-sync-60469ec6.local/` holds the original drafts. The shared agent repository retains revision `9f4c19875`. |
| `hello-test-extraction` | `.gallery-acceptance.local/` holds 90 files, including the browser logs, captures and workflow patch. |
| `foundation-inspect` | `.inspection-verification.local/` holds 25 files, including the inspection capture and verification logs. |
| `android-device-host` and `fix-time-sources` | The main branch includes their device and clock work. Neither checkout has separate test evidence. |

Git ignores the local evidence. The first three rows also have links under `.artefacts/retired/<former checkout>/`.
The links point to the original MacMaster captures. Keep those destinations read-only.

## Resume on the Mac

1. Check the current branch and local changes before editing. Use the assigned checkout and its own Cargo home.
2. Read the [desktop goal][goal], [Hello][hello], [Greeting][greeting], [Gallery][gallery] and [inspection goal][inspect] for the relevant work.
3. Review the feature examples and existing evidence. Confirm the assignment with the coordinator.
4. Keep desktop input off the owner's session. Use an isolated display, Dark Tower or hosted runners.
5. Record the revision, platform, delivery mode, result and capture location. Keep local and server results separate.
6. Sign and push verified changes to the matching branch. Check the remote commit and file list.

```sh
git worktree list
git -C .worktrees/foundation-ui-platforms status -sb
git fetch origin master
git log -3 --oneline origin/master
gh run list --branch master --limit 10
```

## Delivered work and verification

The 2086 check summary includes six failures. Confirm the corrected Linux desktop job on X11 and Wayland.
These results describe earlier revisions. Repeat affected checks on the merged revision. Its final head is `b05625f84`. All 27 review threads are resolved.
The signed head changes only the shared skills link to `9f4c1987`. That revision adds a question-and-answer summary to the research skill.
[Shared skill change][skills]
The hosted audit runs at `8c08535bb`. Its Plan job passes, including every nested lockfile. The macOS package test job passes. [Audit][audit] · [macOS job][mac-audit]
GitHub also schedules an [audit on the final pull request head][head-audit].
Earlier audit planning failed on the nested iOS lockfile. Locked Cargo metadata passes after the fix.

| Host or check | Result | Evidence |
| --- | --- | --- |
| Linux X11 | 13 pass. Two Hello, four Greeting, and seven inspection cases. | [Desktop progress][progress] |
| Linux Wayland | 13 pass with the first-paint fix. Two Hello, four Greeting, and seven inspection cases. | `7b7efff01`, [#2110][2110] |
| Windows desktop | Eight pass. Two Hello, four Greeting, and two inspection cases. The keyboard check preserves hyphens. | `2d18c92c6`, [#2109][2109] |
| Chromium | Hello 2/2 and Greeting 4/4 pass. | [Desktop progress][progress] |
| iOS | Hello 2/2 and Greeting 4/4 pass on iPhone 17e, iOS 27.0, and Xcode 27.2. Four Greeting result manifests and screenshots remain. | `ddfdf7f32`, [desktop progress][progress] |
| Android | Hello 2/2 and Greeting 4/4 pass on Android 16 in a headless emulator. Local Hello passes on retry after a system dialog closes. Four Greeting screenshots remain. | `41d266708`, [desktop progress][progress] |
| macOS desktop | Eight pass on hosted macOS 26. Two Hello, four Greeting, and two window inspection cases. | `8c08535bb`, [macOS job][mac-audit] |
| Native media routing | Two focused cases pass. All 17 integration cases with `test-infrastructure` and all 11 default integration cases pass on macOS. | `dc1980e30`, [#2114][2114] |
| Media source checks | Targeted formatting, all-targets Cargo check, and Git diff checks pass. | `dc1980e30`, [desktop progress][progress] |

The desktop form review logs and captures use the prefix `.artefacts/hello/extraction/desktop-review-`.
Read `finish-ios-hello-retry.log` and `finish-ios-greeting-final.log` under `.artefacts/retired/hello-test-extraction/hello/extraction/`.
The iOS result manifests are under `finish-ios-greeting-final/ios/`.
For Android, use `finish-android-greeting-identity.log` and `finish-android-greeting-identity/` in the same directory.
The Android Hello retry log records the server pass. `finish-android-hello-local-verified.log` records the local pass.
The hosted macOS job log is in `.artefacts/retired/hello-test-extraction/hello/extraction/finish-hosted-macos.log`.
The earlier Dark Tower logs are under `.artefacts/greeting/dark-tower-7cb8fc58c/`.
Run the `hello_spec`, `greeting_spec`, and `inspection_spec` test targets using the registered package features.
For exact commands, follow the [acceptance registration and pairing check][parity] and [native testing guide][native-tests].

## Issue queue

GitHub assigns #2101 and #2106 to `influx6`. Issues #2093, #2112 and #2117 remain open without assignees.

| Outcome | Issue | Severity | State and next check |
| --- | --- | --- | --- |
| iOS audit | [#2115][2115] | High | Closed on merge. Hosted Plan passes at `8c08535bb`. |
| iOS form identity | [#2105][2105] | High | Closed on merge. `ddfdf7f32` preserves keyboard focus during named swaps. |
| iOS capture export | [#2104][2104] | Medium | Closed on merge. `ddfdf7f32` gives each greeting result its own directory. |
| iOS runner settings | [#2093][2093] | High | Open with live proof. `bc8b553cc` uses the `TEST_RUNNER_` environment and `XCTUnwrap`. Verify closure against the merged result. |
| Mobile build storage | [#2101][2101] | Medium | Open and reproduced. A temporary compiler wrapper worked around the registry symlink. The wrapper was removed. |
| Android server launch | [#2111][2111] | High | Closed on merge. `41d266708` loads the packaged binding library in server mode. |
| Android form identity | [#2113][2113] | High | Closed on merge. `41d266708` keeps the named editor mounted through a swap. |
| Android fixture isolation | [#2106][2106] | Medium | Open and reproduced. One emulator used explicit fresh staging directories. Two concurrent emulator runs still need verification. |
| Android timeout evidence | [#2112][2112] | Low | Open for triage. Include the focused window with the timeout report. |
| Nested media placement | [#2114][2114] | Low | Closed on merge. The tests landed from `dc1980e30`. |
| Workbench links | [#2103][2103] | Low | Closed. The document check passes at `697a7122e` on #2123. |
| Native test lint | [#2117][2117] | Low | Open for triage. Two feature-gated dependencies emit unused-dependency warnings. |
| Windows desktop input | [#2109][2109] | — | Closed after verification on the official GPUI matrix. |
| Wayland frame readiness | [#2110][2110] | — | Closed after verification on the official GPUI matrix. |
| Greeting fixture input | [#2107][2107] | — | Closed. `28479d6b7` separates the fixture values. |

For #2106, `ensure_built` uses a shared default path, removes the fixture application folder, and caches Android package files within one process.
Confirm that the normal entry point supports isolated runs before closing the issue.

## Unassigned issues

GitHub lists all 59 issues below as open and unassigned. Entries group work by the user outcome. Reports need current evidence before assignment.

| Outcome | Open issues |
| --- | --- |
| Desktop and Hello | [#1922][1922] splash headers, [#1867][1867] dedicated desktop fixture, [#1865][1865] multi-window selection, [#1831][1831] action configuration, [#1806][1806] cold macOS observation, [#1728][1728] index response format. |
| Inspection and test infrastructure | [#1885][1885] incomplete list evidence, [#1870][1870] strict native lint, [#1854][1854] strict platform action lint, [#1491][1491] parallel publication test, [#2034][2034] parallel Todo storage tests. |
| Browser package and build | [#2033][2033] module fixture, [#1887][1887] smoke-test lint, [#1882][1882] bundle tooling inputs, [#1500][1500] Windows descriptor write, [#1444][1444] generated imports, [#1440][1440] resource release, [#1156][1156] logical asset paths, [#649][649] bundle output paths. |
| Browser use and runtime | [#1894][1894] Firefox profile home, [#1851][1851] classic frame binding, [#1450][1450] Space on manual tabs, [#1192][1192] Enter on buttons, [#739][739] test filters, [#734][734] time backend lint, [#613][613] browser signal warning, [#548][548] replay backlog, [#493][493] connection retries, [#226][226] test clock. |
| Mobile start and packaging | [#1814][1814] simulator release, [#1755][1755] duplicate index request, [#1731][1731] published starter negotiation, [#1458][1458] simulator compiler selection, [#1371][1371] App Intents extraction, [#1341][1341] iPad orientation, [#1316][1316] generated checkout size, [#1307][1307] Xcode checkout cleanup, [#1306][1306] Swift package checkout, [#1201][1201] template manifest discovery. |
| Android build and observation | [#1206][1206] pinned emulator tools, [#1178][1178] duplicate binding resources, [#1146][1146] landscape focus, [#1044][1044] macOS Android tool path, [#660][660] Gradle toolchain check. |
| Example and test host follow-ups | [#1363][1363] Todo audio diagnostic, [#1311][1311] display readiness, [#1280][1280] Todo tracing order, [#1265][1265] physical iPhone texture test, [#707][707] text example lockfile, [#525][525] Windows example icon, [#505][505] template compiler output. |
| Related tooling and research | [#842][842] tool output closure, [#509][509] and [#431][431] iOS warnings, [#417][417] route names, [#374][374] and [#373][373] macOS provisioning, [#353][353] mobile warning, [#156][156] native-first renderer research. |

Earlier closed work includes the [upstream GPUI migration][1878], [browser profile selection][1879], [Apple build-lock fix][1968], [Windows browser inspection][1999], [Windows WebAssembly build hook][2000], [Linux inspection time guard][2047], [desktop package planning][2048], and [iOS host icon][2051].
The closed Hello reports cover [scenario registration][1904], [iOS screenshot filters][1920], [Windows window selection][1819], and [Windows server splash][1936].
Other closed reports cover [desktop accessibility labels][1817], [embedded Android session][1818], [starter reports][1869], and [iOS overdraw][1748].
Keep their test records when auditing regressions.

## Implementation notes

### Gallery

The owner approves the Gallery documentation and design and authorizes implementation after the documentation commit.
Read the [story](https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/ewe_desktop_ui/stories/03-browse-image-gallery/STORY.md) and its [feature](https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/ewe_desktop_ui/stories/03-browse-image-gallery/features/01-show-and-browse-the-gallery.md).
Use the [feature plan](https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/ewe_desktop_ui/stories/03-browse-image-gallery/plans/01-show-and-browse-the-gallery.md) for the screenshots and technical design.

The Gallery Backend Service coordinates collection operations. The Gallery View Service owns each gallery's selection and theme.
The Server group comes first. New Local batches follow earlier Local images.
A Server refresh preserves the Local group. A cached Server image still shows its Server badge.
Restore the selected image by identity, then restore its previous position when available. Otherwise, select the first available image.
The sync ring supports scheduled and manual refreshes. The File menu supports adding selected images and scanning a folder.

Continue in the `ui_gallery` package under `examples/ui_gallery`. Complete the Gallery lock record with the host evidence.
The package registers `gallery_spec` at `tests/acceptance/gallery/mod.rs`. The current acceptance drivers cover the browser.
Reuse the shared host fixtures and keep per-case files, server data, and aliases independent.
See the [GPUI Kit research](https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/ewe_desktop_ui/research/gpui-kit.md) in the platform checkout.

### Desktop input and remaining validation

Review the isolated input plan and its design with the owner. Keep the approval step before implementation.
The draft reserves one window or device per test session and routes input to named controls.
First, verify that the Mac renderer accepts background clicks and text through public system interfaces.
Test launch activation separately. The developer must retain foreground keyboard focus and pointer control.
Check issue closure and exact capture evidence against the branch.
The macOS result applies to audit revision `8c08535bb`. Final head `b05625f84` updates the shared skills link.

[pr]: https://github.com/ewe-studios/ewe_platform/pull/2086
[audit]: https://github.com/ewe-studios/ewe_platform/actions/runs/48987780492
[mac-audit]: https://github.com/ewe-studios/ewe_platform/actions/runs/48987780492/job/150677182079
[goal]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/ewe_desktop_ui/GOAL.md
[hello]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/ewe_desktop_ui/stories/01-render-hello/STORY.md
[greeting]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/ewe_desktop_ui/stories/02-submit-greeting/STORY.md
[gallery]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/ewe_desktop_ui/stories/03-browse-image-gallery/STORY.md
[progress]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/ewe_desktop_ui/progress.md
[learnings]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/ewe_desktop_ui/learnings.md
[inspect]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/foundation_inspect/GOAL.md
[inspect-story]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/foundation_inspect/stories/01-capture-the-running-interface/STORY.md
[inspect-feature]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/foundation_inspect/stories/01-capture-the-running-interface/features/01-observe-the-open-view.md
[inspect-progress]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/foundation_inspect/progress.md
[156]: https://github.com/ewe-studios/ewe_platform/issues/156
[226]: https://github.com/ewe-studios/ewe_platform/issues/226
[353]: https://github.com/ewe-studios/ewe_platform/issues/353
[373]: https://github.com/ewe-studios/ewe_platform/issues/373
[374]: https://github.com/ewe-studios/ewe_platform/issues/374
[417]: https://github.com/ewe-studios/ewe_platform/issues/417
[431]: https://github.com/ewe-studios/ewe_platform/issues/431
[493]: https://github.com/ewe-studios/ewe_platform/issues/493
[509]: https://github.com/ewe-studios/ewe_platform/issues/509
[548]: https://github.com/ewe-studios/ewe_platform/issues/548
[613]: https://github.com/ewe-studios/ewe_platform/issues/613
[734]: https://github.com/ewe-studios/ewe_platform/issues/734
[739]: https://github.com/ewe-studios/ewe_platform/issues/739
[842]: https://github.com/ewe-studios/ewe_platform/issues/842
[1044]: https://github.com/ewe-studios/ewe_platform/issues/1044
[1146]: https://github.com/ewe-studios/ewe_platform/issues/1146
[1178]: https://github.com/ewe-studios/ewe_platform/issues/1178
[1192]: https://github.com/ewe-studios/ewe_platform/issues/1192
[1206]: https://github.com/ewe-studios/ewe_platform/issues/1206
[1306]: https://github.com/ewe-studios/ewe_platform/issues/1306
[1341]: https://github.com/ewe-studios/ewe_platform/issues/1341
[1371]: https://github.com/ewe-studios/ewe_platform/issues/1371
[1450]: https://github.com/ewe-studios/ewe_platform/issues/1450
[1458]: https://github.com/ewe-studios/ewe_platform/issues/1458
[1491]: https://github.com/ewe-studios/ewe_platform/issues/1491
[1500]: https://github.com/ewe-studios/ewe_platform/issues/1500
[1728]: https://github.com/ewe-studios/ewe_platform/issues/1728
[1731]: https://github.com/ewe-studios/ewe_platform/issues/1731
[1755]: https://github.com/ewe-studios/ewe_platform/issues/1755
[1806]: https://github.com/ewe-studios/ewe_platform/issues/1806
[1814]: https://github.com/ewe-studios/ewe_platform/issues/1814
[1831]: https://github.com/ewe-studios/ewe_platform/issues/1831
[1865]: https://github.com/ewe-studios/ewe_platform/issues/1865
[1867]: https://github.com/ewe-studios/ewe_platform/issues/1867
[1870]: https://github.com/ewe-studios/ewe_platform/issues/1870
[1878]: https://github.com/ewe-studios/ewe_platform/issues/1878
[1879]: https://github.com/ewe-studios/ewe_platform/issues/1879
[1882]: https://github.com/ewe-studios/ewe_platform/issues/1882
[1885]: https://github.com/ewe-studios/ewe_platform/issues/1885
[1887]: https://github.com/ewe-studios/ewe_platform/issues/1887
[1922]: https://github.com/ewe-studios/ewe_platform/issues/1922
[1968]: https://github.com/ewe-studios/ewe_platform/issues/1968
[1999]: https://github.com/ewe-studios/ewe_platform/issues/1999
[2000]: https://github.com/ewe-studios/ewe_platform/issues/2000
[2033]: https://github.com/ewe-studios/ewe_platform/issues/2033
[2034]: https://github.com/ewe-studios/ewe_platform/issues/2034
[2047]: https://github.com/ewe-studios/ewe_platform/issues/2047
[2048]: https://github.com/ewe-studios/ewe_platform/issues/2048
[2051]: https://github.com/ewe-studios/ewe_platform/issues/2051
[2093]: https://github.com/ewe-studios/ewe_platform/issues/2093
[2101]: https://github.com/ewe-studios/ewe_platform/issues/2101
[2103]: https://github.com/ewe-studios/ewe_platform/issues/2103
[2104]: https://github.com/ewe-studios/ewe_platform/issues/2104
[2105]: https://github.com/ewe-studios/ewe_platform/issues/2105
[2106]: https://github.com/ewe-studios/ewe_platform/issues/2106
[2107]: https://github.com/ewe-studios/ewe_platform/issues/2107
[2109]: https://github.com/ewe-studios/ewe_platform/issues/2109
[2110]: https://github.com/ewe-studios/ewe_platform/issues/2110
[2111]: https://github.com/ewe-studios/ewe_platform/issues/2111
[2112]: https://github.com/ewe-studios/ewe_platform/issues/2112
[2113]: https://github.com/ewe-studios/ewe_platform/issues/2113
[2114]: https://github.com/ewe-studios/ewe_platform/issues/2114
[2115]: https://github.com/ewe-studios/ewe_platform/issues/2115
[2117]: https://github.com/ewe-studios/ewe_platform/issues/2117
[505]: https://github.com/ewe-studios/ewe_platform/issues/505
[525]: https://github.com/ewe-studios/ewe_platform/issues/525
[649]: https://github.com/ewe-studios/ewe_platform/issues/649
[660]: https://github.com/ewe-studios/ewe_platform/issues/660
[707]: https://github.com/ewe-studios/ewe_platform/issues/707
[1156]: https://github.com/ewe-studios/ewe_platform/issues/1156
[1201]: https://github.com/ewe-studios/ewe_platform/issues/1201
[1265]: https://github.com/ewe-studios/ewe_platform/issues/1265
[1280]: https://github.com/ewe-studios/ewe_platform/issues/1280
[1307]: https://github.com/ewe-studios/ewe_platform/issues/1307
[1311]: https://github.com/ewe-studios/ewe_platform/issues/1311
[1316]: https://github.com/ewe-studios/ewe_platform/issues/1316
[1363]: https://github.com/ewe-studios/ewe_platform/issues/1363
[1440]: https://github.com/ewe-studios/ewe_platform/issues/1440
[1444]: https://github.com/ewe-studios/ewe_platform/issues/1444
[1851]: https://github.com/ewe-studios/ewe_platform/issues/1851
[1854]: https://github.com/ewe-studios/ewe_platform/issues/1854
[1894]: https://github.com/ewe-studios/ewe_platform/issues/1894
[head-audit]: https://github.com/ewe-studios/ewe_platform/actions/runs/48988161031
[skills]: https://github.com/ewe-studios/ewe-skills/commit/9f4c1987551bab2baf21b454b32e606f8f3efb37
[hello-feature]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/ewe_desktop_ui/stories/01-render-hello/features/01-display-shared-text.md
[greeting-feature]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/ewe_desktop_ui/stories/02-submit-greeting/features/01-validate-and-submit-a-greeting.md
[gallery-feature]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/ewe_desktop_ui/stories/03-browse-image-gallery/features/01-show-and-browse-the-gallery.md
[parity]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/ewe_desktop_ui/checks/03-scenario-parity/check.md
[native-tests]: https://github.com/ewe-studios/ewe_platform/blob/master/backends/foundation_ui_native/docs/usage/testing.md
[1748]: https://github.com/ewe-studios/ewe_platform/issues/1748
[1817]: https://github.com/ewe-studios/ewe_platform/issues/1817
[1818]: https://github.com/ewe-studios/ewe_platform/issues/1818
[1819]: https://github.com/ewe-studios/ewe_platform/issues/1819
[1869]: https://github.com/ewe-studios/ewe_platform/issues/1869
[1904]: https://github.com/ewe-studios/ewe_platform/issues/1904
[1920]: https://github.com/ewe-studios/ewe_platform/issues/1920
[1936]: https://github.com/ewe-studios/ewe_platform/issues/1936
[followup-pr]: https://github.com/ewe-studios/ewe_platform/pull/2123
[platform-catalog]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/foundation_ui_platforms/catalog.md
[platform-work]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/foundation_ui_platforms/WORKBENCH.md
[platform-evidence]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/foundation_ui_platforms/handoff.md
[runtime-map]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/foundation_ui_platforms/runtime-catalog.md
[inspection-proof]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/foundation_inspect/verification.md
[inspection-coverage]: https://github.com/ewe-studios/ewe_platform/blob/master/.workbenches/foundation_inspect/coverage.md
[native-acceptance]: https://github.com/ewe-studios/ewe_platform/tree/master/backends/foundation_ui_native/tests/acceptance
