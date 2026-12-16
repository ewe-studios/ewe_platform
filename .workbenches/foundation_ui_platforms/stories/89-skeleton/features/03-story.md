# Skeleton — Gallery acceptance

## Context

Kit registers `SkeletonStory` for this example. See the [source record](../research/01-source.md).

Both examples stay in the loading state. Only separate Foundation fixtures receive profile data.

## Scenarios

```gherkin
Feature: Compare the loading shapes

  Rule: Both examples stay in the loading state. Only separate Foundation fixtures receive profile data

    Scenario: B3 — I compare the two stacked Text bars
      Given Text shows a round placeholder
      When I compare the two stacked Text bars
      Then The first bar fills its column and the second spans two thirds

    Scenario: B4 — I inspect the loading shapes
      Given Card is visible
      When I inspect the loading shapes
      Then A 200-by-180-pixel media block sits above two 200-pixel bars
```

## Scope

Use the [full gallery scenarios](../checks/04-acceptance/gallery.feature) for the remaining sections, values and interactions.

## Invariants

Both examples stay in the loading state. Only separate Foundation fixtures receive profile data.

## Kit sections and images

[Measured Text and Card layouts, source dimensions and manual checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Text and Card | Text has a pale circle and two bars. Card has a pale rectangular image area and two bars below. These are placeholders without action symbols. |

### Light · Text, Card

[![Light · Text, Card](../../../design/explorer-review/reference/light/67-skeleton.jpg)](../../../design/explorer-review/reference/light/67-skeleton.jpg)

<!-- end Kit sections -->

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)

## Named acceptance checks

Open each section in both delivery modes. Click each placeholder. Verify unchanged focus, zero actions and six loading shapes.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Text | A 48-pixel circle precedes 300-pixel and 200-pixel bars. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/skeleton_story.rs#L58-L77) |
| Card | The media and both lines share a 200-pixel width and leave focus unchanged. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/skeleton_story.rs#L80-L105) |
