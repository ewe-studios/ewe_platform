# Resizable

## Context

I use the component explorer to learn how Resizable works.

## Product goals

- Resize adjacent areas while keeping both usable.
- Make this result observable. The left pane returns to 200 pixels.

## Owner's outcome

As an application user, I want to resize adjacent areas while keeping both usable.

<!-- story-kit-preview-start -->
[![Light theme. Nested Panels, Growing Panel](../../design/explorer-review/reference/light/57-resizable.jpg)](../../design/explorer-review/reference/light/57-resizable.jpg)

Light theme. Nested Panels, Growing Panel. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

Open Nested Panels, Growing Panel, Flex Behavior and Programmatic Resize in order.
Both outer panes in Programmatic Resize start at 200 pixels.
Choose “Compact left → 100” to prepare the reset example.

## Behaviours

- The base fixture stops at 100 pixels. Nested Left stops at 120 and 300. Left 2 stops at 200 and 400.
- The left pane grows and the right pane shrinks.

## Examples

### Narratives

1. Choose “Compact left → 100” in Programmatic Resize.
2. Choose “Reset left → 200”.
3. The left pane returns to 200 pixels.

### Activities

- Drag Bottom above 150 pixels. Compare hiding Left with fixed and growing sides.
- Compact and reset each outer pane. Check the [observed right pane minimum](research/01-source.md#right-pane-minimum).
- Check that resizing the left pane preserves all three pane names.

## Entities and aggregates

- Each example owns its pane sizes. Flex Behavior also tracks visibility and growth.
- The separate base fixture checks minimum size. Two panes start at 200 pixels and the first has a 100 pixel minimum.

## End

The left pane returns to 200 pixels.

## Checks

- [Coverage check](checks/01-coverage/check.md)
- [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The [workbench goal](../../GOAL.md) defines the user outcome.
The linked source defines the reference behavior. The plans remain proposed.

| Feature | Proposed plan |
| --- | --- |
| [Base](features/01-base.md) | [Plan](plans/01-base.md) |
| [Styled component](features/02-styled-component.md) | [Plan](plans/02-styled-component.md) |
| [Story](features/03-story.md) | [Plan](plans/03-story.md) |

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
