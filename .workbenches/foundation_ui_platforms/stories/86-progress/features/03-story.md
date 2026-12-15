# Progress — Gallery acceptance

## Context

Kit registers `ProgressStory` for this component. Use Upload and Circular as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

The design-assets.zip upload is running. I cancel the upload. Check that the named status reports cancellation and the value stops advancing.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I cancel the upload. The named status reports cancellation and the value stops advancing.
- L2. When the upload switches to an unknown duration, neither shape reports a numeric value.

## Invariants

- I1. A task without a known value exposes no percentage.

## Scenarios

```gherkin
Feature: Progress — Gallery acceptance
  Rule: A task without a known value exposes no percentage
    Scenario: Read upload progress
      Given the design-assets.zip upload is running
      When I cancel the upload
      Then the named status reports cancellation and the value stops advancing

    Scenario: The upload previously reported 60 percent
      Given the upload previously reported 60 percent
      When the upload switches to an unknown duration
      Then neither shape reports a numeric value
```

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 53-progress](../../../design/explorer-review/reference/light/53-progress.jpg)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Upload | The bar tracks the reported upload value. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L150-L194) |
| Circular | The circle exposes the same percentage as the bar. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L195-L239) |
| Toolbar and catalog | Play advances the value without changing the selected size. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L44-L149) |
