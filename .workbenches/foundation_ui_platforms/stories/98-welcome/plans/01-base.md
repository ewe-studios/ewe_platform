# Welcome plan — Base

[Story](../STORY.md) · [Feature](../features/01-base.md) · [Source index](../research/01-source.md)

The [20 December approval](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers the audited Kit components. Verification remains separate.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B1. Start with this condition. The introduction is open. I open Introduction again. Confirm that one introduction stays open.
- B2. Start with this condition. One Introduction panel is already open. I return to the same panel. Confirm that no duplicate page appears.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Keep the input rules independent of the theme. Expose the observed result through the public component contract.
3. Enforce this rule. One introduction serves repeated requests.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The headless behavior owns the result without drawing it. The caller owns the source values.
Use `backends/foundation_ui/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Compare the returned values and the original input after each action.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Observe the result without a window or theme.

[Source index](../research/01-source.md)

## Introduction checks

Request Introduction twice. Return from the gallery. Count one document and reject a second copy of the opening sentence.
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

1. Open a visible gallery card and focus the sidebar search.
2. Filter the list. Resize from 841 points to 840 points and then widen the window.
3. Check the hidden search and row separately. Neither can accept focus. Back receives focus.
4. Check the query, selected row and heading after widening. Return to the original card with Enter.
5. Repeat at 640 and 390 points. The hidden sidebar reserves no space for a divider.

Keep the existing search policy and compact threshold. This change does not replace the Introduction article.
