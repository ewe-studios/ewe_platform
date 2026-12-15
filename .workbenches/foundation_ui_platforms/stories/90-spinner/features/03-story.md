# Spinner — Gallery acceptance

## Context

Kit registers `SpinnerStory` for this component. Use Icon and Easing as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

Both icon examples represent the same task. I compare both icon examples during loading. Check that the symbols differ and both expose the same loading status.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I compare both icon examples during loading. The symbols differ and both expose the same loading status.
- L2. When the animation repeats without a task change, no additional start announcement occurs.

## Invariants

- I1. A change of icon cannot start another task.

## Scenarios

```gherkin
Feature: Spinner — Gallery acceptance
  Rule: A change of icon cannot start another task
    Scenario: Recognize an ongoing task
      Given both icon examples represent the same task
      When I compare both icon examples during loading
      Then the symbols differ and both expose the same loading status

    Scenario: The task has already announced its start
      Given the task has already announced its start
      When the animation repeats without a task change
      Then no additional start announcement occurs
```

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 70-spinner](../../../design/explorer-review/reference/light/70-spinner.jpg)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Default | Loading starts with one rotating symbol. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L64-L67) |
| Color | Color changes without changing the status. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L70-L74) |
| Custom size | The custom symbol uses its requested size. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L77-L80) |
| Icon | LoaderCircle replaces the default symbol. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L83-L96) |
| Easing | Changing easing preserves continuous rotation. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L99-L119) |
| Panel-level audit | Check the initial state after resetting the panel. I selected two words in the input by touch. I choose Copy. The clipboard receives the final two words once. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs) |
