# InputGroup · Gallery story

<!-- kit-reference-start -->
## Kit reference for InputGroup

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/input_group_story.rs`.

Page title — **Input Group**

Page description — “Compose inputs and textareas with icons, text, actions, and toolbars in one frame.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | — |
| Alignment | Place addons before, after, above, or below the control. |
| Icons | Leading, paired, and multiple trailing icons. |
| Text | Leading and trailing text share the input frame. |
| Buttons | Multiple native actions retain their own behavior and focus. |
| Tooltips | Compact help triggers keep the explanation beside its field. |
| Dropdown menus | Menus act on the filename or choose the search scope and country code. |
| Popover | A native popover keeps contextual details attached to its trigger. |
| Labels and descriptions | — |
| Text and icon actions | Use larger buttons for a clear text action; keep secondary actions compact. |
| Keyboard shortcut and loading | — |
| Spinner placement | Progress can lead, trail, or sit next to status text. |
| Validation and disabled | — |
| Textarea variants | — |
| Textarea toolbars | — |
| Comment composer | Cancel clears the draft; Post keeps the submitted text below the composer. |
| Auto-growing textarea | The textarea keeps its own typography; the footer holds a primary submit action. |
| Form composition | Use Field and GroupBox to keep labels, descriptions, and the save action together. |
| Chat textarea | The retained textarea grows with the message; its actions remain below it. |
| Sizes | — |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Search](../../../design/kit-icons/search.svg) · [Star](../../../design/kit-icons/star.svg) · [Check](../../../design/kit-icons/check.svg) · [Copy](../../../design/kit-icons/copy.svg) · [Eye](../../../design/kit-icons/eye.svg) · [EyeOff](../../../design/kit-icons/eye-off.svg) · [Info](../../../design/kit-icons/info.svg) · [File](../../../design/kit-icons/file.svg) · [Plus](../../../design/kit-icons/plus.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/search.svg" width="24" height="24" alt="Search"> | Search | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/star.svg" width="24" height="24" alt="Star"> | Star | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="Check"> | Check | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/copy.svg" width="24" height="24" alt="Copy"> | Copy | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/eye.svg" width="24" height="24" alt="Eye"> | Eye | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/eye-off.svg" width="24" height="24" alt="EyeOff"> | EyeOff | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/info.svg" width="24" height="24" alt="Info"> | Info | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/file.svg" width="24" height="24" alt="File"> | File | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/plus.svg" width="24" height="24" alt="Plus"> | Plus | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/37-input-group.jpg](../../../design/explorer-review/reference/light/37-input-group.jpg) | 1141 × 1399 | 184, 249, 341, 812, 904, 1065, 1157, 1366 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 37-input-group](../../../design/explorer-review/reference/light/37-input-group.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Input Group | 272 | 61 | 127 | 22 |
| Compose inputs and textareas with icons, text, actions, and toolbars in one frame. | 272 | 99 | 591 | 16 |
| Default | 272 | 156 | 51 | 12 |
| Alignment | 272 | 293 | 72 | 16 |
| Enter password | 518 | 488 | 98 | 12 |
| Text | 272 | 1110 | 29 | 12 |
| Leading and trailing text share the input frame. | 272 | 1133 | 259 | 11 |
| .com | 852 | 1283 | 30 | 8 |
| @company.com | 781 | 1329 | 101 | 13 |

</details>

### Select the complete read-only address

At the end of the documentation field, Copy URL uses the Copy symbol and changes to Check after copying.
In the password row, Eye reveals the text. EyeOff hides it again. Both states say “Toggle password visibility”.

```gherkin
Rule: A read-only address can be selected in full
Scenario: Select the complete read-only address
  Given the documentation address reads "https://gpui-kit.com"
  When I press Select all
  Then focus returns to the address field
  And the entire address is selected
  And the field remains read-only
```

### Open Input Group from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/37-input-group.jpg)

The desktop sidebar places **Input Group** at position 37, counting Introduction as the first page.
The filter `input` returns Input, Input Group, NumberInput, OtpInput in that order. Initially it opens Input.

```gherkin
Rule: The exact Input Group title opens grouped input examples
Scenario: Choose Input Group among matching titles
  Given the sidebar search contains "input"
  When I choose the row named "Input Group"
  Then the highlighted row, heading and status name all read "Input Group"
  And the sidebar search still contains "input"
  And the body shows the Input Group example
