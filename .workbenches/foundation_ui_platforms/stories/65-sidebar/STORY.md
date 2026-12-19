# Sidebar

## Context

I use the component explorer to learn how Sidebar works.

## Product goals

- Reach the same destination when space or placement changes.
- Make this result observable. The breadcrumb shows the chosen parent and child.

## Owner's outcome

As an application user, I want to reach the same destination when space or placement changes.

<!-- story-kit-preview-start -->
[![Light theme. Company Name, Platform, Projects, Jason Lee, breadcrumb, Playground, summary cards and Recent activity](../../design/explorer-review/reference/light/66-sidebar.jpg)](../../design/explorer-review/reference/light/66-sidebar.jpg)

Light theme. Company Name, Platform, Projects, Jason Lee, breadcrumb, Playground, summary cards and Recent activity. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

The left sidebar starts expanded in Icon mode. Playground is open and selected.

## Behaviours

- The same route is selected.
- The collapsed icon rail appears on the right.

## Examples

### Narratives

1. The left sidebar starts expanded in Icon mode. Playground is open and selected.
2. Open Documentation and choose Tutorial. Move the sidebar right, collapse it and reopen it.
3. The breadcrumb shows the chosen parent and child.

### Activities

- Check the main interaction from the explorer.
- Open a nested menu and verify its action does not select its parent route.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- Sidebar groups the state used in the example. The parent and optional child identify the route. Disclosure and switch values are separate.

## End

The breadcrumb shows the chosen parent and child.

The dashboard keeps Documentation as its heading and Tutorial as the final breadcrumb.

## Checks

[Section measurements and manual checks](checks/04-acceptance/visuals.md)

- [Coverage check](checks/01-coverage/check.md)
- [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The [workbench goal](../../GOAL.md) defines the user outcome.
The linked source defines the reference behavior. The plans remain proposed.

| Feature | Proposed plan |
| --- | --- |
| [Base](features/01-base.md) | [Plan](plans/01-base.md) |
| [Styled component](features/02-styled-component.md) | [Plan](plans/02-styled-component.md) |
| [Story](features/03-story.md) | [Plan](plans/03-story.md) |

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
