# NavigationStack

## Context

I use the component explorer to learn how NavigationStack works.

## Product goals

- Return to a previous page and follow a new route.
- Make this result observable. The root stays current.

## Owner's outcome

As an application user, I want to return to a previous page and follow a new route.

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Start

The Kit base showcase has returned to its root page.

## Behaviours

- Settings becomes current and Photos leaves forward history.
- Photos is the only visible page.

## Examples

### Narratives

1. The Kit base showcase has returned to its root page.
2. Invoke Back.
3. The root stays current.

### Activities

- Check the main interaction from the explorer.
- Going forward after a new push cannot restore the discarded branch.

## Entities and aggregates

- The example owns its inputs and reports the visible result.
- NavigationStack groups the state used in the example. The stack contains Home, Notes and Photos with Notes current after going back.

## End

The root stays current.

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
