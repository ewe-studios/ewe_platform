# Checkbox

## Context

I use Checkbox in an application to select one file or all files.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Checkbox to select one file or all files.

## Owner's outcome

I can select one file or all files on each supported device.

<!-- story-kit-preview-start -->
[![Light theme. Default, Without label, Indeterminate, Disabled, Labels](../../design/explorer-review/reference/light/14-checkbox.jpg)](../../design/explorer-review/reference/light/14-checkbox.jpg)

Light theme. Default, Without label, Indeterminate, Disabled, Labels. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Checkbox control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

I open [Checkbox in Kit](checks/04-acceptance/visuals.md). I see Size above five sections.
Default and Without label offer independent choices. Indeterminate groups three files under All files.
Disabled keeps both values visible. Labels includes help, a wrapped notification and a separate link.
I use the [gallery examples](features/03-story.md#scenarios) in both delivery modes.

### Example 1

#### Narratives

1. Only README.md is checked among README.md, Cargo.toml and main.rs.
2. I activate All files once.
3. I observe that all three files and All files become checked.

#### Activities

- I activate All files once.
- I confirm that all three files and All files become checked.

### Example 2

#### Narratives

1. Product updates is clear and Remember this device is checked.
2. I focus Product updates and press Space.
3. I observe that Product updates becomes checked with one action and Remember this device remains checked.

#### Activities

- I focus Product updates and press Space.
- I confirm that Product updates becomes checked with one action and Remember this device remains checked.

## Entities and aggregates

- Checkbox holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that Product updates becomes checked with one action and Remember this device remains checked.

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
