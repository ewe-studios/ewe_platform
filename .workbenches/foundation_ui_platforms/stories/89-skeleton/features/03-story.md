# Skeleton — Gallery acceptance

## Context

Kit registers `SkeletonStory` for this example. See the [source record](../research/01-source.md).

Both examples stay in the loading state. Only the base example receives profile data.

## Scenarios

```gherkin
Feature: Compare the loading shapes

  Rule: Both examples stay in the loading state. Only the base example receives profile data

    Scenario: B3 — I compare the two adjacent bars
      Given Text shows a round placeholder
      When I compare the two adjacent bars
      Then The first bar fills its column and the second spans two thirds

    Scenario: B4 — I inspect the loading shapes
      Given Card is visible
      When I inspect the loading shapes
      Then A 180-pixel media block sits above a full-width bar and a 200-pixel bar
```

## Scope

Use the [full gallery scenarios](../checks/04-acceptance/gallery.feature) for the remaining sections, values and interactions.

## Invariants

Both examples stay in the loading state. Only the base example receives profile data.

## Kit sections and images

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

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Text | The second line is shorter than the first. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/skeleton_story.rs#L58-L77) |
| Card | The loading block and lines leave focus unchanged. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/skeleton_story.rs#L80-L105) |
