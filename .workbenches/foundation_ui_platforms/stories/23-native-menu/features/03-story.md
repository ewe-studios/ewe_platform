# Native Menu gallery example

## Context

The Kit gallery registers [NativeMenuStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L113) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Native Menu gallery example

  Rule: The next builder menu shows Word Wrap clear

    Scenario: Clear Word Wrap in Open Menu
      Given the Native Menu panel is open on a supported host
      When I clear Word Wrap in Open Menu
      Then the next builder menu shows Word Wrap clear
```

## Verbs (actions)

I clear Word Wrap in Open Menu.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I clear Word Wrap in Open Menu, the next builder menu shows Word Wrap clear.

## Invariants

Word Wrap starts checked. Both demo menus read the same setting. No item adds a click report.

## Kit sections and images

[Measured section bounds and live states](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Builder API and Dropdown | Right-click the first area or choose Open Menu. Github and Inbox have their matching icons. Search (SVG bytes) uses search.svg. Word Wrap toggles its check mark. The host draws the menu. |
| Menu Items | Right-click the second area for plain Copy and Paste and the Share submenu with Email and Message. No explicit item icons appear in this definition. |

### Light · Builder API, Menu Items, Dropdown

[![Light · Builder API, Menu Items, Dropdown](../../../design/explorer-review/reference/light/47-nativemenu.jpg)](../../../design/explorer-review/reference/light/47-nativemenu.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes on the simulated desktop.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Builder API.** Check Word Wrap in the menu and compare the next Dropdown menu. [native_menu_story.rs:143](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs#L143-L158)
- **Menu Items.** Check Copy, Paste and the Share submenu with Email and Message. [native_menu_story.rs:161](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs#L161-L187)
- **Dropdown.** Use Open Menu and compare Word Wrap with the builder menu. [native_menu_story.rs:190](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs#L190-L219)
