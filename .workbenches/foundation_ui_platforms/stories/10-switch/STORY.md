# Switch

## Context

I use Switch in an application to turn a setting on or off.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Switch to turn a setting on or off.

## Owner's outcome

I can turn a setting on or off on each supported device.

<!-- story-kit-preview-start -->
[![Light theme. Default, Long labels, Disabled, Color](../../design/explorer-review/reference/light/73-switch.jpg)](../../design/explorer-review/reference/light/73-switch.jpg)

Light theme. Default, Long labels, Disabled, Color. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Switch control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. A labeled switch is off and enabled.
2. I activate it once.
3. I observe that the setting changes to on and emits one change.

#### Activities

- I activate it once.
- I confirm that the setting changes to on and emits one change.

### Example 2

#### Narratives

1. Airplane mode is disabled and on.
2. I click its label.
3. I observe that Airplane mode stays on and emits no change.

#### Activities

- I click its label.
- I confirm that Airplane mode stays on and emits no change.

### Example 3

#### Narratives

1. Product updates starts on and Security alerts starts off.
2. I turn Product updates off.
3. Both switches are off. The application accepts one change.

#### Activities

- Check that only the Product updates thumb moves left.

### Example 4

#### Narratives

1. Both settings are off. Security alerts has focus.
2. I press Space.
3. Security alerts turns on and keeps focus. Product updates stays off.

#### Activities

- Check that only the Security alerts thumb moves right.

### Example 5

#### Narratives

1. Product updates is off. Security alerts is on. The open menu marks Medium.
2. I choose Small.
3. The caption changes to “Size: Small”. Both settings keep their values.

#### Activities

- Compare [the four sections](checks/04-acceptance/visuals.md) in light and dark themes.
- Activate each available setting separately. Verify one change per action.
- Try all four unavailable settings. Verify zero changes.
- Repeat the [sixteen examples](features/03-story.md#scenarios) in both delivery modes.

## Entities and aggregates

- Switch holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see each selected value. All unavailable settings stay on.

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

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
