# GroupBox

## Context

I use the component explorer to learn how GroupBox works.

## Product goals

I compare five groups and change one setting without changing another group.

## Owner's outcome

As an application user, I can tell which choices belong together, even when two switches share a label.

<!-- story-kit-preview-start -->
[![Light theme. Default, Filled, Outlined, Without Title, Custom Style](../../design/explorer-review/reference/light/32-groupbox.jpg)](../../design/explorer-review/reference/light/32-groupbox.jpg)

Light theme. Default, Filled, Outlined, Without Title, Custom Style. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

Open GroupBox. All three email choices start clear. Both profile switches start on.
Private contributions starts off. Appearance starts at System.

## Behaviours

- Each checkbox and switch changes independently.
- Appearance selects one option. It does not set the gallery theme.
- Neither save button changes the settings, opens a dialog or confirms a save.

## Examples

### Narratives

1. Select Product updates and press Save preferences. Only Product updates stays checked.
2. Enable private contributions. Turn off the untitled profile switch. The Filled profile switch stays on.
3. Select Dark. Select System with the keyboard. The email choices stay unchanged.

### Activities

Compare Default, Filled, Outlined, Without Title and Custom Style in order.
Read the Filled footer. Compare the untitled outline with the custom title and inset border.

## Entities and aggregates

The story owns three email values, three switch values and one appearance selection.
The group supplies an optional title, a content area and an optional footer.

## End

The controls show my choices. The headings, footer and custom explanation stay in place.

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
