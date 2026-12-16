# Skeleton — Gallery acceptance

## Context

Kit registers `SkeletonStory` for this component. Use Text and Card as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

The Card example is visible. I inspect its reading order. Check that one image block appears above two text bars.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I inspect its reading order. One image block appears above two text bars.
- L2. When I press Tab while only loading shapes exist, focus skips every loading shape.

## Invariants

- I1. A loading shape never receives focus.

## Scenarios

```gherkin
Feature: Skeleton — Gallery acceptance
  Rule: A loading shape never receives focus
    Scenario: Read the Card placeholder
      Given the Card example is visible
      When I inspect its reading order
      Then one image block appears above two text bars

    Scenario: The placeholders are visible
      Given the placeholders are visible
      When I press Tab while only loading shapes exist
      Then focus skips every loading shape
```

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