```

### Live Kit observation on Mac

The first three hints read “Search components…”, “Search…” and “Enter password”. The third field conceals its contents.
Full name, Amount with footer and Email with icon show “Enter your full name”, “0.00” and “Enter your email”.
Verified username starts at “ada”. Both website examples show “gpui-kit.com”. Favorite website follows the second example.
Amount, Domain and Work username show “0.00”, “example” and “Enter your username”.
The documentation field reads `https://gpui-kit.com`. Copy URL and Select all follow it.
The next password controls provide Toggle password visibility and Password help.
Password help reads “Use at least 8 characters.” Email help reads “Used for notifications about this workspace.”
File name starts at “notes.txt” with More. Scoped search shows “Enter search query” with Documentation.


### Symbols in the example

The drawings below use a common preview size. The Kit image gives the final proportions.

| Symbol | Placement and state |
| --- | --- |
| <img src="../../../design/kit-icons/search.svg" width="24" height="24" alt="search"> | Place the magnifier before the leading search field. |
| <img src="../../../design/kit-icons/eye-off.svg" width="24" height="24" alt="eye-off"> | Place the crossed eye after the concealed password in Alignment. In Buttons, EyeOff appears when the user reveals the password. |
| <img src="../../../design/kit-icons/inbox.svg" width="24" height="24" alt="inbox"> | Use the tray before the email address and profile email. |
| <img src="../../../design/kit-icons/user.svg" width="24" height="24" alt="user"> | Place the person before the verified username. |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="check"> | Put the check after the verified username. |
| <img src="../../../design/kit-icons/star.svg" width="24" height="24" alt="star"> | Show the star before Info in the two-symbol website group. |
| <img src="../../../design/kit-icons/info.svg" width="24" height="24" alt="info"> | Use the circle with a dot and stem for field help and address details. |
| <img src="../../../design/kit-icons/copy.svg" width="24" height="24" alt="copy"> | Use two overlapping sheets for the address copy action. |
| <img src="../../../design/kit-icons/arrow-up.svg" width="24" height="24" alt="arrow-up"> | Place the upward arrow on Submit opposite Plain text. Disable Submit when only white space remains. |


### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Validation and disabled, empty email | you@example.com |
| Keyboard shortcut and loading, editable search | Search… |
| Keyboard shortcut and loading, read-only search | Searching… |
| Chat textarea, empty message | Write a message… |
| Text, currency suffix | USD |
| Loading, status | Please wait… |
| Disabled invalid field, error | The error remains visible while editing is unavailable. |
| Textarea toolbars, pointer hint | Copy script |
| Chat textarea, pointer hint | Toggle sample attachment |

The disabled invalid row retains “Invalid saved value” and its error together.
Keep the inactive “Unavailable” field separate. Neither field accepts typed changes.


### Search counts, validation and chat boundaries

Search components uses these twelve names in the example.
Button, Input, Textarea, Input Group, Select, Combobox, Checkbox, Radio, Slider, Switch, Calendar and Color Picker.
Match a substring anywhere in the name. Ignore letter case. Keep the magnifying glass at the start and the count at the end.

```gherkin
Rule: Each input group applies its own search, validation or message action
Scenario Outline: Count matching names inside the search field
  Given I open the Default example
  When I replace the query with "<query>"
  Then the trailing text reads "<count>"

  Examples:
    | query | count      |
    |       | 12 results |
    | InPuT | 2 results  |
    | box   | 2 results  |
    | radio | 1 results  |
    | xyz   | 0 results  |

Scenario: Show an incomplete email address
  Given the email field is empty
  When I enter "a@b"
  Then the field shows an error
  And the warning reads "Enter an email address such as you@example.com."

Scenario: Clear the email warning
  Given the email field shows an error
  When I clear the address
  Then the warning disappears
  And muted text reads "Validation comes from the application's field value."

Scenario: Send a message with the sample attachment
  Given I type "Hello" in Message
  And I press Plus to show notes.txt above the draft
  And the counter reads "5/280"
  When I choose Send
  Then the receipt reads "Sent: Hello"
  And the attachment disappears
  And the empty field has focus
  And the counter reads "0/280"
  And Send is unavailable
```

