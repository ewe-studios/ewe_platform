# Settings gallery example

## Context

The Kit gallery registers [SettingsStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L128) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Settings gallery example

  Rule: The search field shows update and the visible matches include the Auto Update row

    Scenario: Activate Search “update”
      Given the Settings panel offers Search “update”
      When I activate Search “update”
      Then the search field shows update and the visible matches include the Auto Update row
```

## Verbs (actions)

I activate Search “update”.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I activate Search “update”, the search field shows update and the visible matches include the Auto Update row.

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

- **Page and group routes.** General has Appearance, Font, and Other groups. Software Update has Updates. About has Links and additional content. Exercise the applicable controls and assert the described result. [settings_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L133)
- **Toolbar commands.** Toolbar actions open General Font, reveal Line Height or Auto Update, and search for update. Exercise the applicable controls and assert the described result. [settings_story.rs:538](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L538)
- **Nested groups.** Preferences and Application are nested settings groups. Exercise the applicable controls and assert the described result. [settings_story.rs:596](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L596)
- **Appearance.** Open General and select Appearance. Confirm the selected group and visible appearance controls. [settings_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L133)
- **Font.** Open General Font and confirm the Font group is current. [settings_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L133)
- **Other.** Open General Other and confirm the Other group is current. [settings_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L133)
- **Updates.** Open Software Update and confirm Auto Update is in Updates. [settings_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L133)
- **Links.** Open About Links and confirm the Links group is current. [settings_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L133)
- **About content.** Open About and confirm the gallery symbol, GPUI Component and the description precede Links. [settings_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L133)
- **Open General Font.** Activate Open General Font and confirm General opens with Font selected. [settings_story.rs:538](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L538)
- **Reveal Line Height.** Confirm the Line Height row is revealed in Font. [settings_story.rs:538](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L538)
- **Reveal Auto Update.** Confirm the Auto Update row is revealed in Updates. [settings_story.rs:538](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L538)
- **Search “update”.** Confirm the search field reads update and shows Auto Update among its matches. [settings_story.rs:538](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L538)
