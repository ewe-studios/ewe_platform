# Label · Gallery story

## Context

The Kit registers [LabelStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L105) for Label. The [source record](../research/01-source.md) lists the example and its visual references.

<!-- kit-reference-start -->
## Kit reference for Label

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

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

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/eye-off.svg" width="24" height="24" alt="EyeOff"> | EyeOff | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/eye.svg" width="24" height="24" alt="Eye"> | Eye | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/39-label.jpg](../../../design/explorer-review/reference/light/39-label.jpg) | 1141 × 1399 | 251, 376, 476, 643, 743, 948, 1048, 1158 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 39-label](../../../design/explorer-review/reference/light/39-label.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Label | 272 | 61 | 57 | 18 |
| Display concise text with hierarchy, highlighting, and masking. | 272 | 100 | 446 | 15 |
| Options | 1066 | 158 | 49 | 14 |
| Default | 272 | 204 | 51 | 12 |
| Present primary text with optional supporting context. | 272 | 227 | 300 | 11 |
| Account details | 538 | 271 | 112 | 13 |
| Highlighting | 272 | 429 | 85 | 15 |
| Find matching text across Latin and CJK content. | 272 | 452 | 273 | 11 |
| Mask | 816 | 503 | 33 | 11 |
| Search labels | 550 | 504 | 85 | 10 |
| Design system documentation | 556 | 561 | 218 | 16 |
| Layout | 272 | 696 | 47 | 15 |
| Start aligned | 555 | 779 | 91 | 16 |
| Center aligned | 646 | 807 | 104 | 16 |
| End aligned | 758 | 835 | 83 | 16 |
| Long labels wrap cleanly | 539 | 889 | 177 | 16 |
| inside constrained layouts. | 539 | 913 | 191 | 16 |
| Masked | 272 | 1001 | 55 | 12 |
| Reveal or conceal sensitive values in place. | 272 | 1024 | 238 | 11 |
| Available balance | 555 | 1087 | 97 | 9 |

</details>

### Distinguish prefix and substring highlights

The Mask control changes the display of the sample text. The Prefix Match option changes which characters qualify for highlighting.

[See the scenarios for Text highlights distinguish prefix and interior matches](#scenario-reference-1).

### Open Label from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/39-label.jpg)

The desktop sidebar places **Label** at position 39, counting Introduction as the first page.
Searching for `lab` leaves only **Label**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

Options precedes Account details, Company address Optional and Workspace owner Administrator. Search labels starts empty. Mask starts off.
The next examples include Design system documentation, AAA中文BB, Start aligned, Center aligned and End aligned.


### Mask a Chinese match and reveal it from the balance

In the 953 × 1038 light Mac window, the inner column spans x 444–763.
At the top of the page, the search field spans x 444–704. Mask sits eight pixels to its right.
The bordered results occupy y 541–626. The two text lines start at x 461.

[See the scenarios for The two labels retain their values when hidden and shown](#scenario-reference-2).

In Layout, line one ends with “cleanly”. Line two reads “inside constrained layouts.”
The first three labels align to the start, center and end of the same inset area.


### Read the complete wrap example

The original sentence is “Long labels wrap cleanly inside constrained layouts.”
Keep a line height of 24 pixels at the default text scale. The line break follows the available width.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Label in the component gallery

  Background:
    Given I use the English gallery in Local or signed Server mode

  Rule: Account details, Company address with Optional and Workspace owner with Administrator show separate text levels

    Scenario: Open Label
      Given I have the component gallery open
      When I open Label
      Then Account details, Company address with Optional and Workspace owner with Administrator show separate text levels
      And Highlighting, Layout and Masked follow in order without extra sections

  Rule: The middle two characters of AAA中文BB receive the highlight and the surrounding letters remain readable

    Scenario: Search for 中文
      Given the labels are visible
      When I search for 中文
      Then the middle two characters of AAA中文BB receive the highlight and the surrounding letters remain readable

  Rule: The middle word in Design system documentation does not receive a prefix highlight

    Scenario: Search for system
      Given Prefix Match is enabled
      When I search for system
      Then the middle word in Design system documentation does not receive a prefix highlight

  Rule: Start aligned, Center aligned and End aligned occupy their named positions

    Scenario: Compare alignment
      Given the layout samples are visible
      When I compare alignment
      Then Start aligned, Center aligned and End aligned occupy their named positions
      And the 220 pixel label wraps after "Long labels wrap cleanly"
      And the next line reads "inside constrained layouts."

  Rule: The number reads $9,182.10 without moving the label

    Scenario: Reveal the balance
      Given Available balance is concealed
      When I press EyeOff beside the balance
      Then the number reads $9,182.10 without moving the label

  Rule: Nine bullets replace the amount and EyeOff replaces Eye

    Scenario: Mask the balance
      Given the balance is visible
      When I press Eye beside the balance
      Then nine bullets replace the amount and EyeOff replaces Eye
      And the accessible names omit all three private values

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Display concise text with hierarchy, highlighting, and masking. |
        | Default | Present primary text with optional supporting context. |
        | Highlighting | Find matching text across Latin and CJK content. |
        | Layout | Labels support alignment and natural wrapping. |
        | Masked | Reveal or conceal sensitive values in place. |

  Rule: Prefix Match and Mask are clear and Available balance shows $9,182.10

    Scenario: Read the initial masking and matching controls
      Given the query is empty
      When I open Options above the empty Search labels field
      Then Prefix Match and Mask are clear and Available balance shows $9,182.10

  Rule: Only system in Design system documentation gains emphasis

    Scenario: Search for system as a substring
      Given Prefix Match is clear
      When I search for system as a substring
      Then only system in Design system documentation gains emphasis

  Rule: The query remains system and the middle match disappears

    Scenario: Enable Prefix Match
      Given the search contains system
      When I enable Prefix Match
      Then the query remains system and the middle match disappears

  Rule: The first word of Design system documentation gains emphasis

    Scenario: Search for Design
      Given Prefix Match is enabled
      When I search for Design
      Then the first word of Design system documentation gains emphasis

  Rule: The balance and both examples conceal their values together

    Scenario: Choose Mask by the search field
      Given the balance and both labels are visible with 中文 highlighted
      When I choose Mask by the search field
      Then the balance and both examples conceal their values together
      And the eye beside the balance gains a slash
      And the highlighted range disappears while the query stays 中文

  Rule: Both labels and $9,182.10 return together

    Scenario: Choose the balance eye
      Given both labels and the balance are concealed
      When I choose the balance eye
      Then both labels and $9,182.10 return together
      And the eye beside the balance loses its slash
```

<!-- gallery-cases-end -->

```gherkin
Feature: Label Gallery story

  Rule: The user can compare highlights with masking

    Scenario: Compare highlights with masking
      Given the Highlighting example highlights 中文 inside AAA中文BB
      When I activate Mask
      Then the private characters are unavailable in the display and accessibility output
```

<a id="scenario-reference-1"></a>

### Kit reference – Text highlights distinguish prefix and interior matches

```gherkin
Rule: Text highlights distinguish prefix and interior matches
Scenario: Distinguish prefix and substring highlights
  Given I search for "中文" with masking and Prefix Match off
  When I inspect "AAA中文BB"
  Then only the two matching characters are highlighted
  And the surrounding Latin letters stay visible
```

<a id="scenario-reference-2"></a>

### Kit reference – The two labels retain their values when hidden and shown

```gherkin
Rule: The two labels retain their values when hidden and shown
Scenario: Highlight both characters inside the second label
  Given Prefix Match is off and the text is visible
  When I type 中文 in Search labels
  Then only 中文 appears blue within AAA中文BB
  And Design system documentation keeps its original color

Scenario: Hide the matched text
  Given the query is 中文 with Prefix Match off
  When I turn Mask on
  Then the query remains visible and Mask reports on
  And the results show 27 and 7 bullets respectively without blue text
  And Available balance shows 9 bullets beside the crossed eye
  And the three original values disappear from the accessible text
  And Default and Layout keep their original text

Scenario: Reveal the same values from below
  Given Mask is on and I scroll to the bottom
  When I choose the crossed eye beside Available balance
  Then $9,182.10 reappears and Mask reports off
  And Design system documentation and AAA中文BB return to the accessible text
  And Search labels still contains 中文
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

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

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
- **Panel controls.** Use the [detailed examples](#scenarios) for control states, order and outcomes. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L92)

## Gallery contract

Use all [13 scenarios](#scenarios) in Local and signed Server modes.
Compare each section with the [measured Kit image and source dimensions](../checks/04-acceptance/visuals.md).
The query starts empty. Options toggles Prefix Match without editing the query.
Mask and the balance eye share one state. Default and Layout stay unchanged.
