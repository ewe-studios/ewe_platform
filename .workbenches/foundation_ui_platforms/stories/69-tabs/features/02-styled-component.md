# Tabs — Styled component

## Context

Check the rendered layout and state.

<!-- story-kit-preview-start -->
[![Light theme. Tabs, Underline Tabs, Pill Tabs, Outline Tabs, Segmented Tabs, Folder Tabs, Dynamic Tabs, Filling Space (heading)](../../../design/explorer-review/reference/light/75-tabs.jpg)](../../../design/explorer-review/reference/light/75-tabs.jpg)

Light theme. Tabs, Underline Tabs, Pill Tabs, Outline Tabs, Segmented Tabs, Folder Tabs, Dynamic Tabs, Filling Space (heading). See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Select Documents.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The underline moves to Documents.

## Invariants

- One enabled tab stays selected throughout a rejected activation.

## Scenarios

```gherkin
Rule: The underline moves to Documents

  Scenario: The underline moves to Documents
    Given An underline tab row displays Account and Documents
    When I select Documents
    Then The underline moves to Documents
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

## Layout checks

Compare the [eight measured sections](../checks/04-acceptance/visuals.md).
Check active and disabled styles separately. Check long captions at 60px and Unlimited.
Only the light theme has a matching reference.
