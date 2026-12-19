# Kbd gallery example

## Context

The Kit gallery registers [KbdStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L104) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- kit-reference-start -->
## Kit reference for Kbd

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/kbd_story.rs`.

Page title — **Kbd**

Page description — “A tag style to display keyboard shortcuts”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Displays single keys and multi-key shortcuts. |
| Outlined | An outlined treatment adds emphasis on dense surfaces. |
| Label | Shows text that is not a single keystroke, such as a range or a choice of keys. |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/38-kbd.jpg](../../../design/explorer-review/reference/light/38-kbd.jpg) | 1141 × 1399 | 203, 252, 352, 403, 503, 554 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 38-kbd](../../../design/explorer-review/reference/light/38-kbd.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Kbd | 272 | 61 | 42 | 18 |
| Default | 272 | 156 | 51 | 12 |
| Outlined | 272 | 305 | 59 | 12 |
| Label | 272 | 456 | 38 | 12 |
| Shows text that is not a single keystroke, such as a range or a choice of keys. | 272 | 479 | 431 | 11 |

</details>

### Keep literal key labels intact

The default row includes the minus and plus shortcuts, Escape, Backspace, slash and Enter. Preserve the outlined treatment in the second section.

[See the scenarios for Literal key labels keep their text](#scenario-reference-1).

### Open Kbd from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/38-kbd.jpg)

The desktop sidebar places **Kbd** at position 38, counting Introduction as the first page.
Searching for `kbd` leaves only **Kbd**. Keep the heading and status name equal to the selected row.


### Live Kit observation on Mac

The three groups display 8, 3 and 4 key labels. Their vertical centers sit at y=228, 378 and 529.
Default uses pale filled labels. The order is ⇧⌘P, ⌃⌘T, ⌘-, ⌘+, Escape, Backspace, slash and Return.
Show the key symbols for Escape, Backspace and Return. Outlined repeats ⇧⌘P, ⌃⌘T and Return with thin borders.
Label shows “Esc”, “⌘1–9”, “↑↓” and “Enter / Tab”. Only the last label has an outline.
The Mac exposes no separate action for these labels.


### Wrap complete keyboard hints

Kit `kbd.rs` centers muted text inside each key. At the default scale, each key has a minimum width of 20 pixels.
Allow four pixels of padding on each side and two above and below. Use half the theme corner radius.
Outlined adds a one-pixel border and uses the page background. Default uses a muted fill.
Each example centers a wrapping row up to 560 pixels wide with eight-pixel gaps.

[See the scenarios for Key symbols remain distinct from literal labels](#scenario-reference-2).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Kbd in the component gallery
  Background:
    Given I browse the English light gallery in Local or signed Server mode

  Rule: Default, Outlined and Label show exactly eight, three and four hints respectively

    Scenario: Open Kbd
      When I open Kbd
      Then Default, Outlined and Label show exactly eight, three and four hints respectively
      And each centered group follows its description and precedes the next heading
      And no separate icon, toolbar, size selector or command appears

  Rule: Outlined shows only ⇧⌘P, ⌃⌘T and ⏎ in that order with borders

    Scenario: Compare Outlined and Label
      Given I open Kbd on a Mac
      When I compare Outlined and Label
      Then Outlined shows only ⇧⌘P, ⌃⌘T and ⏎ in that order with borders
      And Label shows Esc, ⌘1–9, ↑↓ and Enter / Tab in that order
      And only Enter / Tab has an outline in Label

  Rule: Compare the visible headings and descriptions. Each heading precedes this description

    Scenario: Compare the visible headings and descriptions
      Given I open Kbd
      When I read down the left edge of the page
      Then each heading precedes this description
        | Heading | Description |
        | Kbd | A tag style to display keyboard shortcuts |
        | Default | Displays single keys and multi-key shortcuts. |
        | Outlined | An outlined treatment adds emphasis on dense surfaces. |
        | Label | Shows text that is not a single keystroke, such as a range or a choice of keys. |

  Rule: ⇧⌘P, ⌃⌘T, ⌘- and ⌘+ appear first

    Scenario: Read the eight key hints in order
      Given I open Kbd on a Mac
      When I read Default from left to right
      Then ⇧⌘P, ⌃⌘T, ⌘- and ⌘+ appear first
      And ⎋, ⌫, / and ⏎ follow
      And none has a border
```

