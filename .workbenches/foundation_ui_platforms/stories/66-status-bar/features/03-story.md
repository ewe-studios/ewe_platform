# StatusBar — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [StatusBarStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L138). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L58).

## Verbs (actions)

- Inspect the Editor and Alignment examples.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- The editor values remain readable and the alignment example keeps distinct regions.

## Invariants

- Start and end items remain in their assigned regions.

## Scenarios

```gherkin
Rule: The editor values remain readable and the alignment example keeps distinct regions

  Scenario: The editor values remain readable and the alignment example keeps distinct regions
    Given Editor displays Ln 12, Col 34 and Rust
    When I inspect the Editor and Alignment examples
    Then The editor values remain readable and the alignment example keeps distinct regions
```

```gherkin
Rule: A notification reads “Go to Line/Column”

  Scenario: A notification reads “Go to Line/Column”
    Given The Editor status bar displays Ln 12, Col 34
    When I activate Ln 12, Col 34
    Then A notification reads “Go to Line/Column”
```

## Gallery acceptance checks

- **Editor**. Check the main branch at the start and document values at the end. Activate the line command and read its notification. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L65-L142)
- **Application**. Read Connected, Syncing, All changes saved and the notification count. Activate the count to show its notice. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L145-L178)
- **Alignment**. Compare start, end and center placement as left and right regions are added or removed. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L182-L207)

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Reference image 71-statusbar](../../../design/explorer-review/reference/light/71-statusbar.jpg)
