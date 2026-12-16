# Notification — Gallery acceptance

## Context

Kit registers `NotificationStory` for this component. Review both toolbar controls and all eleven sections. These scenarios describe proposed Foundation outcomes.

## Actions

I choose A Notification and B Notification in Keyed. I choose A Notification again. Check that one A notice replaces the earlier A and B stays visible.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I choose A Notification again. One A notice replaces the earlier A and B stays visible.
- L2. When I choose B Notification again, only B changes and A stays visible.

## Invariants

- I1. Each task key identifies at most one visible notice.

## Scenarios

```gherkin
Feature: Notification — Gallery acceptance
  Rule: Each task key identifies at most one visible notice
    Scenario: Distinguish task notices
      Given I choose A Notification and B Notification in Keyed
      When I choose A Notification again
      Then one A notice replaces the earlier A and B stays visible

    Scenario: A and B each appear once
      Given A and B each appear once
      When I choose B Notification again
      Then only B changes and A stays visible
```

## Kit sections and images

[Measured section layouts and source states](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Types and Title and description | Each notice starts with its type symbol. Info uses Info in the information color. Success uses green CircleCheck. Warning uses amber TriangleAlert. Error uses red CircleX. The default plain notice has no type symbol. |
| Lifecycle | Hover the notice to reveal Close at its top trailing corner. Activating Close dismisses it without triggering the body click. |

### Light · Default, Types, Title and description, Unique, Keyed, Action, Lifecycle, Placement per notification (partial)

[![Light · Default, Types, Title and description, Unique, Keyed, Action, Lifecycle, Placement per notification (partial)](../../../design/explorer-review/reference/light/48-notification.jpg)](../../../design/explorer-review/reference/light/48-notification.jpg)

### Light · Unique (continued), Keyed, Action, Lifecycle, Placement per notification, System notification, Custom content, Manual close

[![Light · Unique (continued), Keyed, Action, Lifecycle, Placement per notification, System notification, Custom content, Manual close](../../../design/explorer-review/reference/light/48-notification-page2.jpg)](../../../design/explorer-review/reference/light/48-notification-page2.jpg)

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
| Default | Show Notification adds one entry. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L132-L141) |
| Types | Info, Success, Warning and Error retain distinct treatments. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L144-L201) |
| Title and description | Each title keeps its supporting detail. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L204-L265) |
| Unique | Repeated triggers replace the same type. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L268-L285) |
| Keyed | A and B each retain one entry. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L288-L317) |
| Action | Retry dismisses the notice without a visible result. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L320-L352) |
| Lifecycle | Both paths dismiss. Close skips the body action. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L355-L381) |
| Placement per notification | Only the selected notice changes position. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L384-L399) |
| System notification | System only adds no in-app copy on a supported host. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L404-L449) |
| Custom content | The supplied content replaces the default body. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L452-L466) |
| Manual close | Dismiss All removes only the manual entry. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L471-L497) |
