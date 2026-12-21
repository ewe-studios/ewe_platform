# Link · Gallery story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use the underlined documentation link below the guide sentence. The adjacent Open report button has a different purpose.

[Related Kit page](../../78-bubble/features/03-story.md) · [Page measurements](../../78-bubble/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![link in the Kit gallery, 09-bubble-page2 with light theme](../../../design/explorer-review/reference/light/09-bubble-page2.jpg)

### Two distinct targets in Links and buttons

The outlined bubble starts with “The implementation guide is available online.”
Eight pixels below it, the link reads “Open the component documentation”. Its destination is `https://gpui-kit.com/`.
The next bubble starts 12 pixels below the first. It uses a muted background.
“The generated report is ready.” and the small Open report button share a row with a 12-pixel gap.
Open report has no documentation destination. The Kit example assigns no report action.

[See the scenarios for Report and documentation links dispatch separate actions](#scenario-reference-1).

<!-- shared-kit-end -->

## Context

The Kit registers [BubbleStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L75) for Bubble. The Link example uses this shared story. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: Link Gallery story

  Rule: The user can exercise a shared documentation link

    Scenario: Exercise a shared documentation link
      Given the Bubble example shows Open the component documentation
      When I activate the link by keyboard once
      Then the opener receives https://gpui-kit.com/ once
```

<a id="scenario-reference-1"></a>

### Kit reference – Report and documentation links dispatch separate actions

```gherkin
Rule: Report and documentation links dispatch separate actions
Scenario: Keep report and documentation actions separate
  Given the pointer rests on Open report
  When I press that button
  Then the browser receives no documentation request
  And both bubbles keep their original text
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Exercise a shared documentation link | The opener receives https://gpui-kit.com/ once. |

## Scope

Own the example setup and observation needed to exercise a shared documentation link. The base and themed features own reusable behavior.

## Laws

L1. The shared example uses the destination configured on its documentation link.

## Invariants

I1. A disabled link never calls the opener.

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).
