# Feature: Shell — Story

## Context

This example tracks the feed and board snapshots. Kit registers `ShellStory` for this panel. Use the desktop gallery only. Compare Off, both quote rates and repaint alone. Repainting alone must not change prices. Compare the Rust and JavaScript boards.

## Scenarios

```gherkin
Feature: Compare live and paused prices

  Rule: A pause only freezes the selected board

    Scenario: B4 — I pause one board while quotes change
      Given both desktop boards receive live prices
      When I pause one board while quotes change
      Then its prices stay fixed while the other board updates

    Scenario: B5 — I resume the paused board
      Given one board is paused
      When I resume the paused board
      Then it shows current quotes again
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I pause one board while quotes change | its prices stay fixed while the other board updates |
| B5 | I resume the paused board | it shows current quotes again |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. A pause only freezes the selected board.

## Invariants

I1. A feed choice replaces the previous choice.
I2. Reading a paused board preserves its frozen prices until the board resumes.

## Kit sections and images

[Section measurements and visual checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Rust and JavaScript · gpui-shell | The boards distinguish positive and negative changes with green and red signed text. Pause, Reload script, Watch all and Clear use text labels. |
| Native motion · gpui-shell | The captured Transition control shows a text check mark. The selected motion mode carries ✓. Run motion and Reload motion are text actions. |

### Light · Rust, JavaScript · gpui-shell, Render frequency, Native motion · gpui-shell, Where the boundary is (partial)

[![Light · Rust, JavaScript · gpui-shell, Render frequency, Native motion · gpui-shell, Where the boundary is (partial)](../../../design/explorer-review/reference/light/63-shell-visual-only.jpg)](../../../design/explorer-review/reference/light/63-shell-visual-only.jpg)

### Light · Rust and JavaScript · gpui-shell (continued), Render frequency, Native motion · gpui-shell, Where the boundary is

[![Light · Rust and JavaScript · gpui-shell (continued), Render frequency, Native motion · gpui-shell, Where the boundary is](../../../design/explorer-review/reference/light/63-shell-visual-only-page2.jpg)](../../../design/explorer-review/reference/light/63-shell-visual-only-page2.jpg)

<!-- end Kit sections -->

## Verification

Run each scenario with independent data. Repeat in Local and in-process Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

### Named acceptance checks

[Explorer sections](../../../checks/explorer-coverage/04-navigation.md#shell) · [Reference images](../research/01-source.md#reference-images)

Record the actual observation and capture for each row in Local and in-process Server modes.
Compare preview and detail. Report any missing example separately.
The observations below define expectations. They do not report product results.

| Named check | Expected observation | Source |
| --- | --- | --- |
| 01 Rust | Choose Watch all and then Clear. The watched count returns to zero. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1395-L1402) |
| 02 JavaScript · gpui-shell | Pause the script board. Its prices remain fixed while the Rust board changes. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1407-L1427) |
| 03 Render frequency | Choose Repaint only. Redraws continue while prices remain fixed. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1432-L1462) |
| 04 Native motion · gpui-shell | Choose Spring. Only the selection changes. Run motion moves the card. Send back restores it. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1465-L1480) |
| 05 Where the boundary is | Read the boundary description. It separates market operations from read-only theme values. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1483-L1509) |

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
