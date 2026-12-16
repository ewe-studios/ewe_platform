# Label · Gallery story

<!-- kit-reference-start -->
## Kit reference for Label

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/label_story.rs`.

Page title — **Label**

Page description — “Display concise text with hierarchy, highlighting, and masking.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Present primary text with optional supporting context. |
| Highlighting | Find matching text across Latin and CJK content. |
| Layout | Labels support alignment and natural wrapping. |
| Masked | Reveal or conceal sensitive values in place. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[EyeOff](../../../design/kit-icons/eye-off.svg) · [Eye](../../../design/kit-icons/eye.svg)

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/39-label.jpg](../../../design/explorer-review/reference/light/39-label.jpg) | 1141 × 1399 | 251, 376, 476, 643, 743, 948, 1048, 1158 |

### Distinguish prefix and substring highlights

The Mask control changes the display of the sample text. The Prefix Match option changes which characters qualify for highlighting.

```gherkin
Scenario: Distinguish prefix and substring highlights
  Given I search for "中文" with masking and Prefix Match off
  When I inspect "AAA中文BB"
  Then only the two matching characters are highlighted
  And the surrounding Latin letters stay visible
```

### Open Label from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/39-label.jpg)

The desktop sidebar places **Label** at position 39, counting Introduction as the first page.
Searching for `lab` leaves only **Label**. Keep the heading and status name equal to the selected row.
<!-- kit-reference-end -->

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

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Masked | The ghost control beside the balance uses EyeOff while masked and Eye while visible. Activation changes the value display and symbol together. |

### Light · Default, Highlighting, Layout, Masked

[![Light · Default, Highlighting, Layout, Masked](../../../design/explorer-review/reference/light/39-label.jpg)](../../../design/explorer-review/reference/light/39-label.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Default.** Open. Compare Account details with Company address and its Optional context. [label_story.rs:114](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L114-L129)
- **Highlighting.** Open. Enter 中文 and check that the two matched characters are highlighted. [label_story.rs:132](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L132-L173)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [label_story.rs:149](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L149)
- **Layout.** Open. Compare the shown alignments and wrapping with the label content intact. [label_story.rs:176](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L176-L203)
- **Masked.** Open. Read $9,182.10. Activate Eye and check that all three private values disappear. [label_story.rs:206](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L206-L248)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [label_story.rs:243](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L243)
- **Panel controls.** Use the [detailed examples](../checks/04-acceptance/gallery.feature) for control states, order and outcomes. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L92)

## Gallery contract

Use all [13 scenarios](../checks/04-acceptance/gallery.feature) in Local and signed Server modes.
Compare each section with the [measured Kit image and source dimensions](../checks/04-acceptance/visuals.md).
The query starts empty. Options toggles Prefix Match without editing the query.
Mask and the balance eye share one state. Default and Layout stay unchanged.
