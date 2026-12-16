# Text · Gallery story

<!-- shared-kit-start -->
## Kit reference for this shared example

Read the label and value pairs in DescriptionList. Keep wrapped text within its original value cell.

[Related Kit page](../../50-description-list/features/03-story.md) · [Page measurements](../../50-description-list/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![text in the Kit gallery, 22-descriptionlist with light theme](../../../design/explorer-review/reference/light/22-descriptionlist.jpg)

### Text and emphasis in the shared summary

The DescriptionList example has three columns and a maximum width of 720 pixels.
Name has the value GPUI Component. Description spans all three columns.
Preserve the three paragraphs below. User interface (UI) names the controls a person sees.

> UI components for building fantastic desktop application by using GPUI.
>
> Contains a lot of useful UI components, such as **Button**, **Input**, **Table**, **List**, **Select**, **DatePicker** ...
>
> You can easily create your native desktop application by using GPUI Component.

The next row pairs Version with 0.1.0, License with Apache-2.0 and Author with Longbridge.
A separator precedes Repository. The repository address occupies two columns and reads `https://github.com/longbridge/gpui-kit`.
Category reads “UI, Desktop, Framework”. The last label reads “This is a long label for Platform”.
Its value reads “macOS, Windows, Linux”. Wrapping must keep that value with its own label.

<!-- shared-kit-end -->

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
