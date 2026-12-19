# Form · Gallery story

<!-- kit-reference-start -->
## Kit reference for Form

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/form_story.rs`.

Page title — **Form**

Page description — “Form to collect multiple inputs.”

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/circle-x.svg" width="24" height="24" alt="CircleX"> | CircleX | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/30-form.jpg](../../../design/explorer-review/reference/light/30-form.jpg) | 1141 × 1399 | 203, 241, 272, 308, 339, 375, 492, 583, 614, 701, 732 |
| [dark/30-form.jpg](../../../design/explorer-review/reference/dark/30-form.jpg) | 1141 × 1399 | 203 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 30-form](../../../design/explorer-review/reference/light/30-form.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Form | 272 | 62 | 54 | 17 |
| Form to collect multiple inputs. | 272 | 100 | 222 | 15 |
| Name | 288 | 223 | 36 | 10 |
| Mr. | 300 | 252 | 19 | 10 |
| Enter text here... | 299 | 310 | 105 | 28 |
| Bio | 288 | 356 | 19 | 11 |
| Use at most 100 words to describe yourself. | 288 | 500 | 244 | 11 |
| This is a full width form field. | 287 | 528 | 206 | 13 |
| Please select your birthday | 288 | 564 | 173 | 14 |
| Select your birthday, we will send you a gift. | 288 | 622 | 243 | 11 |
| Subscribe our newsletter | 332 | 650 | 160 | 11 |
| Theme color | 287 | 682 | 81 | 11 |

[Dark · 30-form](../../../design/explorer-review/reference/dark/30-form.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Form | 272 | 61 | 54 | 18 |
| Form to collect multiple inputs. | 272 | 100 | 222 | 15 |
| Name | 288 | 223 | 36 | 10 |
| Mr. | 300 | 252 | 19 | 10 |
| Enter text here... | 299 | 310 | 105 | 28 |
| Bio | 288 | 356 | 19 | 11 |
| Use at most 100 words to describe yourself. | 288 | 500 | 244 | 11 |
| This is a full width form field. | 287 | 529 | 206 | 12 |
| Please select your birthday | 288 | 564 | 174 | 14 |
| Select your birthday, we will send you a gift. | 288 | 622 | 243 | 11 |
| Subscribe our newsletter | 332 | 650 | 160 | 11 |
| Theme color | 287 | 682 | 81 | 11 |

</details>

### Reflow the form without losing input

Name offers Mr., Mrs., Ms. and Dr. The Bio instruction reads “Use at most 100 words to describe yourself.”

```gherkin
Rule: Form layout changes preserve entered values
Scenario: Reflow the form without losing input
  Given I have edited Name and Email
  When I change Multiple columns under Options
  Then both values stay with their labels
  And the full-width field still spans the form
```

### Open Form from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/30-form.jpg)

The desktop sidebar places **Form** at position 30, counting Introduction as the first page.
Searching for `form` leaves only **Form**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

The title starts at Mr. and the name reads Jason Lee. The multiline field contains “Hello 世界，this is GPUI component.”
Subscribe our newsletter starts off.

### Symbols by state

Use [CircleX](../../../design/kit-icons/circle-x.svg) beside the field error. Keep the circle around the cross.

Kit source under `crates/component/src` — `form/field.rs`.

### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Color choice | Use this color for future events |

<!-- kit-reference-end -->

## Context

The Kit registers [FormStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L96) for Form. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: Form Gallery story

  Rule: The user can reflow without discarding drafts

    Scenario: Reflow without discarding drafts
      Given the Form example has horizontal labels and edited Email and Bio drafts
      When I change the column count
      Then the drafts remain and the Email label still names the same control
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Reflow without discarding drafts | The drafts remain and the Email label still names the same control. |

## Scope

Own the example setup and observation needed to reflow without discarding drafts. The base and themed features own reusable behavior.

## Laws

L1. Each field retains its draft when the column count changes.

## Invariants

I1. Field identity stays stable across layout changes.

## Kit sections and images

[Measured Kit layout and manual checks](../checks/04-acceptance/visuals.md)

Use the same thirteen [gallery examples](../checks/04-acceptance/gallery.feature) in Local and signed Server modes.
Start with Medium controls. Size changes retain drafts. Options changes layout independently of size.
The two choices share state. Color and birthday remain independent.

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Fields | Use a trailing down caret for the title and color fields. Calendar ends the birthday field. The selected color swatch precedes the hexadecimal value. |
| Validation | Only Email has a red asterisk. The initial page has no error message or error icon. |

### Light · Name, Email, Bio, full width field, birthday, newsletter, Theme color and future events

[![Light · Name, Email, Bio, full width field, birthday, newsletter, Theme color and future events](../../../design/explorer-review/reference/light/30-form.jpg)](../../../design/explorer-review/reference/light/30-form.jpg)

### Dark · Name, Email, Bio, full width field, birthday, newsletter, Theme color and future events

[![Dark · Name, Email, Bio, full width field, birthday, newsletter, Theme color and future events](../../../design/explorer-review/reference/dark/30-form.jpg)](../../../design/explorer-review/reference/dark/30-form.jpg)

<!-- end Kit sections -->

## Verification

Open the Form detail from the component catalog. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Reference behavior.** Open. The toolbar changes size, horizontal layout, and column count. Exercise the applicable controls and assert the described result. [form_story.rs:147](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L147)
- **Reference behavior.** Open. The form uses a name prefix, email, bio, birthday, newsletter switch, theme color, and future events checkbox. Exercise the applicable controls and assert the described result. [form_story.rs:176](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L176)
- **Horizontal layout.** Open. Change this option and retain the field drafts. [form_story.rs:147](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L147)
- **Multiple columns.** Open. Change this option and retain the field drafts. [form_story.rs:147](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L147)
- **Size.** Open. Change this option and retain the field drafts. [form_story.rs:147](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L147)
- **Name prefix.** Open. Choose Dr. and keep Jason Lee. Verify its accessible name, value, and next focus target. [form_story.rs:173](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L173-L185)
- **Email.** Open. Edit the field. Verify its accessible name, value, and next focus target. [form_story.rs:188](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L188-L192)
- **Bio.** Open. Edit the field. Verify its accessible name, value, and next focus target. [form_story.rs:194](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L194-L201)
- **Birthday.** Open. Select a birthday. Verify its accessible name, value, and next focus target. [form_story.rs:209](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L209-L212)
- **Newsletter.** Open. Toggle the newsletter switch and check the future event box. Verify its accessible name, value, and next focus target. [form_story.rs:215](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L215-L230)
- **Theme color.** Open. Choose a new swatch. Verify its accessible name, value, and next focus target. [form_story.rs:232](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L232-L234)
- **Future event checkbox.** Open. Toggle the box and check the newsletter switch. Verify its accessible name, value, and next focus target. [form_story.rs:237](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L237-L251)
- **Panel controls.** Use the [detailed examples](../checks/04-acceptance/gallery.feature) for control states, order and outcomes. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L116)