<!-- gallery-cases-end -->

```gherkin
Feature: Kbd gallery example

  Rule: Reading the three groups preserves the keys and emits no command

    Scenario: Open Kbd
      Given I browse the English light gallery
      When I open Kbd
      Then Default, Outlined and Label show exactly eight, three and four hints respectively
      And each centered group follows its description and precedes the next heading
      And no separate icon, toolbar, size selector or command appears

    Scenario: Compare Outlined and Label
      Given I open Kbd on a Mac
      When I compare Outlined and Label
      Then Outlined shows only ⇧⌘P, ⌃⌘T and ⏎ in that order with borders
      And Label shows Esc, ⌘1–9, ↑↓ and Enter / Tab in that order
      And only Enter / Tab has an outline in Label

    Scenario: Compare the visible headings and descriptions
      Given I open Kbd
      When I read down the left edge of the page
      Then each heading precedes this description
        | Heading | Description |
        | Kbd | A tag style to display keyboard shortcuts |
        | Default | Displays single keys and multi-key shortcuts. |
        | Outlined | An outlined treatment adds emphasis on dense surfaces. |
        | Label | Shows text that is not a single keystroke, such as a range or a choice of keys. |

    Scenario: Read the eight key hints in order
      Given I open Kbd on a Mac
      When I read Default from left to right
      Then ⇧⌘P, ⌃⌘T, ⌘- and ⌘+ appear first
      And ⎋, ⌫, / and ⏎ follow
      And none has a border
```

<a id="scenario-reference-1"></a>

### Kit reference – Literal key labels keep their text

```gherkin
Rule: Literal key labels keep their text
Scenario: Keep literal key labels intact
  Given the Label row is visible
  When I read the keycaps in order
  Then I see “Esc”, “⌘1–9”, “↑↓” and “Enter / Tab”
  And the range and the choice each occupy a single keycap
```

<a id="scenario-reference-2"></a>

### Kit reference – Key symbols remain distinct from literal labels

```gherkin
Rule: Key symbols remain distinct from literal labels
Scenario: Read literal labels alongside key symbols
  Given Label shows Esc, ⌘1–9, ↑↓ and Enter / Tab
  When the available width forces a new row
  Then the hints keep their order and each key keeps its own width
  And the range retains its en dash
  And Enter / Tab remains one outlined hint with spaces around the slash
  And Esc remains three letters even though Default uses the Escape symbol
```

## Verbs (actions)

I read the minus, plus and Escape hints in order.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I read the minus, plus and Escape hints in order, each hint displays its own key and reading them emits no command.

## Invariants

Displaying a shortcut hint emits no command action.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Keyboard symbols | Render shortcut modifier glyphs in the key labels. Preserve the outlined treatment and the literal range and choice labels. No separate symbol appears. |

### Light · Default, Outlined, Label

[![Light · Default, Outlined, Label](../../../design/explorer-review/reference/light/38-kbd.jpg)](../../../design/explorer-review/reference/light/38-kbd.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Default.** Check all eight hints. Compare the complete minus, plus and Escape strings independently. [kbd_story.rs:51](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/kbd_story.rs#L51-L68)
- **Outlined.** Compare the two letter chords and Enter with their plain versions. Check each border. [kbd_story.rs:71](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/kbd_story.rs#L71-L83)
- **Label.** Read Esc, ⌘1–9, ↑↓ and Enter / Tab exactly. Only the last choice has an outline. [kbd_story.rs:86](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/kbd_story.rs#L86-L99)

## Comparison procedure

Use the [measured Kit layout](../checks/04-acceptance/visuals.md) and [four gallery cases](#scenarios).
Check all four heading and description pairs. Compare each group with its own description.
Read eight plain hints, three outlined hints and four literal labels in order.
Reject extra controls, missing symbols and command effects. Check the preview separately from the open page.

Compare [each painted symbol with its key bounds](../checks/04-acceptance/visuals.md#check-each-painted-key).
Check both Command symbols, the minus and both plus strokes independently.
