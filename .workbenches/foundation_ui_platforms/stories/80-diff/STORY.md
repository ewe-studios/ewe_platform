# Diff — Review and copy a change

## Context

I review a pull request. A patch shows the removed and added lines. A hunk groups nearby lines in the patch.
The gutter shows numbers and marks beside the source.

<!-- story-kit-preview-start -->
[![Light theme. Unified and Split toolbar, Find in the diff, Pull request, src/retry.rs patch and Alex review comment](../../design/explorer-review/reference/light/24-diff.jpg)](../../design/explorer-review/reference/light/24-diff.jpg)

Light theme. Unified and Split toolbar, Find in the diff, Pull request, src/retry.rs patch and Alex review comment. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Product goals

I need the same source, navigation and review actions in Local and signed Server modes.

## Start

I open Diff in Unified. Pull request shows three changes in the first file, `src/retry.rs`.
An added file has the same path. The deleted file is `src/legacy_retry.rs`. The last file changes the mode of `scripts/review.sh`.

[Opening view in Kit](../../design/explorer-review/reference/light/24-diff.jpg)

## Behaviours

- B1. I move between changed groups in the scroll view. Next first reaches line 12, then line 21.
- B2. I switch between Unified and Split without losing the selected source.
- B3. I copy source without the numbers, marks or review.
- B4. I choose Source file. Neither arrow can move to a change.
- B5. I search across files and change display options without editing source.
- B6. I inspect the warning and manage Alex’s comments on the modified line.
- B7. I compare the eleven examples, reveal supplied context and undo a conflict choice.

## Examples

### Positive example

#### Narratives

I check the delay cap and copy its calculation for review.

#### Activities

1. Choose Next change twice from the opening view.
2. Compare the old multiplication by `attempt` with the new power calculation on line 21.
3. Select modified lines 21 and 22. Choose Split and copy them.
4. Check the eight initial spaces, one line break and four spaces before the closing brace.

```text
        self.base_delay * 2_u32.pow(attempt.min(6))
    }
```

### Negative example

#### Narratives

I need to read an unchanged file without seeing the previous review or change marks.

#### Activities

1. Choose Source file under Options and Example.
2. Check that both change arrows are disabled.
3. Switch between Split and Unified. Check that the source has no change marks or review.

## Entities and aggregates

Each file entry owns its hunks. A selection identifies a side and source lines.
A review belongs below its final selected line.

## End

The clipboard contains only the selected source. The unchanged example offers no change navigation.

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
