# Breadcrumb — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [BreadcrumbStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L74). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/breadcrumb_story.rs#L51).

## Verbs (actions)

- Activate Documents.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- The example displays “Selected: Documents”.

## Invariants

- The last breadcrumb remains the current location when an earlier callback runs.

## Scenarios

```gherkin
Rule: The example displays “Selected: Documents”

  Scenario: The example displays “Selected: Documents”
    Given The Interactive example shows Home, Documents, Projects and Current
    When I activate Documents
    Then The example displays “Selected: Documents”
```

```gherkin
Rule: No selected-message appears and Projects stays current

  Scenario: No selected-message appears and Projects stays current
    Given The Default trail reads Home, Documents and Projects
    When I activate its plain Documents crumb
    Then No selected-message appears and Projects stays current
```

## Gallery acceptance checks

- **Default**. Home, Documents and Projects appear in that order with Projects last. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/breadcrumb_story.rs#L56-L64)
- **Interactive**. Activate Documents and read “Selected: Documents”. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/breadcrumb_story.rs#L67-L99)

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Reference image 08-breadcrumb](../../../design/explorer-review/reference/light/08-breadcrumb.jpg)
