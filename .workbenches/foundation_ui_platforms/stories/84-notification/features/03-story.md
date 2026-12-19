# Notification — Gallery acceptance

<!-- kit-reference-start -->
## Kit reference for Notification

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/notification_story.rs`.

Page title — **Notification**

Page description — “Show transient feedback without interrupting the current task.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Show a short message. |
| Types | Use semantic treatments for common outcomes. |
| Title and description | Pair a concise title with supporting detail. |
| Unique | Replace duplicate notifications by type. |
| Keyed | Keep separate unique notifications with keys. |
| Action | Add an inline action to the notification. |
| Lifecycle | Handle body clicks and close events independently. |
| Placement per notification | Override the global placement for a single notification. |
| System notification | Deliver to the OS notification center; click the system notification to refocus the app. macOS shows them only when running from a bundled .app; Windows requires cx.set_app_identity(). |
| Custom content | Render application-owned notification content. |
| Manual close | Keep a notification visible until it is dismissed. |

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/info.svg" width="24" height="24" alt="Info"> | Info | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/circle-check.svg" width="24" height="24" alt="CircleCheck"> | CircleCheck | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/triangle-alert.svg" width="24" height="24" alt="TriangleAlert"> | TriangleAlert | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/circle-x.svg" width="24" height="24" alt="CircleX"> | CircleX | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/close.svg" width="24" height="24" alt="Close"> | Close | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/48-notification.jpg](../../../design/explorer-review/reference/light/48-notification.jpg) | 1141 × 1399 | 239, 304, 392, 457, 545, 610, 698, 763, 851, 916, 1004, 1069, 1157, 1222, 1310 |
| [light/48-notification-page2.jpg](../../../design/explorer-review/reference/light/48-notification-page2.jpg) | 1141 × 1399 | 195, 283, 348, 436, 501, 589, 654, 742, 855, 958, 1023, 1111, 1176, 1264, 1329 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 48-notification](../../../design/explorer-review/reference/light/48-notification.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Notification | 272 | 61 | 125 | 18 |
| Show transient feedback without interrupting the current task. | 272 | 100 | 448 | 15 |
| Default | 272 | 192 | 51 | 12 |
| Show a short message. | 272 | 215 | 126 | 11 |
| Show Notification | 642 | 266 | 112 | 11 |
| Types | 272 | 345 | 42 | 15 |
| Use semantic treatments for common outcomes. | 272 | 368 | 270 | 9 |
| Info | 562 | 419 | 23 | 11 |
| Success | 623 | 419 | 53 | 11 |
| Warning | 713 | 419 | 53 | 14 |
| Error | 804 | 420 | 31 | 10 |
| Title and description | 272 | 497 | 146 | 16 |
| Info | 562 | 572 | 23 | 12 |
| Success | 623 | 572 | 53 | 12 |
| Warning | 713 | 572 | 54 | 15 |
| Error | 804 | 573 | 31 | 10 |
| Unique | 272 | 650 | 50 | 16 |
| Replace duplicate notifications by type. | 272 | 674 | 218 | 11 |
| Unique Notification | 636 | 725 | 122 | 14 |
| Keyed | 272 | 804 | 43 | 15 |
| Keep separate unique notifications with keys. | 272 | 827 | 250 | 11 |
| B Notification | 716 | 878 | 86 | 11 |
| Action | 272 | 957 | 44 | 12 |
| Notification with Title | 630 | 1031 | 136 | 11 |
| Lifecycle | 272 | 1110 | 63 | 15 |
| Handle body clicks and close events independently. | 272 | 1133 | 288 | 11 |
| Click vs Close | 653 | 1184 | 89 | 11 |
| Placement per notification | 272 | 1263 | 188 | 15 |
| TopLeft | 340 | 1337 | 49 | 14 |
| TopRight | 534 | 1337 | 57 | 14 |
| LeftCenter | 631 | 1337 | 68 | 11 |
| RightCenter | 738 | 1337 | 76 | 14 |
| BottomLeft | 854 | 1337 | 71 | 11 |
| TopCenter | 428 | 1338 | 68 | 13 |
| BottomCenter | 965 | 1338 | 90 | 10 |

[Light · 48-notification-page2](../../../design/explorer-review/reference/light/48-notification-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Notification | 272 | 61 | 125 | 18 |
| Show transient feedback without interrupting the current task. | 272 | 99 | 448 | 16 |
| Unique Notification | 636 | 157 | 122 | 14 |
| Keyed | 272 | 236 | 43 | 15 |
| Keep separate unique notifications with keys. | 272 | 259 | 250 | 11 |
| B Notification | 716 | 310 | 86 | 11 |
| Action | 272 | 389 | 44 | 12 |
| Notification with Title | 630 | 463 | 136 | 11 |
| Lifecycle | 272 | 541 | 63 | 16 |
| Handle body clicks and close events independently. | 272 | 565 | 288 | 11 |
| Click vs Close | 653 | 608 | 89 | 28 |
| Placement per notification | 272 | 695 | 188 | 15 |
| TopLeft | 340 | 769 | 49 | 14 |
| TopRight | 534 | 769 | 57 | 14 |
| LeftCenter | 631 | 769 | 68 | 11 |
| RightCenter | 738 | 769 | 76 | 14 |
| BottomLeft | 854 | 769 | 71 | 11 |
| TopCenter | 428 | 770 | 68 | 13 |
| BottomCenter | 965 | 770 | 90 | 10 |
| BottomRight | 658 | 817 | 79 | 14 |
| System notification | 272 | 896 | 137 | 15 |
| System only | 580 | 985 | 78 | 14 |
| In-app and system | 697 | 985 | 118 | 14 |
| Custom content | 272 | 1064 | 115 | 12 |
| Render application-owned notification content. | 272 | 1087 | 261 | 11 |
| Show Custom Notification | 615 | 1138 | 166 | 11 |
| Manual close | 272 | 1217 | 94 | 12 |
| Keep a notification visible until it is dismissed. | 272 | 1240 | 254 | 11 |
| Show | 627 | 1291 | 34 | 11 |
| Dismiss All | 701 | 1291 | 68 | 11 |

</details>

### Replace a repeated unique notification

The default trigger produces “This is a notification.” The unique example uses “This is a unique notification.”

```gherkin
Rule: A repeated unique notification replaces the previous notice
Scenario: Replace a repeated unique notification
  Given one unique notification is still visible
  When I press its trigger again
  Then only one copy of "This is a unique notification." remains
