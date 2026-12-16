# Button gallery example

<!-- kit-reference-start -->
## Kit reference for Button

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/button_story.rs`.

Page title — **Button**

Page description — “Displays a button or a component that looks like a button.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Pressed style | — |
| Variants | Visual treatments communicate action priority. |
| Icons | Icons can lead labels or appear in custom content. |
| Progress | Buttons can show determinate progress. |
| Outline | Outlined treatments keep actions visually quiet. |
| Dropdown | A caret indicates an attached menu. |
| Horizontal group | — |
| Vertical group | — |
| Selection group | Groups support single or multiple selection. |
| Icon-only | Compact actions can omit visible labels. |
| Custom size | A fixed pixel size is available for compact icon actions. |
| Custom color | — |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Check](../../../design/kit-icons/check.svg) · [Close](../../../design/kit-icons/close.svg) · [Maximize](../../../design/kit-icons/maximize.svg) · [ChevronDown](../../../design/kit-icons/chevron-down.svg) · [Eye](../../../design/kit-icons/eye.svg) · [Search](../../../design/kit-icons/search.svg) · [LoaderCircle](../../../design/kit-icons/loader-circle.svg) · [Info](../../../design/kit-icons/info.svg) · [ArrowLeft](../../../design/kit-icons/arrow-left.svg) · [Heart](../../../design/kit-icons/heart.svg) · [Bell](../../../design/kit-icons/bell.svg) · [Loader](../../../design/kit-icons/loader.svg)

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/10-button.jpg](../../../design/explorer-review/reference/light/10-button.jpg) | 1141 × 1399 | 232, 297, 397, 510, 610, 675, 775, 840, 940, 1088, 1188, 1301 |
| [light/10-button-page2.jpg](../../../design/explorer-review/reference/light/10-button-page2.jpg) | 1141 × 1399 | 227, 340, 421, 486, 567, 696, 796, 861, 961, 1026, 1126, 1183, 1264, 1329 |
| [dark/10-button.jpg](../../../design/explorer-review/reference/dark/10-button.jpg) | 1141 × 1399 | 232, 297, 397, 510, 610, 675, 775, 840, 940, 1088, 1188, 1301 |

### Icon-only commands and their proportions

![Kit icon-only commands below the selection group](../../../design/explorer-review/reference/light/10-button-page2.jpg)

The heading starts at y=914. The description reads “Compact actions can omit visible labels.”
The frame spans x=271–1124 and y=961–1026. The six centers share y=994.
At Medium, each target measures 32 × 32 pixels. The group spans 272 pixels with five 16-pixel gaps.
The symbols use 16-pixel boxes. Keep the actual drawn strokes inside each box.

| Position | Horizontal target pixels | Symbol | Resting appearance |
| --- | --- | --- | --- |
| 1 | 562–593 | Search | Light lens and handle on near-black |
| 2 | 610–641 | Info | Dark circle, separate dot and upright stem on white with a thin border |
| 3 | 658–689 | Close | Two red diagonal strokes on pale red |
| 4 | 706–737 | Search | Same size, shape and treatment as position 1 |
| 5 | 754–785 | Search | Dark lens and handle inside a white outlined square |
| 6 | 802–833 | ArrowLeft | A left arrow without a resting border or fill |

| Size choice | Each square | Each symbol | Width of all six with gaps |
| --- | --- | --- | --- |
| XSmall | 20 | 12 | 200 |
| Small | 24 | 14 | 224 |
| Medium | 32 | 16 | 272 |
| Large | 32 | 24 | 272 |

Size changes apply to every position. Compact changes label padding on other buttons. It preserves these six square targets.
The separate Custom size heart remains in a 24-pixel square with an 18-pixel symbol.
At rest all four selection controls show off. Info has no permanent loading state.
Loading replaces positions 1 and 6 with LoaderCircle. The other four positions use the standard loader.
Each spinner repeats one turn every 800 milliseconds with acceleration and deceleration. Loading and Disabled both suppress activation.
Turning Loading off restores all six symbols. The row has no visible captions or action report.
The dropdown carets in the example above illustrate the shape. They do not open the toolbar menu.
Kit defines the size rules in `component/src/button/button.rs` lines 695–699 and 741–748 and `component/src/icon.rs` lines 265–269.

```gherkin
Scenario Outline: Change all six icon targets together
  Given the Icon-only section shows six buttons with Loading off
  When I choose <size> in Size
  Then all six targets measure <target> pixels on each side
  And the six centered symbols measure <symbol> pixels on each side
  And the second symbol shows Info
  And the fourth symbol matches the first Search
  And each adjacent pair has 16 pixels of clear space

  Examples:
    | size   | target | symbol |
    | XSmall | 20     | 12     |
    | Small  | 24     | 14     |
    | Medium | 32     | 16     |
    | Large  | 32     | 24     |
```

### Pointer and keyboard behavior

Use the primary pointer button, Enter or Space on an enabled action. Tab and Shift+Tab skip disabled buttons.
If a focused button becomes disabled, it keeps focus until the next move. Its activation stays unavailable.

### Open Button from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/10-button.jpg)

The desktop sidebar places **Button** at position 10, counting Introduction as the first page.
The filter `button` returns Button, DropdownButton in that order. Initially it opens Button.

```gherkin
Scenario: Choose Button among matching titles
  Given the sidebar search contains "button"
  When I choose the row named "Button"
  Then the highlighted row, heading and status name all read "Button"
  And the sidebar search still contains "button"
  And the body shows the Button example