A nonempty email needs both an at sign and a period to clear the warning.
The message limit includes spaces. A blank draft cannot send.
At 280 nonblank characters Send remains available. At 281 the frame shows an error and Send becomes unavailable.


### Names and values for composed fields

| Example | Name for assistive tools | Initial content or state |
| --- | --- | --- |
| Text | Website | gpui-kit.com |
| Buttons | Documentation URL | https://gpui-kit.com, read only |
| Keyboard shortcut and loading | Search in progress | Empty search with a busy indicator |
| Validation and disabled | Email address | Empty |
| Validation and disabled | Disabled input | Unavailable |
| Validation and disabled | Disabled invalid input | Invalid saved value |
| Textarea toolbars | Script text | `console.log('Hello, GPUI Kit!');` |

The Uniform Resource Locator (URL) identifies the documentation address.
The copy controls use different values. Copy script uses the editor contents. Copying the documentation address includes the scheme.


### Read the lower examples at 728 points

Keep the red summary border and its guidance above the muted disabled example.
In the script editor, place the copy icon opposite script.js. Place Run opposite Run count at the bottom.
The comment footer places the character count on the left and Cancel before Post on the right.
The growing field pairs Plain text with Submit. The contact form pairs Ada Lovelace with ada@example.com.
Align Save contact to the right. The empty chat shows 0/280 opposite the plus and Send.
Keep the four search fields equally wide. Increase their heights from xs through lg.

![Invalid and disabled examples have separate messages.](../../../design/explorer-review/reference/states/37-input-group-buttons.jpg)

![The script editor and empty comment composer have different footers.](../../../design/explorer-review/reference/states/37-input-group-validation.jpg)

![The growing field precedes the contact form.](../../../design/explorer-review/reference/states/37-input-group-toolbars.jpg)

![Chat and four sizes end the page.](../../../design/explorer-review/reference/states/37-input-group-end.jpg)

### Kit window at 1600 × 1200

![Buttons precedes Tooltips and Dropdown menus.](../../../design/explorer-review/reference/states/kit-group-mid.png)

![Keyboard shortcut and loading precedes Spinner placement and Validation and disabled.](../../../design/explorer-review/reference/states/kit-group-validation.png)

<!-- kit-reference-end -->

## Context

The Kit registers [InputGroupStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L103) for InputGroup. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: InputGroup Gallery story

  Rule: The user can compare enabled and disabled actions

    Scenario: Compare enabled and disabled actions
      Given the Validation and disabled section shows disabled Search
      When I click disabled Search
      Then Search produces zero actions and the field value stays the same
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare enabled and disabled actions | Search produces zero actions and the field value stays the same. |

## Scope

Own the example setup and observation needed to compare enabled and disabled actions. The base and themed features own reusable behavior.

## Laws

L1. A disabled trailing action emits no action event.

## Invariants

I1. Disabled Search preserves “Unavailable”. Read-only selection preserves the address.

I2. Count Unicode scalar values before trimming. Reject blank messages and counts above 280.
After Send, keep the original message in the receipt. Clear the draft and attachment. Focus Message.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default and Alignment | Search leads the results field and inline-start example. EyeOff trails the masked inline-end example. |
| Icons and Text | Inbox leads email. User precedes the paired field and Check follows it. Star and Info share the trailing area. Preserve Star on the text action. |
| Buttons, Keyboard shortcut and loading, Validation and disabled | Copy becomes Check after copying. Eye reveals a password and EyeOff masks it. Search and Info remain aligned with shortcut, disabled and validation fields. |
| Textarea toolbars, Chat textarea and Sizes | File marks script.js and notes.txt. Copy copies the script. Plus marks the chat action. Search stays fixed while the field heights change. |
| Remaining examples | Info identifies help and Address details. Copy identifies the icon action. ArrowUp marks the composer action. Inbox leads the profile email field. |

### Light · Default, Alignment, Icons, Text

[![Light · Default, Alignment, Icons, Text](../../../design/explorer-review/reference/light/37-input-group.jpg)](../../../design/explorer-review/reference/light/37-input-group.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Use the [20 sections in render order](../checks/04-acceptance/visuals.md) and [23 gallery cases](../checks/04-acceptance/gallery.feature).
Start each case with an independent Local session. Repeat with a signed Server session.
Compare initial values, effects, placement and rejected actions. Record each mode separately.
