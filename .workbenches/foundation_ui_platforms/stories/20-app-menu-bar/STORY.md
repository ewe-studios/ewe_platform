# App Menu Bar

## Context

I use App Menu Bar in an application to move between top-level application menus.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use App Menu Bar to move between top-level application menus.

## Owner's outcome

I can move between top-level application menus on each supported device.

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Start

I open the application and find the App Menu Bar control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. File and Edit menus exist and File is open.
2. I move right once.
3. I observe that Edit opens and File closes.

#### Activities

- I move right once.
- I confirm that Edit opens and File closes.

### Example 2

#### Narratives

1. The shared application menu bar has Edit open.
2. I press Escape.
3. I observe that Edit closes and no item action runs.

#### Activities

- I press Escape.
- I confirm that Edit closes and no item action runs.

## Entities and aggregates

- AppMenuBar holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that Edit closes and no item action runs.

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

- [Related gallery story](../19-menu/STORY.md)
