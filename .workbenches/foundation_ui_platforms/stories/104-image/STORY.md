# Image — Inspect the remote illustration

## Context

The gallery shows one image. Image navigation belongs to the separate application example.

## Product goals

- Inspect the remote illustration.
- Compare the same examples in local and server views.

## Owner's outcome

A blue Python square appears left of a gold Rust circle with construction lines.

<!-- story-kit-preview-start -->
[![Light theme. Remote SVG](../../design/explorer-review/reference/light/35-image.jpg)](../../design/explorer-review/reference/light/35-image.jpg)

Light theme. Remote SVG. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

I filter the component gallery for Image.

## Behaviours

The base and styled examples supply their own data.

- B1. I select the third image. The third description becomes current.
- B2. I select the unavailable second image. Its own description replaces the missing image.
- B3. I inspect the loaded remote illustration. The illustration sits centered inside a rounded frame with a border.

The gallery shows these independent examples.

- B4. I inspect the artwork. A blue Python square appears left of a gold Rust circle with construction lines.
- B5. I inspect the frame. The centered illustration measures 96 pixels high and retains its proportions.

## Examples

### Example 1 — I inspect the artwork

#### Narratives

The remote illustration has loaded.

#### Activities

1. I inspect the artwork.
2. A blue Python square appears left of a gold Rust circle with construction lines.

### Example 2 — I inspect the frame

#### Narratives

The 480 by 180 pixel frame is visible.

#### Activities

1. I inspect the frame.
2. The centered illustration measures 96 pixels high and retains its proportions.

### Example 3 — I open Image and read the page

I select Image. I read “Image and SVG image supported.”
The only section reads “Remote SVG” followed by “Loads and renders an SVG from a remote URL.”
The illustration has no action. I see no chart controls or search symbol.

### Example 4 — I narrow the Image window

The complete illustration is visible at 1141 × 1399. I resize to 640 × 760.
The 480 × 180 frame fits the viewport. The centered picture keeps its proportions and 96 pixel height.

### Example 5 — I widen the narrow Image window

The complete illustration is centered in its frame at 640 × 760. I resize to 1320 × 1000.
The same picture remains centered at 96 pixels high. All edges stay inside the 480 × 180 frame.
The [visual comparison](checks/04-acceptance/visuals.md) shows the expected layout.

## Entities and aggregates

The gallery shows one image. Image navigation belongs to the separate application example.

## End

The centered illustration measures 96 pixels high and retains its proportions.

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