```

### Live Kit observation on Mac

At Medium, Disabled, Loading, Selected and Compact all report off. Six unnamed buttons follow this group. A seventh belongs to Custom size.
The next three buttons read Custom Button, Outline Button and Icon Button. Use the image to identify the unnamed symbols.
<!-- kit-reference-end -->

## Context

The Kit gallery registers [ButtonStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L76) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Button gallery example

  Rule: Press me keeps its busy state

    Scenario: Try the busy Press me example
      Given Loading is on in Options
      When I activate Press me while it loads
      Then Press me keeps its busy state

  Rule: Only a ready custom button responds to the pointer

    Scenario Outline: Custom color · ready · <step>
      Given Disabled and Loading are clear
      And the pointer starts <position>
      When I <action>
      Then all three faces use magenta at <opacity> opacity

      Examples:
        | step | position | action | opacity |
        | Enter | outside | move the pointer inside | 10% |
        | Press | inside | press and hold the pointer | 20% |
        | Release | held inside | release the pointer inside | 10% |
        | Leave | inside after release | move the pointer outside | 20% |

    Scenario Outline: Custom color · disabled · <step>
      Given Disabled is checked and Loading is clear
      And the pointer starts <position>
      When I <action>
      Then Custom Button stays at 15% magenta opacity
      And Outline Button and Icon Button stay at 10% magenta opacity
      And no button accepts an action

      Examples:
        | step | position | action |
        | Enter | outside | move the pointer inside |
        | Press | inside | press and hold the pointer |
        | Release | held inside | release the pointer inside |
        | Leave | inside after release | move the pointer outside |

    Scenario Outline: Custom color · loading · <step>
      Given Loading is checked and Disabled is clear
      And the pointer starts <position>
      When I <action>
      Then all three faces keep the resting 20% magenta fill
      And each shows a spinner and rejects activation

      Examples:
        | step | position | action |
        | Enter | outside | move the pointer inside |
        | Press | inside | press and hold the pointer |
        | Release | held inside | release the pointer inside |
        | Leave | inside after release | move the pointer outside |
```

## Verbs (actions)

I activate Press me while it loads.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I activate Press me while it loads, Press me keeps its busy state.

## Invariants

The loading indicator stays visible until I clear Loading.
The two joined groups stay available during Loading.
Options and Selection group share Disabled, Loading, Selected and Compact.
Only the heart overrides Size. Small Button follows Size.
An activation adds no receipt, status line or counter. Save belongs to the separate application example.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Icons | Use leading Check for Confirm, Close for Abort and Maximize for Maximize. Check also precedes Link and Text Button. Preserve the composed ChevronDown and Eye pair. |
| Progress and Dropdown | Place progress rings before the labels. A trailing Caret uses 75 percent of the normal foreground opacity. |
| Icon-only | Show Search, Info, Close, Search, Search and ArrowLeft in order. The first and last specify LoaderCircle for loading. |
| Custom size and Custom color | Keep Heart in the compact button and Bell before Icon Button in the custom palette. |

### Light · Pressed style, Variants, Icons, Progress, Outline, Dropdown, Horizontal group heading

[![Light · Pressed style, Variants, Icons, Progress, Outline, Dropdown, Horizontal group heading](../../../design/explorer-review/reference/light/10-button.jpg)](../../../design/explorer-review/reference/light/10-button.jpg)

### Light · Dropdown, Horizontal group, Vertical group, Selection group, Icon-only, Custom size, Custom color

[![Light · Dropdown, Horizontal group, Vertical group, Selection group, Icon-only, Custom size, Custom color](../../../design/explorer-review/reference/light/10-button-page2.jpg)](../../../design/explorer-review/reference/light/10-button-page2.jpg)

### Dark · Pressed style, Variants, Icons, Progress, Outline, Dropdown, Horizontal group heading

[![Dark · Pressed style, Variants, Icons, Progress, Outline, Dropdown, Horizontal group heading](../../../design/explorer-review/reference/dark/10-button.jpg)](../../../design/explorer-review/reference/dark/10-button.jpg)

<!-- end Kit sections -->

## Verification

Run all 42 examples in Local and signed Server modes.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Pressed style.** Press the shadowed button and observe the shadow disappear. Release it and verify the normal style returns. [button_story.rs:144](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L144-L153)
- **Variants.** Activate each enabled variant. Check disabled and selected examples independently. [button_story.rs:156](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L156-L267)
- **Icons.** Compare icon placement and icon-only naming. Activate the enabled controls by keyboard. [button_story.rs:270](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L270-L353)
- **Progress.** Compare the four determinate values. Check each ring, accessible value and exact `Installing...` label. [button_story.rs:356](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L356-L386)
- **Outline.** Compare the outlined states by style. Check selection, disabling, and keyboard focus. [button_story.rs:389](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L389-L489)
- **Dropdown.** Compare the caret styles and activate each bound button. Verify a menu action only where the source binds one. [button_story.rs:492](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L492-L559)
- **Horizontal group.** Activate each segment and verify the pressed state and adjacency. Toggle the shared Selected flag separately. [button_story.rs:562](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L562-L590)
- **Vertical group.** Activate each segment and verify the pressed state and vertical focus order. Toggle the shared Selected flag separately. [button_story.rs:593](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L593-L622)
- **Selection group.** Choose different group entries and check that the intended selection changes once. [button_story.rs:625](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L625-L659)
- **Icon-only.** Compare the six symbols without visible labels. Info follows Loading. These examples have no click handler. [button_story.rs:662](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L662-L719)
- **Custom size.** Compare the custom dimensions against the reference and verify the full press target. [button_story.rs:722](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L722-L733)
- **Custom color.** Compare focus and [five pointer states](../checks/04-acceptance/visuals.md#custom-color-pointer-comparison) on each face in both themes. [button_story.rs:736](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L736-L769)

[Section measurements and visual checks](../checks/04-acceptance/visuals.md)
