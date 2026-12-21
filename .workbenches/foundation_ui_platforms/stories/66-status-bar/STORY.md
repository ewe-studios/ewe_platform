# StatusBar

## Context

I use the component explorer to learn how StatusBar works.

## Product goals

- Read status and use the commands at the bottom of a view.
- Make this result observable. The editor values remain readable and the alignment example keeps distinct regions.

## Owner's outcome

As an application user, I want to read status and use the commands at the bottom of a view.

<!-- story-kit-preview-start -->
[![Light theme. Editor, Application, Alignment](../../design/explorer-review/reference/light/71-statusbar.jpg)](../../design/explorer-review/reference/light/71-statusbar.jpg)

Light theme. Editor, Application, Alignment. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

Editor displays Ln 12, Col 34 and Rust.

## Behaviours

- Each of four Editor commands and the notification button sends one matching notice.
- Connected, Syncing… at 45 percent and All changes saved remain visible together.
- The middle follows its neighbors. It starts alone or with Right, ends with Left and centers between both.
- The main branch and UTF-8 appear in their assigned regions.

## Examples

### Narratives

1. Editor displays Ln 12, Col 34 and Rust.
2. Inspect Editor, Application and five Alignment rows.
3. The editor values remain readable and the alignment example keeps distinct regions.

### Activities

- Check the main interaction from the explorer.
- Static status text does not dispatch an action.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- StatusBar groups the state used in the example. The five commands leave all status values unchanged.

## End

The editor values remain readable and the alignment example keeps distinct regions.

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
