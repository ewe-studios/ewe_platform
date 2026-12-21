# Explorer test inventory review

This review checks the [Explorer test correction plan](../../plans/component-explorer.md#correct-existing-tests-first) against source registrations.
The live acceptance source counts use revision `022780686`.
The [owned outcome run](owned-outcomes.md#verification-and-limits) records the committed Mac discovery.
A registration counts one runner entry. Several entries run a group of actions or observations inside one test.

## Explorer registration totals

| Target or feature | Entries | Source and boundary |
| --- | ---: | --- |
| `acceptance`, default Server feature | 51 | 50 ignored Chromium cases and one registration-table check. The [browser language migration](browser-language.md) records 15 Local and 17 signed Server browser cases. |
| `acceptance`, add `overlap-acceptance` | 6 | Two [Server Chromium tests][overlap], one [Local Chromium test][local-overlap] and three [native service fixture entries][native-overlap]. The three browser tests and one fixture server use the ignore attribute. |
| `acceptance`, add `android-acceptance` | 15 | The [Android macro][android] registers seven cases per mode and one case table check. The 14 device entries use the ignore attribute by default. |
| Apple mobile | 10 | [XCTest methods][apple] register two language batches, two keyboard, two VoiceOver and four held or unfocused reply checks. Each language batch runs seven named cases. |
| `desktop_acceptance` | One executable | The [Cargo target][explorer-cargo] has `harness = false` and `test = false`. The [desktop runner][desktop-runner] calls the Local and Server sequences. |
| `controls_spec`, enable `desktop-acceptance` | 114 | Seven [control specifications][shared-controls] register 57 Local and 57 signed Server entries. See the [signed desktop table](acceptance.md#shared-desktop-control-cases). |
| `desktop_headless`, enable `desktop-headless-acceptance` | 3,480 | The [suite root][headless-root] registers simulated acceptance, frame, renderer and service checks. The [headless inventory](headless.md#mac-discovery-and-job-budget) records Mac discovery. |
| `integration`, default Server feature | 47 | At `7475ca071`, the [integration root][integration-root] registers tests in 21 files. The [Server session module][sessions] contributes 13 default entries. |
| `integration`, add `desktop` | 2 | One signed Switch state check and one workspace tab decoder check. The test source has 49 entries across both features. |

The default Chromium total contains 32 language, four catalog and two entries per remaining workflow module.
The [acceptance inventory](acceptance.md) links these workflows and their host boundaries.
Some Chromium groups run several scenarios inside each Local or Server entry.
The Apple runner can select one language batch at a time. Its named language cases run inside that batch.
Android gives the runner a separate entry for each named device case and mode.
The native service fixture checks provide transport evidence. Native focus and input need a separate device run.

The Mac suite registers 1,607 simulated desktop acceptance cases and 71 owned action-frame cases per delivery mode.
A further 124 checks cover renderer, fixture, service and frame replay behavior.
The 2,904-entry baseline contains 48 original Sample Route and Settings and Forms tests.
The [Sample Route](sample-routes.md) and [Settings and Forms](settings-forms.md) migrations replace those tests.
The 217 entries in the original headless inventory are the baseline before migration.

## Foundation library registration totals

| Cargo target | Entries | Boundary |
| --- | ---: | --- |
| `units` | 2 | [Input formatting][units] covers signed decimals and partial code groups. |
| `ui_base` | 42 | [Shared tests][shared] cover state, components and layout across 14 registered files. |
| `components_tests` | 53 | [Component tests][components] cover generated markup and component behavior. |
| `behaviour_matrix_tests` | 3 | [Behavior matrix tests][matrix] cover behavior options, calls and named anchors. |
| `gpui_inspection` | 6 | [Desktop inspection][inspection] covers observation decoding, geometry and captured pixels. Cargo requires `gpui-inspection`. |

The [Foundation test manifest][foundation-cargo] defines the five targets.
The [integration inventory](integration.md#foundation-shared-and-component-tests) maps the test boundaries to component stories.
The [continuous integration registration][ci] lists the three dedicated desktop targets and their features.

## Mac host prerequisites

- The dedicated Ewe Component Explorer simulator already runs iOS 27.0. It has the Local app, Server app and XCTest runner installed.
  Xcode 27.2 (27B52) provides Swift 6.4.2. Use its full path because the default selector points to Command Line Tools.
  The [Apple test guide][apple-guide] gives the loopback and application settings.
- The mise Android development kit has Android Debug Bridge (adb) 37.0.3, the emulator, Android 36 and Android 37.2 build files.
  The runner requires a matching dedicated emulator name and serial. It also needs both application packages installed.
  Android emulator execution remains open. The [Android guide][android-guide] lists Java 17. This Mac has Java 25 through mise.
- The [continuous integration registration][ci] lists the Rust desktop targets. The Apple and Android device checks use their dedicated runners.

## Evidence still open

- The Apple and Android registrations primarily cover Story 01. Chromium also covers a limited set of component workflows.
- Foundation markup checks and frame tests provide source and protocol evidence. Real browser and device interaction need platform runs.
- The migrated headless checks use a simulated desktop and an in-process Server. The live driver and signed Server use separate fixtures.
- Compare overlap at the observation level. For example, the visible Switch count and stale request rejection exercise different behavior.
- Catalog search, category state and return navigation belong to the [Explorer plan](../../plans/component-explorer.md#structure).
  [Story 108](../../stories/108-shell/STORY.md) owns the market boards and quote feeds.
- The records for individual cases give the available test results. Live hosts, assistive technology and Kit images need their own evidence.

[explorer-cargo]: ../../../../backends/foundation_ui/examples/component_explorer/Cargo.toml
[acceptance-root]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/mod.rs
[overlap]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/overlap.rs
[local-overlap]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/local_overlap.rs
[native-overlap]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/native_server_overlap.rs
[android]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/android.rs
[apple]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/ios/LanguageUITests.swift
[desktop-runner]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/desktop/runner.rs
[shared-controls]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/mod.rs
[headless-root]: ../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/mod.rs
[integration-root]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/mod.rs
[sessions]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/server_sessions.rs
[foundation-cargo]: ../../../../backends/foundation_ui/Cargo.toml
[units]: ../../../../backends/foundation_ui/tests/units/input/mod.rs
[shared]: ../../../../backends/foundation_ui/tests/shared/mod.rs
[components]: ../../../../backends/foundation_ui/tests/components_tests.rs
[matrix]: ../../../../backends/foundation_ui/tests/behaviour_matrix_tests.rs
[inspection]: ../../../../backends/foundation_ui/tests/gpui_inspection/mod.rs
[ci]: ../../../../ci/packages.toml

[apple-guide]: ../../../../backends/foundation_ui/examples/component_explorer/ios/README.md#check-the-language-examples
[android-guide]: ../../../../backends/foundation_ui/examples/component_explorer/android/README.md
