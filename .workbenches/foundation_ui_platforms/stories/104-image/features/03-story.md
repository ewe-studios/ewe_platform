# Image — Gallery acceptance

## Context

Kit registers `ImageStory` for this example. See the [source record](../research/01-source.md).

The gallery shows one image. Image navigation belongs to the separate application example.

## Scenarios

```gherkin
Feature: Inspect the remote illustration

  Rule: The gallery shows one image. Image navigation belongs to the separate application example

    Scenario: B4 — I inspect the artwork
      Given The remote illustration has loaded
      When I inspect the artwork
      Then A blue Python square appears left of a gold Rust circle with construction lines

    Scenario: B5 — I inspect the frame
      Given The 480 by 180 pixel frame is visible
      When I inspect the frame
      Then The centered illustration measures 96 pixels high and retains its proportions
```

## Scope

Use the [full gallery scenarios](../checks/04-acceptance/gallery.feature) for the remaining sections, values and interactions.

## Invariants

The gallery shows one image. Image navigation belongs to the separate application example.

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

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
