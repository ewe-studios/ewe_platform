# Label · Gallery story

## Context

The Kit registers [LabelStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L105) for Label. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: Label Gallery story

  Rule: The user can compare highlights with masking

    Scenario: Compare highlights with masking
      Given the Highlighting example highlights 中文 inside AAA中文BB
      When I activate Mask
      Then the private characters are unavailable in the display and accessibility output
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare highlights with masking | The private characters are unavailable in the display and accessibility output. |

## Scope

Own the example setup and observation needed to compare highlights with masking. The base and themed features own reusable behavior.

## Laws

L1. Masking applies to every label configured for the shared mask.

## Invariants

I1. Highlighting leaves the source characters intact.

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Default.** Open. Compare Account details with Company address and its Optional context. [label_story.rs:114](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L114-L129)
- **Highlighting.** Open. Enter 中文 and check that the two matched characters are highlighted. [label_story.rs:132](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L132-L173)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [label_story.rs:149](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L149)
- **Layout.** Open. Compare the shown alignments and wrapping with the label content intact. [label_story.rs:176](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L176-L203)
- **Masked.** Open. Check that the private label's visible content and accessible name omit its private characters. [label_story.rs:206](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L206-L248)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [label_story.rs:243](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L243)
- **Panel controls.** Open. Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L92)
