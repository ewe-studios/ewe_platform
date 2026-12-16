# Feature: Shell — Story

<!-- kit-reference-start -->
## Kit reference for Shell

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/shell_story.rs`.

Page title — **Shell**

Page description — “Run a ticking JavaScript quote board beside a Rust one, sharing state through a native module.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Rust | — |
| JavaScript · gpui-shell | — |
| Render frequency | A script render and a GPUI frame are not the same event. Change the feed and watch the two counters come apart. |
| Native motion · gpui-shell | A separate ScriptView with pixel targets. Clicking a control retargets transition or spring tracks; GPUI owns every in-between frame. |
| Where the boundary is | The script holds no host object. Market data crosses the one native module this story registered; appearance comes from gpui-shell's call-scoped context. |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/63-shell-visual-only.jpg](../../../design/explorer-review/reference/light/63-shell-visual-only.jpg) | 1141 × 1399 | 184, 548, 651, 826, 914, 1229, 1332 |
| [light/63-shell-visual-only-page2.jpg](../../../design/explorer-review/reference/light/63-shell-visual-only-page2.jpg) | 1141 × 1399 | 444, 547, 722, 810, 1125, 1228, 1329 |

### Watch the entire quote board

The board contains ten symbols. The initial feed moves prices every 50 milliseconds. Quotes also offers 16 milliseconds.
Repaint only redraws every 16 milliseconds without moving prices. Off stops the feed. The sampling interval is one second.

```gherkin
Scenario: Watch the entire quote board
  Given no symbols are watched and Clear is disabled
  When I choose Watch all
  Then all ten symbols become watched
  And Watch all becomes unavailable
  And Clear becomes available
```

### Open Shell from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/63-shell-visual-only.jpg)

The desktop sidebar places **Shell** at position 63, counting Introduction as the first page.
Searching for `shell` leaves only **Shell**. Keep the heading and status name equal to the selected row.
<!-- kit-reference-end -->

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
