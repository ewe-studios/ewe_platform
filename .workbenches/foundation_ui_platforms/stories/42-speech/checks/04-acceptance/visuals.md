# Speech visual checks

## Measured light image

Use the [original Kit capture](../../../../design/explorer-review/reference/light/69-speech.jpg) at 1141 × 1399 pixels.
Coordinates start at the top left. Text anchors estimate the first visible ink. Allow one pixel for rounded edges.
The white detail starts at x 255. Its grey divider crosses y 135. The left rail selects Speech.
The content has 16 pixel side margins. Keep the space below the second card empty.

### [Page header](../../../../design/explorer-review/reference/light/69-speech.jpg)

Place bold black “Speech” near (271, 61). Place regular grey “Dictate text through the system recognizer or your own.” near (271, 100).
The title is about 1.5 times the description size. Keep both lines left aligned above the divider.
Reject a surrounding card, an extra action, an icon, clipping or a second title.

### [With a custom recognizer](../../../../design/explorer-review/reference/light/69-speech.jpg)

The medium grey heading starts near (271, 155). The smaller grey description starts near (271, 179).
Read “A recognizer defined in this story types a scripted sentence while it receives audio.”
The white rounded card starts at (271, 203) and measures 854 × 66.
Center one white rounded field at (442, 220), size 512 × 32. Both outlines are thin light grey.
The grey “Type or dictate” prompt starts near (453, 231). Center the dark Mic at (933, 236).
Keep the prompt and icon vertically centered. The icon sits inside the trailing edge.

### [System recognizer](../../../../design/explorer-review/reference/light/69-speech.jpg)

Repeat the first group 153 pixels lower. The medium grey heading starts near (271, 308).
The smaller grey description starts near (271, 332). Read the full line below.

> Recognizes speech on macOS and Windows. Elsewhere, and in an app without the required usage descriptions, the button is disabled.

Place the white rounded card at (271, 356), size 854 × 66.
Center the white rounded field at (442, 373), size 512 × 32. Keep both thin light grey outlines.
Align the grey “Type or dictate” prompt near (453, 384). Center the faded Mic at (933, 389).
Only the microphone is disabled. Both fields accept typing.

## Inclusive pixel bounds

At x 650, the custom card borders cross rows 203 and 268. Its field borders cross rows 220 and 251.
At the same column, the system card borders cross rows 356 and 421. Its field borders cross rows 373 and 404.
Count both border rows in each height. The card spans columns 271 through 1124. Its field spans columns 442 through 953.

## Source dimensions and state changes

Use the Kit files under `crates/story/src`. These rules apply to each section.
`lib.rs` uses a medium title, a muted extra-small description and `gap_1`.
The outlined group has `mb_6`, centered content, large rounded corners and hidden horizontal overflow.
`stories/speech_story.rs` stacks the two sections with `gap_3`. Each uses `w_128` and a full-width field.
At the reference scale the field spans about 60 percent of the card. Keep its 171 pixel side insets and 17 pixel vertical insets.
Reject stretched fields, displaced icons, wrapped reference lines, overlapping text, missing groups, duplicate controls or separate Start and Cancel buttons.

During capture, check the 48 × 12 suffix waveform, then an extra-small button with an 8 pixel gap.
Below the field show a full-width 24 pixel high liquid waveform, then small muted transcript text.
Use `gap_2` between rows. Move the lower group down when the upper card grows.
The Kit files `crates/component/src/speech/{button,waveform}.rs` define the heights and button states.
The capture indicator uses a 20 pixel square. Hover or keyboard focus reveals Square. While stopping, the loading spinner replaces Square. See `crates/component/src/button/button_icon.rs`.
Hide both waves when capture ends. Clear the temporary line when the session ends. Restore Mic.
Reject idle waves, stray transcript text, a hidden unavailable system button or changes to the other draft.

## Review outside desktop assertions

The image shows only idle light mode. Check font sizes and weights, exact ink and fill colors, corner radii and faded icon opacity visually.
Check line clipping, duplicate unnamed items, bar movement, the liquid shape, keyboard focus and the stopping transition during interaction.
Check audio sample delivery, device permission, failure notifications and successful system recognition with a controlled recognizer.
The desktop clock alone cannot establish audio delivery. No dark or active capture supplies a pixel baseline.

## Manual interaction checks

Repeat in Local and signed Server modes. Open English Speech in light mode at the reference size.
Use the English names from Kit `crates/component/locales/ui.yml`. Check the focus rule in `crates/base/src/button.rs`.

1. Disable system recognition on the test host. Type “Plan” in the upper field and “Notes” in the lower field.
2. Inspect each microphone with the platform accessibility inspector. Expect one enabled “Dictate” button and one disabled “Dictation unavailable” button.
3. Hover each icon. Match each tooltip to its accessible name. Compare the lighter lower icon with the capture.
4. Press Tab from the upper field. Expect focus on the upper microphone. Repeat from the lower field. Tab skips the lower microphone.
5. Click the lower microphone. Both drafts stay unchanged. Reject any recording indicator, permission request or notification.
6. Start the upper microphone with Enter. Expect “Stop dictation” and Square. Move focus and the pointer away. Expect moving bars.
7. Supply 9600 mono samples at 16000 samples per second. Check “Speech input” below the liquid wave. Keep “Plan” in the field.
8. With a controlled recognizer, delay final delivery. Stop capture. Expect a spinner, no waves and the temporary words until completion.
9. Release the final result. Check one insertion at the caret, no temporary line and the restored “Dictate” button.
10. Restart with “Plan” and “Notes”. Report “Microphone unavailable” during capture. Expect one “speech recognition failed: Microphone unavailable” notification.
11. Check both original drafts. Reject inserted partial words or continuing capture.
12. On a permitted macOS or Windows host, clear the lower field. Keep “Plan” above. Start the lower microphone.
13. Say “Add notes” and stop. Expect “Add notes” only below. Check both idle icons and no remaining waves.

Record missing host controls as unverified. A fast final result can hide the stopping frame. Use delayed delivery to verify it.
