# Button gallery example

## Context

The Kit gallery registers [ButtonStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L76) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit capture, dark 10-button](../../../design/explorer-review/reference/dark/10-button.jpg)

[Kit capture, light 10-button-page2](../../../design/explorer-review/reference/light/10-button-page2.jpg)

[Kit capture, light 10-button](../../../design/explorer-review/reference/light/10-button.jpg)

## Scenarios

```gherkin
Feature: Button gallery example

  Rule: The gallery records one accepted Save action and shows its completion

    Scenario: Try a second activation while Save loads
      Given the save sample shows a loading indicator after the first activation
      When I attempt a second activation while Save loads
      Then the gallery records one accepted Save action and shows its completion
```

## Verbs (actions)

I attempt a second activation while Save loads.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I attempt a second activation while Save loads, the gallery records one accepted Save action and shows its completion.

## Invariants

The Save count measures accepted actions.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Pressed style.** Press the shadowed button and observe the shadow disappear. Release it and verify the normal style returns. [button_story.rs:144](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L144-L153)
- **Variants.** Activate each enabled variant. Check disabled and selected examples independently. [button_story.rs:156](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L156-L267)
- **Icons.** Compare icon placement and icon-only naming. Activate the enabled controls by keyboard. [button_story.rs:270](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L270-L353)
- **Progress.** Compare the four determinate values. Check each ring, accessible value, and Installing label. [button_story.rs:356](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L356-L386)
- **Outline.** Compare the outlined states by style. Check selection, disabling, and keyboard focus. [button_story.rs:389](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L389-L489)
- **Dropdown.** Compare the caret styles and activate each bound button. Verify a menu action only where the source binds one. [button_story.rs:492](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L492-L559)
- **Horizontal group.** Activate each segment and verify click feedback and adjacency. Toggle the shared Selected flag separately. [button_story.rs:562](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L562-L590)
- **Vertical group.** Activate each segment and verify click feedback and vertical focus order. Toggle the shared Selected flag separately. [button_story.rs:593](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L593-L622)
- **Selection group.** Choose different group entries and check that the intended selection changes once. [button_story.rs:625](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L625-L659)
- **Icon-only.** Activate named icons by keyboard and pointer. Check disabled controls and exposed names. [button_story.rs:662](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L662-L719)
- **Custom size.** Compare the custom dimensions against the reference and verify the full press target. [button_story.rs:722](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L722-L733)
- **Custom color.** Check the custom-color control in both themes and compare its focus and press states. [button_story.rs:736](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L736-L769)
