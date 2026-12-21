# Progress — Compare upload and analysis progress

## Context

The bar and circle share the value and loading state. The gallery offers no cancellation action.

## Product goals

- Compare upload and analysis progress.
- Compare the same examples in local and server views.

## Owner's outcome

Both indicators restart at zero and advance in two percentage point steps to 100%.

<!-- story-kit-preview-start -->
[![Light theme. Upload, Circular](../../design/explorer-review/reference/light/53-progress.jpg)](../../design/explorer-review/reference/light/53-progress.jpg)

Light theme. Upload, Circular. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

Size shows Medium. Value shows 25%. Loading is off.
Upload appears above Circular. I choose 75% before the Play example.
The [fourteen gallery cases](features/03-story.md#scenarios) use a fresh panel for each example.

## Behaviours

The base and styled examples supply their own data.

- B1. When the upload reports 125 percent, the reported value stops at 100 percent.
- B2. I inspect both indicators at 60 percent. Both fills and both accessible values indicate 60 percent.

The gallery uses one shared value for Upload and Circular.

- B3. I press Play. Both indicators restart at zero and advance in two percentage point steps to 100%.
- B4. I enable Loading. Both indicators animate and the status labels read “Calculating…” and “Preparing analysis…”.

## Examples

### Example 1 — I press Play

#### Narratives

Loading is off and Value shows 75%.

#### Activities

1. I press Play.
2. Both indicators restart at zero and advance in two percentage point steps to 100%.

### Example 2 — I enable Loading

#### Narratives

The two indicators show 25%.

#### Activities

1. I enable Loading.
2. Both indicators animate and the status labels read “Calculating…” and “Preparing analysis…”.

## Entities and aggregates

The bar and circle share the value and loading state. The gallery offers no cancellation action.

## End

Both indicators animate and the status labels read “Calculating…” and “Preparing analysis…”.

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
