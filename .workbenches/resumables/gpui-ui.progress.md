# Resume desktop, browser, and mobile user interface work

12 December 2026 · [Follow-up pull request #2123][followup-pr] · [Pull request #2086][pr] merged into `master` at `855ad2c6c`

## Current acceptance checkout

Use `.worktrees/foundation-ui-platforms` for native acceptance work on [pull request 2151](https://github.com/ewe-studios/ewe_platform/pull/2151).
The [test directory](../../backends/foundation_ui_native/tests/acceptance) contains Hello, Greeting and Choose.
The checkout includes the history of `gpui-renderer` through `0d2e437fa`. The earlier worker assignments below describe the previous checkout.

## Previous handoff

The shared examples are Hello, Greeting, and Gallery. They cover local and server rendering on desktop, browser, Android, and iOS.
The inspection work verifies the running interface by name and retains capture evidence.
GPUI is the native desktop renderer. User interface (UI) tests observe the same outcomes across hosts.

## Read first

- [Desktop goal][goal], [Hello story][hello], [Greeting story][greeting], and [Gallery story][gallery].
- [Inspection goal][inspect], [inspection story][inspect-story], and [running-view feature][inspect-feature].
- [Desktop progress][progress], [desktop learnings][learnings], and [inspection progress][inspect-progress].
- Read each feature's scenarios and checks before handoff. [Hello feature][hello-feature] · [Greeting feature][greeting-feature] · [Gallery feature][gallery-feature]

## Resume on the Mac

1. Open this file in the main checkout at `/Users/darkvoid/Dev/ewe_platform`.
2. Fetch `master` and `feature/gpui-ui-followup`. Review the merged baseline and the latest audit jobs.
3. Check the assigned worktree for local changes. Preserve drafts before you move its revision.
4. Use the assigned worktree and its configured Cargo home and target. Wait for normal Cargo locks.
5. Keep interactive desktop tests off the owner's Mac session. Use Dark Tower or the hosted matrix.
6. Record the host, revision, result, capture location, and blocker in the relevant workbench.
7. Review the task changes with the coordinator and make a signed commit.
8. Wait for the coordinator to confirm your push slot. Only one worker pushes to the shared branch at a time.
9. Fetch the shared branch again. Apply your reviewed commits to its current tip in your assigned worktree.
10. Push the reviewed change to `feature/gpui-ui-followup` with a normal fast-forward push.
11. Verify the commit and intended files on the remote branch. Notify the coordinator before the next worker pushes.

The worker in `hello-test-extraction` holds the local shared branch. Other workers can base their own local branch on its remote tip.
If the remote advances, fetch and reconcile the commits before retrying. Preserve local drafts and use no forced pushes.
The coordinator manages [pull request #2123][followup-pr] into `master`.

```sh
git fetch origin master feature/gpui-ui-followup
git show origin/feature/gpui-ui-followup:.workbenches/resumables/gpui-ui.progress.md
git worktree list
gh pr view 2123 --json state,headRefOid,mergeStateStatus
gh run view 48987780492
```

## Owners and worktrees

Paths in this table are relative to the main checkout. The coordinator works with at most three simultaneous workers.
These names identify workbench ownership. The issue tables record GitHub state separately.

| Owner | Checkout and observed revision | Work |
| --- | --- | --- |
| Coordinator | `.worktrees/consolidated-ui`, old consolidated branch at `4c814e1f3` with local drafts | Own follow-up review, push coordination, Gallery decisions, and the desktop input isolation draft. Verified #2109 and #2110 closures. |
| finish_sol | `.worktrees/hello-test-extraction`, `feature/gpui-ui-followup` | Own the hosted audit and mobile acceptance. Review closure evidence for #2093. Triage #2101, #2106, and #2112. |
| kit_study | Former `gpui-renderer` checkout | The platform branch includes the Gallery and GPUI Kit research. |
| handoff | `.worktrees/hello-test-extraction` for this update | Maintain this inventory and resume record. Coordinate checkout changes with finish_sol. |
| Unassigned | No checkout assigned | Review the older issue groups below with the owner before handoff. |

The earlier workers were `hello_sol` for desktop, Windows, and Wayland, `evidence` for the audit, `mobile_review` for iOS and GPUI, and `qa_skill` for the research skill.
The `foundation-inspect` checkout is clean at `45ad62f1e` on its published branch. Its integration work ships in [pull request 2086][pr].
Historical branches include `feature/gpui-renderer`, `feature/foundation-inspect`, `refactor/hello-platform-files`, and `refactor/hello-test-capabilities`.

### Local drafts to preserve

- In `consolidated-ui`, preserve the modified `stories/02-submit-greeting/greeting-test-plan.md` and untracked `stories/02-submit-greeting/design/isolated-input.md`.
- The platform branch tracks the four GPUI Kit notes and the Gallery collection research.
- The paths above are under `.workbenches/ewe_desktop_ui` in each checkout. Keep the local `.agents` changes in the main and consolidated checkouts.

## Delivered work and verification

Pull request 2086 merges into `master` at `855ad2c6c`. Its final head is `b05625f84`. All 27 review threads are resolved.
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
In `hello-test-extraction`, read `finish-ios-hello-retry.log` and `finish-ios-greeting-final.log` under `.artefacts/hello/extraction/`.
The iOS result manifests are under `finish-ios-greeting-final/ios/`.
For Android, use `finish-android-greeting-identity.log` and `finish-android-greeting-identity/` in the same directory.
The Android Hello retry log records the server pass. `finish-android-hello-local-verified.log` records the local pass.
The hosted macOS job log is in `hello-test-extraction/.artefacts/hello/extraction/finish-hosted-macos.log`.
The earlier Dark Tower logs are under `.artefacts/greeting/dark-tower-7cb8fc58c/`.
Run the `hello_spec`, `greeting_spec`, and `inspection_spec` test targets using the registered package features.
For exact commands, follow the [acceptance registration and pairing check][parity] and [native testing guide][native-tests].

## Issue queue with owners

GitHub issue states below reflect the merge of pull request 2086. Check each open report against the merged code.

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
| Workbench links | [#2103][2103] | Low | Verified fix on #2123 in `697a7122e`. The full document check passes. GitHub closure follows merge. |
| Native test lint | [#2117][2117] | Low | Open for triage. Two feature-gated dependencies emit unused-dependency warnings. |
| Windows desktop input | [#2109][2109] | — | Closed after verification on the official GPUI matrix. |
| Wayland frame readiness | [#2110][2110] | — | Closed after verification on the official GPUI matrix. |
| Greeting fixture input | [#2107][2107] | — | Closed. `28479d6b7` separates the fixture values. |

For #2106, `ensure_built` uses a shared default path, removes the fixture application folder, and caches Android package files within one process.
Confirm that the normal entry point supports isolated runs before closing the issue.

## Unassigned issues

These issues remain open. Entries group work by the user outcome. Reports need current evidence before assignment.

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

## Pending decisions

### Gallery

The owner approves the Gallery documentation and design and authorizes implementation after the documentation commit.
Read the [story](../ewe_desktop_ui/stories/03-browse-image-gallery/STORY.md) and its [feature](../ewe_desktop_ui/stories/03-browse-image-gallery/features/01-show-and-browse-the-gallery.md).
Use the [feature plan](../ewe_desktop_ui/stories/03-browse-image-gallery/plans/01-show-and-browse-the-gallery.md) for the screenshots and technical design.

The Gallery Backend Service coordinates collection operations. The Gallery View Service owns each gallery's selection and theme.
The Server group comes first. New Local batches follow earlier Local images.
A Server refresh preserves the Local group. A cached Server image still shows its Server badge.
Restore the selected image by identity, then restore its previous position when available. Otherwise, select the first available image.
The sync ring supports scheduled and manual refreshes. The File menu supports adding selected images and scanning a folder.

Implement in the `ui_gallery` package under `examples/ui_gallery`.
The pending executable specification is `gallery_spec` at `tests/acceptance/gallery/mod.rs`.
Reuse the shared host fixtures and keep per-case files, server data, and aliases independent.
See the [GPUI Kit research](../ewe_desktop_ui/research/gpui-kit.md) in the platform checkout.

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
[followup]: https://github.com/ewe-studios/ewe_platform/tree/feature/gpui-ui-followup
[followup-pr]: https://github.com/ewe-studios/ewe_platform/pull/2123
