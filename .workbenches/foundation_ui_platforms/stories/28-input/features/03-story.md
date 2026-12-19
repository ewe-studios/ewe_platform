# Input · Gallery story

## Context

The Kit registers [InputStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L102) for Input. The [source record](../research/01-source.md) lists the example and its visual references.

<!-- kit-reference-start -->
## Kit reference for Input

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/input_story.rs`.

Page title — **Input**

Page description — “Capture and validate short-form text, credentials, identifiers, and formatted values.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Text, email, and clearable inputs. |
| States | Disabled, read-only and revealable password inputs. |
| Content type | Content types adapt input behavior. |
| Alignment | Align text to the center or end. |
| Prefix and suffix | Add icons or actions inside the field. |
| Composed states | Composed inputs support disabled state. |
| Currency | Format currency while retaining its value. |
| Phone mask | Expose formatted and raw phone values. |
| Mask pattern | Combine letter and number placeholders. |
| Validation | Validate values while the user types. |
| Clear on Escape | Clear a value with its action or Escape. |
| Focused value | Read the value of the focused input. |
| Custom appearance | Remove the default field appearance. |
| Context menu | Add actions to the editing menu. |
| Text color | Apply a semantic text color. |
| Atomic inline tokens | References keep their identity through selection, deletion and undo. Copy returns the underlying text. |
| List | A list under the field helps type a value without limiting it: any text is accepted. The list searches as you type, here with a simulated remote search. Down and Up highlight a row, Enter accepts it, and Enter with none highlighted submits the text. |
| Completion | The application owns the candidates, the menu and the keys it captures; type $ to complete a variable. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Search](../../../design/kit-icons/search.svg) · [Info](../../../design/kit-icons/info.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/search.svg" width="24" height="24" alt="Search"> | Search | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/info.svg" width="24" height="24" alt="Info"> | Info | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/36-input-visual-only.jpg](../../../design/explorer-review/reference/light/36-input-visual-only.jpg) | 1141 × 1399 | 239, 352, 440, 601, 689, 1282 |
| [light/36-input-visual-only-page2.jpg](../../../design/explorer-review/reference/light/36-input-visual-only-page2.jpg) | 1141 × 1399 | 285, 373, 486, 574, 681, 769, 902, 990, 1123, 1211, 1276, 1364 |
| [light/36-input-visual-only-page3.jpg](../../../design/explorer-review/reference/light/36-input-visual-only-page3.jpg) | 1141 × 1399 | 147, 206, 294, 385, 473, 538, 626, 691, 779, 796, 977, 1080, 1145, 1233, 1329 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 36-input-visual-only](../../../design/explorer-review/reference/light/36-input-visual-only.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Input | 272 | 62 | 55 | 21 |
| Capture and validate short-form text, credentials, identifiers, and formatted values. | 272 | 100 | 597 | 15 |
| Default | 272 | 192 | 51 | 12 |
| Text, email, and clearable inputs. | 271 | 215 | 181 | 11 |
| Enter text here... | 454 | 315 | 105 | 10 |
| States | 272 | 393 | 45 | 12 |
| Disabled, read-only and revealable password inputs. | 272 | 416 | 294 | 11 |
| This is disabled input | 454 | 468 | 135 | 12 |
| This is read-only input | 453 | 515 | 144 | 14 |
| Content type | 272 | 642 | 93 | 15 |
| Content types adapt input behavior. | 272 | 665 | 199 | 11 |
| Name | 443 | 717 | 36 | 10 |
| Jane Doe | 658 | 717 | 59 | 10 |
| jane.doe | 657 | 764 | 54 | 14 |
| Username | 443 | 765 | 65 | 10 |
| Password | 443 | 812 | 60 | 11 |
| New password | 443 | 860 | 93 | 14 |
| One-time code | 443 | 908 | 95 | 11 |
| Email | 443 | 956 | 33 | 11 |
| jane.doe@example.com | 657 | 956 | 153 | 14 |
| Telephone | 442 | 1004 | 66 | 14 |
| https://example.com | 658 | 1052 | 130 | 14 |
| URL | 443 | 1053 | 26 | 10 |
| Credit card number | 443 | 1100 | 124 | 11 |
| Credit card expiration | 443 | 1148 | 138 | 14 |
| Credit card security code | 443 | 1196 | 162 | 14 |
| Postal code | 443 | 1244 | 74 | 11 |
| Alignment | 272 | 1323 | 72 | 15 |
| Align text to the center or end. | 271 | 1346 | 168 | 11 |

[Light · 36-input-visual-only-page2](../../../design/explorer-review/reference/light/36-input-visual-only-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Input | 272 | 62 | 55 | 21 |
| Capture and validate short-form text, credentials, identifiers, and formatted values. | 272 | 99 | 597 | 16 |
| Composed states | 272 | 326 | 126 | 15 |
| Composed inputs support disabled state. | 272 | 349 | 228 | 11 |
| Currency | 272 | 527 | 65 | 15 |
| Format currency while retaining its value. | 272 | 550 | 227 | 11 |
| Phone mask | 272 | 722 | 88 | 12 |
| Expose formatted and raw phone values. | 272 | 745 | 225 | 11 |
| Mask pattern | 272 | 943 | 94 | 15 |
| Combine letter and number placeholders. | 272 | 966 | 229 | 11 |
| Validation | 272 | 1164 | 69 | 12 |
| Validate values while the user types. | 271 | 1187 | 201 | 11 |
| validate to limit float number. | 453 | 1238 | 186 | 11 |
| Clear on Escape | 272 | 1317 | 116 | 15 |
| Clear a value with its action or Escape. | 272 | 1340 | 213 | 11 |

[Light · 36-input-visual-only-page3](../../../design/explorer-review/reference/light/36-input-visual-only-page3.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Input | 272 | 62 | 55 | 21 |
| Capture and validate short-form text, credentials, identifiers, and formatted values. | 272 | 99 | 593 | 16 |
| Custom appearance | 272 | 247 | 145 | 15 |
| Remove the default field appearance. | 272 | 270 | 206 | 11 |
| Custom Input use monospace, 0123456789. | 477 | 333 | 325 | 14 |
| Context menu | 272 | 426 | 100 | 12 |
| Text color | 272 | 579 | 70 | 12 |
| Apply a semantic text color. | 271 | 602 | 156 | 11 |
| Custom text color input | 454 | 645 | 150 | 29 |
| Atomic inline tokens | 272 | 731 | 144 | 13 |
| References keep their identity through selection, deletion and undo. Copy returns the underlying text. | 272 | 755 | 568 | 11 |
| Text | 288 | 891 | 27 | 10 |
| References | 289 | 917 | 71 | 11 |
| List | 272 | 1017 | 25 | 13 |
| Down and Up highlight a row, Enter accepts it, and Enter with none highlighted submits the text. | 272 | 1056 | 536 | 11 |
| Metric, such as cpu.load | 454 | 1107 | 156 | 13 |
| Completion | 272 | 1185 | 82 | 16 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `backspace` | Backspace | Shared | `base/src/input/base/state.rs#L175` |
| `shift-backspace` | Backspace | Shared | `base/src/input/base/state.rs#L176` |
| `ctrl-h` | Backspace | macOS | `base/src/input/base/state.rs#L178` |
| `ctrl-backspace` | Backspace | macOS | `base/src/input/base/state.rs#L180` |
| `delete` | Delete | Shared | `base/src/input/base/state.rs#L181` |
| `shift-delete` | Delete | Shared | `base/src/input/base/state.rs#L182` |
| `cmd-backspace` | Delete To Beginning Of Line | macOS | `base/src/input/base/state.rs#L184` |
| `ctrl-k` | Delete To End Of Line | macOS | `base/src/input/base/state.rs#L186` |
| `cmd-delete` | Delete To End Of Line | macOS | `base/src/input/base/state.rs#L188` |
| `alt-backspace` | Delete To Previous Word Start | macOS | `base/src/input/base/state.rs#L190` |
| `ctrl-backspace` | Delete To Previous Word Start | Other desktops | `base/src/input/base/state.rs#L192` |
| `alt-delete` | Delete To Next Word End | macOS | `base/src/input/base/state.rs#L194` |
| `ctrl-delete` | Delete To Next Word End | Other desktops | `base/src/input/base/state.rs#L196` |
| `enter` | Enter | Shared | `base/src/input/base/state.rs#L197` |
| `shift-enter` | Enter | Shared | `base/src/input/base/state.rs#L205` |
| `escape` | Escape | Shared | `base/src/input/base/state.rs#L225` |
| `up` | Move Up | Shared | `base/src/input/base/state.rs#L226` |
| `down` | Move Down | Shared | `base/src/input/base/state.rs#L227` |
| `ctrl-b` | Move Left | macOS | `base/src/input/base/state.rs#L229` |
| `left` | Move Left | Shared | `base/src/input/base/state.rs#L230` |
| `ctrl-f` | Move Right | macOS | `base/src/input/base/state.rs#L232` |
| `right` | Move Right | Shared | `base/src/input/base/state.rs#L233` |
| `pageup` | Move Page Up | Shared | `base/src/input/base/state.rs#L234` |
| `pagedown` | Move Page Down | Shared | `base/src/input/base/state.rs#L235` |
| `tab` | Indent Inline | Shared | `base/src/input/base/state.rs#L236` |
| `shift-tab` | Outdent Inline | Shared | `base/src/input/base/state.rs#L237` |
| `cmd-]` | Indent | macOS | `base/src/input/base/state.rs#L239` |
| `ctrl-]` | Indent | Other desktops | `base/src/input/base/state.rs#L241` |
| `cmd-[` | Outdent | macOS | `base/src/input/base/state.rs#L243` |
| `ctrl-[` | Outdent | Other desktops | `base/src/input/base/state.rs#L245` |
| `shift-left` | Select Left | Shared | `base/src/input/base/state.rs#L246` |
| `shift-right` | Select Right | Shared | `base/src/input/base/state.rs#L247` |
| `shift-up` | Select Up | Shared | `base/src/input/base/state.rs#L248` |
| `shift-down` | Select Down | Shared | `base/src/input/base/state.rs#L249` |
| `shift-alt-left` | Select Left | Shared | `base/src/input/base/state.rs#L251` |
| `shift-alt-right` | Select Right | Shared | `base/src/input/base/state.rs#L253` |
| `cmd-alt-up` | Add Cursor Above | macOS | `base/src/input/base/state.rs#L256` |
| `cmd-alt-down` | Add Cursor Below | macOS | `base/src/input/base/state.rs#L258` |
| `ctrl-alt-up` | Add Cursor Above | Shared | `base/src/input/base/state.rs#L260` |
| `shift-alt-up` | Add Cursor Above | Shared | `base/src/input/base/state.rs#L262` |
| `ctrl-alt-down` | Add Cursor Below | Shared | `base/src/input/base/state.rs#L264` |
| `shift-alt-down` | Add Cursor Below | Shared | `base/src/input/base/state.rs#L266` |
| `home` | Move Home | Shared | `base/src/input/base/state.rs#L267` |
| `end` | Move End | Shared | `base/src/input/base/state.rs#L268` |
| `ctrl-home` | Move To Start | Other desktops | `base/src/input/base/state.rs#L270` |
| `ctrl-end` | Move To End | Other desktops | `base/src/input/base/state.rs#L272` |
| `ctrl-shift-home` | Select To Start | Other desktops | `base/src/input/base/state.rs#L274` |
| `ctrl-shift-end` | Select To End | Other desktops | `base/src/input/base/state.rs#L276` |
| `shift-home` | Select To Start Of Line | Shared | `base/src/input/base/state.rs#L277` |
| `shift-end` | Select To End Of Line | Shared | `base/src/input/base/state.rs#L278` |
| `ctrl-shift-a` | Select To Start Of Line | macOS | `base/src/input/base/state.rs#L280` |
| `ctrl-shift-e` | Select To End Of Line | macOS | `base/src/input/base/state.rs#L282` |
| `shift-cmd-left` | Select To Start Of Line | macOS | `base/src/input/base/state.rs#L284` |
| `shift-cmd-right` | Select To End Of Line | macOS | `base/src/input/base/state.rs#L286` |
| `alt-shift-left` | Select To Previous Word Start | Shared | `base/src/input/base/state.rs#L288` |
| `ctrl-shift-left` | Select To Previous Word Start | Other desktops | `base/src/input/base/state.rs#L290` |
| `alt-shift-right` | Select To Next Word End | Shared | `base/src/input/base/state.rs#L292` |
| `ctrl-shift-right` | Select To Next Word End | Other desktops | `base/src/input/base/state.rs#L294` |
| `ctrl-cmd-space` | Show Character Palette | macOS | `base/src/input/base/state.rs#L296` |
| `cmd-a` | Select All | macOS | `base/src/input/base/state.rs#L298` |
| `ctrl-a` | Select All | Other desktops | `base/src/input/base/state.rs#L300` |
| `cmd-c` | Copy | macOS | `base/src/input/base/state.rs#L302` |
| `ctrl-c` | Copy | Other desktops | `base/src/input/base/state.rs#L304` |
| `cmd-x` | Cut | macOS | `base/src/input/base/state.rs#L306` |
| `ctrl-x` | Cut | Other desktops | `base/src/input/base/state.rs#L308` |
| `cmd-v` | Paste | macOS | `base/src/input/base/state.rs#L310` |
| `ctrl-v` | Paste | Other desktops | `base/src/input/base/state.rs#L312` |
| `ctrl-a` | Move Home | macOS | `base/src/input/base/state.rs#L314` |
| `cmd-left` | Move Home | macOS | `base/src/input/base/state.rs#L316` |
| `ctrl-e` | Move End | macOS | `base/src/input/base/state.rs#L318` |
| `cmd-right` | Move End | macOS | `base/src/input/base/state.rs#L320` |
| `cmd-z` | Undo | macOS | `base/src/input/base/state.rs#L322` |
| `cmd-shift-z` | Redo | macOS | `base/src/input/base/state.rs#L324` |
| `cmd-up` | Move To Start | macOS | `base/src/input/base/state.rs#L326` |
| `cmd-down` | Move To End | macOS | `base/src/input/base/state.rs#L328` |
| `alt-left` | Move To Previous Word | macOS | `base/src/input/base/state.rs#L330` |
| `alt-right` | Move To Next Word | macOS | `base/src/input/base/state.rs#L332` |
| `ctrl-left` | Move To Previous Word | Other desktops | `base/src/input/base/state.rs#L334` |
| `ctrl-right` | Move To Next Word | Other desktops | `base/src/input/base/state.rs#L336` |
| `cmd-shift-up` | Select To Start | macOS | `base/src/input/base/state.rs#L338` |
| `cmd-shift-down` | Select To End | macOS | `base/src/input/base/state.rs#L340` |
| `ctrl-z` | Undo | Other desktops | `base/src/input/base/state.rs#L342` |
| `ctrl-y` | Redo | Other desktops | `base/src/input/base/state.rs#L344` |
| `cmd-.` | Toggle Code Actions | macOS | `base/src/input/base/state.rs#L346` |
| `ctrl-.` | Toggle Code Actions | Other desktops | `base/src/input/base/state.rs#L348` |
| `cmd-f` | Search | macOS | `base/src/input/base/state.rs#L350` |
| `ctrl-f` | Search | Other desktops | `base/src/input/base/state.rs#L352` |
| `cmd-shift-f` | Replace | macOS | `base/src/input/base/state.rs#L354` |
| `ctrl-h` | Replace | Other desktops | `base/src/input/base/state.rs#L356` |

