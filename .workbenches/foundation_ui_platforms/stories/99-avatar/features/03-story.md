# Feature: Avatar — Story

## Context

This example tracks the portrait and fallback. Kit registers `AvatarStory` for this panel. Compare named and unnamed portraits. Check removal in the base example. The gallery shows the two states together. Check the user and building symbols.

## Scenarios

```gherkin
Feature: Recognize a person without a portrait

  Rule: The fallback depends on the supplied identity

    Scenario: B4 — I compare the three fallback examples
      Given the Avatar panel has a Fallback section
      When I compare the three fallback examples
      Then I see JL, a user symbol and a building symbol

    Scenario: B5 — I compare Image with Fallback
      Given Image and Fallback are visible together
      When I compare Image with Fallback
      Then Jason Lee has a portrait in Image and JL in Fallback

    Scenario: B6 — I compare both groups
      Given Medium is active
      When I compare the two centered rows in Group
      Then the upper row shows three portraits without an overflow symbol
      And the lower row repeats those portraits before two more portraits and a separate ellipsis
      And each earlier portrait covers three tenths of the next portrait
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I compare the three fallback examples | I see JL, a user symbol and a building symbol |
| B5 | I compare Image with Fallback | Jason Lee has a portrait in Image and JL in Fallback |
| B6 | I compare both groups | The upper row shows three portraits. The lower row shows five and a separate ellipsis. |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. The fallback depends on the supplied identity.

## Invariants

I1. An available portrait takes priority over initials.
I2. Repeating an observation leaves the portrait and fallback unchanged.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Fallback | Keep initials distinct from the centered User fallback and custom Building2 placeholder. Fit each symbol inside its avatar. |

### Light · Image, Fallback, Group, Custom shape, Custom style

[![Light · Image, Fallback, Group, Custom shape, Custom style](../../../design/explorer-review/reference/light/06-avatar.jpg)](../../../design/explorer-review/reference/light/06-avatar.jpg)

<!-- end Kit sections -->

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

### Named acceptance checks

[Explorer sections](../../../checks/explorer-coverage/06-visuals.md#avatar) · [Reference images](../research/01-source.md#reference-images)

Record the actual observation and capture for each row in Local and signed Server modes.
Compare preview and detail. Report any missing example separately.
The observations below define expectations. They do not report product results.

| Named check | Expected observation | Source |
| --- | --- | --- |
| 01 Image | Compare the two circular portraits in their original order. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L80-L89) |
| 02 Fallback | Compare the three missing portraits. The row shows JL, a user symbol and a building symbol. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L92-L101) |
| 03 Group | Read the first six portraits with the default limit. Only the first three appear. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L104-L121) |
| 04 Limited group | Read the eleven portraits with a limit of five. Five portraits precede the ellipsis. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L115-L121) |
| 05 Custom shape | Measure the portrait. Its width is 100 pixels and its corner radius is 20 pixels. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L124-L131) |
| 06 Custom style | Inspect the 100-pixel portrait. A three-pixel border and shadow surround it. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L134-L143) |
| 07 Toolbar | Change the shared size. Standard portraits measure 16, 24, 48 and 80 pixels while custom sizes stay fixed. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L580-L610) |

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

## Gallery comparison

Use the [section measurements](../checks/04-acceptance/visuals.md) and [nine scenarios](../checks/04-acceptance/gallery.feature).
Size starts at Medium. Only one choice has a check mark.
Image, Fallback and Group change together. Both custom portraits retain their dimensions and source images.
Keep the preview actions outside the detail page.

## Initial portrait display

[Check all twelve picture positions and the shadow](../checks/04-acceptance/visuals.md#first-settled-frame).
Open the page once in a fresh process. No additional action should be necessary for the pictures to appear.
Keep the [delivery mode evidence](../checks/04-acceptance/check.md#first-view-evidence) separate from file and geometry checks.
