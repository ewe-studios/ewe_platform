# Native Menu gallery example

## Context

The Kit gallery registers [NativeMenuStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L113) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit capture, light 47-nativemenu](../../../design/explorer-review/reference/light/47-nativemenu.jpg)

## Scenarios

```gherkin
Feature: Native Menu gallery example

  Rule: The story reports the matching menu click

    Scenario: Choose an enabled item from Open Menu
      Given the Native Menu panel is open on a supported host
      When I choose an enabled item from Open Menu
      Then the story reports the matching menu click
```

## Verbs (actions)

I choose an enabled item from Open Menu.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I choose an enabled item from Open Menu, the story reports the matching menu click.

## Invariants

The last click display identifies the item the host reports.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Builder API.** Confirm the host displays the constructed menu and reports the selected item. [native_menu_story.rs:143](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs#L143-L158)
- **Menu Items.** Confirm checked, disabled and nested rows retain their individual states. [native_menu_story.rs:161](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs#L161-L187)
- **Dropdown.** Use Open Menu and confirm the story reports the selected item. [native_menu_story.rs:190](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs#L190-L219)
