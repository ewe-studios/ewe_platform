# Text · Gallery story

## Context

The Kit registers [DescriptionListStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L88) for DescriptionList. The Text example uses this shared story. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: Text Gallery story

  Rule: The user can read a rich description value

    Scenario: Read a rich description value
      Given a Description List row contains a formatted value
      When I render the shared example in both themes
      Then the value remains readable and uses the same text in both themes
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Read a rich description value | The value remains readable and uses the same text in both themes. |

## Scope

Own the example setup and observation needed to read a rich description value. The base and themed features own reusable behavior.

## Laws

L1. A rich description value retains its label association.

## Invariants

I1. Display style does not change the link destination.

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).
