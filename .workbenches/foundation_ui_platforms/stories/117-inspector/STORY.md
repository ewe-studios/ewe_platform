# Inspector — Edit only the selected element

## Context

Inspector is a desktop window tool. It has no separate Kit gallery registration.
The example tracks the selected element and style.

## Product goals

I can edit only the selected element in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can edit only the selected element. Only a valid edit can change the selected element.

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Start

Two named elements have different styles.

## Behaviours

- B1. I select the second and change its width. Only the second width changes.
- B2. I submit an invalid width. The previous width stays in effect.
- B3. I inspect an invalid style entry. A diagnostic appears beside the edit and the selected element keeps its size.
- B4. I switch selection between two named elements. The inspector shows the second element and its style.
- B5. I submit invalid JavaScript Object Notation (JSON) text. The diagnostic appears without changing either element.

## Examples

### Example 1 — Edit only the selected element

#### Narratives

1. I select the second and change its width.
2. I check that only the second width changes.

#### Activities

- I switch selection between two named elements.
- I confirm that the inspector shows the second element and its style.

### Example 2 — I submit an invalid width

The selected element has a valid width.

#### Narratives

1. I submit an invalid width.
2. I check that the previous width stays in effect.

#### Activities

- I submit an invalid width.
- Check that the previous width stays in effect.

## Entities and aggregates

The Inspector example groups the selected element and style. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

Only a valid edit can change the selected element. Selection determines which style the inspector displays.

## Checks

[01 Coverage](checks/01-coverage/check.md) runs during-writing.
It checks records. Product verification needs separate evidence.

[02 Visual reference](checks/02-visual-reference/check.md) runs after-feature.
Use the [Kit image list](checks/02-visual-reference/references.tsv) to verify the expected appearance.

## Authority and boundaries

The application owns the data. The desktop window owns its controls. The theme controls presentation only.
[Source index](research/01-source.md) · [Workbench goal](../../GOAL.md)

- [Base](features/01-base.md) · [Proposed plan](plans/01-base.md)
- [Styled component](features/02-styled-component.md) · [Proposed plan](plans/02-styled-component.md)
- [Story](features/03-story.md) · [Proposed plan](plans/03-story.md)
