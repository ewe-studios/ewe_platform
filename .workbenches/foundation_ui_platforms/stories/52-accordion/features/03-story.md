# Accordion — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [AccordionStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L68). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L141).

## Verbs (actions)

- Open and close headers by pointer, Enter or Space. Move focus with Tab.
- Set Size and Options. Try both controls inside the content answer.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- Each group owns its answers. Multiple permits several open answers in each group.
- Disabled blocks both groups. Size, Icons and Bordered change Default only.

## Invariants

- Opening an item in single mode leaves at most one item open.

## Scenarios

```gherkin
Rule: Only the animation answer remains visible in Default

  Scenario: Only the animation answer remains visible in Default
    Given The Default section is in single mode with “Is it accessible?” open
    When I open “Is it animated?”
    Then Only the animation answer remains visible in Default
```

```gherkin
Rule: Its panel stays hidden and the expanded items stay open

  Scenario: Its panel stays hidden and the expanded items stay open
    Given The Disabled item header is visible and closed
    When I activate Disabled item
    Then Its panel stays hidden and the expanded items stay open
```

## Gallery acceptance checks

- **Default**. Open headers respond in single and multiple mode. Check the configured size, borders and disabled item. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L192-L257)
- **Custom style**. Rounded framing and outline appearance keep the header icons and open answer readable. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L260-L315)

## Kit sections and images

[Measured layout, exact text and rejection checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default | A muted ChevronDown at the trailing edge turns up for an open answer. Disabled item omits the chevron. Icons enables leading Info, Inbox and Moon on the first three questions. |
| Custom style | Small muted Settings, Eye and Info precede Account Settings, Privacy & Security and Help & Support. New follows Account Settings. |

### Light · Default, Custom style

[![Light · Default, Custom style](../../../design/explorer-review/reference/light/02-accordion.jpg)](../../../design/explorer-review/reference/light/02-accordion.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
