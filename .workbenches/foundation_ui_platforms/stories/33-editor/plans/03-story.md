# Plan for Editor · Gallery story

The owner requests implementation and validation on 19 December 2026. See the [feature](../features/03-story.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the Editor example contains one text edit and uses a larger font.
2. I undo the text edit.
3. Verify that the original source returns and the editor can continue accepting input.

Open the matching example in the gallery. Run the case in Local and signed Server modes where supported.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the gallery story to the outcome in the feature.
3. Run the case and record the observed result.

## Restore the Kit editor

Use the [Kit Editor image](../../../design/explorer-review/reference/light/28-editor.jpg) and the linked Kit story.
Open the editable Rust source from `editor_preview.rs` in Code.
Show line numbers, source indentation, syntax colors and folding controls.
Check Code, Decorations, Completions and Options against their Kit examples.
Change the text, change the font size, then undo the edit.
Verify that the original source returns and accepts the next edit.
Compare the desktop detail with the reference image at its original size.

## Review the complete example

1. Compare the [Code image measurements](../checks/02-visual-reference/check.md) at the original size.
2. Run the [gallery cases](../features/03-story.md#scenarios) in both modes.
3. Check the full documents, selection, folding, history, indentation, clipboard and Find.
4. Compare each Options group and checked value before and after changes.
5. Check all decoration ranges, gutter icons and scrollbar marks after insertion and deletion.
6. Compare suggestion order and highlighted letters. Test cancellation, keyboard selection, clicks and unmatched input.
7. Record missing visual evidence separately from keyboard and frame results.

## Verify the running Explorer

![Kit example](../../../design/explorer-review/reference/light/28-editor.jpg)

Edit 72 to 84. Change the font size. Undo the edit and keep the selected size.
Compare the named controls and source text in Local and signed Server modes.
Check the visible layout against the Kit image. Record any difference in [issue 2574](https://github.com/ewe-studios/ewe_platform/issues/2574).
