# Skeleton — Gallery acceptance

## Context

Kit registers `SkeletonStory` for this component. Use Text and Card as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

The Card example has loaded its profile. I inspect its reading order. Check that the loaded content appears once without any placeholder names.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I inspect its reading order. The loaded content appears once without any placeholder names.
- L2. When I press Tab while only loading shapes exist, focus skips every loading shape.

## Invariants

- I1. A loading shape never receives focus.

## Scenarios

```gherkin
Feature: Skeleton — Gallery acceptance
  Rule: A loading shape never receives focus
    Scenario: Read a loaded profile
      Given the Card example has loaded its profile
      When I inspect its reading order
      Then the loaded content appears once without any placeholder names

    Scenario: Profile data has yet to arrive
      Given profile data has yet to arrive
      When I press Tab while only loading shapes exist
      Then focus skips every loading shape
```

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 67-skeleton](../../../design/explorer-review/reference/light/67-skeleton.jpg)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Text | The second line is shorter than the first. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/skeleton_story.rs#L58-L77) |
| Card | The loading block and lines leave focus unchanged. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/skeleton_story.rs#L80-L105) |
| Panel-level audit | Check the initial state after resetting the panel. I selected two words in the input by touch. I choose Copy. The clipboard receives the final two words once. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/skeleton_story.rs) |
