# Shimmer — Gallery acceptance

## Context

Kit registers `ShimmerStory` for this component. Use Play once and Typography and wrapping as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

The first sweep has stopped. I choose Replay in Play once. Check that the highlight crosses the same label exactly once.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I choose Replay in Play once. The highlight crosses the same label exactly once.
- L2. When I request replay with reduced motion enabled, the label stays visible without movement.

## Invariants

- I1. Animation never replaces the label text.

## Scenarios

```gherkin
Feature: Shimmer — Gallery acceptance
  Rule: Animation never replaces the label text
    Scenario: Replay a single sweep
      Given the first sweep has stopped
      When I choose Replay in Play once
      Then the highlight crosses the same label exactly once

    Scenario: The reader requests reduced motion
      Given the reader requests reduced motion
      When I request replay with reduced motion enabled
      Then the label stays visible without movement
```

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default through Play once | The light image shows six frames. Replay sits below the label. |
| Reusable style through Attachment | Use the source for these four sections. No image shows them. |

### Light · Default, Color, Duration, Spread, Direction, Play once

[![Light · Default, Color, Duration, Spread, Direction, Play once](../../../design/explorer-review/reference/light/65-shimmer.jpg)](../../../design/explorer-review/reference/light/65-shimmer.jpg)

<!-- end Kit sections -->

## Verification

Run all [twelve scenarios](../checks/04-acceptance/gallery.feature) in both modes. Follow the [visual comparison](../checks/04-acceptance/visuals.md).
Compare all ten sections in order. Reject extra controls. Replay sits below the single label.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Default | The highlight crosses the original text. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L70-L79) |
| Color | The chosen highlight color leaves the label readable. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L82-L95) |
| Duration | The shorter duration completes first. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L98-L114) |
| Spread | The wide highlight covers more text than the narrow one. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L117-L125) |
| Direction | Reverse changes the sweep direction. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L128-L134) |
| Play once | Replay starts exactly one sweep. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L137-L154) |
| Reusable style | The shared style preserves each label. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L157-L169) |
| Typography and wrapping | The wrapped text keeps its line breaks. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L172-L195) |
| Marker | Generating an answer remains readable during motion. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L198-L208) |
| Attachment | The attachment keeps its name while the highlight moves. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L211-L227) |
