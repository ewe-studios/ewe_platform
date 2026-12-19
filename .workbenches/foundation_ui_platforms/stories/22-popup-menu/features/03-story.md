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

### Keyboard movement in an open menu

Use the [Edit rows](../../19-menu/features/03-story.md#edit) and [scrollable rows](../../19-menu/features/03-story.md#scrollable).
Down starts at the first available choice. Up starts at the last.
Both directions wrap. Skip labels, dividers and disabled rows.
The arrow toward a submenu enters it and selects its first available choice.
The reverse arrow returns to the parent. Follow the physical side when the submenu changes sides.

[See the scenarios for Keyboard navigation wraps within the short popup menu](#scenario-reference-1).

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="Check"> | Check | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/external-link.svg" width="24" height="24" alt="ExternalLink"> | ExternalLink | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-right.svg" width="24" height="24" alt="ChevronRight"> | ChevronRight | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-left.svg" width="24" height="24" alt="ChevronLeft"> | ChevronLeft | 24 × 24 | 2 |

</details>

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

<a id="scenario-reference-1"></a>

### Kit reference – Keyboard navigation wraps within the short popup menu

```gherkin
Rule: Keyboard navigation wraps within the short popup menu
Scenario: Wrap in the short menu
  Given Item 4 has focus in the five-item menu
  When I press Down
  Then Item 0 has focus
  And the caption still reads "Total 100 items"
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
