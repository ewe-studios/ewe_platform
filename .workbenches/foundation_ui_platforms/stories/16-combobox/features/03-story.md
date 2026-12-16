# Combobox gallery example

## Context

The Kit gallery registers [ComboboxStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L84) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Combobox gallery example

  Rule: Two chips remain selected

    Scenario: Attempt a third selection
      Given the sample permits at most two frameworks and already shows two chips
      When I attempt a third selection
      Then two chips remain selected
```

## Verbs (actions)

I attempt a third selection.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I attempt a third selection, two chips remain selected.

## Invariants

The limited example holds at most two selected frameworks.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Icons and Check icon | Lead industry rows with Cpu for technology, Heart for healthcare, Globe for finance, BookOpen for education and Star for entertainment. Use CircleCheck for the custom selection mark. |
| Footer and Custom trigger | Plus precedes New university. Small primary-colored Palette marks the custom trigger. The default trigger uses a trailing down caret. |
| Badges and results | Small Close removes an individual badge. A small muted Check marks selection. Inbox identifies the empty result state. |

### Light · Default, Multiple, Groups, Disabled items, Icons, Check icon, Footer, Custom trigger

[![Light · Default, Multiple, Groups, Disabled items, Icons, Check icon, Footer, Custom trigger](../../../design/explorer-review/reference/light/18-combobox.jpg)](../../../design/explorer-review/reference/light/18-combobox.jpg)

### Light · Badges, Maximum selections, Pinned items, Rich items, Overflow, Count, Values

[![Light · Badges, Maximum selections, Pinned items, Rich items, Overflow, Count, Values](../../../design/explorer-review/reference/light/18-combobox-page2.jpg)](../../../design/explorer-review/reference/light/18-combobox-page2.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Default.** Choose React and confirm the trigger displays React. [combobox_story.rs:529](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L529-L537)
- **Multiple.** Choose React and Angular and confirm both remain selected. [combobox_story.rs:540](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L540-L548)
- **Groups.** Filter grouped foods and verify results remain under their matching headings. [combobox_story.rs:551](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L551-L559)
- **Disabled items.** Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [combobox_story.rs:562](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L562-L570)
- **Icons.** Confirm industry icons stay beside their corresponding option labels. [combobox_story.rs:573](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L573-L624)
- **Check icon.** Confirm the check appears on the selected framework. [combobox_story.rs:627](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L627-L636)
- **Footer.** Open the university picker and confirm New university appears below the list. [combobox_story.rs:639](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L639-L675)
- **Custom trigger.** Confirm the trigger shows the selected framework after the list closes. [combobox_story.rs:678](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L678-L736)
- **Badges.** Remove one framework badge and confirm the other badges remain. [combobox_story.rs:739](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L739-L820)
- **Maximum selections.** With two frameworks selected, attempt a third. Confirm only the first two remain. [combobox_story.rs:823](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L823-L831)
- **Pinned items.** Confirm the pinned choices appear before ordinary results. [combobox_story.rs:834](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L834-L842)
- **Rich items.** Confirm each rich result uses its configured content and can still be selected. [combobox_story.rs:845](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L845-L853)
- **Overflow.** Confirm additional selected items can be reached when the trigger cannot show every selection. [combobox_story.rs:856](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L856-L904)
- **Count.** Confirm the displayed count agrees with the number of selected items. [combobox_story.rs:907](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L907-L955)
- **Values.** Confirm the value record identifies the selected choices. [combobox_story.rs:958](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L958-L990)
