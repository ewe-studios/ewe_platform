# Select gallery example

<!-- kit-reference-start -->
## Kit reference for Select

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/select_story.rs`.

Page title — **Select**

Page description — “Displays a list of options for the user to pick from—triggered by a button.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Search and clear | Search options and clear the value. |
| Menu width | Set trigger and menu widths independently. |
| Disabled | Keep the selected value visible. |
| Title prefix | Prefix the selected value. |
| Menu height | Limit the popup height. |
| Search | Filter options from the popup. |
| Empty | Render a custom empty state. |
| Custom appearance | Compose an appearance-free select with another control. |
| Values | Read selected values from state. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Search](../../../design/kit-icons/search.svg)

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/60-select.jpg](../../../design/explorer-review/reference/light/60-select.jpg) | 1141 × 1399 | 243, 308, 400, 465, 557, 622, 714, 779, 871, 936, 1028, 1093, 1185, 1250, 1342 |
| [light/60-select-page2.jpg](../../../design/explorer-review/reference/light/60-select-page2.jpg) | 1141 × 1399 | 158, 223, 315, 380, 472, 537, 629, 694, 786, 851, 943, 1026, 1118, 1329 |

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `space` | Confirm | Shared | `base/src/select.rs#L18` |
| `up` | Select Up | Shared | `base/src/select.rs#L23` |
| `down` | Select Down | Shared | `base/src/select.rs#L24` |
| `enter` | Confirm | Shared | `base/src/select.rs#L25` |
| `escape` | Cancel | Shared | `base/src/select.rs#L35` |

### Clear the country without losing the fruit

Search and clear uses a 280-pixel country trigger. Group countries by their first letter. Its search prompt reads “Search…”.
Menu width uses a Search symbol on a 280-pixel fruit trigger. The popup spans 400 pixels. Its options include Apple, Orange, Banana, Grape, Pineapple, Watermelon and Avocado.

```gherkin
Scenario: Clear the country without losing the fruit
  Given I choose Banana under Menu width and select a country under Search and clear
  When I clear the country
  Then the country trigger loses its selection
  And the fruit trigger still reads Banana
```

### Open Select from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/60-select.jpg)

The desktop sidebar places **Select** at position 60, counting Introduction as the first page.
The filter `sel` returns Carousel, Select in that order. Initially it opens Carousel.

```gherkin
Scenario: Choose Select among matching titles
  Given the sidebar search contains "sel"
  When I choose the row named "Select"
  Then the highlighted row, heading and status name all read "Select"
  And the sidebar search still contains "sel"
  And the body shows the Select example
```

### Position the open dropdown

The default popup leaves six pixels between the trigger and the surface. It starts eight pixels above its final position.
It moves down and fades in over 150 milliseconds. Motion slows near the end. The shadow becomes visible after the surface starts to appear.
Closing removes the surface immediately. Reduced motion shows the final position on the first frame.

Kit sources under `crates` — `component/src/searchable_list/state.rs`, `component/src/popover.rs`.
<!-- kit-reference-end -->

## Context

The Kit gallery registers [SelectStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L126) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Select gallery example

  Rule: The popup closes and the trigger shows Language: Rust

    Scenario: Confirm Rust
      Given the Language example is open with Go selected
      When I confirm Rust
      Then the popup closes and the trigger shows Language: Rust
```

## Verbs (actions)

I confirm Rust.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I confirm Rust, the popup closes and the trigger shows Language: Rust.

## Invariants

The trigger value and the selected row agree after confirmation.

## Kit sections and images

[Section measurements, icon positions and manual checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Search and clear | Close follows Argentina (AR). Clearing the value restores muted ChevronDown. The selected menu row has a trailing Check. |
| Menu width and Disabled | A small muted Search replaces ChevronDown at the end of the fruit trigger. Disabled retains a faint ChevronDown. Options uses Check for Disabled. |
| Title prefix, Menu height, Search, Empty and Custom appearance | The closed fields use a trailing muted ChevronDown. The custom field keeps the chevron inside the shared border with the text input and Send. |

### Light · Search and clear, Menu width, Disabled, Title prefix, Menu height, Search, Empty, Custom appearance (heading)

[![Light · Search and clear, Menu width, Disabled, Title prefix, Menu height, Search, Empty, Custom appearance (heading)](../../../design/explorer-review/reference/light/60-select.jpg)](../../../design/explorer-review/reference/light/60-select.jpg)

### Light · Disabled (continued), Title prefix, Menu height, Search, Empty, Custom appearance, Values

[![Light · Disabled (continued), Title prefix, Menu height, Search, Empty, Custom appearance, Values](../../../design/explorer-review/reference/light/60-select-page2.jpg)](../../../design/explorer-review/reference/light/60-select-page2.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes with the same fixture.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Search and clear.** Confirm a choice and activate its clear control. The trigger returns to its placeholder. [select_story.rs:221](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L221-L232)
- **Menu width.** Open the width example and compare the popup width and trigger width. Check the longest option remains legible. [select_story.rs:235](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L235-L246)
- **Disabled.** Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [select_story.rs:249](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L249-L258)
- **Title prefix.** Choose a value and verify the UI prefix remains before it. [select_story.rs:261](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L261-L272)
- **Menu height.** Reach an option below the configured popup height by scrolling. [select_story.rs:275](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L275-L287)
- **Search.** Filter the Language popup and confirm the trigger shows the chosen language. [select_story.rs:290](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L290-L302)
- **Empty.** Open Empty and confirm the No Data message. Dismiss it and confirm the stored value is unchanged. [select_story.rs:305](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L305-L321)
- **Custom appearance.** Check that the region picker keeps its selection separate from the phone number field. [select_story.rs:324](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L324-L362)
- **Values.** Confirm the reported selected value matches the trigger after choosing an option. [select_story.rs:365](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L365-L388)
- **Unmatched query.** Type a query with no matching language. Confirm the popup shows its empty result and preserves the prior choice. Clear the query to restore the options. [Explorer coverage](../../../checks/explorer-coverage/02-settings.md#select)
