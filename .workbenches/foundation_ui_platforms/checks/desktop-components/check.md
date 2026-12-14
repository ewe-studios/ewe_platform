---
id: desktop-components
trigger: workbench
scope: Public desktop component acceptance
---

# Desktop component acceptance

The three component tables cover the 84 unique desktop reference entries.
Each table records the behavior checked for its entries and any open gaps.

| Reference entries | Evidence table |
| --- | --- |
| 20 Settings and Forms controls | [Settings and Forms](../desktop-settings-forms-controls/progress.md) |
| 34 Dialogs, Messages, Collections, and Forms controls | [Dialogs, Messages, Collections, and Forms](../desktop-public-dialogs-messages-collections/progress.md) |
| 30 Visuals, Language, Navigation, and Menu controls | [Visuals, Language, Navigation, and Menus](../visual-components/progress.md) |

## Commands

Use the configured Cargo cache and target on each host. The test profile is `uat`.

```sh
env -u DISPLAY -u WAYLAND_DISPLAY cargo test --locked --offline --profile uat \
  -p foundation_ui_native --features desktop-headless-tests \
  --test desktop_language --test desktop_visual_components --test integration \
  --no-fail-fast
```

## Baseline results before the simulated host cases

Tested code revision `226b1123cd26f575e8e93291d04105555a1ac2cf`.

| Host | Desktop Language | Desktop Visual Components | Native Integration | Failed | Ignored |
| --- | ---: | ---: | ---: | ---: | ---: |
| macOS on Apple Silicon | 41 | 32 | 31 | 0 | 0 |
| Linux on Dark Tower | 41 | 32 | 31 | 0 | 0 |
| GitHub-hosted Windows | 41 | 32 | 31 | 0 | 0 |

The isolated Linux fixture verifies the 103-file baseline overlay and the 17-file follow-up overlay.
The headless targets pass 104 tests on each host.

The package-scoped Windows run uses signed revision `08cea196523df0a0e36204417ea6a4ff82840608`.
That revision has the same tested code and adds this verification record.
The existing hosted suites also pass two Hello, four Greeting, and three Inspection tests.
[Windows job](https://github.com/ewe-studios/ewe_platform/actions/runs/49343442867/job/151849233969)

## Windows lock repair follow-up

On 15 December 2026, the package-scoped Windows job passes all 119 headless tests at signed revision
`4a6f8b65eb4e92bf8dea7b438d80a6baf2fd3ff4`.
Desktop Language passes 46, Desktop Visual Components passes 34, and Native Integration passes 39.
No headless tests are ignored. The hosted job also passes two Hello, four Greeting, and three Inspection tests.
[Windows job](https://github.com/ewe-studios/ewe_platform/actions/runs/49353516204/job/151910444455)

## Supporting checks

- macOS passes 30 public component tests, including the three Slider gesture tests.
- The native theme suite passes six tests, including compatibility for the static utility map.
- The wire and vocabulary suite passes 99 tests. The generated file drift check passes.
- The continuous integration (CI) package plan registers all three native targets in its existing desktop phase.

## Joint desktop acceptance for vocabulary 18

Tested signed revision `7af58d991678ea7ba37040cdca76776f703b14ac` on 15 December 2026.

macOS and Dark Tower Linux each pass 132 headless tests with none ignored.

| Target | macOS | Dark Tower Linux |
| --- | ---: | ---: |
| Desktop Language | 50 | 50 |
| Desktop Visual Components | 43 | 43 |
| Native Integration | 39 | 39 |

The public component suite passes 41 tests. The wire suite passes 104 tests. Generated binding checks pass.
See the [archive and scoped Windows retry record](../desktop-otp-popup-viewport/progress.md#joint-desktop-acceptance).

## Follow-up checks

On 15 December 2026, macOS and Dark Tower each pass 51 desktop language tests at signed revision
`2bafb26be77662cf5197f14587be772711d2bd51`.
See the [DatePicker keyboard check](../desktop-date-picker/progress.md).

The desktop headless suite verifies named focus reveal, named popup placement, and automatic verification-code submission.
The virtual list headless check verifies range requests and row offset retention.
See the [desktop verification codes, popups, and viewport results](../desktop-otp-popup-viewport/progress.md).

## Combined input and navigation follow-ups

On 15 December 2026, macOS and Dark Tower Linux each pass 146 tests.
Desktop Language passes 53, Desktop Visual Components passes 54, and Native Integration passes 39.
No tests are ignored. Linux verifies the 25 source and fixture paths against the archive manifest.
The archive digest is `44bcea7d7213a2cac035772c3ba0686b48918f7d108db5542e893826cd1f081a`.

See the [form keyboard results](../desktop-form-keyboard/progress.md) and
the [navigation focus results](../desktop-navigation-focus/progress.md).
The visual suite also verifies the same named Icon action on vocabulary 17 and 18.

## Windows input and navigation follow-up

On 15 December 2026, the package-scoped hosted Windows job tests signed revision
`6599e2052e2a4d8244fb127bb6a9b184debe637a`.
Desktop Language passes 53, Desktop Visual Components passes 54, and Native Integration passes 39.
No tests are ignored. Hello passes two, Greeting passes four, and Inspection passes three.

The overall job fails in the default, `app`, `tasks`, and `android-device-host,tasks` runs.
Each run reports compiler error E0599 in the TimeField segment label action.
The allocation-only build has no `ToOwned` trait in its prelude.
[Windows job](https://github.com/ewe-studios/ewe_platform/actions/runs/49362172339/job/151932696794)
[Issue #2392](https://github.com/ewe-studios/ewe_platform/issues/2392)

## Editor, collection, and decoration follow-ups

On 15 December 2026, the same simulated desktop command passes 159 tests on macOS and Dark Tower Linux.
Desktop Language passes 62, Desktop Visual Components passes 58, and Native Integration passes 39.
No tests are ignored. Linux verifies the 18 source paths against the archive manifest.
The archive digest is `7e902fef6a4c8e142a8ba0314b6c1478c0c7ce891df08fb155315d387c112d1d`.

See the [editor results](../desktop-editor-input/progress.md), [collection results](../desktop-collection-input/progress.md),
and [visual components results](../visual-components/progress.md).

## Windows catalog package verification

On 15 December 2026, the package-scoped Windows job passes signed revision
`137c69151820cee3183c34bfea8f9f348a255006`.
Desktop Language passes 81, Desktop Visual Components passes 67, and Native Integration passes 43.
No tests are ignored in these three targets.
Hello passes two, Greeting passes four, and Inspection passes three.
The [four package configurations](../desktop-alloc-build/progress.md) pass after the TimeField build repair.

[Windows job](https://github.com/ewe-studios/ewe_platform/actions/runs/49377613660/job/151970797788)

## Open gaps

- Desktop live-region metadata has headless checks. Assistive speech needs an independent host result. [Issue #2354](https://github.com/ewe-studios/ewe_platform/issues/2354)
- Each component table lists the additional presentation and interaction variants that still need checks.
