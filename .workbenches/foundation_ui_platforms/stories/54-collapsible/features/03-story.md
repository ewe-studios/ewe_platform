# Collapsible — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [CollapsibleStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L82). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L585).

## Verbs (actions)

- Open and close summaries. Change notification checkboxes.
- Activate Billing, Add key and More independently. Open and close both folders.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- On first use, only Push has a check mark. Closing Settings preserves all three values.
- Each trigger changes its own details. Billing, Add key and More leave the examples unchanged.
- The seven sections retain their order and exact content in both delivery modes.

## Invariants

- A child group keeps its own expanded state.

## Scenarios

```gherkin
Rule: Push, Email and SMS appear below the trigger with only Push checked

  Scenario: Push, Email and SMS appear below the trigger with only Push checked
    Given I closed the initially open Notification settings
    When I expand Notification settings
    Then Push, Email and SMS appear below the trigger with only Push checked
```

```gherkin
Rule: The child row appears with its own details still hidden

  Scenario: The child row appears with its own details still hidden
    Given I closed components while ui was closed
    When I open the parent without activating the child
    Then The child row appears with its own details still hidden
```

## Gallery acceptance checks

Check “An interactive element that expands/collapses.” above Basic in each theme.
Compare the initial frame geometry separately. Check all seven section descriptions independently of the page description.

- **Basic**. Expand the basic trigger to show its details. Collapse it to hide them. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L205-L249)
- **Row trigger**. Activate the row and observe its detail content immediately below it. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L256-L278)
- **Bottom trigger**. Use the bottom trigger to reveal the remainder of the card. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L286-L364)
- **Settings**. Expand Notification settings and check each option can keep its value after collapse. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L371-L419)
- **Row actions**. Use a separate row action without expanding the row. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L427-L495)
- **Nested**. Open ui. Check 12-pixel indentation per level. Hover each folder and file. Only the hovered row receives the rounded accent. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L500-L533)
- **Profile**. Close Profile and reopen it. Keep JL and @huacnlee above the three fields. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L540-L575)

## Kit sections and images

[Section measurements and visual checks](../checks/04-acceptance/visuals.md)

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
