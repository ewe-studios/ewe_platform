# Form · Gallery story

## Context

The Kit registers [FormStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L96) for Form. The [source record](../research/01-source.md) lists the example and its visual references.

<!-- kit-reference-start -->
## Kit reference for Form

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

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

[See the scenarios for Form layout changes preserve entered values](#scenario-reference-1).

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

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Form in the component gallery

  Background:
    Given I use a fresh English gallery in Local or signed Server mode

  Rule: Size: Medium and Options share the right edge above a separator

    Scenario: Open Form
      Given I have the component gallery open
      When I open Form
      Then Size: Medium and Options share the right edge above a separator
      And Mr. and Jason Lee share one Name frame with a down chevron after Mr.
      And Email, Bio, birthday, newsletter and Theme color appear with their own labels
      And the order is Name, Email, Bio, full width line, birthday, newsletter, Theme color and future events
      And Name and Email have 32-pixel frames with top edges 67 pixels apart
      And changing theme changes their fills and borders without changing the text
      And only Email has a red asterisk and no error appears
      And the calendar ends the birthday field and a swatch precedes the color code and down chevron

  Rule: Mr., Mrs., Ms. and Dr. appear in order

    Scenario: Read the titles
      Given the title field is open
      When I read the titles
      Then Mr., Mrs., Ms. and Dr. appear in order

  Rule: The title changes and Jason Lee remains intact

    Scenario: Choose Dr.
      Given the name is Jason Lee
      When I choose Dr.
      Then the title changes and Jason Lee remains intact

  Rule: Labels reserve 140 pixels beside their fields and the edited Email and Bio stay unchanged

    Scenario: Enable Horizontal
      Given I select day 15, enter pat@example.test and append Pat to the multilingual Bio
      When I enable Horizontal
      Then labels reserve 140 pixels beside their fields and the edited Email and Bio stay unchanged

  Rule: Name and Email share one row with 100-pixel labels and a 24-pixel column gap

    Scenario: Enable Multiple columns
      Given Horizontal is enabled after editing Email and Bio
      When I enable Multiple columns
      Then Name and Email share one row with 100-pixel labels and a 24-pixel column gap
      And the plain line spans both columns and the edited drafts stay unchanged

  Rule: Subscribe our newsletter and Use this color for future events both turn on

    Scenario: Toggle Subscribe our newsletter
      Given both choices are off and the birthday shows Select date
      And I record the calendar month and year and select day 15
      When I toggle Subscribe our newsletter
      Then Subscribe our newsletter and Use this color for future events both turn on
      And the birthday matches the recorded year, two-digit month and day 15

  Rule: The closed field displays #EF4444 and its swatch interior is red

    Scenario: Select a color
      Given both choices are off and the birthday shows Select date
      And the color control is open
      When I select the red #EF4444 swatch
      Then the closed field displays #EF4444 and its swatch interior is red
      And both choices stay off and the birthday still shows Select date

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Form | Form to collect multiple inputs. |

  Rule: Mr. precedes Jason Lee and required Email shows Enter text here...

    Scenario: Inspect the original field values
      Given the form is new
      When I inspect the original field values
      Then Mr. precedes Jason Lee and required Email shows Enter text here...
      And Bio reads “Hello 世界，this is GPUI component.” above “Use at most 100 words to describe yourself.”
      And the birthday shows Select date, Theme color shows #6366F1 and the newsletter switch and future events checkbox are off

  Rule: Both controls turn off and the selected color and birthday stay unchanged

    Scenario: Clear Use this color for future events
      Given I select day 15 and #EF4444 and turn on the newsletter switch
      When I clear Use this color for future events
      Then both controls turn off and the selected color and birthday stay unchanged

  Rule: Each label moves above its own field with the two columns intact

    Scenario: Disable Horizontal
      Given the form has two columns with horizontal labels
      When I disable Horizontal
      Then each label moves above its own field with the two columns intact

  Rule: The form returns to one column without losing the name, email or bio

    Scenario: Disable Multiple columns
      Given the labels are above their fields in two columns
      When I disable Multiple columns
      Then the form returns to one column without losing the name, email or bio

  Rule: “This is a full width form field.” spans both columns

    Scenario: Read the full-width line and birthday field
      Given the form has two columns
      When I inspect the fields below Bio
      Then “This is a full width form field.” spans both columns
      And the date label reads “Please select your birthday”
      And its hint reads “Select your birthday, we will send you a gift.”

  Rule: The palette closes and the field displays #EF4444 with a red swatch interior

    Scenario: Select red with a birthday
      Given I select day 15 in the displayed month and open Theme color
      When I select the red #EF4444 swatch
      Then the palette closes and the field displays #EF4444 with a red swatch interior
      And both choices stay off and the complete selected date stays unchanged

  Rule: Both choices turn on and the complete date and #6366F1 stay unchanged

    Scenario: Enable future events
      Given day 15 is selected and both choices are off
      When I check Use this color for future events
      Then both choices turn on and the complete date and #6366F1 stay unchanged

  Rule: Both choices turn off and the complete date and #6366F1 stay unchanged

    Scenario: Disable newsletter
      Given I select day 15 and turn on Subscribe our newsletter
      When I turn off Subscribe our newsletter
      Then both choices turn off and the complete date and #6366F1 stay unchanged

  Rule: Size shows XSmall and Email measures 20 logical pixels high

    Scenario: Resize to XSmall
      Given I select day 15, enter pat@example.test and append Pat to Bio
      And the form uses Medium controls
      When I choose XSmall from Size
      Then Size shows XSmall and Email measures 20 logical pixels high
      And the title, name, Email, Bio, birthday, color and linked choices retain their values

  Rule: Size shows Small and Email measures 24 logical pixels high

    Scenario: Resize to Small
      Given I select day 15, enter pat@example.test and append Pat to Bio
      And the form uses Medium controls
      When I choose Small from Size
      Then Size shows Small and Email measures 24 logical pixels high
      And the title, name, Email, Bio, birthday, color and linked choices retain their values

  Rule: Size shows Medium and Email measures 32 logical pixels high

    Scenario: Restore Medium
      Given I select day 15, enter pat@example.test and append Pat to Bio
      And the form uses Small controls
      When I choose Medium from Size
      Then Size shows Medium and Email measures 32 logical pixels high
      And the title, name, Email, Bio, birthday, color and linked choices retain their values

  Rule: Size shows Large and Email measures 44 logical pixels high

    Scenario: Resize to Large
      Given I select day 15, enter pat@example.test and append Pat to Bio
      And the form uses Medium controls
      When I choose Large from Size
      Then Size shows Large and Email measures 44 logical pixels high
      And the title, name, Email, Bio, birthday, color and linked choices retain their values
```

<!-- gallery-cases-end -->

```gherkin
Feature: Form Gallery story

  Rule: The user can reflow without discarding drafts

    Scenario: Reflow without discarding drafts
      Given the Form example has horizontal labels and edited Email and Bio drafts
      When I change the column count
      Then the drafts remain and the Email label still names the same control
```

<a id="scenario-reference-1"></a>

### Kit reference – Form layout changes preserve entered values

```gherkin
Rule: Form layout changes preserve entered values
Scenario: Reflow the form without losing input
  Given I have edited Name and Email
  When I change Multiple columns under Options
  Then both values stay with their labels
  And the full-width field still spans the form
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

Use the same thirteen [gallery examples](#scenarios) in Local and signed Server modes.
Start with Medium controls. Size changes retain drafts. Options changes layout independently of size.
The two choices share state. Color and birthday remain independent.

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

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
- **Panel controls.** Use the [detailed examples](#scenarios) for control states, order and outcomes. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L116)
