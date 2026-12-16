# Progress — Gallery acceptance

## Context

Kit registers `ProgressStory` for this component. Use Upload and Circular as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

The indicator shows 75% with Loading off. I press Play. Check that both shapes restart at zero and fill to 100%.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I press Play. Both shapes restart at zero and fill to 100%.
- L2. When I enable Loading, Upload keeps its 75% heading and Circular hides its number.

## Invariants

- I1. Loading hides only the circular readout.

## Scenarios

```gherkin
Feature: Progress — Gallery acceptance
  Rule: Loading hides only the circular readout
    Scenario: Read upload progress
      Given the indicator shows 75% with Loading off
      When I press Play
      Then both shapes restart at zero and fill to 100%

    Scenario: The upload shows 75 percent
      Given the upload shows 75 percent
      When I enable Loading
      Then Upload keeps its 75% heading and Circular hides its number
```

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Header | Play appears after Options as an outlined triangle. Activate it to reset progress to zero and advance to 100 percent. Check marks the matching Value preset and the enabled Loading option. |
| Upload and Circular | The bar and ring display the same percentage. The ring surrounds the percentage text. |

### Light · Upload, Circular

[![Light · Upload, Circular](../../../design/explorer-review/reference/light/53-progress.jpg)](../../../design/explorer-review/reference/light/53-progress.jpg)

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
| Upload | The bar tracks the reported upload value. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L150-L194) |
| Circular | The circle exposes the same percentage as the bar. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L195-L239) |
| Toolbar and catalog | Play advances the value without changing the selected size. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L44-L149) |
