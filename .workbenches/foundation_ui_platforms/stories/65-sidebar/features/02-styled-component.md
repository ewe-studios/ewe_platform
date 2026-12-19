# Sidebar — Styled component

## Context

Check the rendered layout and state.

<!-- story-kit-preview-start -->
[![Light theme. Company Name, Platform, Projects, Jason Lee, breadcrumb, Playground, summary cards and Recent activity](../../../design/explorer-review/reference/light/66-sidebar.jpg)](../../../design/explorer-review/reference/light/66-sidebar.jpg)

Light theme. Company Name, Platform, Projects, Jason Lee, breadcrumb, Playground, summary cards and Recent activity. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Collapse it.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The collapsed icon rail appears on the right.

## Invariants

- The selected route retains its identity after a sidebar placement change.

## Scenarios

```gherkin
Rule: The collapsed icon rail appears on the right

  Scenario: The collapsed icon rail appears on the right
    Given The open sidebar is on the right in Icon mode
    When I collapse it
    Then The collapsed icon rail appears on the right
```

Measure 220 pixels expanded and 48 collapsed in Icon mode. Offcanvas releases all width. Fixed hides the toggle.

## Verification

[Visual criteria](../checks/04-acceptance/visuals.md)

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
