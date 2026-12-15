# Feature: Welcome — Story

## Context

This example tracks the introduction and selection. Kit registers `WelcomeStory` for this panel. Check the scrollable project introduction without a zoom button. Select text near the end.

## Scenarios

```gherkin
Feature: Read the introduction

  Rule: Welcome opens the Introduction document

    Scenario: B4 — I open Welcome
      Given the gallery lists Welcome
      When I open Welcome
      Then the panel title reads Introduction

    Scenario: B5 — I scroll down the introduction
      Given the introduction extends beyond the visible area
      When I scroll down the introduction
      Then I can select a new passage without opening another panel
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I open Welcome | the panel title reads Introduction |
| B5 | I scroll down the introduction | I can select a new passage without opening another panel |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. Welcome opens the Introduction document.

## Invariants

I1. One introduction serves repeated requests.
I2. Repeating an observation leaves the introduction and selection unchanged.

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
