# Empty — Recover from an empty search

## Context

A list has a selected project. I want to recover from an empty search.

## Product goals

- Recover from an empty search.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

No projects found appears for my query. I choose Clear search after a search with no matches. The query clears and the example returns to its reset state.

## Start

A list has a selected project. For the gallery example, No projects found appears for my query.

## Behaviours

- B1. When I enter a query with no matches, selection clears and Next has no target.
- B2. I inspect the empty search in a narrow view. No projects found and Clear search remain readable together.
- B3. I choose Clear search after a search with no matches. The query clears and the example returns to its reset state.
- B4. When I try Next with no matching rows, no previous project opens.

## Examples

### Positive example

#### Narratives

No projects found appears for my query. I choose Clear search after a search with no matches. The query clears and the example returns to its reset state.

#### Activities

1. I choose Clear search after a search with no matches.
2. Check that the query clears and the example returns to its reset state.

### Negative example

#### Narratives

The search has no results. When I try Next with no matching rows, no previous project opens.

#### Activities

1. Start with this condition. The search has no results.
2. I try Next with no matching rows.
3. Check that no previous project opens.

## Entities and aggregates

The Empty example keeps the query and the matching projects together. The application supplies the initial data.

## End

The query clears and the example returns to its reset state. For the negative example, no previous project opens.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/05-collections.md#empty)

Kit registers `EmptyStory` for this component. The proposed plans need owner approval before implementation.

### Related children and dependencies

[02-button](../02-button/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
