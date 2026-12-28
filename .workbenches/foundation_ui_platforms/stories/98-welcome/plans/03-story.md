# Welcome plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

The [20 December approval](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers the audited Kit components. Verification remains separate.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The gallery lists Introduction. I open Introduction. Confirm that the panel title reads Introduction.
- B5. Start with this condition. The introduction extends beyond the visible area. I scroll down the introduction. Confirm that I can select a new passage without opening another panel.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. The Welcome route opens Introduction directly.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Run each [named check](../features/03-story.md#named-acceptance-checks). Keep a separate observation and capture for every row.

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Kit registers `WelcomeStory` for this panel. Check the scrollable project introduction without a zoom button. Select text near the end.

[Kit visual references](../research/01-source.md#reference-images)

## Introduction checks

Check all 12 cases in Local and signed Server modes. Enter the Welcome route once. Reject a second open step, reset and zoom.
Use the [original Kit captures and section measurements](../checks/04-acceptance/visuals.md).
Follow the [gallery cases](../features/03-story.md#scenarios) and record failures separately for each delivery mode.

## Shared sidebar audit for issue 2817

[Gallery navigation](../features/03-story.md#gallery-navigation-and-search) · [Issue 2817](https://github.com/ewe-studios/ewe_platform/issues/2817) · [Kit audit](../../../checks/explorer-coverage/kit-audit.md)

Compare [Introduction](../../../design/explorer-review/reference/light/01-introduction.jpg) and [scrolled Introduction](../../../design/explorer-review/reference/light/01-introduction-page2.jpg).
Compare [Combobox](../../../design/explorer-review/reference/light/18-combobox.jpg) and [scrolled Combobox](../../../design/explorer-review/reference/light/18-combobox-page2.jpg).
At 1141 × 1399, the [Kit sidebar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L343-L352) includes the divider in its 255 pixels.
The rule occupies x 254. The white pane starts at x 255. Heading ink begins at x 272.
The current Explorer uses a 232-point column and a 24-point gap.
It starts the pane at x 256. The shared header and gallery styles add 15 points on the left.
The existing Combobox check subtracts 255 without measuring the actual pane. It can miss a one-point error.

Use separate Local and in-process Server cases in the ordinary desktop test module.
Each scenario calls named steps. The driver captures the live rail, rule, pane, header and frame edges.
Given and When save typed observations. Then reads only the saved observations.

1. Demonstrate that the original Combobox check passes despite a measured 15-point left gutter.
2. Check the live pane origin and both actual gutters separately. Expect 255, 16 and 16.
3. Check the painted divider at x 254 and the 886-point pane width. The main pane must touch the rail.
4. Keep the first frame at x 271–1124 and y 203–268. Keep its trigger centered at x 558–837.
5. Scroll 1,233 points. Keep the heading fixed. The Badges frame starts at y 226.
6. Repeat the [compact focus checks](01-base.md#shared-sidebar-audit-for-issue-2817). Check the actual gutters while the rail is hidden.
7. Replace the shared gap with one rail that includes its rule. Use 16-point shared left and right padding.
8. Repeat the failing cases and the existing layout and navigation checks. Compare the [Combobox measurements](../../16-combobox/checks/04-acceptance/visuals.md).

[Issue 2815](https://github.com/ewe-studios/ewe_platform/issues/2815) adds the selected page name below the scrolling pane.
Check its fixed position separately when both changes are present.
