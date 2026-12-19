# Select

## Context

I use Select in an application to choose a value from a predefined list.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Select to choose a value from a predefined list.

## Owner's outcome

I can choose a value from a predefined list on each supported device.

<!-- story-kit-preview-start -->
[![Light theme. Search and clear, Menu width, Disabled, Title prefix, Menu height, Search, Empty, Custom appearance (heading)](../../design/explorer-review/reference/light/60-select.jpg)](../../design/explorer-review/reference/light/60-select.jpg)

Light theme. Search and clear, Menu width, Disabled, Title prefix, Menu height, Search, Empty, Custom appearance (heading). See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open Select in Components. Search starts with the Language prompt. I choose Go before changing to Rust.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1. Store a programming language

#### Narratives

1. The open Language fixture offers Rust and shows Go as selected.
2. I confirm Rust.
3. I observe that the stored value becomes Rust and the list closes.

#### Activities

- I confirm Rust.
- I confirm that the stored value becomes Rust and the list closes.

### Example 2. Show the confirmed language

#### Narratives

1. The Language example is open with Go selected.
2. I confirm Rust.
3. I observe that the popup closes and the trigger shows Language: Rust.

#### Activities

- I confirm Rust.
- I confirm that the popup closes and the trigger shows Language: Rust.

## Entities and aggregates

- Select holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that the popup closes and the trigger shows Language: Rust.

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
