# Settings gallery example

## Context

The Kit gallery registers [SettingsStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L128) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- kit-reference-start -->
## Kit reference for Settings

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/settings_story.rs`.

Page title — **Settings**

Page description — “A collection of settings groups and items for the application.”

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Settings2](../../../design/kit-icons/settings-2.svg) · [Info](../../../design/kit-icons/info.svg) · [Globe](../../../design/kit-icons/globe.svg) · [Cpu](../../../design/kit-icons/cpu.svg) · [GalleryVerticalEnd](../../../design/kit-icons/gallery-vertical-end.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/settings-2.svg" width="24" height="24" alt="Settings2"> | Settings2 | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/info.svg" width="24" height="24" alt="Info"> | Info | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/globe.svg" width="24" height="24" alt="Globe"> | Globe | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/cpu.svg" width="24" height="24" alt="Cpu"> | Cpu | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/gallery-vertical-end.svg" width="24" height="24" alt="GalleryVerticalEnd"> | GalleryVerticalEnd | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/search.svg" width="24" height="24" alt="Search"> | Search | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/undo-2.svg" width="24" height="24" alt="Undo2"> | Undo2 | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/62-settings.jpg](../../../design/explorer-review/reference/light/62-settings.jpg) | 1141 × 1399 | 176, 288 |
| [light/62-settings-page2.jpg](../../../design/explorer-review/reference/light/62-settings-page2.jpg) | 1141 × 1399 | 176 |
| [dark/62-settings.jpg](../../../design/explorer-review/reference/dark/62-settings.jpg) | 1141 × 1399 | 176, 288 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 62-settings](../../../design/explorer-review/reference/light/62-settings.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Settings | 272 | 61 | 89 | 23 |
| Reveal Line Height | 431 | 150 | 119 | 14 |
| Preferences | 276 | 244 | 66 | 9 |
| Appearance | 522 | 256 | 86 | 15 |
| Appearance | 300 | 304 | 77 | 13 |
| Dark Mode | 539 | 309 | 69 | 11 |
| Switch between light and dark themes. | 539 | 331 | 245 | 13 |
| Font | 301 | 336 | 28 | 10 |
| Other | 301 | 367 | 36 | 11 |
| Auto Switch Theme | 538 | 368 | 125 | 11 |
| Automatically switch theme based on system | 539 | 390 | 288 | 13 |
| Application | 275 | 400 | 63 | 11 |
| settings. | 539 | 413 | 54 | 14 |
| resettable | 539 | 450 | 64 | 11 |
| Enable/Disable reset button for settings. | 539 | 472 | 254 | 13 |
| Group Variant | 539 | 509 | 87 | 14 |
| Select the variant for setting groups. | 539 | 531 | 234 | 14 |
| Group Size | 539 | 568 | 69 | 14 |
| Select the size for the setting group. | 539 | 590 | 233 | 14 |
| Font | 522 | 660 | 31 | 12 |
| Font Family | 539 | 713 | 73 | 14 |
| Select the font family for the story. | 539 | 735 | 221 | 13 |
| Font Size | 539 | 772 | 58 | 11 |
| Adjust the font size for better readability between 8 | 539 | 794 | 330 | 13 |
| and 72. | 539 | 817 | 46 | 11 |
| Line Height | 539 | 854 | 72 | 14 |
| Adjust the line height for better readability between | 539 | 876 | 329 | 13 |
| 8 and 32. | 539 | 900 | 56 | 10 |
| Font preferences apply to this story only. | 522 | 947 | 259 | 14 |
| Other | 522 | 1000 | 40 | 12 |
| Disable Settings | 539 | 1053 | 104 | 14 |
| Lock the other settings. | 539 | 1075 | 151 | 14 |
| Find me by searching for my sibling | 539 | 1134 | 226 | 14 |
| View source, report issues, and follow project updates. | 538 | 1176 | 395 | 16 |
| Density | 539 | 1219 | 48 | 14 |
| A custom element field with reset support via | 539 | 1241 | 290 | 13 |
| CLI Path | 539 | 1301 | 52 | 11 |
| Path to the CLI executable. | 539 | 1323 | 168 | 11 |

[Light · 62-settings-page2](../../../design/explorer-review/reference/light/62-settings-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Settings | 272 | 61 | 89 | 23 |
| A collection of settings groups and items for the application. | 272 | 100 | 433 | 15 |
| Reveal Line Height | 431 | 150 | 119 | 14 |
| Reveal Auto Update | 577 | 150 | 126 | 14 |
| Switch between light and dark themes. | 539 | 238 | 245 | 14 |
| Preferences | 276 | 244 | 66 | 9 |
| Auto Switch Theme | 538 | 275 | 125 | 11 |
| Automatically switch theme based on system | 538 | 297 | 290 | 14 |
| settings. | 539 | 320 | 54 | 14 |
| Font | 301 | 336 | 28 | 10 |
| resettable | 539 | 357 | 64 | 11 |
| Other | 301 | 367 | 36 | 11 |
| Enable/Disable reset button for settings. | 539 | 379 | 257 | 14 |
| Application | 275 | 400 | 63 | 11 |
| Group Variant | 539 | 416 | 87 | 14 |
| Select the variant for setting groups. | 539 | 438 | 234 | 14 |
| Group Size | 539 | 475 | 69 | 14 |
| Select the size for the setting group. | 539 | 497 | 233 | 14 |
| Font | 522 | 567 | 31 | 12 |
| Font Family | 539 | 620 | 73 | 14 |
| Select the font family for the story. | 539 | 642 | 221 | 14 |
| Font Size | 539 | 679 | 58 | 11 |
| Adjust the font size for better readability between 8 | 538 | 701 | 331 | 14 |
| and 72. | 539 | 724 | 46 | 11 |
| Line Height | 539 | 761 | 72 | 14 |
| Adjust the line height for better readability between | 538 | 783 | 330 | 14 |
| 8 and 32. | 539 | 807 | 59 | 10 |
| Font preferences apply to this story only. | 522 | 854 | 261 | 14 |
| Other | 522 | 907 | 40 | 12 |
| Disable Settings | 539 | 960 | 104 | 14 |
| Lock the other settings. | 539 | 982 | 151 | 14 |
| Foo | 539 | 1020 | 23 | 10 |
| Find me by searching for my sibling | 539 | 1041 | 226 | 14 |
| View source, report issues, and follow project updates. | 538 | 1083 | 395 | 16 |
| Density | 539 | 1126 | 48 | 14 |
| CLI Path | 539 | 1208 | 52 | 11 |
| Path to the CLI executable. | 539 | 1230 | 168 | 11 |
| with width 100%. | 538 | 1276 | 106 | 11 |

[Dark · 62-settings](../../../design/explorer-review/reference/dark/62-settings.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Settings | 272 | 61 | 89 | 22 |
| A collection of settings groups and items for the application. | 272 | 100 | 433 | 15 |
| Reveal Line Height | 431 | 150 | 119 | 14 |
| Reveal Auto Update | 577 | 150 | 126 | 13 |
| Preferences | 276 | 244 | 66 | 9 |
| Appearance | 522 | 256 | 86 | 15 |
| Dark Mode | 539 | 309 | 69 | 11 |
| Switch between light and dark themes. | 539 | 332 | 245 | 12 |
| Font | 301 | 336 | 28 | 10 |
| Other | 301 | 367 | 36 | 11 |
| Auto Switch Theme | 538 | 368 | 125 | 11 |
| Automatically switch theme based on system | 539 | 391 | 288 | 12 |
| Application | 275 | 400 | 63 | 11 |
| settings. | 539 | 415 | 54 | 11 |
| resettable | 539 | 450 | 64 | 11 |
| Enable/Disable reset button for settings. | 539 | 472 | 254 | 13 |
| Group Variant | 539 | 509 | 87 | 14 |
| Outline | 1027 | 521 | 45 | 11 |
| Select the variant for setting groups. | 539 | 531 | 234 | 13 |
| Group Size | 539 | 568 | 69 | 14 |
| Select the size for the setting group. | 539 | 591 | 233 | 12 |
| Font | 522 | 660 | 31 | 12 |
| Font Family | 539 | 713 | 73 | 14 |
| Select the font family for the story. | 539 | 735 | 221 | 13 |
| Font Size | 539 | 772 | 59 | 11 |
| Adjust the font size for better readability between 8 | 539 | 794 | 330 | 13 |
| and 72. | 539 | 818 | 46 | 10 |
| Line Height | 539 | 854 | 72 | 14 |
| Adjust the line height for better readability between | 539 | 869 | 329 | 28 |
| 8 and 32. | 539 | 900 | 55 | 10 |
| Font preferences apply to this story only. | 522 | 947 | 259 | 13 |
| Other | 522 | 1000 | 40 | 12 |
| Disable Settings | 539 | 1053 | 104 | 14 |
| Lock the other settings. | 539 | 1076 | 151 | 12 |
| Foo | 539 | 1113 | 23 | 10 |
| Find me by searching for my sibling | 539 | 1135 | 226 | 12 |
| View source, report issues, and follow project updates. | 538 | 1177 | 395 | 15 |
| Density | 539 | 1219 | 48 | 14 |
| A custom element field with reset support via | 539 | 1242 | 290 | 12 |
| CLI Path | 539 | 1301 | 53 | 11 |
| Path to the CLI executable. | 539 | 1324 | 168 | 10 |

</details>

### Keep appearance settings distinct

In General, group Dark Mode and Auto Switch Theme under Appearance. The help action opens https://gpui-kit.com/.

[See the scenarios for Appearance settings retain separate values](#scenario-reference-1).

### Open Settings from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/62-settings.jpg)

The desktop sidebar places **Settings** at position 62, counting Introduction as the first page.
Searching for `settings` leaves only **Settings**. Keep the heading and status name equal to the selected row.

### Symbols by state

The search field uses [Search](../../../design/kit-icons/search.svg). A reset action uses [Undo2](../../../design/kit-icons/undo-2.svg).

Kit source under `crates/component/src` — `setting/page.rs`, `setting/settings.rs`.

### Live Kit observation on Mac

General starts open under Preferences. The children read Appearance, Font and Other.
Application contains Software Update and About. Dark Mode and Auto Switch Theme start off. The resettable switch starts on.
Group Variant reads Outline. Group Size reads Medium. Font Family reads Arial. Font Size reads 14 and Line Height reads 12.
Disable Settings and Foo start off. Repository... precedes Comfortable and Compact. The path reads `/usr/local/bin/bash`.

[See the scenarios for The settings search stays within its own page](#scenario-reference-2).


### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Font, size | Adjust the font size for better readability between 8 and 72. |
| Font, line height | Adjust the line height for better readability between 8 and 32. |
| Other, custom field | A custom element field with reset support via `on_reset`. |
| Update group | Updates |
| Update notifications | Receive notifications about updates and news. |
| Automatic updates | Automatically download and install updates. |
| Application name | GPUI Component |
| Links group | Links |
| Repository link | Open the GitHub repository in your default browser. |
| Website action | Website... |
| Website description | Official website and documentation for the GPUI Component. |
| Font shortcut | Open General › Font |
| Search shortcut | Search "update" |

Open General › Font navigates to the Font group. Search "update" puts update in the query field.
Keep the search result separate from the Font shortcut.


### Read all three destinations under Links

The table reproduces the choices in Kit `settings_story.rs`. The button labels end with three periods.

| Setting | Button | Description | Destination |
| --- | --- | --- | --- |
| GitHub Repository | Repository... | Open the GitHub repository in your default browser. | `https://github.com/longbridge/gpui-kit` |
| Documentation | Rust Docs... | Rust doc for the `gpui-component` crate. | `https://docs.rs/gpui-component` |
| Website | Website... | Official website and documentation for the GPUI Component. | `https://gpui-kit.com/` |

