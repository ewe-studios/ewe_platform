# Breadcrumb

## Context

I use the component explorer to learn how Breadcrumb works.

## Product goals

- Read the current location and return to a parent.
- Make this result observable. The example displays “Selected: Documents”.

## Owner's outcome

As an application user, I want to read the current location and return to a parent.

## Start

The Interactive example shows Home, Documents, Projects and Current.

## Behaviours

- The callback receives Documents once.
- Separators appear between segments and Projects appears last.

## Examples

### Narratives

1. The Interactive example shows Home, Documents, Projects and Current.
2. Activate Documents.
3. The example displays “Selected: Documents”.

### Activities

- Check the main interaction from the explorer.
- Activating a segment without a callback leaves the selection unchanged.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- Breadcrumb groups the state used in the example. The path has Home, Documents and Projects.

## End

The example displays “Selected: Documents”.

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
