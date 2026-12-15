# Notification — Gallery acceptance

## Context

Kit registers `NotificationStory` for this component. Use Keyed and Title and description as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

A Notification and B Notification each appear once in Keyed. I choose A Notification again. Check that two notices appear with separate task labels.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I choose A Notification again. Two notices appear with separate task labels.
- L2. When the same cancellation arrives again, the task produces only one cancellation announcement.

## Invariants

- I1. Each task key identifies at most one visible notice.

## Scenarios

```gherkin
Feature: Notification — Gallery acceptance
  Rule: Each task key identifies at most one visible notice
    Scenario: Distinguish task notices
      Given A Notification and B Notification each appear once in Keyed
      When I choose A Notification again
      Then two notices appear with separate task labels

    Scenario: A task has announced cancellation
      Given a task has announced cancellation
      When the same cancellation arrives again
      Then the task produces only one cancellation announcement
```

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 48-notification-page2](../../../design/explorer-review/reference/light/48-notification-page2.jpg) · [light 48-notification](../../../design/explorer-review/reference/light/48-notification.jpg)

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
| Action | Retry invokes one action. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L320-L352) |
| Lifecycle | Closing does not invoke the body action. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L355-L381) |
| Placement per notification | Only the selected notice changes position. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L384-L399) |
| System notification | System only adds no in-app copy on a supported host. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L404-L449) |
| Custom content | The supplied content replaces the default body. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L452-L466) |
| Manual close | The entry remains until Dismiss All. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L471-L497) |
| Panel-level audit | Check the initial state after resetting the panel. I selected two words in the input by touch. I choose Copy. The clipboard receives the final two words once. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs) |
