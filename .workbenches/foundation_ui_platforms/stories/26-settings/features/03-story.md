# Settings gallery example

<!-- kit-reference-start -->
## Kit reference for Settings

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/settings_story.rs`.

Page title — **Settings**

Page description — “A collection of settings groups and items for the application.”

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Settings2](../../../design/kit-icons/settings-2.svg) · [Info](../../../design/kit-icons/info.svg) · [Globe](../../../design/kit-icons/globe.svg) · [Cpu](../../../design/kit-icons/cpu.svg) · [GalleryVerticalEnd](../../../design/kit-icons/gallery-vertical-end.svg)

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/62-settings.jpg](../../../design/explorer-review/reference/light/62-settings.jpg) | 1141 × 1399 | 176, 288 |
| [light/62-settings-page2.jpg](../../../design/explorer-review/reference/light/62-settings-page2.jpg) | 1141 × 1399 | 176 |
| [dark/62-settings.jpg](../../../design/explorer-review/reference/dark/62-settings.jpg) | 1141 × 1399 | 176, 288 |

### Keep appearance settings distinct

In General, group Dark Mode and Auto Switch Theme under Appearance. The help action opens https://gpui-kit.com/.

```gherkin
Scenario: Keep appearance settings distinct
  Given I open General
  When I read the Appearance descriptions
  Then Dark Mode says "Switch between light and dark themes."
  And Auto Switch Theme says "Automatically switch theme based on system settings."
```

### Open Settings from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/62-settings.jpg)

The desktop sidebar places **Settings** at position 62, counting Introduction as the first page.
Searching for `settings` leaves only **Settings**. Keep the heading and status name equal to the selected row.
<!-- kit-reference-end -->

## Context

The Kit gallery registers [SettingsStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L128) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Settings gallery example

  Rule: The search field shows update and the visible matches include the Auto Update row

    Scenario: Activate Search "update"
      Given the Settings panel offers Search "update"
      When I activate Search "update"
      Then the search field shows update and the visible matches include the Auto Update row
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

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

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
Run [all 29 scenarios](../checks/04-acceptance/gallery.feature) in Local and signed Server modes.
Check the toolbar status after each navigation. Verify each page excludes the other pages' rows.
Check reset scope, both lock switches, the search keyword and both numeric limits.
Compare the three About destinations separately from the General help and repository actions.
