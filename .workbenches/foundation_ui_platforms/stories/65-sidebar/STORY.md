# Sidebar

## Context

I use the component explorer to learn how Sidebar works.

## Product goals

- Reach the same destination when space or placement changes.
- Make this result observable. The breadcrumb shows the chosen parent and child.

## Owner's outcome

As an application user, I want to reach the same destination when space or placement changes.

## Start

The Offcanvas sidebar is open and a nested item is visible.

## Behaviours

- The same route is selected.
- The collapsed icon rail appears on the right.

## Examples

### Narratives

1. The Offcanvas sidebar is open and a nested item is visible.
2. Choose a nested item.
3. The breadcrumb shows the chosen parent and child.

### Activities

- Check the main interaction from the explorer.
- Open a nested menu and verify its action does not select its parent route.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- Sidebar groups the state used in the example. A nested route is selected while the sidebar is closed.

## End

The breadcrumb shows the chosen parent and child.

## Checks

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
