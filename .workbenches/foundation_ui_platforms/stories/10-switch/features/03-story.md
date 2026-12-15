# Switch gallery example

## Context

The Kit gallery registers [SwitchStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L140) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit capture, dark 73-switch](../../../design/explorer-review/reference/dark/73-switch.jpg)

[Kit capture, light 73-switch](../../../design/explorer-review/reference/light/73-switch.jpg)

## Scenarios

```gherkin
Feature: Switch gallery example

  Rule: The switch stays off and emits no change

    Scenario: Try the disabled switch label
      Given a switch is disabled and off
      When I click its label
      Then the switch stays off and emits no change
```

## Verbs (actions)

I click its label.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I click its label, the switch stays off and emits no change.

## Invariants

A disabled switch emits no change.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Default.** Confirm the labeled switches change independently and their thumbs move on activation. [switch_story.rs:76](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L76-L143)
- **Long labels.** Confirm long text remains readable and the label activates the corresponding switch. [switch_story.rs:146](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L146-L174)
- **Disabled.** Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [switch_story.rs:177](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L177-L193)
- **Color.** Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [switch_story.rs:196](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L196-L227)
- **Panel options.** The  supplies the initial values. The track dimensions come from the public reference control. [reference state](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L43-L54)
