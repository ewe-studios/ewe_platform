# Textarea · Gallery story

<!-- kit-reference-start -->
## Kit reference for Textarea

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/textarea_story.rs`.

Page title — **Textarea**

Page description — “Input with multi-line mode.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Textarea | — |
| No Wrap | — |
| Auto Grow | — |
| Spell Check | — |
| Auto Grow with No Wrap | — |
| Submit on Enter (Chat) | — |
| Paste Images (Composer) | Paste a screenshot, it lands as an attachment pill above. |
| Atomic inline tokens | References keep their identity through selection, deletion and undo. Copy returns the underlying text. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[FileText](../../../design/kit-icons/file-text.svg) · [Close](../../../design/kit-icons/close.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/file-text.svg" width="24" height="24" alt="FileText"> | FileText | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/close.svg" width="24" height="24" alt="Close"> | Close | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/77-textarea.jpg](../../../design/explorer-review/reference/light/77-textarea.jpg) | 1141 × 1399 | 220, 607, 676, 909, 978, 1129, 1198, 1289, 1358 |
| [light/77-textarea-page2.jpg](../../../design/explorer-review/reference/light/77-textarea-page2.jpg) | 1141 × 1399 | 190, 341, 410, 501, 570, 641, 710, 789, 877, 948, 1036, 1053, 1156, 1329 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 77-textarea](../../../design/explorer-review/reference/light/77-textarea.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Textarea | 271 | 62 | 92 | 17 |
| Input with multi-line mode. | 272 | 100 | 191 | 15 |
| Textarea | 272 | 192 | 60 | 12 |
| including. | 430 | 310 | 61 | 14 |
| Here is an application that is built by using GPUI Component. | 430 | 390 | 391 | 14 |
| &gt; This application is still under development, not published yet. | 430 | 430 | 405 | 14 |
| b563-b78cc79c8894) | 430 | 490 | 143 | 13 |
| No Wrap | 272 | 648 | 62 | 15 |
| This is a very long line of text to test if the horizontal scrolling function is working pro | 429 | 706 | 546 | 14 |
| The second line is also very long text, used to test the horizontal scrolling effect unde | 429 | 726 | 548 | 14 |
| Auto Grow | 272 | 950 | 74 | 12 |
| is working properly, and it should not wrap automatically but display a horizontal | 430 | 1028 | 514 | 14 |
| scrollbar. | 430 | 1048 | 57 | 11 |
| The second line is also very long text, used to test the horizontal scrolling effect | 429 | 1068 | 515 | 14 |
| Spell Check | 272 | 1170 | 85 | 15 |
| Teh words this spell checker does not know are underlined; right-click one for | 429 | 1228 | 500 | 14 |
| what it guesses. | 429 | 1248 | 104 | 14 |
| Auto Grow with No Wrap | 272 | 1330 | 176 | 15 |

[Light · 77-textarea-page2](../../../design/explorer-review/reference/light/77-textarea-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Textarea | 271 | 62 | 92 | 17 |
| Input with multi-line mode. | 272 | 100 | 191 | 15 |
| Auto Grow | 272 | 162 | 75 | 12 |
| is working properly, and it should not wrap automatically but display a horizontal | 430 | 240 | 514 | 14 |
| scrollbar. | 430 | 260 | 57 | 11 |
| The second line is also very long text, used to test the horizontal scrolling effect | 429 | 280 | 515 | 14 |
| under multiple lines, and you can input more content to test. | 430 | 300 | 386 | 14 |
| Spell Check | 272 | 382 | 85 | 15 |
| what it guesses. | 429 | 460 | 104 | 14 |
| Auto Grow with No Wrap | 272 | 542 | 176 | 15 |
| Submit on Enter (Chat) | 272 | 682 | 164 | 15 |
| Type a message, Enter to send, Shift+Enter for newline | 430 | 748 | 352 | 14 |
| Paste Images (Composer) | 272 | 830 | 185 | 15 |
| Paste a screenshot, it lands as an attachment pill above. | 272 | 853 | 312 | 11 |
| Paste a screenshot here, it becomes an attachment above | 430 | 907 | 372 | 13 |
| Atomic inline tokens | 272 | 989 | 144 | 12 |
| References keep their identity through selection, deletion and undo. Copy returns the underlying text. | 272 | 1012 | 568 | 11 |
| Text | 289 | 1220 | 26 | 10 |
| References | 289 | 1269 | 71 | 11 |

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

### Send a multiline message once

Shift+Enter inserts a newline. Enter trims leading and trailing whitespace before sending. An empty trimmed message adds nothing.

```gherkin
Rule: Sending a multiline message records it once
Scenario: Send a multiline message once
  Given I type "first", press Shift+Enter and type "second"
  When I press Enter
  Then one message appears with first above second
  And the composer clears
