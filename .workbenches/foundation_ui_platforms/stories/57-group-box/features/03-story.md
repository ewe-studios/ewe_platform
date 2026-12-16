# GroupBox — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [GroupBoxStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L98). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L67).

## Verbs (actions)

- Toggle Product updates.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- Product updates changes and its neighbor choices stay as they are.

## Invariants

- Changing an option leaves neighboring option values intact.

## Scenarios

```gherkin
Rule: Product updates changes and its neighbor choices stay as they are

  Scenario: Product updates changes and its neighbor choices stay as they are
    Given The Default example shows Email notifications
    When I toggle Product updates
    Then Product updates changes and its neighbor choices stay as they are
```

```gherkin
Rule: Dark alone shows the selected state

  Scenario: Dark alone shows the selected state
    Given The Outlined example offers Light, Dark and System
    When I choose Dark
    Then Dark alone shows the selected state
```

## Gallery acceptance checks

- **Default**. Toggle Product updates and check its two neighbor values. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L74-L105)
- **Filled**. Read the Contributions & activity footer and toggle a switch independently of the other switch. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L108-L141)
- **Outlined**. Choose Dark within Appearance and check that only Dark is selected. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L144-L160)
- **Without Title**. Toggle the profile switch and check that the group has no title space. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L163-L177)
- **Custom Style**. Compare the larger corners and the title and content border styles. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L180-L205)

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Group controls | Keep the notification setting and Light and Dark radio indicators within their groups. The story supplies no standalone heading icon. |

### Light · Default, Filled, Outlined, Without Title, Custom Style

[![Light · Default, Filled, Outlined, Without Title, Custom Style](../../../design/explorer-review/reference/light/32-groupbox.jpg)](../../../design/explorer-review/reference/light/32-groupbox.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
