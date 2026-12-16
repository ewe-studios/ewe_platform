# Spinner — Recognize an ongoing task

## Context

A named task is idle. I want to recognize an ongoing task.

## Product goals

- Recognize an ongoing task.
- Keep the same outcome in Local and signed Server modes.

## Owner's outcome

Both icon examples represent the same task. I compare both icon examples during loading. The symbols differ and both expose the same loading status.

## Start

A named task is idle. For the gallery example, both icon examples represent the same task.

## Behaviours

- B1. When the task starts loading, one announcement identifies the busy task.
- B2. I replace the default spinning icon with LoaderCircle. The circular icon rotates and the same task name remains.
- B3. I compare both icon examples during loading. The symbols differ and both expose the same loading status.
- B4. When the animation repeats without a task change, no additional start announcement occurs.

## Examples

### Positive example

#### Narratives

Both icon examples represent the same task. I compare both icon examples during loading. The symbols differ and both expose the same loading status.

#### Activities

1. I compare both icon examples during loading.
2. Check that the symbols differ and both expose the same loading status.

### Negative example

#### Narratives

The task has already announced its start. When the animation repeats without a task change, no additional start announcement occurs.

#### Activities

1. Start with this condition. The task has already announced its start.
2. The animation repeats without a task change.
3. Check that no additional start announcement occurs.

## Entities and aggregates

The Spinner example keeps the active task and its loading status together. The application supplies the initial data.

## End

The symbols differ and both expose the same loading status. For the negative example, no additional start announcement occurs.

## Features and plans

- [Base behavior](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Gallery acceptance](features/03-story.md) · [Proposed plan](plans/03-story.md)

## Checks

[Check the written coverage](checks/01-coverage/check.md) · [Source evidence](research/01-source.md)

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

[Goal](../../GOAL.md) · [Reference examples](../../checks/explorer-coverage/07-dialogs.md#spinner)

Kit registers `SpinnerStory` for this component. The proposed plans need owner approval before implementation.

### Related children and dependencies

[103-icon](../103-icon/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
