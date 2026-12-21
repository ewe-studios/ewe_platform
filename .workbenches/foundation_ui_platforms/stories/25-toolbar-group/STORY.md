# Toolbar Group

## Context

I use Toolbar Group in an application to find related toolbar actions together.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Toolbar Group to find related toolbar actions together.

## Owner's outcome

I can find related toolbar actions together on each supported device.

<!-- story-kit-preview-start -->
[![toolbar group in the Kit gallery, 81-toolbar with light theme](../../design/explorer-review/reference/light/81-toolbar.jpg)](../../design/explorer-review/reference/light/81-toolbar.jpg)

toolbar group in the Kit gallery, 81-toolbar with light theme. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Toolbar Group control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. Formatting contains Bold and Italic and both are clear.
2. I activate Italic.
3. I observe that Italic becomes pressed and Bold stays clear.

#### Activities

- I activate Italic.
- I confirm that Italic becomes pressed and Bold stays clear.

### Example 2

#### Narratives

1. Bold and Italic are both pressed in Formatting.
2. I clear Bold.
3. I observe that Italic remains pressed in Formatting.

#### Activities

- I clear Bold.
- I confirm that Italic remains pressed in Formatting.

## Entities and aggregates

- ToolbarGroup holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that Italic remains pressed in Formatting.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | [Coverage](checks/01-coverage/check.md) | during-writing | Check records and source links. |

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

I own my input choices. The control reports the result.
The host owns device input. The gallery owns its route and fixture.
See the [source evidence](research/01-source.md).

- [Related gallery story](../24-toolbar/STORY.md)