### Replace pending metric suggestions

Allow 150 milliseconds after the latest query. Match a substring without regard to case. Omit the exact completed metric.
The other four available names are disk.read_bytes, memory.available, memory.used and network.received_bytes.

[See the scenarios for The latest metric query replaces pending suggestions](#scenario-reference-1).

### Open Input from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/36-input-visual-only.jpg)

The desktop sidebar places **Input** at position 36, counting Introduction as the first page.
The filter `input` returns Input, Input Group, NumberInput, OtpInput in that order. Initially it opens Input.

[See the scenarios for The exact Input title opens the input gallery](#scenario-reference-2).

### Follow the insertion point

With the default blink setting, the focused insertion point is one pixel wide. It alternates visible and hidden phases every 500 milliseconds.
The default setting has no idle cutoff. With steady display, the focused insertion point stays visible.

Kit sources under `crates` — `base/src/input/base/blink_cursor.rs`.

### Metric search and linked fields

Kit `input_story.rs` defines seven metric names. Match any part of the name without regard to letter case.
Wait 150 milliseconds for the latest query. Exclude a name that exactly matches the query.
The following results keep their original order.

| Query | Suggestions |
| --- | --- |
| CPU | cpu.load, cpu.temperature, disk.cpu_wait |
| cpu.load | None |
| disk | disk.cpu_wait, disk.read_bytes |
| memory | memory.available, memory.used |
| bytes | disk.read_bytes, network.received_bytes |
| network | network.received_bytes |

[See the scenarios for Input suggestions and mirrored fields reflect current text](#scenario-reference-3).


### Inline references and draft actions

The single line starts with “Ask @alice to review [Image 1] 🙂”. The four controls and Send follow the text on the same line.

Kit `input_tokens.rs` defines the four choices. Each tooltip uses the action name.

| Drawing | Action | Display | Copied text | Status after a click on the reference |
| --- | --- | --- | --- | --- |
| <img src="../../../design/kit-icons/square-terminal.svg" width="24" height="24" alt="square-terminal"> | Insert command | /commit-pr | /commit-pr | Would run /commit-pr |
| <img src="../../../design/kit-icons/image.svg" width="24" height="24" alt="image"> | Attach image | Image 1 | [Image 1] | Would preview Image 1 |
| <img src="../../../design/kit-icons/sparkles.svg" width="24" height="24" alt="sparkles"> | Insert skill | gpui-kit | $gpui-kit | Would open the gpui-kit skill |
| <img src="../../../design/kit-icons/at-sign.svg" width="24" height="24" alt="at-sign"> | Mention someone | Alice | @alice | Would open Alice's profile |

Insert a space before the reference if the preceding character is not white space. Always insert one space after it.
The readout starts with Text and References. Show Tokens only when references exist. Show Status only after an action supplies a message.
Send reports the text without outer spaces in quotes and the number of references. Keep duplicate occurrences in the count.
Save draft reports “Draft saved”. Readonly and Disabled each prevent Restore draft.

[See the scenarios for Restored references retain the text available to copy](#scenario-reference-4).


### Variable completion

The empty hint reads “Type $ to complete a variable”. The initial status reads “Enter submits when no menu is open.”
Kit `input_completion.rs` places the menu below the left edge of the field. The description follows each name in muted text.

| Name | Description |
| --- | --- |
| EDITOR | default editor |
| HOME | user home directory |
| LANG | locale identifier |
| PATH | executable search path |
| PWD | working directory |
| SHELL | login shell |
| TERM | terminal type |
| USER | current user name |

A dollar sign starts completion at the beginning of the field or after white space.
Letters, digits and underscores can follow it. Ignore letter case. List prefix matches first, then other matches. Sort each group alphabetically.
Hide the list if no names match. Up and Down stop at the first and last rows.
When the list shrinks, keep the same position or use the last available row.
Enter, Tab or a click accepts the highlighted choice. Replace only the text from the dollar sign to the caret.
Add a trailing space and retain focus. Without an active choice, Enter reports the submitted text in quotes.
The custom editing menu has Custom Action, a divider, Copy and Paste. Custom Action selects all text.

[See the scenarios for Autocomplete ranks prefixes first and keeps surrounding text](#scenario-reference-5).


### Initial field contents and hints

Kit `input_story.rs` defines the following example values. Keep each hint separate from the current value.
The first Default field starts with “Hello 世界，this is GPUI component, this is a long text.” It has a clear action.
The second starts empty with “Enter text here...”.
States starts with “This is disabled input”, “This is read-only input” and a masked example with reveal and clear actions.

Content type uses a 192-pixel label column, a 12-pixel gap and a flexible field. Keep each label on one line.
The three concealed samples have individual reveal controls. The remaining nine show their text.

| Label | Empty hint | Example text | Conceal initially |
| --- | --- | --- | --- |
| Name | Full name | Jane Doe | No |
| Username | Username | jane.doe | No |
| Password | Current password | current-password | Yes |
| New password | New password | new-password | Yes |
| One-time code | 123456 | 123456 | No |
| Email | Email address | jane.doe@example.com | No |
| Telephone | Telephone number | +1 415 555 0198 | No |
| URL | Website URL | https://example.com | No |
| Credit card number | Card number | 4242 4242 4242 4242 | No |
| Credit card expiration | MM/YY | 12/28 | No |
| Credit card security code | CVC | 123 | Yes |
| Postal code | Postal code | 94107 | No |

Alignment gives “Centered Text” and “Right Aligned Text” equal flexible widths. Leave 16 pixels between them and allow wrapping.
The first prefix example uses a small Search icon. The middle combines Search and an extra-small Info action.
The third uses only the Info suffix and accepts Latin letters and digits. All three have a clear action when populated.
Composed states starts with “jane.doe@example.com” and “disabled.account@example.com”. Only the first accepts edits.
Custom appearance uses a monospaced face, a two-pixel bottom border and 24 pixels of horizontal padding on each side.
Text color starts with “Custom text color input” in the information color.

### Formatting and editing

The number mask groups integer digits in threes with commas. Keep a leading sign before the first digit.
Allow up to three fractional digits. Keep a shorter fraction without adding zeroes.
Phone mask uses `(999)-999-9999`. A 9 takes a digit.
Mask pattern uses `AAA-###-AAA`. A takes a letter. Each number sign takes a letter or a digit.
Both masks show “Value” and “Unmask Value” separately.
Validation accepts a floating-point number. Clear on Escape provides a clear button and the Escape key.

[See the scenarios for Structured inputs apply masks, currency formatting and editing actions](#scenario-reference-6).


### Live Kit observation on Mac

The visual preview uses the pinned Kit revision at 953 by 1038 pixels.
It omits the graphics library debug assertions because of [issue 2441](https://github.com/ewe-studios/ewe_platform/issues/2441).
Use this observation for visible results only. It cannot establish accessibility behavior.

The sidebar lists Input, Input Group, NumberInput and OtpInput. Input stays selected.
At Medium, the first two fields start at (348,256) and (348,304). Each measures 512 by 32 pixels.
The three States fields begin at y=457, 505 and 553. The disabled field uses muted text on gray.
The read-only field keeps dark text on white. The masked field shows the eye before the clear symbol.
The twelve labels start at x=348. Their fields span x=552–859. The first starts at y=706. The vertical step is 48 pixels.
Entering “name@example.com” in the second Default field also puts that value in the disabled field.

At the bottom of the page, the Message row spans x=288–919. Its four insertion symbols center at x=745, 777, 809 and 841.
Send follows at the right. The row below contains Save draft, Restore draft, Readonly and Disabled. Both checkboxes start clear.
The readout gives “person:alice 4..10, image:1 21..30” and places Alice before Image 1.
The metric field starts at (348,736). The suggestions span x=348–859 and y=772–865. Keep 28 pixels between their centers.

[See the scenarios for Suggestions support interior metric matches and variable completion](#scenario-reference-7).

The completion menu extends below the window at this scroll position. The source gives the full order above.
The first three rows are visible in the narrow preview.


### Empty field prompts

| Example or state | Exact Kit text |
| --- | --- |
| Clear on Escape | Enter text and clear it by pressing ESC |
| States, empty password | Enter your password... |
| Prefix and suffix, Search only | Search some thing... |
| Prefix and suffix, Info only | This input only support [a-zA-Z0-9] characters. |
| Prefix and suffix, Search and Info | This input have prefix and suffix. |
| Composed states, account | Search account... |
| Context menu | Input with custom context menu... |
| Text color | Type something... |
| Alignment, center | Enter text to test center layout... |
| Alignment, right | Enter text to test right layout... |

These prompts appear only in empty fields. Keep the Kit spelling, letter case and periods.
The center and right fields start with “Centered Text” and “Right Aligned Text”.
The account rows start with jane.doe@example.com and disabled.account@example.com. The second row prevents editing.
The colored field starts with “Custom text color input”.

[See the scenarios for Clearing an input keeps its decorations visible](#scenario-reference-8).


### Reveal the sample password

The example supplies the demonstration text `this-is-password-中文🚀🎉`.
The field starts masked. Reveal shows the two Chinese characters and both emoji after the final hyphen.
Masking again keeps that text. Clearing the value reveals the password prompt.

### Kit window at 1600 × 1200

![Prefix and suffix shows three distinct icon arrangements.](../../../design/explorer-review/reference/states/kit-input-mid.png)

![Focused value follows Clear on Escape.](../../../design/explorer-review/reference/states/kit-input-focus.png)

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Input in the component gallery

  Background:
    Given I use English in Local or signed Server mode

  Rule: The first field reads “Hello 世界，this is GPUI component, this is a long text.”

    Scenario: Open Input
      Given I have the component gallery open
      When I open Input
      Then the first field reads “Hello 世界，this is GPUI component, this is a long text.”
      And its clear control appears before the editable email field with the placeholder “Enter text here...”
      And States separates disabled, read-only and masked fields
      And Alignment shows Centered Text centered and Right Aligned Text at the end

  Rule: Reveal the password. The field reads this-is-password-中文🚀🎉 and the same value remains after hiding

    Scenario: Reveal the password
      Given the password is masked
      When I reveal the password
      Then the field reads this-is-password-中文🚀🎉 and the same value remains after hiding

  Rule: Its full text stays unchanged

    Scenario: Try to replace its text
      Given the read-only input contains This is read-only input
      When I try to replace its text
      Then its full text stays unchanged

  Rule: Disabled.account@example.com remains visible

    Scenario: Try to edit the account
      Given the disabled account field is visible
      When I try to edit the account
      Then disabled.account@example.com remains visible

  Rule: Jane Doe, jane.doe, 123456, jane.doe@example.com and +1 415 555 0198 belong to their respective fields

    Scenario: Read their values
      Given the content examples are open
      When I read their values
      Then Jane Doe, jane.doe, 123456, jane.doe@example.com and +1 415 555 0198 belong to their respective fields
      And the payment examples show 4242 4242 4242 4242, 12/28, a masked three-digit code and 94107

  Rule: The visible value is (415)-555-0198 and the unmasked report is 4155550198

    Scenario: Enter 4155550198
      Given Phone mask is empty
      When I enter 4155550198
      Then the visible value is (415)-555-0198 and the unmasked report is 4155550198

  Rule: Enter ABC123XYZ. The field displays ABC-123-XYZ

    Scenario: Enter ABC123XYZ
      Given the pattern field is empty
      When I enter ABC123XYZ
      Then the field displays ABC-123-XYZ

  Rule: Type punctuation. The value stays A9

    Scenario: Type punctuation
      Given the alphanumeric input contains A9
      When I type punctuation
      Then the value stays A9

  Rule: Only the active example clears

    Scenario: Press Escape
      Given the clearable example has text
      When I press Escape
      Then only the active example clears

  Rule: Focused value shows the active value A9

    Scenario: Enter a different value
      Given Clear on Escape has focus and contains no text
      When I enter A9
      Then Focused value shows the active value A9
      And the other fields keep their values

  Rule: The readout says “Value: None”

    Scenario: Read the value without a focused input
      Given no input has focus
      When I inspect Focused value
      Then the readout says “Value: None”

  Rule: The first has Search on the left only

    Scenario: Compare the three field decorations
      Given the three Prefix and suffix fields are empty
      When I read the fields from top to bottom
      Then the first has Search on the left only
      And the second has Search on the left and Info on the right
      And the third has Info on the right only

  Rule: Custom Action, Copy and Paste appear together

    Scenario: Open its context menu
      Given the custom field is visible
      When I open its context menu
      Then Custom Action, Copy and Paste appear together

  Rule: The query stays cpu with no result rows through 149 milliseconds

    Scenario: Type cpu
      Given the List field is empty
      When I type cpu
      Then the query stays cpu with no result rows through 149 milliseconds
      And at 150 milliseconds the rows are cpu.load, cpu.temperature and disk.cpu_wait in order
      And a newer query cancels the pending search

  Rule: The text is “Ask @alice to review  🙂” and the report reads “person:alice 4..10”

    Scenario: Press Backspace after the token
      Given the text is “Ask @alice to review [Image 1] 🙂” with the caret immediately after [Image 1]
      When I press Backspace after the token
      Then the text is “Ask @alice to review  🙂” and the report reads “person:alice 4..10”
      And the caret stays between the two spaces

  Rule: The text reads “Ask @alice to review x 🙂” and the report stays “person:alice 4..10”

    Scenario: Insert text at the deleted token position
      Given I just removed [Image 1] from “Ask @alice to review [Image 1] 🙂” with Backspace
      When I type x
      Then the text reads “Ask @alice to review x 🙂” and the report stays “person:alice 4..10”

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Capture and validate short-form text, credentials, identifiers, and formatted values. |
        | Default | Text, email, and clearable inputs. |
        | States | Disabled, read-only and revealable password inputs. |
        | Content type | Content types adapt input behavior. |
        | Alignment | Align text to the center or end. |
        | Prefix and suffix | Add icons or actions inside the field. |
        | Composed states | Composed inputs support disabled state. |
        | Currency | Format currency while retaining its value. |
        | Phone mask | Expose formatted and raw phone values. |
        | Mask pattern | Combine letter and number placeholders. |
        | Validation | Validate values while the user types. |
        | Clear on Escape | Clear a value with its action or Escape. |
        | Focused value | Read the value of the focused input. |
        | Custom appearance | Remove the default field appearance. |
        | Context menu | Add actions to the editing menu. |
        | Text color | Apply a semantic text color. |
        | Atomic inline tokens | References keep their identity through selection, deletion and undo. Copy returns the underlying text. |
        | List | A list under the field helps type a value without limiting it: any text is accepted. The list searches as you type, here with a simulated remote search. Down and Up highlight a row, Enter accepts it, and Enter with none highlighted submits the text. |
        | Completion | The application owns the candidates, the menu and the keys it captures; type $ to complete a variable. |

  Rule: The fields have these values and only the two passwords and security code conceal them

    Scenario: Read the twelve field values
      Given Content type is visible
      When I read the twelve field values
      Then the fields have these values and only the two passwords and security code conceal them
        | Label | Value |
        | Name | Jane Doe |
        | Username | jane.doe |
        | Password | current-password |
        | New password | new-password |
        | One-time code | 123456 |
        | Email | jane.doe@example.com |
        | Telephone | +1 415 555 0198 |
        | URL | https://example.com |
        | Credit card number | 4242 4242 4242 4242 |
        | Credit card expiration | 12/28 |
        | Credit card security code | 123 |
        | Postal code | 94107 |

  Rule: The active row changes without replacing the query

    Scenario: Move down to cpu.temperature
      Given the List field shows cpu matches
      When I move down to cpu.temperature
      Then the active row changes without replacing the query

  Rule: Cpu.load becomes active and the query stays cpu

    Scenario: Move up to cpu.load
      Given cpu.temperature is highlighted
      When I move up to cpu.load
      Then cpu.load becomes active and the query stays cpu

  Rule: The List field reads cpu.load and the suggestions close

    Scenario: Confirm the metric with Enter
      Given cpu.load is highlighted
      When I confirm the metric with Enter
      Then the List field reads cpu.load and the suggestions close

  Rule: The submitted List value is xz

    Scenario: Enter an unlisted value
      Given the focused List field contains xz
      And the 150 millisecond search has finished with no matches or highlighted row
      When I press Enter
      Then the submitted List value is xz
      And the List field still reads xz with no suggestion rows

  Rule: I see EDITOR, HOME, LANG, PATH, PWD, SHELL, TERM and USER in order

    Scenario: Type $ in Completion
      Given Completion is empty
      When I type $ in Completion
      Then I see EDITOR, HOME, LANG, PATH, PWD, SHELL, TERM and USER in order
      And List keeps its value

  Rule: A9 remains unchanged

    Scenario: Paste punctuation into the alphanumeric suffix field
      Given the alphanumeric suffix field contains A9
      When I paste punctuation into the alphanumeric suffix field
      Then A9 remains unchanged

  Rule: The complete text becomes selected

    Scenario: Choose Custom Action
      Given the custom action menu is open over text
      When I choose Custom Action
      Then the complete text becomes selected

  Rule: Read the empty Escape field. It reads “Enter text and clear it by pressing ESC”

    Scenario: Read the empty Escape field
      Given Clear on Escape contains no text
      When I inspect its placeholder
      Then it reads “Enter text and clear it by pressing ESC”
```

<!-- gallery-cases-end -->

```gherkin
Feature: Input Gallery story

  Rule: The user can compare raw and formatted text

    Scenario: Compare raw and formatted text
      Given the Phone mask example is open
      When I type 4155550198
      Then the readouts show (415)-555-0198 and 4155550198
```

<a id="scenario-reference-1"></a>

### Kit reference – The latest metric query replaces pending suggestions

```gherkin
Rule: The latest metric query replaces pending suggestions
Scenario: Replace pending metric suggestions
  Given I type memory in the metric input
  When I replace it with CPU before the suggestions appear
  Then the suggestions read cpu.load, cpu.temperature and disk.cpu_wait in order
  And the older memory results never replace those suggestions
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact Input title opens the input gallery

```gherkin
Rule: The exact Input title opens the input gallery
Scenario: Choose Input among matching titles
  Given the sidebar search contains "input"
  When I choose the row named "Input"
  Then the highlighted row, heading and status name all read "Input"
  And the sidebar search still contains "input"
  And the body shows the Input example
```

<a id="scenario-reference-3"></a>

### Kit reference – Input suggestions and mirrored fields reflect current text

```gherkin
Rule: Input suggestions and mirrored fields reflect current text
Scenario: Replace a partial metric
  Given the query is "CPU"
  And the selected suggestion is "disk.cpu_wait"
  When I confirm the suggestion
  Then the entire field reads "disk.cpu_wait"

Scenario: Keep the latest suggestions
  Given I enter "disk" in metric search
  When I replace it with "memory" before 150 milliseconds pass
  Then only "memory.available" and "memory.used" appear after the search delay

Scenario: Mirror the second Default field
  Given the States section shows a disabled field
  When I enter "name@example.com" in the second Default field
  Then the disabled field shows "name@example.com"
  And the disabled field remains unavailable for editing
```

<a id="scenario-reference-4"></a>

### Kit reference – Restored references retain the text available to copy

```gherkin
Rule: Restored references retain the text available to copy
Scenario: Restore named references and their copied text
  Given I save a draft with Alice and Image 1
  And I delete both references
  When I choose Restore draft
  Then Alice and Image 1 return in their saved positions
  And the Text row contains "@alice" and "[Image 1]"
  And Status reads "Draft restored"
```

<a id="scenario-reference-5"></a>

### Kit reference – Autocomplete ranks prefixes first and keeps surrounding text

```gherkin
Rule: Autocomplete ranks prefixes first and keeps surrounding text
Scenario: Prefer a prefix over a later match
  Given the variable field is empty
  When I type "$e"
  Then EDITOR comes first
  And HOME, SHELL, TERM and USER follow in that order

Scenario: Preserve the surrounding words
  Given the field contains "echo $ho"
  And HOME has the highlight
  When I press Tab
  Then the field reads "echo $HOME "
  And the status reads "Completed $HOME"
  And the field keeps focus
```

<a id="scenario-reference-6"></a>

### Kit reference – Structured inputs apply masks, currency formatting and editing actions

```gherkin
Rule: Structured inputs apply masks, currency formatting and editing actions
Scenario: Mix letters and digits in the middle mask group
  Given Mask pattern is empty
  When I enter "ABC1D2XYZ"
  Then the formatted value reads "ABC-1D2-XYZ"
  And the unmasked value reads "ABC1D2XYZ"

Scenario: Group currency without adding zeroes
  Given Currency is empty
  When I enter "1234567.8"
  Then the field reads "1,234,567.8"

Scenario: Select all from the custom editing menu
  Given the custom context field contains "one two"
  When I choose Custom Action from its context menu
  Then both words and their space have the selection highlight
```

<a id="scenario-reference-7"></a>

### Kit reference – Suggestions support interior metric matches and variable completion

```gherkin
Rule: Suggestions support interior metric matches and variable completion
Scenario: Choose a match inside the metric name
  Given I type "CPU" in List
  And the menu shows cpu.load, cpu.temperature and disk.cpu_wait in order
  When I click disk.cpu_wait
  Then the field reads "disk.cpu_wait"
  And the three-row menu closes

Scenario: Complete the second visible variable
  Given I type "$e" in Completion
  And EDITOR appears above HOME and SHELL
  And I move down once to HOME
  When I press Tab
  Then the field reads "$HOME " with a trailing space
  And the status reads "Completed $HOME"
  And the caret follows the space
  And the metric field still reads "disk.cpu_wait"
```

<a id="scenario-reference-8"></a>

### Kit reference – Clearing an input keeps its decorations visible

```gherkin
Rule: Clearing an input keeps its decorations visible
Scenario: Keep the two field decorations after clearing the value
  Given I enter text in the field with Search and Info
  When I clear that field
  Then I see "This input have prefix and suffix." between Search and Info
  And the adjacent field with only Info retains its own value
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare raw and formatted text | The readouts show (415)-555-0198 and 4155550198. |

## Scope

Own the order, descriptions, starting values and interactions for all 18 sections. The base and themed features own reusable behavior.

## Laws

L1. The raw and formatted readouts describe the same field.

## Invariants

I1. Formatting preserves the raw value.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default and Content type | Close clears a populated clearable field. The password toggle uses Eye while masked and EyeOff while revealed. |
| Prefix and suffix and Composed states | Small Search leads the search examples. Info ends the help examples. Keep Close separate from Info on the populated enabled row. |
| Atomic inline tokens | Use SquareTerminal for commands, Image for images, Sparkles for skills and AtSign for people when the token shows an icon. Preserve identity through edits. |

### Light · Default, States, Content type, Alignment heading and description

[![Light · Default, States, Content type, Alignment heading and description](../../../design/explorer-review/reference/light/36-input-visual-only.jpg)](../../../design/explorer-review/reference/light/36-input-visual-only.jpg)

### Light · Prefix and suffix fields, Composed states, Currency, Phone mask, Mask pattern, Validation, Clear on Escape heading and description

[![Light · Prefix and suffix fields, Composed states, Currency, Phone mask, Mask pattern, Validation, Clear on Escape heading and description](../../../design/explorer-review/reference/light/36-input-visual-only-page2.jpg)](../../../design/explorer-review/reference/light/36-input-visual-only-page2.jpg)

### Light · Focused value readout, Custom appearance, Context menu, Text color, Atomic inline tokens, List, Completion

[![Light · Focused value readout, Custom appearance, Context menu, Text color, Atomic inline tokens, List, Completion](../../../design/explorer-review/reference/light/36-input-visual-only-page3.jpg)](../../../design/explorer-review/reference/light/36-input-visual-only-page3.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Use the [visual specification](../checks/04-acceptance/visuals.md) for all 18 sections.
Run the [24 gallery cases](#scenarios) in each mode.
The revised checks await execution. Earlier results do not verify these cases.
