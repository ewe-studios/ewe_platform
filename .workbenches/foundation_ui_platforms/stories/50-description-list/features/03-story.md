# DescriptionList · Gallery story

## Context

The Kit registers [DescriptionListStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L88) for DescriptionList. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: DescriptionList Gallery story

  Rule: The user can compare layout options

    Scenario: Compare layout options
      Given the description list shows a Markdown value and a separator
      When I enable Vertical and clear Bordered
      Then each label sits above its value and the blank separator follows Author
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare layout options | Each label sits above its value and the blank separator follows Author. |

## Scope

Own the example setup and observation needed to compare layout options. The base and themed features own reusable behavior.

## Laws

L1. Changing appearance preserves the reading order.

## Invariants

I1. A separator remains distinct from term-value entries.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Summary rows | The story supplies text values and a repository link. The rows have no leading symbols. |

### Light · Name, Description, Version, License, Author, Repository, Category, Platform

[![Light · Name, Description, Version, License, Author, Repository, Category, Platform](../../../design/explorer-review/reference/light/22-descriptionlist.jpg)](../../../design/explorer-review/reference/light/22-descriptionlist.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Use the [section measurements and state checks](../checks/04-acceptance/visuals.md).
Run every [gallery scenario](../checks/04-acceptance/gallery.feature) in Local and signed Server modes.
The eight labels use plain text. The values use Markdown. The separator has no text.
The toolbar controls size, orientation and borders. It never changes the three-column grouping.
