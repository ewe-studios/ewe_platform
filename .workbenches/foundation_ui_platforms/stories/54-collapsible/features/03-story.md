# Collapsible — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [CollapsibleStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L82). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L585).

## Verbs (actions)

- Expand Notification settings.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- Its options become visible below the trigger.

## Invariants

- A child group keeps its own expanded state.

## Scenarios

```gherkin
Rule: Its options become visible below the trigger

  Scenario: Its options become visible below the trigger
    Given The Settings example shows Notification settings
    When I expand Notification settings
    Then Its options become visible below the trigger
```

```gherkin
Rule: The child row appears with its own details still hidden

  Scenario: The child row appears with its own details still hidden
    Given The Nested example has a closed parent and child
    When I open the parent without activating the child
    Then The child row appears with its own details still hidden
```

## Gallery acceptance checks

- **Basic**. Expand the basic trigger to show its details. Collapse it to hide them. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L205-L249)
- **Row trigger**. Activate the row and observe its detail content immediately below it. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L256-L278)
- **Bottom trigger**. Use the bottom trigger to reveal the remainder of the card. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L286-L364)
- **Settings**. Expand Notification settings and check each option can keep its value after collapse. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L371-L419)
- **Row actions**. Use a separate row action without expanding the row. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L427-L495)
- **Nested**. Open a parent and then test the independent child trigger. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L500-L533)
- **Profile**. Expand the Profile summary and check that its details remain grouped under it. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L540-L575)

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Basic and Row trigger | ChevronsUpDown sits beside the order title. The question uses ChevronRight when closed and ChevronDown when open. |
| Bottom trigger and Settings | The bottom edge switches between ChevronDown and ChevronUp. Notification settings uses a leading disclosure chevron. |
| Row actions | Plus sits beside API Keys. Asterisk marks each key. Ellipsis marks the sample action without opening a menu. |
| Nested and Profile beyond capture | Use Folder and FolderOpen for closed and open branches, File for leaves. Inbox, Calendar and Globe mark Last activity, Online since and Location. |

### Light · Basic, Row trigger, Bottom trigger, Settings, Row actions

[![Light · Basic, Row trigger, Bottom trigger, Settings, Row actions](../../../design/explorer-review/reference/light/16-collapsible.jpg)](../../../design/explorer-review/reference/light/16-collapsible.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
