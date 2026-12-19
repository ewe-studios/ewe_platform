# Searchable List

## Context

I use Searchable List in an application to find an item in a list by entering a query.

## Product goals

- [Use the same application on each platform](../../GOAL.md).
- I get a visible result when I use Searchable List to find an item in a list by entering a query.

## Owner's outcome

I can find an item in a list by entering a query on each supported device.

<!-- story-kit-preview-start -->
[![searchable list in the Kit gallery, 18-combobox with light theme](../../design/explorer-review/reference/light/18-combobox.jpg)](../../design/explorer-review/reference/light/18-combobox.jpg)

searchable list in the Kit gallery, 18-combobox with light theme. See the [shared Kit page and its notes](features/03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Start

I open the application and find the Searchable List control.

## Behaviours

- [Base behavior](features/01-base.md) and [plan](plans/01-base.md).
- [Styled component](features/02-styled-component.md) and [plan](plans/02-styled-component.md).
- [Gallery story](features/03-story.md) and [plan](plans/03-story.md).

## Examples

### Example 1

#### Narratives

1. The shared list delegate contains Go, Ruby and Rust.
2. I apply the query rus.
3. I observe that Rust is the only matching result.

#### Activities

- I apply the query rus.
- I confirm that Rust is the only matching result.

### Example 2

#### Narratives

1. The Combobox framework picker shows React as the search result.
2. I confirm React.
3. I observe that React appears in the picker and the list closes.

#### Activities

- I confirm React.
- I confirm that React appears in the picker and the list closes.

## Entities and aggregates

- SearchableList holds the control contract.
- The gallery fixture combines the control, example data and route.

## End

I see that React appears in the picker and the list closes.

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

- [Related gallery story](../16-combobox/STORY.md)
