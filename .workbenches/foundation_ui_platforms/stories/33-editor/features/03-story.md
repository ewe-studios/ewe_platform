# Editor · Gallery story

## Context

The Kit registers [EditorStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L94) for Editor. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: Editor Gallery story

  Rule: The user can undo after a font change

    Scenario: Undo after a font change
      Given the Editor example contains one text edit and uses a larger font
      When I undo the text edit
      Then the original source returns and the editor can continue accepting input
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Undo after a font change | The original source returns and the editor can continue accepting input. |

## Scope

Own the example setup and observation needed to undo after a font change. The base and themed features own reusable behavior.

## Laws

L1. The keyboard can resume editing the same document after a size change.

## Invariants

I1. Font changes add no text edit to undo history.

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Reference behavior.** Open. Options set font family, size, and completion highlighting. Exercise the applicable controls and assert the described result. [editor_story.rs:370](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L370)
- **Reference behavior.** Open. Three tabs show Code, Decorations, and Completions. Completions invites typing fl or log. Exercise the applicable controls and assert the described result. [editor_story.rs:470](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L470)
- **Font family.** Open. Change this setting and verify the active editor reflects it. [editor_story.rs:370](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L370)
- **Font size.** Open. Change this setting and verify the active editor reflects it. [editor_story.rs:370](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L370)
- **Completion highlight.** Open. Change this setting and verify the active editor reflects it. [editor_story.rs:370](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L370)
- **Code.** Open. Open this tab and exercise the example. For Completions, type fl and log. [editor_story.rs:470](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L470)
- **Decorations.** Open. Open this tab and exercise the example. For Completions, type fl and log. [editor_story.rs:470](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L470)
- **Completions.** Open. Open this tab and exercise the example. For Completions, type fl and log. [editor_story.rs:470](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L470)
- **Panel controls.** Open. Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L461)