The Website button uses an outline. Each button opens only the destination on its own row.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Settings in the component gallery

  Rule: Open Settings. Preferences contains General and Application contains Software Update and About

    Scenario: Open Settings
      Given I have the component gallery open
      When I open Settings
      Then Preferences contains General and Application contains Software Update and About
      And Outline is the initial group style
      And Open General › Font, Reveal Line Height, Reveal Auto Update and Search "update" appear above the settings

  Rule: Read Appearance. Dark Mode is off in light mode, Auto Switch Theme is unchecked and resettable is on

    Scenario: Read Appearance
      Given General is visible
      When I read Appearance
      Then Dark Mode is off in light mode, Auto Switch Theme is unchecked and resettable is on
      And Group Variant offers Normal, Outline and Fill and Group Size offers Medium, Small and XSmall

  Rule: Opening General at Font shows Font Family, Font Size and Line Height

    Scenario: Choose Open General › Font
      Given another group is open
      When I choose Open General › Font
      Then Font appears with Font Family, Font Size and Line Height
      And the footer reads "Font preferences apply to this story only."

  Rule: Reveal Line Height opens General and scrolls to the tinted row

    Scenario: Choose Reveal Line Height
      Given Font is offscreen
      When I choose Reveal Line Height
      Then General becomes current and Line Height scrolls into view with a tint
      And the keyboard focus stays on the initiating control

  Rule: Reveal Auto Update opens Software Update and scrolls to the setting

    Scenario: Choose Reveal Auto Update
      Given General is open
      When I choose Reveal Auto Update
      Then Software Update becomes current and Auto Update scrolls into view inside Updates
      And the row gains a tint without taking the keyboard focus

  Rule: Search for update. Only Application and Software Update remain with Updates, Enable Notifications and Auto Update

    Scenario: Search for update
      Given General is visible
      When I search for update
      Then only Application and Software Update remain with Updates, Enable Notifications and Auto Update
      And the search field reads update and both switches stay on

  Rule: Clear the search. The full settings navigation returns without resetting any values

    Scenario: Clear the search
      Given the update results are visible
      When I clear the search
      Then the full settings navigation returns without resetting any values

  Rule: Choose Courier New. The setting reports Courier New without changing the surrounding application font

    Scenario: Choose Courier New
      Given the font starts at Arial
      When I choose Courier New
      Then the setting reports Courier New without changing the surrounding application font

  Rule: Font Size stays at its upper limit of 72 without changing Line Height

    Scenario: Try to increase Font Size
      Given Font Size is 72
      When I try to increase Font Size
      Then the value stays at 72 and Line Height stays unchanged

  Rule: Line Height stays at its lower limit of 8 without changing Font Size

    Scenario: Try to decrease Line Height
      Given Line Height is 8
      When I try to decrease Line Height
      Then the value stays at 8 and Font Size stays unchanged

  Rule: Choose Outline. Each group gains an outline while its values stay intact

    Scenario: Choose Outline
      Given Group Variant is Normal
      When I choose Outline
      Then each group gains an outline while its values stay intact

  Rule: Choose Compact. The custom field reports Compact and offers reset when reset is enabled

    Scenario: Choose Compact
      Given Density is Comfortable
      When I choose Compact
      Then the custom field reports Compact and offers reset when reset is enabled

  Rule: Reset restores Comfortable on General

    Scenario: Reset the changed setting on General
      Given only Density has changed to Compact on General
      When I choose Reset All on General
      Then the field reads Comfortable again

  Rule: Enable Disable Settings. Font Size and Line Height stop accepting edits while Foo and Disable Settings remain available

    Scenario: Enable Disable Settings
      Given the other controls are editable
      When I enable Disable Settings
      Then Font Size and Line Height stop accepting edits while Foo and Disable Settings remain available

  Rule: Release Disable Settings. Foo turns off and Font Size accepts an increase from 14 to 15

    Scenario: Release Disable Settings
      Given the settings are locked
      When I release Disable Settings
      Then Foo turns off and Font Size accepts an increase from 14 to 15

  Rule: Toggle Auto Update. Auto Update turns off and Enable Notifications stays on

    Scenario: Toggle Auto Update
      Given Updates is visible
      When I toggle Auto Update
      Then Auto Update turns off and Enable Notifications stays on
      And Reset All restores both switches to on

  Rule: Read Links. GitHub Repository, Documentation and Website appear in that order below the centered GalleryVerticalEnd, GPUI Component and its description

    Scenario: Read Links
      Given About is open
      When I read Links
      Then GitHub Repository, Documentation and Website appear in that order below the centered GalleryVerticalEnd, GPUI Component and its description

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | A collection of settings groups and items for the application. |

  Rule: Foo shows the current settings lock state

    Scenario: Inspect Foo
      Given Disable Settings is on
      When I inspect Foo
      Then Foo reflects the same lock state

  Rule: Search for Bar. Only Foo appears in General under Other and the lock stays off

    Scenario: Search for Bar
      Given the settings search is empty
      When I search for Bar
      Then only Foo appears in General under Other and the lock stays off

  Rule: Choose Fill. A filled surface replaces the outline without changing the font settings

    Scenario: Choose Fill
      Given the font group uses Outline
      When I choose Fill
      Then a filled surface replaces the outline without changing the font settings

  Rule: Choose Normal. The group returns to the plain layout with its values intact

    Scenario: Choose Normal
      Given Fill is selected
      When I choose Normal
      Then the group returns to the plain layout with its values intact

  Rule: Read Font and Other before editing. Font Family shows Arial, Font Size shows 14 and Line Height shows 12

    Scenario: Read Font and Other before editing
      Given General opens with its original values
      When I inspect Font and Other
      Then Font Family shows Arial, Font Size shows 14 and Line Height shows 12
      And CLI Path appears above its description and the full-width input reads /usr/local/bin/bash

  Rule: Editing CLI Path displays the new command path

    Scenario: Edit the command path
      Given Disable Settings is off
      When I replace the CLI Path value with /bin/sh
      Then CLI Path reads /bin/sh

  Rule: The settings lock keeps CLI Path at its last value

    Scenario: Lock the command path
      Given Disable Settings is on and CLI Path reads /bin/sh
      When I try to type in CLI Path
      Then the unavailable field keeps /bin/sh

  Rule: Reset restores the default CLI Path

    Scenario: Reset the command path
      Given CLI Path is the only changed value on General and resets are enabled
      When I choose Reset All on General
      Then CLI Path returns to /usr/local/bin/bash

  Rule: Repository opens the project on GitHub

    Scenario: Open Repository...
      Given About shows the Links group
      When I choose Repository...
      Then the requested destination is https://github.com/longbridge/gpui-kit

  Rule: Rust Docs opens the component documentation

    Scenario: Open Rust Docs...
      Given About shows the Links group
      When I choose Rust Docs...
      Then the requested destination is https://docs.rs/gpui-component

  Rule: Website opens the Kit home page

    Scenario: Open Website...
      Given About shows the Links group
      When I choose Website...
      Then the requested destination is https://gpui-kit.com/
