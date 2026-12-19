# RevealTabFocus

## Context

I use the component explorer to learn how RevealTabFocus works.

## Product goals

- See the field that gets keyboard focus in a nested form.
- Make this result observable. Field 9 receives focus and appears in the inner viewport.

## Owner's outcome

As an application user, I want to see the field that gets keyboard focus in a nested form.

<!-- story-kit-preview-start -->
[![Light theme. Nested scroll areas](../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)](../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)

Light theme. Nested scroll areas. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

Open Reveal Tab Focus. Click Field 1 in Nested scroll areas.

## Behaviours

- Field 5 has focus and both clipping regions expose it.
- Field 8 appears with focus inside both scroll areas.

## Examples

### Narratives

1. Field 10 has focus inside Nested scroll areas.
2. Press Shift+Tab.
3. Field 9 receives focus and appears in the inner viewport.

### Activities

- Press Tab through all 14 fields. Press Shift+Tab back to Field 1.
- Scroll Fields 5 through 10 without moving the inner frame.
- Check that scrolling to reveal a field preserves its value.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- Fields 1–4 and 11–14 belong to the outer form. Fields 5–10 share an inner scroll area.
- Each field owns a separate draft. An empty draft shows Value followed by its field number.

## End

Field 9 receives focus and appears in the inner viewport.

## Checks

- [Coverage check](checks/01-coverage/check.md)
- [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The [workbench goal](../../GOAL.md) defines the user outcome.
The linked source defines the reference behavior. The revised plans await review. Product work remains paused.

| Feature | Proposed plan |
| --- | --- |
| [Base](features/01-base.md) | [Plan](plans/01-base.md) |
| [Styled component](features/02-styled-component.md) | [Plan](plans/02-styled-component.md) |
| [Story](features/03-story.md) | [Plan](plans/03-story.md) |

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
