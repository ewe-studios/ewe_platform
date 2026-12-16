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

## Kit sections and images

[Measured section anchors, content and states](../checks/04-acceptance/visuals.md)

Run all twenty examples in Local and in-process Server modes. The first seven sections share the size control.
The token composer keeps its own layout. Replace Text changes the selection. Select all to replace the whole draft.
Chat ignores whitespace. A successful send clears only the chat draft. Token Send reports the content and preserves it.


[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Paste Images (Composer) | A pasted attachment appears above the field. FileText precedes its name and details. Its small Close removes only that attachment. |
| Atomic inline tokens | Four buttons precede Send. SquareTerminal means Insert command. Image means Attach image. Sparkles means Insert skill. AtSign means Mention someone. The same symbols identify the tokens and their readout. Readonly disables insertion. |

### Light · Textarea, No Wrap, Auto Grow, Spell Check, Auto Grow with No Wrap (heading)

[![Light · Textarea, No Wrap, Auto Grow, Spell Check, Auto Grow with No Wrap (heading)](../../../design/explorer-review/reference/light/77-textarea.jpg)](../../../design/explorer-review/reference/light/77-textarea.jpg)

### Light · Auto Grow, Spell Check, Auto Grow with No Wrap, Submit on Enter (Chat), Paste Images (Composer), Atomic inline tokens

[![Light · Auto Grow, Spell Check, Auto Grow with No Wrap, Submit on Enter (Chat), Paste Images (Composer), Atomic inline tokens](../../../design/explorer-review/reference/light/77-textarea-page2.jpg)](../../../design/explorer-review/reference/light/77-textarea-page2.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and in-process Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Textarea.** Open. Use Insert Text and Replace Text. Compare the inserted characters, selection boundaries and position. [textarea_story.rs:285](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L285-L317)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [textarea_story.rs:301](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L301)
- **No Wrap.** Open. Enter a long line and check that it stays on one display line. [textarea_story.rs:320](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L320-L322)
- **Auto Grow.** Open. Add lines and check that the field grows. [textarea_story.rs:325](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L325-L327)
- **Spell Check.** Open. Enter a misspelled word and check its spelling indicator. [textarea_story.rs:330](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L330-L332)
- **Auto Grow with No Wrap.** Open. Add a long line and a second line. Check width and the increased height. [textarea_story.rs:335](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L335-L337)
- **Submit on Enter (Chat).** Open. Press Enter in a populated draft and count one submission. [textarea_story.rs:340](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L340-L356)
- **Paste Images (Composer).** Open. Paste an image and check that an attachment appears above the draft. [textarea_story.rs:359](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L359-L445)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [textarea_story.rs:393](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L393)
- **Atomic inline tokens.** Open. Move the caret over a token and check that it moves across the entire token. [textarea_story.rs:447](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L447-L449)
- **Panel controls.** Use the [detailed examples](../checks/04-acceptance/gallery.feature) for control states, order and outcomes. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L272)
