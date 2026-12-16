# Select gallery example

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
