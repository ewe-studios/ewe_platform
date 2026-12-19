# Empty — Recover from an empty search

## Context

I open Empty to see why a panel has no data and what I can do next.

## Product goals

I can create a project, find existing projects or open a prompt in Local and signed Server modes.

## Owner's outcome

Clear search restores Design system, Website and Mobile app in order. It returns focus to Search projects….

<!-- story-kit-preview-start -->
[![Light theme. Default, Outline, Background, Avatar heading and description](../../design/explorer-review/reference/light/29-empty.jpg)](../../design/explorer-review/reference/light/29-empty.jpg)

Light theme. Default, Outline, Background, Avatar heading and description. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

Default says No projects yet. Search contains Archive and says No projects found. Search pages… starts empty.

## Behaviours

- B1. Create project and Import sample change Default alone. Reset example restores both actions and Learn more.
- B2. Upload, message, invitation and shared file actions open separate dialogs. Refresh posts No new notifications.
- B3. Search matches any part of a name without regard to case. Each field clears independently.
- B4. The Chinese message wraps above its action. Minimal has only a title and description.

## Examples

### Positive example

#### Narratives

I create a project and clear Archive. I see Untitled project above the independent search results.

#### Activities

1. Choose Create project.
2. Choose Clear search.
3. Read all three original results. Check that Default still says Untitled project.

### Negative example

#### Narratives

I find Website with wEb. I replace the query with Archive. No old result remains.

#### Activities

1. Clear the project field and type wEb.
2. Check that only Website appears.
3. Clear the field and type Archive. Check that Clear search replaces all rows. There is no Next action.

## Entities and aggregates

The page owns one optional project and two separate input values. Search filters three fixed names.
An Empty panel displays the supplied media, title, description and actions.

## End

I can dismiss a prompt without creating data. I can clear Search without resetting Default.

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

Kit registers `EmptyStory` for this component. Implementation remains paused.

### Related children and dependencies

[02-button](../02-button/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
