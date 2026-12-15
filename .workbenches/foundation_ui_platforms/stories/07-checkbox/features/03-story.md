# Checkbox gallery example

## Context

The Kit gallery registers [CheckboxStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L80) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit capture, dark 14-checkbox](../../../design/explorer-review/reference/dark/14-checkbox.jpg)

[Kit capture, light 14-checkbox](../../../design/explorer-review/reference/light/14-checkbox.jpg)

## Scenarios

```gherkin
Feature: Checkbox gallery example

  Rule: Product updates becomes checked with one action and Remember this device remains checked

    Scenario: Focus Product updates and press Space
      Given Product updates is clear and Remember this device is checked
      When I focus Product updates and press Space
      Then Product updates becomes checked with one action and Remember this device remains checked
```

## Verbs (actions)

I focus Product updates and press Space.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I focus Product updates and press Space, Product updates becomes checked with one action and Remember this device remains checked.

## Invariants

Product updates and Remember this device retain separate values.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Default.** Product updates starts clear. Remember this device starts selected. Each accepts changes independently. [checkbox_story.rs:77](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L77-L98)
- **Without label.** The checkbox without text has its own accessible name and changes once per activation. [checkbox_story.rs:101](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L101-L111)
- **Indeterminate.** One selected file gives All files a mixed state. All files selects every file. [checkbox_story.rs:114](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L114-L148)
- **Disabled.** Attempt activation and confirm the disabled checkbox keeps its original value. [checkbox_story.rs:151](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L151-L172)
- **Labels.** Activate the labeled examples and confirm only the corresponding checkbox changes. [checkbox_story.rs:175](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L175-L227)
- **Size controls.** Measure XSmall, Small, Medium and Large on the checkbox without text. Keep selection and count unchanged. [Explorer coverage](../../../checks/explorer-coverage/02-settings.md#checkbox)
- **Reset.** Restore Medium, the initial file selections and zero accepted changes. [Explorer coverage](../../../checks/explorer-coverage/02-settings.md#checkbox)
- **Preview.** Select Notes in the preview and verify mixed selection in the detail. Back restores the card focus and search. [Explorer coverage](../../../checks/explorer-coverage/02-settings.md#checkbox)