```

<!-- gallery-cases-end -->

```gherkin
Feature: Settings gallery example

  Rule: The search field shows update and the visible matches include the Auto Update row

    Scenario: Activate Search "update"
      Given the Settings panel offers Search "update"
      When I activate Search "update"
      Then the search field shows update and the visible matches include the Auto Update row
```

<a id="scenario-reference-1"></a>

### Kit reference – Appearance settings retain separate values

```gherkin
Rule: Appearance settings retain separate values
Scenario: Keep appearance settings distinct
  Given I open General
  When I read the Appearance descriptions
  Then Dark Mode says "Switch between light and dark themes."
  And Auto Switch Theme says "Automatically switch theme based on system settings."
```

<a id="scenario-reference-2"></a>

### Kit reference – The settings search stays within its own page

```gherkin
Rule: The settings search stays within its own page
Scenario: Search settings without changing the gallery page
  Given General shows Appearance, Font and Other
  When I choose Search "update"
  Then the settings search field contains "update"
  And the result reads "Showing: Software Update"
  And only Software Update remains under Application
  And Enable Notifications and Auto Update both show on
  And the gallery still selects Settings
```

## Verbs (actions)

I activate Search "update".

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I activate Search "update", the search field shows update and the visible matches include the Auto Update row.

## Invariants

A search query can reveal a row without changing its stored value.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Navigation | Search precedes the search field. Settings2 leads General. Cpu leads Software Update. Info leads About. An expanded page has a downward disclosure mark. |
| General | The small Info after General opens the Kit website. Undo2 appears at the trailing edge for Reset All when reset is available. It is visible in the dark capture. |
| Appearance, Font and Other | ChevronDown follows selector values. Minus and Plus flank Font Size and Line Height. Globe precedes Repository... in Other. |
| About | A large GalleryVerticalEnd appears in the About content. |

### Light · General with Appearance, Font and Other (partial), Preferences and Application navigation

[![Light · General with Appearance, Font and Other (partial), Preferences and Application navigation](../../../design/explorer-review/reference/light/62-settings.jpg)](../../../design/explorer-review/reference/light/62-settings.jpg)

### Light · General with Appearance (continued), Font and Other, Preferences and Application navigation

[![Light · General with Appearance (continued), Font and Other, Preferences and Application navigation](../../../design/explorer-review/reference/light/62-settings-page2.jpg)](../../../design/explorer-review/reference/light/62-settings-page2.jpg)

### Dark · General with Appearance, Font and Other (partial), Preferences and Application navigation

[![Dark · General with Appearance, Font and Other (partial), Preferences and Application navigation](../../../design/explorer-review/reference/dark/62-settings.jpg)](../../../design/explorer-review/reference/dark/62-settings.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

Use the [section measurements and exact content](../checks/04-acceptance/visuals.md).
Run [all 29 scenarios](#scenarios) in Local and signed Server modes.
Check the toolbar status after each navigation. Verify each page excludes the other pages' rows.
Check reset scope, both lock switches, the search keyword and both numeric limits.
Compare the three About destinations separately from the General help and repository actions.
