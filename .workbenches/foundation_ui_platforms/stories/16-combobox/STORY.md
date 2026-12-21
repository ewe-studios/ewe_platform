# Combobox

## Context

I use Combobox in an application to find and select an option by typing.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Combobox to find and select an option by typing.

## Owner's outcome

I can find and select an option by typing on each supported device.

<!-- story-kit-preview-start -->
[![Light theme. Default, Multiple, Groups, Disabled items, Icons, Check icon, Footer, Custom trigger](../../design/explorer-review/reference/light/18-combobox.jpg)](../../design/explorer-review/reference/light/18-combobox.jpg)

Light theme. Default, Multiple, Groups, Disabled items, Icons, Check icon, Footer, Custom trigger. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Combobox control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. The choices are Rust, Ruby and Go.
2. I enter the query ru.
3. I observe that Rust and Ruby remain available and Go is filtered out.

#### Activities

- I enter the query ru.
- I confirm that Rust and Ruby remain available and Go is filtered out.

### Example 2

#### Narratives

1. I select React and Angular in Maximum selections.
2. I try to add Astro.
3. I observe that React and Angular remain selected.

#### Activities

- I try to add Astro.
- I confirm that React and Angular remain selected.

## Entities and aggregates

- Combobox holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that React and Angular remain selected.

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
- [SearchableList](../27-searchable-list/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.

## Gallery outcomes

I can confirm SvelteKit with Enter or keep Astro with Escape.
I can select Tea in Groups. Coffee cannot replace it.
I can add Northbridge College from an empty search and select it.
I can remove React without losing Angular. The report shows the remaining name.
I can select React and Angular in Maximum selections. I must remove one before I can add Astro.

[All 34 examples](features/03-story.md#scenarios) · [Section layout](checks/04-acceptance/visuals.md)
