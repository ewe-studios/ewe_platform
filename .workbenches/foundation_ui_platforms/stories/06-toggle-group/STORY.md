# Toggle Group

## Context

I use Toggle Group in an application to choose one period or several formats.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Toggle Group to choose one period or several formats.

## Owner's outcome

I can choose one period or several formats on each supported device.

<!-- story-kit-preview-start -->
[![toggle group in the Kit gallery, 80-toggle with light theme](../../design/explorer-review/reference/light/80-toggle.jpg)](../../design/explorer-review/reference/light/80-toggle.jpg)

toggle group in the Kit gallery, 80-toggle with light theme. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Toggle Group control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. Week is pressed in the period group.
2. I activate Day.
3. I observe that Day alone is pressed.

#### Activities

- I activate Day.
- I confirm that Day alone is pressed.

### Example 2

#### Narratives

1. Month is pressed in the Single selection example.
2. I activate Month again.
3. I observe that the period group ends with no selection and the density choice is unchanged.

#### Activities

- I activate Month again.
- I confirm that the period group ends with no selection and the density choice is unchanged.

## Entities and aggregates

- ToggleGroup holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that the period group ends with no selection and the density choice is unchanged.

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

- [Related gallery story](../05-toggle/STORY.md)
