# Collapsible gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/16-collapsible.jpg)

[Visual comparisons](visuals.md) cover the five photographed sections and the [two lower examples](../../../../design/explorer-review/reference/states/kit-collapsible.png).
## Desktop checks for issue [2729](https://github.com/ewe-studios/ewe_platform/issues/2729)

The [coverage table](coverage.tsv) maps each scenario to a method in the [specification](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collapsible/spec.rs).
The gallery block contains 29 cases. The previous count of 28 omitted restoring Profile with the child folder open.
Add three supporting cases, two base cases and one styled case. This gives 35 cases in each mode.

The desktop starts at 1141 × 1399 logical pixels. It uses platform text and the normal component gallery.
The driver reveals each target before clicking it. It measures frame positions from Basic and checks pointer paint in each theme.
The action steps save observations. The outcome steps compare the saved values with the feature and visual checks.

### Local and in-process server results

The first opening check failed in both modes. The detail showed Workspace and omitted Order #4189.
The corrected detail shows seven sections. The Workspace preview keeps Reset and both nested controls.
The final run covers 70 story checks, 16 preview checks and two route checks. Each route check runs both modes.
The run is in progress.
The focused checks use the desktop_headless target with desktop-headless-acceptance and the uat profile.
Strict Clippy and formatting checks pass for the changed Rust files.

### Manual checks

Compare both themes with the [visual instructions](visuals.md). Inspect tooltip placement, font rendering, icon strokes, clipping and the hover edges.
The simulated desktop checks cannot establish final pixel agreement. No manual window capture forms part of this result.
## Desktop checks for issue [2729](https://github.com/ewe-studios/ewe_platform/issues/2729)

The [coverage table](coverage.tsv) maps each scenario to a method in the [specification](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/collapsible/spec.rs).
The gallery block contains 29 cases. The previous count of 28 omitted restoring Profile with the child folder open.
Add three supporting cases, two base cases and one styled case. This gives 35 cases in each mode.

The desktop starts at 1141 × 1399 logical pixels. It uses platform text and the normal component gallery.
The driver reveals each target before clicking it. It measures frame positions from Basic and checks pointer paint in each theme.
The action steps save observations. The outcome steps compare the saved values with the feature and visual checks.

### Local and in-process server results

The first opening check failed in both modes. The detail showed Workspace and omitted Order #4189.
The corrected detail shows seven sections. The Workspace preview keeps Reset and both nested controls.
The [results](results.tsv) include 70 story checks, 16 preview checks and two route checks.
Each route check runs both modes. All 88 checks pass on macOS with no ignored cases.
The full step check for [issue 2843](https://github.com/ewe-studios/ewe_platform/issues/2843) identified early results in 14 scenario bodies.
Those cases now show the opening action before the initial result. All 35 scenario bodies pass the step order check.
The results retain 60 unchanged registrations and replace the 28 affected results with fresh runs.
The focused checks use the desktop_headless target with desktop-headless-acceptance and the uat profile.
Strict Clippy and formatting checks pass for the changed Rust files.

### Manual checks

Compare both themes with the [visual instructions](visuals.md). Inspect tooltip placement, font rendering, icon strokes, clipping and the hover edges.
The simulated desktop checks cannot establish final pixel agreement. No manual window capture forms part of this result.
