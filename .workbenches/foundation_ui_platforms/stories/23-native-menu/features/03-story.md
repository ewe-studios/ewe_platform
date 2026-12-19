# Native Menu gallery example

<!-- kit-reference-start -->
## Kit reference for NativeMenu

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/native_menu_story.rs`.

Page title — **NativeMenu**

Page description — “A menu rendered by the operating system. Unlike `PopupMenu`, it is drawn         by the OS and can extend beyond the window bounds — useful for small windows.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Builder API | Supports disabled items, checked states, and submenus. |
| Menu Items | Existing GPUI menu definitions can be reused directly. |
| Dropdown | A native menu can open from any anchored control. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Github](../../../design/kit-icons/github.svg) · [Inbox](../../../design/kit-icons/inbox.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/github.svg" width="24" height="24" alt="Github"> | Github | 24 × 24 | See drawing |
| <img src="../../../design/kit-icons/inbox.svg" width="24" height="24" alt="Inbox"> | Inbox | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/47-nativemenu.jpg](../../../design/explorer-review/reference/light/47-nativemenu.jpg) | 1141 × 1399 | 203, 332, 432, 561, 661, 726 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 47-nativemenu](../../../design/explorer-review/reference/light/47-nativemenu.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| NativeMenu | 272 | 61 | 129 | 18 |
| Builder API | 272 | 156 | 77 | 12 |
| Supports disabled items, checked states, and submenus. | 272 | 179 | 318 | 11 |
| Right-click here | 641 | 262 | 113 | 15 |
| Menu Items | 272 | 385 | 83 | 12 |
| Existing GPUI menu definitions can be reused directly. | 272 | 408 | 301 | 11 |
| Right-click here | 641 | 491 | 113 | 15 |
| Dropdown | 272 | 614 | 73 | 15 |
| Open Menu | 661 | 689 | 73 | 13 |

</details>

### Retain a native menu check

Open Recent contains project-a and project-b. Its More submenu contains project-c and project-d. Keep the disabled item unavailable.

```gherkin
Rule: The native menu preserves the checked option
Scenario: Retain a native menu check
  Given I right-click the Builder example and toggle Word Wrap
  When I right-click the same example again
  Then Word Wrap shows the opposite check state
  And Open Recent still exposes both submenu levels
```

### Open NativeMenu from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/47-nativemenu.jpg)

The desktop sidebar places **NativeMenu** at position 47, counting Introduction as the first page.
The filter `menu` returns Menu, NativeMenu in that order. Initially it opens Menu.

```gherkin
Rule: The exact NativeMenu title opens the native menu example
Scenario: Choose NativeMenu among matching titles
  Given the sidebar search contains "menu"
  When I choose the row named "NativeMenu"
  Then the highlighted row, heading and status name all read "NativeMenu"
  And the sidebar search still contains "menu"
  And the body shows the NativeMenu example
```

### Native menu positions and hierarchy

Kit `native_menu_story.rs` requests a position four pixels right of each right-click, at the same height.
Open Menu requests the left edge of its container and eight pixels below its bottom.
The operating system controls final placement and can draw outside the window.
A slash below marks a divider.

| Trigger | Ordered contents |
| --- | --- |
| Builder API and Open Menu | Cut, Copy, Paste / Github, Inbox, Search (SVG bytes) / Disabled item, Word Wrap / Open Recent / Select All |
| Open Recent | project-a, project-b / More |
| More | project-c, project-d |
| Menu Items | Copy, Paste / Share |
| Share | Email, Message |

Github, Inbox and Search use their matching drawings. Github opens `https://github.com`.
Disabled item has no action. Word Wrap starts checked. It shares the same state between the two full menus.
The other commands add no result text to the story.

```gherkin
Rule: The menu button reports the native Word Wrap setting
Scenario: Read the same Word Wrap choice from the button
  Given Word Wrap starts checked in the first right-click menu
  When I select Word Wrap there
  Then Open Menu shows Word Wrap unchecked
  And the second right-click menu still offers only Copy, Paste and Share
```


### Live Kit observation on Mac

The search text Menu can leave NativeMenu selected. Its body exposes Open Menu. Select Menu explicitly to reach Edit and Destructive Actions.

<!-- kit-reference-end -->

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
