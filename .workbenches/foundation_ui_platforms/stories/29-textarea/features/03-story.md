# Textarea · Gallery story

## Context

The Kit registers [TextareaStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L144) for Textarea. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: Textarea Gallery story

  Rule: The user can compare editing and submission

    Scenario: Compare editing and submission
      Given the Textarea and Submit on Enter examples hold separate drafts
      When I press Enter in each example
      Then ordinary editing inserts a newline and the chat emits one submission
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare editing and submission | Ordinary editing inserts a newline and the chat emits one submission. |

## Scope

Own the example setup and observation needed to compare editing and submission. The base and themed features own reusable behavior.

## Laws

L1. Submitting a chat draft does not insert a newline into the ordinary example.

## Invariants

I1. Each example has its own draft.

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Textarea.** Open. Use Insert Text and Replace Text. Compare the resulting multiline draft. [textarea_story.rs:285](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L285-L317)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [textarea_story.rs:301](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L301)
- **No Wrap.** Open. Enter a long line and check that it stays on one display line. [textarea_story.rs:320](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L320-L322)
- **Auto Grow.** Open. Add lines and check that the field grows. [textarea_story.rs:325](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L325-L327)
- **Spell Check.** Open. Enter a misspelled word and check its spelling indicator. [textarea_story.rs:330](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L330-L332)
- **Auto Grow with No Wrap.** Open. Add a long line and a second line. Check width and the increased height. [textarea_story.rs:335](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L335-L337)
- **Submit on Enter (Chat).** Open. Press Enter in a populated draft and count one submission. [textarea_story.rs:340](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L340-L356)
- **Paste Images (Composer).** Open. Paste an image and check that an attachment appears beside the draft. [textarea_story.rs:359](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L359-L445)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [textarea_story.rs:393](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L393)
- **Atomic inline tokens.** Open. Move the caret over a token and check that it moves across the entire token. [textarea_story.rs:447](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L447-L449)
- **Panel controls.** Open. Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L272)
