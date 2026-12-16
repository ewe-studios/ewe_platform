# Breadcrumb — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [BreadcrumbStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L74). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/breadcrumb_story.rs#L51).

## Verbs (actions)

- Compare the paths. Choose each link and each plain label.
- Change the theme and reading direction.

## Scope

The [gallery cases](../checks/04-acceptance/gallery.feature) specify the exact descriptions, labels, actions and results.

## Laws

- Each path is a navigation landmark. A landmark lets a screen reader find related controls.
- Only Interactive exposes links. Its plain Home label does not start or change a selection.
- A link replaces the report below the Interactive path. The example stays on the same page.

## Invariants

Default ends at Projects. Interactive ends at Current. No Reset button or initial report appears.
Each section has a left-aligned heading and description above a bordered example.
Center each trail in its own example. Use plain text without button frames.
Use muted text except for the current location. Use muted chevrons between levels.

## Scenarios

```gherkin
Rule: A selection changes only the report

  Scenario: Start without a report
    Given I can open the component gallery
    When I open Breadcrumb
    Then Default shows Home, Documents and Projects
    And Interactive shows Home, Documents, Projects and Current
    And no selection report or Reset button appears

  Scenario: Report the first selection
    Given Interactive has no report
    When I choose Documents in Interactive
    Then the report reads “Selected: Documents” below Interactive

  Scenario: Replace a selection
    Given the report reads “Selected: Documents”
    When I choose Projects in Interactive
    Then the only report reads “Selected: Projects”

  Scenario: Select the last link
    Given the report reads “Selected: Projects”
    When I choose Current in Interactive
    Then the report reads “Selected: Current” and Current stays last

  Scenario: Leave the report unchanged
    Given the report reads “Selected: Projects”
    When I click Documents in Default
    Then the report still reads “Selected: Projects”
```

## Gallery acceptance checks

- **Default**. Home, Documents and Projects appear in that order with Projects last. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/breadcrumb_story.rs#L56-L64)
- **Interactive**. Activate Documents and read “Selected: Documents”. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/breadcrumb_story.rs#L67-L99)

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Path separators | Place muted ChevronRight between levels in left-to-right order. Use ChevronLeft for reversed direction. Separators are outside the link targets. |

### Light · Default, Interactive

[![Light · Default, Interactive](../../../design/explorer-review/reference/light/08-breadcrumb.jpg)](../../../design/explorer-review/reference/light/08-breadcrumb.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

[Measured Kit layout and rejection checks](../checks/04-acceptance/visuals.md)
