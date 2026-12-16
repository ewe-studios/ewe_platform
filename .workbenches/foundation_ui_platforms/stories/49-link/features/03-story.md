# Link · Gallery story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use the underlined documentation link below the guide sentence. The adjacent Open report button has a different purpose.

[Related Kit page](../../78-bubble/features/03-story.md) · [Page measurements](../../78-bubble/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![link in the Kit gallery, 09-bubble-page2 with light theme](../../../design/explorer-review/reference/light/09-bubble-page2.jpg)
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
