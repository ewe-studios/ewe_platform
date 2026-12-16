# Feature: Image — Story

## Context

This example tracks the image position and description. Kit registers `ImageStory` for this panel. Kit shows a remote illustration. Explorer adds image navigation and failure recovery. Load the remote vector illustration inside its 180-pixel frame.

## Scenarios

```gherkin
Feature: Recover from a missing image

  Rule: An unavailable image does not prevent navigation

    Scenario: B4 — I choose Next after image two fails
      Given the second image is unavailable
      When I choose Next after image two fails
      Then image three and its description appear

    Scenario: B5 — I return to image one
      Given image three is current
      When I return to image one
      Then the first image and its own description return
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I choose Next after image two fails | image three and its description appear |
| B5 | I return to image one | the first image and its own description return |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. An unavailable image does not prevent navigation.

## Invariants

I1. Each position has its own description even on failure.
I2. Repeating an observation leaves the image position and description unchanged.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Remote SVG | The image loads sdk.svg as remote content. Keep this distinct from a bundled interface icon. |

### Light · Remote SVG

[![Light · Remote SVG](../../../design/explorer-review/reference/light/35-image.jpg)](../../../design/explorer-review/reference/light/35-image.jpg)

<!-- end Kit sections -->

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

### Named acceptance checks

[Explorer sections](../../../checks/explorer-coverage/06-visuals.md#image) · [Reference images](../research/01-source.md#reference-images)

Record the actual observation and capture for each row in Local and signed Server modes.
Compare preview and detail. Report any missing example separately.
The observations below define expectations. They do not report product results.

Scalable Vector Graphics (SVG) is the image format in these examples.

| Named check | Expected observation | Source |
| --- | --- | --- |
| 01 Remote SVG | Load the remote vector file. The image sits in the center of a bordered frame 180 pixels high. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/image_story.rs#L51-L68) |
| 02 visual-next-image | Press Right or Next. The second image, caption and position agree. | [Explorer](../../../../../backends/foundation_ui/examples/component_explorer/src/visuals.rs#L69) |
| 03 visual-description | Select the missing image. Its description remains readable. | [Explorer](../../../../../backends/foundation_ui/examples/component_explorer/src/visuals.rs#L74) |
| 04 visual-recovery | Choose Next after failure. Image three replaces the fallback. | [Explorer](../../../../../backends/foundation_ui/examples/component_explorer/src/visuals.rs#L79) |

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
