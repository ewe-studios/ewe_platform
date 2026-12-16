# Popup Menu gallery example

<!-- shared-kit-start -->
## Kit reference for this shared example

The resting page shows the popup trigger. Use the Menu story for the available commands and keyboard shortcuts.

[Related Kit page](../../19-menu/features/03-story.md) · [Page measurements](../../19-menu/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![popup menu in the Kit gallery, 43-menu with light theme](../../../design/explorer-review/reference/light/43-menu.jpg)

### Symbols by state

Checked rows use [Check](../../../design/kit-icons/check.svg). External destinations can show [ExternalLink](../../../design/kit-icons/external-link.svg).
Use [ChevronRight](../../../design/kit-icons/chevron-right.svg) for submenus in left-to-right layouts and [ChevronLeft](../../../design/kit-icons/chevron-left.svg) in right-to-left layouts.

Kit source under `crates/component/src` — `menu/popup_menu.rs`.
<!-- shared-kit-end -->

## Context

The [MenuStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L109) panel contains the shared PopupMenu example. PopupMenu has no dedicated Kit panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

See the [related gallery story](../../19-menu/STORY.md).

## Scenarios

```gherkin
Feature: Popup Menu gallery example

  Rule: The popup closes and the selected action is Rename

    Scenario: Choose Rename
      Given the Menu panel shows the popup with Rename and Close
      When I choose Rename
      Then the popup closes and the selected action is Rename
```

## Verbs (actions)

I choose Rename.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I choose Rename, the popup closes and the selected action is Rename.

## Invariants

A successful choice closes the popup.

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).
