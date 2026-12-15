# Stepper gallery example

## Context

The Kit gallery registers [StepperStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L139) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit capture, light 72-stepper](../../../design/explorer-review/reference/light/72-stepper.jpg)

## Scenarios

```gherkin
Feature: Stepper gallery example

  Rule: The active marker moves to step three and prior steps show their completion state

    Scenario: Select Step 3
      Given the interactive example shows step two as current
      When I select Step 3
      Then the active marker moves to step three and prior steps show their completion state
```

## Verbs (actions)

I select Step 3.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I select Step 3, the active marker moves to step three and prior steps show their completion state.

## Invariants

Selecting a step preserves the sequence of step labels.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Horizontal Stepper.** Start on Step 2. Select Step 3 and check the current marker. [stepper_story.rs:89](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L89-L104)
- **Icon Stepper.** Select Preview and check that its icon identifies the active step. [stepper_story.rs:107](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L107-L125)
- **Vertical Stepper.** Confirm the step order runs vertically and the active marker follows a choice. [stepper_story.rs:128](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L128-L156)
- **Text Center.** Confirm each label aligns to the center of its marker when the sample has wide spacing. [stepper_story.rs:159](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L159-L189)
- **Panel settings.** The toolbar sets four sizes and one shared disabled state. [Explorer coverage](../../../checks/explorer-coverage/03-forms.md#stepper)
