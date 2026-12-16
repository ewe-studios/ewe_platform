# Image — Recover from a missing image

## Context

Kit registers `ImageStory` for this panel. Kit shows a remote illustration. Explorer adds image navigation and failure recovery.
The example tracks the image position and description.

## Product goals

I can recover from a missing image in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can recover from a missing image. Each position has its own description even on failure.

## Start

Three images have distinct descriptions.

## Behaviours

- B1. I select the third image. The third description becomes current.
- B2. I select the unavailable second image. Its own description replaces the missing image.
- B3. I inspect the loaded remote illustration. The illustration sits centered inside a rounded frame with a border.
- B4. I choose Next after image two fails. Image three and its description appear.
- B5. I return to image one. The first image and its own description return.

## Examples

### Example 1 — Recover from a missing image

#### Narratives

1. I select the third image.
2. I check that the third description becomes current.

#### Activities

- I choose Next after image two fails.
- I confirm that image three and its description appear.

### Example 2 — I select the unavailable second image

Image two has a description but cannot load.

#### Narratives

1. I select the unavailable second image.
2. I check that its own description replaces the missing image.

#### Activities

- I select the unavailable second image.
- Check that its own description replaces the missing image.

## Entities and aggregates

The Image example groups the image position and description. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

Each position has its own description even on failure. An unavailable image does not prevent navigation.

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
