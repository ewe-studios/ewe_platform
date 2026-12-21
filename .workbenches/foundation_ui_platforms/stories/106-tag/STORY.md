# Tag — Recognize a status across tag styles

## Context

Kit registers `TagStory` for this panel.
The example tracks the status meaning and label.

## Product goals

I can recognize a status across tag styles in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can recognize a status across tag styles. A style change preserves the status meaning.

<!-- story-kit-preview-start -->
[![Light theme. Default, Outline, Rounded, Square, Colors](../../design/explorer-review/reference/light/76-tag.jpg)](../../design/explorer-review/reference/light/76-tag.jpg)

Light theme. Default, Outline, Rounded, Square, Colors. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

A Danger tag identifies an alert. The gallery starts at Medium.
Compare fixed styles side by side. The size menu is the only Tag action.
The caller selects shape and fill in the base examples.

## Behaviours

- B1. I change its shape. The alert retains the Danger label.
- B2. I remove the fill. The status still means Danger.
- B3. I compare the filled and outlined Danger tags. Both show Danger and only the outlined example uses an outline style.
- B4. I change the shared size from Medium to Large. The labels grow across all five groups.
- B5. I compare Rounded and Square. The square tags have no rounded corners.

## Examples

### Example 1 — Recognize a status across tag styles

#### Narratives

1. I change its shape.
2. I check that the alert retains the Danger label.

#### Activities

- I change the shared size from Medium to Large.
- I confirm that the labels grow across all five groups.

### Example 2 — I remove the fill

The filled Danger tag identifies an alert.

#### Narratives

1. I remove the fill.
2. I check that the status still means Danger.

#### Activities

- I remove the fill.
- Check that the status still means Danger.

## Entities and aggregates

The Tag example groups the status meaning and label. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

A style change preserves the status meaning. The shared size reaches every tag group.

## Checks

[01 Coverage](checks/01-coverage/check.md) runs during-writing.
It checks records. Product verification needs separate evidence.

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The application owns the data. The gallery owns its examples. The theme controls presentation only.
[Source index](research/01-source.md) · [Workbench goal](../../GOAL.md)

- [Base](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Story](features/03-story.md) · [Proposed plan](plans/03-story.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.
