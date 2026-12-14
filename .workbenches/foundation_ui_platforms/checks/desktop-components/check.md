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
  -p foundation_ui_native --features desktop \
  --test desktop_language --test desktop_visual_components --test integration \
  --no-fail-fast -- --include-ignored --test-threads=2
```

## Results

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

## Supporting checks

- macOS passes 30 public component tests, including the three Slider gesture tests.
- The native theme suite passes six tests, including compatibility for the static utility map.
- The wire and vocabulary suite passes 99 tests. The generated file drift check passes.
- The continuous integration (CI) package plan registers all three native targets in its existing desktop phase.

## Open gaps

- Named viewport linkage and physical keyboard focus reveal need host tests. [Viewport issue #2356](https://github.com/ewe-studios/ewe_platform/issues/2356) · [Focus reveal issue #2355](https://github.com/ewe-studios/ewe_platform/issues/2355)
- Popovers and hints need viewport placement relative to their opener. [Issue #2357](https://github.com/ewe-studios/ewe_platform/issues/2357)
- Automatic verification-code completion needs a desktop input check. [Issue #2358](https://github.com/ewe-studios/ewe_platform/issues/2358)
- Desktop live-region metadata has headless checks. Assistive speech needs an independent host result. [Issue #2354](https://github.com/ewe-studios/ewe_platform/issues/2354)
- Each component table lists the presentation and interaction variants that still need checks.
