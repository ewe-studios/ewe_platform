# Button

## Context

I use Button to start an action once. I compare its states in the Kit gallery.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Button to save a change once.

## Owner's outcome

I can save a change once on each supported device.
In the gallery, I can compare the same Button examples in both delivery modes.

<!-- story-kit-preview-start -->
[![Kit icon-only commands below the selection group](../../design/explorer-review/reference/light/10-button-page2.jpg)](../../design/explorer-review/reference/light/10-button-page2.jpg)

Kit icon-only commands below the selection group. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Button control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. Save already accepted one activation and is still busy.
2. I attempt to activate Save again.
3. I observe that the action count is one and the second activation is rejected.

#### Activities

- I attempt to activate Save again.
- I confirm that the action count is one and the second activation is rejected.

### Example 2

#### Narratives

1. I open Button at Size: Medium. I enable Loading in Options.
2. I try to activate Press me twice.
3. I observe that Press me keeps its loading indicator and rejects both attempts.

#### Activities

- I try to activate Press me twice.
- I confirm that Press me keeps its loading indicator and rejects both attempts.

### Example 3

#### Narratives

1. I choose Compact in Selection group.
2. I choose Selected. Only Selected remains active.
3. I enable Multiple selection and choose Compact again. Both settings stay active.

#### Activities

- I compare each choice with its check in Options.
- I compare the [gallery examples](features/03-story.md#scenarios) with the [Kit captures](research/01-source.md#reference-images).

## Entities and aggregates

- Button holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I can distinguish active, disabled, loading and selected buttons. I can change one setting or combine several settings.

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
- [ButtonGroup](../03-button-group/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.

## Kit captures

- [Light top](../../design/explorer-review/reference/light/10-button.jpg)
- [Light continuation](../../design/explorer-review/reference/light/10-button-page2.jpg)
- [Dark top](../../design/explorer-review/reference/dark/10-button.jpg)
