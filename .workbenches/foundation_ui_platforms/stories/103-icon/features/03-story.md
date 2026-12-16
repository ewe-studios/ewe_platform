# Feature: Icon — Story

## Context

This example tracks the action name and glyph. Kit registers `IconStory` for this panel. Activate Search and read “Search selected from the button.” Compare the copied symbol, button and custom size examples.

## Scenarios

Run the [complete gallery scenarios](../checks/04-acceptance/gallery.feature) with the [measured Kit layout](../checks/04-acceptance/visuals.md).
The two examples below introduce the gallery. The linked scenarios also govern the result, menu and other four sections.

```gherkin
Feature: Identify a command by its symbol

  Rule: The busy example remains distinct from the available command

    Scenario: B4 — I inspect Search and Searching
      Given the gallery shows the inline search example
      When I inspect Search and Searching
      Then Search shows a magnifying glass and Searching shows a rotating open circle

    Scenario: B5 — I inspect Custom Size
      Given the Icon panel is open
      When I inspect Custom Size
      Then I see 10 centered inside a small outlined square
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I inspect Search and Searching | Search shows a magnifying glass and Searching shows a rotating open circle |
| B5 | I inspect Custom Size | I see 10 centered inside a small outlined square |
| Menu | Choose Search by pointer or Enter | The menu closes and reports the menu selection. |
| Dismiss | Press Escape | The menu closes and retains the button report. |
| Samples | Press a heart or 10 | The previous report and the sample stay unchanged. |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. The busy example remains distinct from the available command.

L2. Only Search changes the report. The button and menu identify their own selections.
L3. Each section keeps its heading, description, frame and ordered samples.

## Invariants

I1. A symbol change preserves the command name.
I2. Repeating an observation leaves the action name and glyph unchanged.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| SVG bytes | Two magnifying glasses precede Search with a magnifier, Searching with a rotating broken circle and Actions. |
| Cloning and views | Clone and Entity each have the same right arrow. |
| Icons | Info, Map, Bot, GitHub, Calendar, Globe and Heart appear in order. |
| Color | Green Maximize comes before red Minimize. |
| Icon Buttons | Gray Heart, red HeartOff and green Heart appear in order. |
| Custom Size | The compact outlined button shows 10 without a symbol. |

### Light · SVG bytes, Cloning and views, Icons, Color, Icon Buttons and Custom Size

[![Light · SVG bytes, Cloning and views, Icons, Color, Icon Buttons and Custom Size](../../../design/explorer-review/reference/light/34-icon.jpg)](../../../design/explorer-review/reference/light/34-icon.jpg)

<!-- end Kit sections -->

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

### Named acceptance checks

[Explorer sections](../../../checks/explorer-coverage/06-visuals.md#icon) · [Reference images](../research/01-source.md#reference-images)

Record the actual observation and capture for each row in Local and signed Server modes.
Compare preview and detail. Report any missing example separately.
The observations below define expectations. They do not report product results.

Scalable Vector Graphics (SVG) is the image format in these examples.

| Named check | Expected observation | Source |
| --- | --- | --- |
| 01 SVG bytes | Activate Search. Its message reads “Search selected from the button.” Searching shows the loading symbol. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L85-L144) |
| 02 Cloning and views | Compare Clone and Entity. Both arrows retain the same 90-degree rotation. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L147-L156) |
| 03 Icons | Count seven symbols from Info to Heart. Map appears second. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L159-L169) |
| 04 Color | Compare Maximize and Minimize. The first is green and the second is red. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L172-L184) |
| 05 Icon Buttons | Compare the three heart buttons. The middle symbol is red and crossed out. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L187-L220) |
| 06 Custom Size | Read the compact outlined control. Its label is 10. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L223-L233) |

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
