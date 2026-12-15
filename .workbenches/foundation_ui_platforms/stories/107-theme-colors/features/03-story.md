# Feature: ThemeColors — Story

## Context

This example tracks the preview and active theme. Kit registers `ThemeColorsStory` for this panel. Compare the preview with the active theme before and after Set Theme. Inspect the current selection in Options.

## Scenarios

```gherkin
Feature: Preview colors before applying a theme

  Rule: The active mark follows the applied theme

    Scenario: B4 — I choose Set Theme for the preview
      Given I preview a theme different from the active one
      When I choose Set Theme for the preview
      Then the surrounding window adopts the selected colors

    Scenario: B5 — I reopen the theme list
      Given I have applied the preview
      When I reopen the theme list
      Then the selected theme carries the active mark
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I choose Set Theme for the preview | the surrounding window adopts the selected colors |
| B5 | I reopen the theme list | the selected theme carries the active mark |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. The active mark follows the applied theme.

## Invariants

I1. Only an explicit application changes the active theme.
I2. Repeating an observation leaves the preview and active theme unchanged.

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

### Named acceptance checks

[Explorer sections](../../../checks/explorer-coverage/01-language.md#themecolors) · [Reference images](../research/01-source.md#reference-images)

Record the actual observation and capture for each row in Local and signed Server modes.
Compare preview and detail. Report any missing example separately.
The observations below define expectations. They do not report product results.

| Named check | Expected observation | Source |
| --- | --- | --- |
| 01 Reference behavior | Select a different theme. Its named color groups replace the previous preview. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L572) |
| 02 Reference behavior | Inspect Options. Inherited Colors and Expand All are separate choices. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L736) |
| 03 Theme color families | Open a color family. Each swatch has a name and readable value. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L572) |
| 04 Palette groups | Open a palette group. Each shade stays beside its value. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L572) |
| 05 Set Theme | Apply the preview. The surrounding window takes the selected colors. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L736) |
| 06 Inherited Colors | Toggle inherited colors. Inherited entries appear and disappear while the theme stays selected. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L788) |
| 07 Expand All | Enable Expand All. Every group opens without another selection. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L788) |

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
