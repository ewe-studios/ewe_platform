# Combobox gallery example

<!-- kit-reference-start -->
## Kit reference for Combobox

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/combobox_story.rs`.

Page title — **Combobox**

Page description — “An autocomplete input paired with a searchable dropdown list.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | — |
| Multiple | — |
| Groups | — |
| Disabled items | — |
| Icons | — |
| Check icon | — |
| Footer | — |
| Custom trigger | — |
| Badges | — |
| Maximum selections | — |
| Pinned items | — |
| Rich items | — |
| Overflow | — |
| Count | — |
| Values | Read selected values from each delegate. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Check](../../../design/kit-icons/check.svg) · [Cpu](../../../design/kit-icons/cpu.svg) · [Heart](../../../design/kit-icons/heart.svg) · [Globe](../../../design/kit-icons/globe.svg) · [BookOpen](../../../design/kit-icons/book-open.svg) · [Star](../../../design/kit-icons/star.svg) · [CircleCheck](../../../design/kit-icons/circle-check.svg) · [Plus](../../../design/kit-icons/plus.svg) · [Palette](../../../design/kit-icons/palette.svg) · [Close](../../../design/kit-icons/close.svg)

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/18-combobox.jpg](../../../design/explorer-review/reference/light/18-combobox.jpg) | 1141 × 1399 | 203, 268, 360, 425, 517, 582, 674, 739, 831, 896, 988, 1053, 1145, 1210, 1302, 1367 |
| [light/18-combobox-page2.jpg](../../../design/explorer-review/reference/light/18-combobox-page2.jpg) | 1141 × 1399 | 226, 291, 383, 448, 540, 605, 697, 762, 854, 919, 1011, 1076, 1168, 1329 |

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `up` | Select Up | Shared | `base/src/combobox.rs#L18` |
| `down` | Select Down | Shared | `base/src/combobox.rs#L19` |
| `enter` | Confirm | Shared | `base/src/combobox.rs#L20` |
| `escape` | Cancel | Shared | `base/src/combobox.rs#L30` |

### Choose from grouped food results

Keep Fruits, Vegetables and Beverages separate. Within Vegetables show Carrots, Broccoli and Spinach in order before filtering.

```gherkin
Scenario: Choose from grouped food results
  Given I open the grouped food list with Broccoli disabled
  When I try to select Broccoli
  Then Broccoli remains unselected
  And the current selection stays unchanged
```

### Open Combobox from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/18-combobox.jpg)

The desktop sidebar places **Combobox** at position 18, counting Introduction as the first page.
Searching for `combobox` leaves only **Combobox**. Keep the heading and status name equal to the selected row.

### Position the open dropdown

The default popup leaves six pixels between the trigger and the surface. It starts eight pixels above its final position.
It moves down and fades in over 150 milliseconds. Motion slows near the end. The shadow becomes visible after the surface starts to appear.
Closing removes the surface immediately. Reduced motion shows the final position on the first frame.

Kit sources under `crates` — `component/src/searchable_list/state.rs`, `component/src/popover.rs`.

### Live Kit observation on Mac

The closed page exposes fourteen popup controls and one additional button. Use their section labels to distinguish the controls.
<!-- kit-reference-end -->

## Context

The Kit gallery registers [ComboboxStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L84) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Combobox gallery example

  Rule: React and Angular remain selected

    Scenario: Attempt a third selection
      Given Maximum selections shows React and Angular
      When I try to add Astro
      Then React and Angular remain selected
```

## Verbs (actions)

I try to add Astro.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I try to add Astro, React and Angular remain selected.

## Invariants

The limited example holds at most two selected frameworks.

## Kit sections and images

[Measured section layout](../checks/04-acceptance/visuals.md) · [Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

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

Exercise the example in Local and in-process Server modes for all 34 examples.
The [case mapping](../checks/04-acceptance/check.md#case-mapping) separates the page description from section checks. Run all 30 tests per mode.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Default.** Search for sVeLtE and confirm SvelteKit with Enter. [combobox_story.rs:529](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L529-L537)
- **Multiple.** Choose Next.js and Remix and confirm both remain selected. [combobox_story.rs:540](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L540-L548)
- **Groups.** Choose Tea under Beverages and verify that Tea replaces Apples. [combobox_story.rs:551](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L551-L559)
- **Disabled items.** Try Bananas and Broccoli. Both remain disabled. The trigger keeps Select item.... [combobox_story.rs:562](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L562-L570)
- **Icons.** Confirm industry icons stay beside their corresponding option labels. [combobox_story.rs:573](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L573-L624)
- **Check icon.** Confirm the check appears on the selected framework. [combobox_story.rs:627](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L627-L636)
- **Footer.** Reselect Harvard University and verify it stays checked. [Check the unused prompt and empty search separately](../checks/04-acceptance/visuals.md#footer-review). [combobox_story.rs:639](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L639-L675)
- **Custom trigger.** Confirm the trigger shows the selected framework after the list closes. [combobox_story.rs:678](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L678-L736)
- **Badges.** Remove one framework badge and confirm the other badges remain. [combobox_story.rs:739](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L739-L820)
- **Maximum selections.** With two frameworks selected, attempt a third. Confirm only the first two remain. [combobox_story.rs:823](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L823-L831)
- **Pinned items.** Confirm the pinned choices appear before ordinary results. [combobox_story.rs:834](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L834-L842)
- **Rich items.** Confirm each rich result uses its configured content and can still be selected. [combobox_story.rs:845](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L845-L853)
- **Overflow.** Confirm additional selected items can be reached when the trigger cannot show every selection. [combobox_story.rs:856](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L856-L904)
- **Count.** Confirm the displayed count agrees with the number of selected items. [combobox_story.rs:907](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L907-L955)
- **Values.** Confirm the value record identifies the selected choices. [combobox_story.rs:958](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L958-L990)

## Gallery verification

Open a fresh Combobox panel for each case in Local and in-process Server modes.
Check the full row order, disabled and checked states, trigger content and report after each action.
Compare both scroll positions. Keep the four reports independent.

[Cases](../checks/04-acceptance/gallery.feature) · [Kit images and dimensions](../checks/04-acceptance/visuals.md)