```

### Open Notification from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/48-notification.jpg)

The desktop sidebar places **Notification** at position 48, counting Introduction as the first page.
Searching for `notification` leaves only **Notification**. Keep the heading and status name equal to the selected row.

### Pause automatic dismissal

Use 400 milliseconds for entry and 200 milliseconds for exit. An automatic notice has five seconds of visible time.
Hover or focus expands the stack and pauses the countdown. Resume the remaining time after both leave.
Manual notices remain until dismissal.

```gherkin
Rule: Hovering over the stack pauses automatic notification dismissal
Scenario: Keep an automatic notice while reading it
  Given the automatic notice has entered and remains visible
  When I hover over its stack for six seconds
  Then the notice stays visible throughout the hover
  And the stack stays expanded
```

Kit sources under `crates` — `component/src/notification.rs`, `base/src/toast.rs`.

### Symbols by state

Information uses [Info](../../../design/kit-icons/info.svg). Success uses [CircleCheck](../../../design/kit-icons/circle-check.svg). Warning uses [TriangleAlert](../../../design/kit-icons/triangle-alert.svg). Error uses [CircleX](../../../design/kit-icons/circle-x.svg). The close action uses [Close](../../../design/kit-icons/close.svg).

Kit source under `crates/component/src` — `notification.rs`.

### Live Kit observation on Mac

Placement starts at TopRight. Max items starts at 10. Show Notification precedes two separate sets of Info, Success, Warning and Error.
The next actions read Unique Notification, A Notification, B Notification, Notification with Title and Click vs Close.


### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Title and description, first | All changes saved |
| Title and description, second | Payment received |
| Title and description, third | Connection unstable |
| Title and description, fourth | Request failed |
| Action, heading | Uh oh! Something went wrong. |
| Action, message | There was a problem with your request. |
| Lifecycle, heading | on_click vs on_close |
| System notification, heading | Build finished |


### Compare notification destinations

Kit `notification_story.rs` uses the title Build finished for both commands.
Use a desktop that permits system notifications. The operating system controls the appearance of its notification center.

```gherkin
Rule: Delivery settings control whether notices appear in the system or both surfaces
Scenario: Deliver to the system alone
  Given the notification center accepts deliveries
  When I choose System only
  Then Build finished says “Delivered straight to the notification center.”
  And no in-app toast appears

Scenario: Deliver to both surfaces
  Given the notification center accepts deliveries
  When I choose In-app and system
  Then both surfaces show Build finished
  And both read “Shown as a toast and in the notification center.”
  And the in-app toast stays visible until dismissed
```

<!-- kit-reference-end -->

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
