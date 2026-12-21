# Marker — Read a delivery status

## Context

Kit registers `MarkerStory` for this panel.
The example tracks the status text and busy state.

## Product goals

I can read a delivery status in local and server views.
I can change the display language without losing my work.

## Owner's outcome

I can read a delivery status. Loading decoration never replaces the message.

<!-- story-kit-preview-start -->
[![Light theme. Variants, Alignment, Status, With icon, Loading styles](../../design/explorer-review/reference/light/44-marker.jpg)](../../design/explorer-review/reference/light/44-marker.jpg)

Light theme. Variants, Alignment, Status, With icon, Loading styles. See the [gallery images and section notes](features/03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Start

A busy notice contains a message.

## Behaviours

- B1. I switch from a spinner to moving highlights. The message retains its text and busy state.
- B2. I supply a status symbol while loading. No second spinner accompanies the symbol.
- B3. I compare Earlier messages and Unread messages. A separator marks the first and a border marks the second.
- B4. I inspect the failed delivery notice. Retry appears beside the failure text.
- B5. I inspect Delivered. The status sits at the trailing edge.

## Examples

### Example 1 — Read a delivery status

#### Narratives

1. I switch from a spinner to moving highlights.
2. I check that the message retains its text and busy state.

#### Activities

- I inspect the failed delivery notice.
- I confirm that Retry appears beside the failure text.

### Example 2 — I supply a status symbol while loading

A loading notice accepts a custom symbol.

#### Narratives

1. I supply a status symbol while loading.
2. I check that no second spinner accompanies the symbol.

#### Activities

- I supply a status symbol while loading.
- Check that no second spinner accompanies the symbol.

## Entities and aggregates

The Marker example groups the status text and busy state. The application supplies the content.
The base behavior determines the result. The themed view presents it.

## End

Loading decoration never replaces the message. The caller supplies the adjacent action.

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

[Icon](../103-icon/STORY.md) · [Spinner](../90-spinner/STORY.md) · [Shimmer](../88-shimmer/STORY.md)

[Gallery acceptance examples and Kit images](checks/04-acceptance/check.md) define the detailed comparison for this tab.

[Section measurements and limits](checks/04-acceptance/visuals.md) · [Light Kit image](../../design/explorer-review/reference/light/44-marker.jpg)

Run all 13 [gallery cases](features/03-story.md#scenarios) in both modes.
Compare ten sections and 34 rows. Keep Retry with the failed send only.
The Status failure has no action. Neither button has a Kit callback.
The loading examples appear together. Exclude Project files, Start loading and reset controls from detail.