```

### Open Textarea from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/77-textarea.jpg)

The desktop sidebar places **Textarea** at position 77, counting Introduction as the first page.
Searching for `textarea` leaves only **Textarea**. Keep the heading and status name equal to the selected row.

### Follow the insertion point

With the default blink setting, the focused insertion point is one pixel wide. It alternates visible and hidden phases every 500 milliseconds.
The default setting has no idle cutoff. With steady display, the focused insertion point stays visible.

Kit sources under `crates` — `base/src/input/base/blink_cursor.rs`.

### Live Kit observation on Mac

The first field starts at Medium. Its empty hint reads “Enter text here...”.
The initial value starts with “Hello 世界，this is GPUI component.” Keep the full-width comma and the blank line after this sentence.
The field shows the original Markdown text, including the quote marker, two image addresses and the Demo heading.


### Inline references and draft actions

The multiline example places four controls below the text. Send aligns to the far right.

The initial text has two lines.

```text
/commit-pr for the token composer, then ask @alice to review [Image 1] against $gpui-kit 🙂
Select part of a reference, delete it, and undo.
```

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

```gherkin
Rule: Restored text area references retain their copied content
Scenario: Restore named references and their copied text
  Given I save a draft with Alice and Image 1
  And I delete both references
  When I choose Restore draft
  Then Alice and Image 1 return in their saved positions
  And the Text row contains "@alice" and "[Image 1]"
  And Status reads "Draft restored"
```


### Editor, chat and pasted images

Kit `textarea_story.rs` uses a 560-pixel section width for the main field and chat.
The first editor measures 320 pixels high. Eight pixels separate it from the action row.
Two extra-small outlined buttons read Insert Text and Replace Text. The line and character position appears at the opposite edge.
Both actions use “Hello 你好”. Insert Text adds it at the caret. Replace Text replaces the current selection.
The caret finishes after the added text. No Wrap uses a 200-pixel height and horizontal scrolling for long lines.
Auto Grow and Auto Grow with No Wrap start at one line and stop growing at five.
Spell Check grows from two lines to five. Its first word is “Teh”. Preserve that spelling for the example.

The chat field grows from one line to five. Shift with Enter starts a new line.
Enter removes outer white space before sending. A blank value adds no message.
Show messages above the field in muted rounded rows. Leave four pixels between messages and eight pixels before the field.
Use eight pixels of horizontal padding and four pixels of vertical padding in each message.

The composer also grows from one line to five. Each pasted image adds a separate attachment above the field.
Start at “pasted-image-0.png”. Increase the number for each image, including several images in one paste.
Use the small FileText drawing and a ghost Close action. Show the image format, a spaced hyphen, the byte count and “bytes”.
Hover repeats the format and size. A paste without images follows ordinary text editing.

```gherkin
Rule: Chat preserves line breaks and assigns attachment numbers in order
Scenario: Keep a line break inside a chat message
  Given I enter "first", Shift with Enter and "second" in chat
  When I press Enter
  Then one message contains both lines in order
  And the chat field clears

Scenario: Preserve the remaining attachment name
  Given the composer contains pasted-image-0.png and pasted-image-1.png
  When I close pasted-image-0.png
  Then only pasted-image-1.png remains above the field

Scenario: Keep increasing the attachment number
  Given I remove the first two pasted images
  When I paste another image
  Then the attachment reads "pasted-image-2.png"
```


### Original editing samples

The No Wrap example has six rows in a 200-pixel frame.
The following three lines each occupy one logical line. A final line break follows the third line.
Use horizontal scrolling to reach their ends.

```text
This is a very long line of text to test if the horizontal scrolling function is working properly, and it should not wrap automatically but display a horizontal scrollbar.
The second line is also very long text, used to test the horizontal scrolling effect under multiple lines, and you can input more content to test.
The third line: Here you can input other long text content that requires horizontal scrolling.
```

Auto Grow starts with the following text. It grows from one to five rows and permits wrapping.

```text
Hello 世界 this is a very long line of text to test if the horizontal scrolling function is working properly, and it should not wrap automatically but display a horizontal scrollbar.
The second line is also very long text, used to test the horizontal scrolling effect under multiple lines, and you can input more content to test.
The third line: Here you can input other long text content that requires horizontal scrolling.
```

Auto Grow with No Wrap starts with “Hello 世界，this is GPUI component.”
It has the same row limits. A long line scrolls horizontally.

Spell Check starts with this deliberate misspelling.

> Teh words this spell checker does not know are underlined; right-click one for what it guesses.

Use the secondary pointer button on an underlined word to inspect suggestions. Keep the original text until a replacement applies.

<!-- kit-reference-end -->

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
