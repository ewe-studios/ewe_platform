# Progress — Read upload progress

## Context

An upload reports progress as a percentage. I want to read upload progress.

## Product goals

- Read upload progress.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

The design-assets.zip upload is running. I cancel the upload. The named status reports cancellation and the value stops advancing.

## Start

An upload reports progress as a percentage. For the gallery example, the design-assets.zip upload is running.

## Behaviours

- B1. When the upload reports 125 percent, the reported value stops at 100 percent.
- B2. I inspect both indicators at 60 percent. Both fills and both accessible values indicate 60 percent.
- B3. I cancel the upload. The named status reports cancellation and the value stops advancing.
- B4. When the upload switches to an unknown duration, neither shape reports a numeric value.

## Examples

### Positive example

#### Narratives

The design-assets.zip upload is running. I cancel the upload. The named status reports cancellation and the value stops advancing.

#### Activities

1. I cancel the upload.
2. Check that the named status reports cancellation and the value stops advancing.

### Negative example

#### Narratives

The upload previously reported 60 percent. When the upload switches to an unknown duration, neither shape reports a numeric value.

#### Activities

1. Start with this condition. The upload previously reported 60 percent.
2. The upload switches to an unknown duration.
3. Check that neither shape reports a numeric value.

## Entities and aggregates

The Progress example keeps the upload and its reported value together. The application supplies the initial data.

## End

The named status reports cancellation and the value stops advancing. For the negative example, neither shape reports a numeric value.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/07-dialogs.md#progress)

Kit registers `ProgressStory` for this component. The proposed plans need owner approval before implementation.

### Related children and dependencies

[02-button](../02-button/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
