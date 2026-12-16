# Diff — Find the next change

## Context

A file has two changed ranges and the first is current. I want to find the next change.

## Product goals

- Find the next change.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

I selected lines after jumping to the second change. I copy the selection. The copied text matches those source lines without gutter numbers.

## Start

A file has two changed ranges and the first is current. For the gallery example, I selected lines after jumping to the second change.

## Behaviours

- B1. When I choose Next change, the second range becomes current.
- B2. I switch from Unified to Split. The marked lines still identify the second change in the same file.
- B3. I copy the selection. The copied text matches those source lines without gutter numbers.
- B4. When I load an unchanged file, Previous change and Next change are both disabled.

## Examples

### Positive example

#### Narratives

I selected lines after jumping to the second change. I copy the selection. The copied text matches those source lines without gutter numbers.

#### Activities

1. I copy the selection.
2. Check that the copied text matches those source lines without gutter numbers.

### Negative example

#### Narratives

The first file has changes. When I load an unchanged file, Previous change and Next change are both disabled.

#### Activities

1. Start with this condition. The first file has changes.
2. I load an unchanged file.
3. Check that Previous change and Next change are both disabled.

## Entities and aggregates

The Diff example keeps the file and its current changed range together. The application supplies the initial data.

## End

The copied text matches those source lines without gutter numbers. For the negative example, Previous change and Next change are both disabled.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/08-messages.md#diff)

Kit registers `DiffStory` for this component. The proposed plans need owner approval before implementation.

### Related children and dependencies

[46-clipboard](../46-clipboard/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
