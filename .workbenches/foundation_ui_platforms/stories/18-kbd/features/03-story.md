# Kbd gallery example

## Context

The Kit gallery registers [KbdStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L104) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit capture, light 38-kbd](../../../design/explorer-review/reference/light/38-kbd.jpg)

## Scenarios

```gherkin
Feature: Kbd gallery example

  Rule: Each hint displays its own key and reading them emits no command

    Scenario: Read the plus, minus and Escape hints in order
      Given the gallery shows the default keyboard hints
      When I read the plus, minus and Escape hints in order
      Then each hint displays its own key and reading them emits no command
```

## Verbs (actions)

I read the plus, minus and Escape hints in order.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I read the plus, minus and Escape hints in order, each hint displays its own key and reading them emits no command.

## Invariants

Displaying a shortcut hint emits no command action.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Default.** Check all eight hints. Compare the complete plus, minus and Escape strings independently. [kbd_story.rs:51](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/kbd_story.rs#L51-L68)
- **Outlined.** Compare the two letter chords and Enter with their plain versions. Check each border. [kbd_story.rs:71](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/kbd_story.rs#L71-L83)
- **Label.** Read Esc, ⌘1–9, ↑↓ and Enter / Tab exactly. Only the last choice has an outline. [kbd_story.rs:86](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/kbd_story.rs#L86-L99)
