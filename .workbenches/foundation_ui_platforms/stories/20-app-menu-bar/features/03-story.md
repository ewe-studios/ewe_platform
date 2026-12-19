# App Menu Bar gallery example

<!-- shared-kit-start -->
## Kit reference for this shared example

The menu belongs to the application window. The Menu story shows related controls. It does not show an open application menu.

[Related Kit page](../../19-menu/features/03-story.md) · [Page measurements](../../19-menu/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

### Application menu groups

Kit `story/src/app_menus.rs` defines four headings. Each slash below means a divider.

| Heading | Items in order |
| --- | --- |
| Application title | About / Open... / Appearance, Language / Quit |
| Edit | Undo, Redo / Cut, Copy, Paste / Delete, Delete Previous Word, Delete Next Word / Find / Select All |
| Go | Go to..., Themes... |
| Help | Documentation / Open Website |

Documentation stays disabled. Open Website uses the same action as Open...
Go to... opens the command palette. Themes... opens the theme chooser.
Appearance lists Light and Dark. Language lists English, 简体中文 and Français.
Each submenu checks the current choice. Update the application and window menus together.
The window bar scrolls horizontally. Escape clears the active heading and restores the previous focus.

[See the scenarios for Appearance changes preserve the selected language](#scenario-reference-1).

<!-- shared-kit-end -->

## Context

The gallery application uses the shared menu bar in the [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/app_menus.rs#L10). The [MenuStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L109) panel is a related menu example. AppMenuBar has no dedicated Kit panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

See the [related gallery story](../../19-menu/STORY.md).

## Scenarios

```gherkin
Feature: App Menu Bar gallery example

  Rule: Edit closes and no item action runs

    Scenario: Dismiss the Edit menu
      Given the shared application menu bar has Edit open
      When I press Escape
      Then Edit closes and no item action runs
```

<a id="scenario-reference-1"></a>

### Kit reference – Appearance changes preserve the selected language

```gherkin
Rule: Appearance changes preserve the selected language
Scenario: Keep the language selection when the appearance changes
  Given I select Français from Language
  When I select Dark from Appearance
  Then Appearance checks only Dark
  And Language still checks only Français
```

## Verbs (actions)

I press Escape.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I press Escape, Edit closes and no item action runs.

## Invariants

Escape closes the current menu without running an item action.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).
