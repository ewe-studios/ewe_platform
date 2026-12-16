# Feature: Welcome — Story

## Context

This example tracks the introduction and selection. Kit registers `WelcomeStory` for this panel. Check the scrollable project introduction without a zoom button. Select text near the end.

## Scenarios

```gherkin
Feature: Read the introduction

  Rule: Introduction opens the Introduction document

    Scenario: B4 — I open Introduction
      Given the gallery lists Introduction
      When I open Introduction
      Then the panel title reads Introduction

    Scenario: B5 — I scroll down the introduction
      Given the introduction extends beyond the visible area
      When I scroll down the introduction
      Then I can select a new passage without opening another panel
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I open Introduction | the panel title reads Introduction |
| B5 | I scroll down the introduction | I can select a new passage without opening another panel |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. Introduction opens the Introduction document.

## Invariants

I1. One introduction serves repeated requests.
I2. Repeating an observation leaves the introduction and selection unchanged.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Header | Introduction and its description stay above the scrolling article. |
| Opening | Center the Kit logo above GPUI Kit. Align languages, badges and prose left. |
| Dependencies | Show the three tree rows, extension note and recipe link before Features. |
| Features | Keep the 15 ordered labels and descriptions. |
| Framework Architecture | Show the layer table, diagram, quotation, guidance and ecosystem pairs in order. |
| Showcase through License | Follow case 11. Keep Desktop Gallery (Story) selectable under Development. |

### Light · GPUI Kit, English and Chinese links, documentation, dependency tree, Features through Code Editor

[![Light · GPUI Kit, English and Chinese links, documentation, dependency tree, Features through Code Editor](../../../design/explorer-review/reference/light/01-introduction.jpg)](../../../design/explorer-review/reference/light/01-introduction.jpg)

### Light · Features tail, Framework Architecture, three layers, architecture diagram and ecosystem comparison

[![Light · Features tail, Framework Architecture, three layers, architecture diagram and ecosystem comparison](../../../design/explorer-review/reference/light/01-introduction-page2.jpg)](../../../design/explorer-review/reference/light/01-introduction-page2.jpg)

<!-- end Kit sections -->

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

### Named acceptance checks

[Explorer sections](../../../checks/explorer-coverage/04-navigation.md#welcome) · [Reference images](../research/01-source.md#reference-images)

Record the actual observation and capture for each row in Local and signed Server modes.
Compare preview and detail. Report any missing example separately.
The observations below define expectations. They do not report product results.

| Named check | Expected observation | Source |
| --- | --- | --- |
| 01 Reference behavior | Open Introduction twice. One document remains open with selectable text after scrolling. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/welcome_story.rs#L53) |

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Measured Kit layout and visual checks](../checks/04-acceptance/visuals.md)
