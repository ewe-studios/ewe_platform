# Resume desktop, browser and mobile user interface work

13 December 2026, Hong Kong time. The verified performance delivery is `0c75a075f`.
This record also covers the user interface (UI) package rename.
GPUI is the desktop renderer. The Apple mobile operating system is iOS. HTTP means Hypertext Transfer Protocol. HTML means Hypertext Markup Language.

## Start here

Use `.worktrees/foundation-ui-platforms` on `feature/ui-gallery-foundations` for all three workbenches.
The [consolidated pull request #2178](https://github.com/ewe-studios/ewe_platform/pull/2178) is a mergeable draft. Hosted checks restarted after the latest push.
Check the current head before using any hosted result. The [master audit](https://github.com/ewe-studios/ewe_platform/actions/runs/49066955974) at `00b57f359` is pending.
[Worker hosts and Mac containers #2176](https://github.com/ewe-studios/ewe_platform/pull/2176) is open and mergeable. Fifteen checks pass and ten skip.

- [Components, language and platform adapters](../foundation_ui_platforms/WORKBENCH.md)
- [Inspection rules and device evidence](../foundation_inspect/WORKBENCH.md)
- [Hello, Greeting and Gallery](../ewe_desktop_ui/WORKBENCH.md)

## Current assignments

See the [delivery handoff](../foundation_ui_platforms/handoff.md#parallel-assignments) before changing shared files.

| Owner | Delivered on #2178 | Next action |
| --- | --- | --- |
| `gallery_owner` | [`0f3916eac`](https://github.com/ewe-studios/ewe_platform/commit/0f3916eac) delivers the standalone Rust Gallery and browser regressions. | Keep the rapid selection change subject to owner approval. Continue the remaining native and mobile Gallery checks. |
| `browser_stack` | [`81959cee9`](https://github.com/ewe-studios/ewe_platform/commit/81959cee9) adds locator scrolling. [`0c75a075f`](https://github.com/ewe-studios/ewe_platform/commit/0c75a075f) adds Gallery performance diagnostics. | Retain the browser measurements and the separate guarded Mac evidence. |
| `ui_foundations` | [`487bd53c3`](https://github.com/ewe-studios/ewe_platform/commit/487bd53c3) shares browser Turso storage across tabs. | Resume native and platform checks. |
| Coordinator | Reviews the shared browser, native inspection and Gallery tracks separately. | Review the proposed rapid selection and shared driver plans. Keep implementation subject to owner approval. |

The acceptance performance skills update is signed at `e335c9a95`. [Skills pull request #21](https://github.com/ewe-studios/ewe-skills/pull/21)
The platform still pins skills revision `e1a767167`. The coordinator assigns the later pointer update separately.
`ui_foundations` returns to the Foundation UI platform checks.

## Restart the team

The coordinator works from `/Users/darkvoid/Dev/ewe_platform` on `Alexs-MacBook-Air`.
The main checkout contains local commits and unstaged records. Keep the sandbox record separate.
Use the assigned worktree for all edits, tests, logs and commits. The main checkout contains a copy for the owner.

### Coordinator

1. Read both agent guides and the session path. Check the branch and local files before any update.
2. Compare the remote head with the local history. Preserve the local inspection files before any branch change.
3. Check each relevant goal, story, feature, plan and approval. Read the latest entries in each progress record.
4. Check the worker list. Resume available workers by name or give a replacement the same scope.
5. Give `ui_foundations` exclusive access to the workspace manifest and lockfile. Sequence changes to shared native files.
6. Review each result against the plan. Require the test command, host, captures, file list and remaining failures.
7. Assign one worker to sign and push each reviewed change to #2178. Verify the remote revision and files.
8. Refresh this record after each delivery. Keep the assigned checkout until the local inspection work reaches the remote.

```sh
cd /Users/darkvoid/Dev/ewe_platform
cat AGENTS.md .agents/AGENTS.md
if test -f .claude/session; then cat .claude/session; fi
git status -sb
cd .worktrees/foundation-ui-platforms
git status -sb
git fetch origin
git log -4 --oneline --decorate
git rev-list --left-right --count origin/master...HEAD
gh pr view 2178 --json headRefOid,isDraft,mergeable,mergeStateStatus
gh pr checks 2178
gh pr checks 2176
```

### Browser and desktop tests

The owner requires headless Mac Chrome for routine browser acceptance. Set `PRIMAL_TEST_HEADFUL=0` or leave it unset.
Setting it to `1` opens visible windows. The earlier five-case visible run is historical evidence.
The separate guarded Mac proof ends before window creation or page input. No visible retry is authorized.
Keep desktop input off the owner's session. Use an approved isolated display for live desktop input.

```sh
export PRIMAL_TEST_HEADFUL=0
export PRIMAL_TEST_CHROMIUM_BIN="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
```

### Hosts and storage

| Location | Current state | Restart check |
| --- | --- | --- |
| Mac | The standalone Rust Gallery listens at `127.0.0.1:54682` for the owner's manual check. | Check the listener with `lsof -nP -iTCP:54682 -sTCP:LISTEN`. Keep it separate from acceptance tests. |
| Kiri | The isolated test display and viewer have stopped. The Kiri engine stays available. | Coordinate a dedicated display before any new guest run. |
| Mac power | Earlier evidence records launch service `local.ewe.awake.1797139764` running `caffeinate -dis` under process 86014. Screen lock settings stay unchanged. | Check `pmset -g assertions` before unattended runs. Process numbers can change. |
| Dark Tower | Linux shell access uses `dark-tower-ssh`. The test checkout and direct container certificates are missing. Windows results cover earlier code. | Verify the checkout revision and isolated display before Linux X11, Wayland and Windows tests. Keep certificate checks active. |
| Mobile | No live Gallery results exist for iOS or Android. Earlier Hello and Greeting runs use separate devices. | Reserve a simulator or emulator per worker. Record its identity, system version, delivery mode and captures. |
| Hosted checks | GitHub runs checks on each push. | Compare the tested revision with the pull request head. Record skipped checks separately. |

Use Kiri for local Mac containers. On the Mac, run these commands from the assigned worktree before Cargo.
Keep the worktree locks separate. Wait for Cargo locks. Leave the target configuration unchanged.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation-ui-platforms/cache
readlink target
readlink "$CARGO_HOME/registry"
readlink "$CARGO_HOME/git"
```

The target link points to `/Volumes/MacSSD/worktrees/foundation-ui-platforms/target`.
The registry and Git links point to their directories under `/Volumes/MacSSD/rust/cache`.

### Worker restart instructions

**Gallery owner** — `gallery_owner` works in `backends/foundation_ui_native/examples/ui_gallery` and `.workbenches/ewe_desktop_ui`.
Read the [browser guide](../../backends/foundation_ui_native/examples/ui_gallery/web/README.md) and the [desktop progress record](../ewe_desktop_ui/progress.md).
Preserve existing captures before another run. Give each run a separate evidence directory.
Start with the standalone host gap #2185. Coordinate shared browser changes with `browser_stack`.

```sh
bash ci/prepare-gallery-browser.sh
cargo test --locked --profile uat -p ui_gallery --test units
cargo test --locked --profile uat -p ui_gallery --features browser-tests --test gallery_spec -- --test-threads=1
```

**Browser support** works in `backends/foundation_browser` and `backends/foundation_inspect`.
Read the [inspection verification](../foundation_inspect/verification.md) and [coverage list](../foundation_inspect/coverage.md).
Use the Rust Foundation browser driver. The eight navigation cases pass in headless Chrome on the Mac.
See [inspection progress](../foundation_inspect/progress.md#gallery-browser-validation-on-pull-request-2178) for evidence and restart commands.

```sh
PRIMAL_TEST_HEADFUL=0 cargo test --locked -p foundation_browser --features browser-tests --test navigation -- --test-threads=1
PRIMAL_TEST_HEADFUL=0 cargo test --locked --profile uat -p ui_gallery --features browser-tests --test gallery_spec startup:: -- --test-threads=1
```

**Platform owner** works in `backends/foundation_db`, `backends/foundation_ui` and `backends/foundation_ui_native`.
Use the [browser Turso contract](../foundation_ui_platforms/checks/browser-turso/check.md) for database proof.
Desktop inspection lives in `backends/foundation_ui/src/gpui/inspection/`.
Shared native test fixtures live under `foundation_ui_native::infrastructure::testing`.
Repeat the [portable checks](../foundation_ui_platforms/checks/portable-components/check.md).
Use the [native test guide](../../backends/foundation_ui_native/docs/usage/testing.md) for live windows.

Commit `749a103ff` renames the Apple observer source package to `ewe_mobile_ios`.
The Rust package uses that name in `mobile/ios/Cargo.toml`. Its Rust entry point is `mobile/ios/cargo/src/lib.rs`.
Locked metadata checks pass for the workspace and 42 nested lockfiles. The macOS smoke test compiles the Swift observer and passes.
The old registry name is `ewe_apple_observer_sources`. The repository rename does not change existing registry releases.
Check the release order in the native test guide before publication. Keep the local inspection copy on the new package name.
Android uses Gradle modules in `mobile/android/settings.gradle.kts`. This directory has no matching Rust package to rename.
The macOS runner in `backends/foundation_ui/src/gpui/inspection/process.rs` compiles three embedded Swift files for window selection and capture.

### Earlier workers

The current roster has no active session for these five earlier roles. Their work continues in the same platform checkout.
Resume a role only when its check needs a separate reviewer. Give each reviewer the current revision and a specific question.

| Earlier role | Where to continue | Check to return |
| --- | --- | --- |
| `base_controls` | `backends/foundation_ui/src/shared/ui_base.rs` and the portable checks | Compare checkbox, range and toggle behavior with the web adapter. |
| `catalog` | [Story catalog](../foundation_ui_platforms/catalog.md) and [source map](../foundation_ui_platforms/source-map.md) | Match each story to its Base modules, components and host evidence. |
| `compare_boundaries` | [Runtime catalog][runtime-map] | Check dependency direction and keep platform dependencies out of the default core. |
| `compare_controls` | [Web control review](../foundation_ui_platforms/web-components.md) | Compare the shared behavior with each host control. Report missing keyboard and accessibility checks. |
| `decision_delivery` | [Platform handoff](../foundation_ui_platforms/handoff.md) and the pull request history | Check that approved decisions, source maps and verification records reach the same branch. |

## Work to resume

### Gallery and browser verification

Read the [Gallery story][gallery], [required architecture](../ewe_desktop_ui/WORKBENCH.md#required-foundation-architecture) and [browser plan](../ewe_desktop_ui/stories/03-browse-image-gallery/plans/01-show-and-browse-the-gallery.md#required-browser-implementation).

| Earlier check on macOS | Result | Evidence under `.gallery-acceptance.local/` |
| --- | --- | --- |
| Chromium | All 48 scenarios pass locally and all 48 pass with the server. Twelve technical checks bring the total to 108. | `gallery-final-108.log` |
| Dependency cleanup | The focused rerun passes 18 tests. The full run precedes cleanup. | `gallery-final-lock-smoke.log` |
| Native services | Ten tests pass. These exercise service logic. | [Desktop progress][progress] |
| Desktop image resources | One focused test passes. Known keys resolve and unknown keys fail. Live Gallery rendering remains unverified. | `gallery-native-image-test.log` |
| Captures | Ten new captures use a separate directory. The first migration run overwrote ten earlier browser captures. | `framework/browser/`. No originals surfaced in the local or MacMaster backup checks. |

The 108-test browser result precedes the Turso migration. The new standalone Rust host starts in both delivery modes.
The Turso adapter contract passes on macOS and in Kiri. It opens an earlier SQLite database and verifies browser restart.
The manual host serves both [Local](http://127.0.0.1:54682/?mode=local) and [Remote](http://127.0.0.1:54682/?mode=remote).

1. Retain standalone Gallery evidence for [#2185](https://github.com/ewe-studios/ewe_platform/issues/2185).
   The shared Turso adapter serializes access across tabs. Older open workers can still hold an exclusive file handle.
   Reload after the old worker unloads. The new startup screen reports the storage error and gives a Retry link.
   Headless Chrome verifies decoded pixels after image-center and source-badge clicks on both manual ports.
   The final-order deployment passes four focused cases on each port. Three two-order stress repeats pass.
   The final headless browser suite passes all 118 cases and 50 ten-position thumbnail sweeps.
   The log is `cargo-final-candidate/run.log` under the same evidence directory.
   Logs are in `.gallery-acceptance.local/turso-gallery/mac-headless/` under `manual-order-54682` and `manual-order-64085`.
   Normal reloads transfer the full Gallery and Turso modules. [Asset startup #2214](https://github.com/ewe-studios/ewe_platform/issues/2214)
   Review duplicate Local image validation during import. [Issue #2216](https://github.com/ewe-studios/ewe_platform/issues/2216)
   See [inspection progress](../foundation_inspect/progress.md#delivered-revisions-and-local-review).

2. Verify the desktop image change [#2181](https://github.com/ewe-studios/ewe_platform/issues/2181) in a live window. Keep input off the owner's desktop.
3. Connect private device images [#2189](https://github.com/ewe-studios/ewe_platform/issues/2189). Run all scenarios locally and remotely on each mobile platform.
4. Update the [scenario checker #2188](https://github.com/ewe-studios/ewe_platform/issues/2188) to distinguish host runs and technical checks. Complete the story lock record.

### Components and inspection

- The shared core owns checkbox, toggle group and range rules. The default build has no normal dependencies.
- `foundation_ui_components` preserves existing imports. Four portable and 60 web Rust tests pass. The compatibility documentation test passes.
- Both WebAssembly configurations pass. The browser suite passes 206 checks and skips one existing fixture. All 42 nested lockfile checks pass.
- Commit `8916f9510` moves desktop inspection. Commit `591ebd949` moves the shared native test fixtures.
- The [shared driver plan](../foundation_inspect/stories/01-capture-the-running-interface/plans/shared-driver.md) records the proposed input and inspection design.
- Live isolated Mac input and fresh Linux and Windows platform results remain open.
- Dark Tower still needs a test checkout. Direct container access lacks certificates. Use the verified shell route. Use Kiri for local Mac containers.

| Area | Verified scope | Remaining work |
| --- | --- | --- |
| [Components and Base][platform-catalog] | Eight stories cover 28 scenarios. The source map lists 81 Base modules and 86 Component modules. | Use the [nine feature plans][platform-work] and [evidence table][platform-evidence]. Stories 03 to 08 need implementation and host evidence. |
| Language | The extractor produces message tables in both locale files. The consumer checks source text against rendered operations. | Check mounted labels, focus, private values and the older receiver in local and server modes. |
| Choose | Chromium passes the server document and full frame switch check. | Run browser-local Rust, desktop and mobile input. Check assistive activation and speech. |
| [Inspection][inspection-coverage] | Two of 62 rules have partial implementations. The [verification record][inspection-proof] reports 25 acceptance passes and nine browser replay examples. | Track 60 remaining rules. Retain both iOS Hello reports for [#2164](https://github.com/ewe-studios/ewe_platform/issues/2164). |
| Hello and Greeting | All 76 files match the former renderer checkout. | Preserve [host evidence](#delivered-work-and-verification). Recheck affected scenarios after adapter changes. |

### Merged baseline

[Pull request 2086][pr] and [2123][followup-pr] merged at `855ad2c6c` and `89f1b1a30`.
[Components #2151](https://github.com/ewe-studios/ewe_platform/pull/2151) and [inspection #2166](https://github.com/ewe-studios/ewe_platform/pull/2166) merged at `5a206e2c5` and `4c3d0fb43`.
The [earlier planning failure](https://github.com/ewe-studios/ewe_platform/actions/runs/49050798342) concerns the guest lockfile. [Issue 2155](https://github.com/ewe-studios/ewe_platform/issues/2155) is closed.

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
| `hello-test-extraction` | `.gallery-acceptance.local/` holds the browser logs, captures and workflow patch. |
| `foundation-inspect` | `.inspection-verification.local/` holds 25 files, including the inspection capture and verification logs. |
| `android-device-host` and `fix-time-sources` | The main branch includes their device and clock work. Neither checkout has separate test evidence. |

Git ignores the local evidence. The first three rows also have links under `.artefacts/retired/<former checkout>/`.
The links point to the original MacMaster captures. Keep those destinations read-only.

## Resume on the Mac

1. Check the current branch and local changes before editing. Use the assigned checkout and its own Cargo home.
2. Read the [desktop goal][goal], [Hello][hello], [Greeting][greeting], [Gallery][gallery] and [inspection goal][inspect] for the relevant work.
3. Review the feature examples and existing evidence. Confirm the assignment with the coordinator.
4. Use Dark Tower for Linux and Windows by default. Keep desktop input off the owner's session.
   Use [Kiri](../../docs/build-storage.md#local-mac-containers) for local Mac containers. Never use OrbStack.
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

The [current issues](https://github.com/ewe-studios/ewe_platform/issues?q=is%3Aissue%20is%3Aopen%20sort%3Acreated-desc) from #2179 through #2192 remain open without GitHub assignees.
The worker assignments above apply within this project.

| Work | Status |
| --- | --- |
| Browser | Verify closure for file selection #2179 and the runtime fixture #2180. Track the unused authentication runtime #2182 separately. |
| Gallery | #2178 includes atomic publication #2186, dismissible failures #2187, missing resources #2190 and the shared executor #2191. Verify closure after merge. |
| Host coverage | Desktop #2181, headers #2185, scenario checks #2188 and mobile #2189 need the checks above. |
| Tooling | Track the clock guard #2183. Verify the local inspection lint fix #2184. Eight renderer findings block strict desktop lint #2192. |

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

The earlier inventory lists 59 issues. Recheck each issue before assignment. Entries group work by the user outcome. Reports need current evidence before assignment.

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

Continue in the `ui_gallery` package under `backends/foundation_ui_native/examples/ui_gallery`. Complete the Gallery lock record with the host evidence.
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
