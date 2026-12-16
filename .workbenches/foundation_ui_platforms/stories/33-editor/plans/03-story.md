# Plan for Editor · Gallery story

The owner approves this plan on 15 December 2026. See the [feature](../features/03-story.md) and [source record](../research/01-source.md).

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
