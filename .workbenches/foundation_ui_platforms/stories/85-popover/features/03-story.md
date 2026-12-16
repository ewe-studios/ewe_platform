# Popover — Gallery acceptance

## Context

Kit registers `PopoverStory` for this component. Use the [eight section checks](../checks/04-acceptance/visuals.md). These scenarios describe proposed Foundation outcomes.

## Actions

Popup Form contains an unsaved edit. I press Escape. Check that the form closes without submitting and Popup Form regains focus.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I press Escape. The form closes without submitting and Popup Form regains focus.
- L2. When I move focus outside before the form closes, the outside control keeps focus.

## Invariants

- I1. Dismissing the form cannot submit its data.

## Scenarios

```gherkin
Feature: Popover — Gallery acceptance
  Rule: Dismissing the form cannot submit its data
    Scenario: Close a temporary form
      Given Popup Form contains an unsaved edit
      When I press Escape
      Then the form closes without submitting and Popup Form regains focus

    Scenario: A form opens above another control
      Given a form opens above another control
      When I move focus outside before the form closes
      Then the outside control keeps focus
```

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Async submenu | Async Menu opens plain Copy and Async Submenu with a trailing ChevronRight in left-to-right layout. Open it to replace Loading... with Loaded Item 1 through Loaded Item 3. |
| Anchor | Arrow toggles the pointer on the popover surface. The trigger itself uses text. |

### Light · Default, Form, List, Right click, Custom style, Async submenu, Boundary (partial)

[![Light · Default, Form, List, Right click, Custom style, Async submenu, Boundary (partial)](../../../design/explorer-review/reference/light/52-popover.jpg)](../../../design/explorer-review/reference/light/52-popover.jpg)

<!-- end Kit sections -->

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Default | Default Open starts visible. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L244-L269) |
| Form | Escape returns focus without submitting. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L272-L287) |
| List | The final list option remains reachable. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L290-L306) |
| Right click | A secondary click opens the panel and Dismiss closes it. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L309-L335) |
| Custom style | The custom radius and shadow surround the custom message. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L338-L353) |
| Async submenu | Three loaded choices replace Loading... one second after Async Menu opens. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L356-L394) |
| Boundary | Both Open triggers keep their panels reachable at both widths. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L397-L435) |
| Anchor | Each edge places the arrow toward its trigger. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L438-L479) |
