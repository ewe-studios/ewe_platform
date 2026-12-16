# Dropdown Button gallery example

## Context

The Kit gallery registers [DropdownButtonStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L92) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Dropdown Button gallery example

  Rule: The alternatives close and the last action display stays unchanged

    Scenario: Dismiss the Export alternatives
      Given the Export alternatives are open
      When I press Escape
      Then the alternatives close and the last action display stays unchanged
```

## Verbs (actions)

I press Escape.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I press Escape, the alternatives close and the last action display stays unchanged.

## Invariants

Dismissal preserves the last action.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Split triggers | The separate trailing trigger contains only Caret (ChevronDown). It inherits the button foreground at reduced opacity. It opens the menu independently of the main action. |

### Light · Last action, Basic split, Inner button options, Inherited styling

[![Light · Last action, Basic split, Inner button options, Inherited styling](../../../design/explorer-review/reference/light/26-dropdownbutton.jpg)](../../../design/explorer-review/reference/light/26-dropdownbutton.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Basic split.** Confirm Export reports Exported current view. Check “Export all rows (.csv)” before “Download report (.pdf)”. [dropdown_button_story.rs:137](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L137-L161)
- **Inner button options.** Check “Save as new file…” before “Save as template…” while Save loads. [dropdown_button_story.rs:164](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L164-L189)
- **Inherited styling.** Confirm the trigger inherits Small and ghost from Open latest. [dropdown_button_story.rs:192](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L192-L220)

## Full comparison

Use the [measured layout and state checks](../checks/04-acceptance/visuals.md).
Run all 26 [gallery scenarios](../checks/04-acceptance/gallery.feature) with fresh Local and signed Server fixtures.
Verify the title, description, toolbar and Last action before the three examples.
Reject the old Search submenu, More commands and Reset example.
