# Settings gallery example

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
