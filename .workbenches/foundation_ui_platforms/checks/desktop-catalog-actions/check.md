---
id: desktop-catalog-actions
trigger: workbench
scope: Named diff navigation, synchronized revision scrolling, and local color preview
---

# Check desktop diff and color actions

Run the simulated desktop catalog tests.

```sh
cargo test --locked --offline --profile uat -p foundation_ui_native \
  --features desktop-headless-tests --test desktop_language catalog_actions
```

Choose Next and Previous in a diff. Check the named changed line and copy its text.
Load an unchanged revision and check that both commands are disabled.

Scroll on the Original side of EditorDiff. Verify that the Modified line moves with it.
Repeat with the line-number gutter visible.

Hover a color swatch and then leave it. Check that the preview returns to the accepted color.
The hover must keep the accepted value and send no application action.

[Results](progress.md) · [Findings](learnings.md)

## Interrupt cases

Run the same command with the `interrupt_catalog` filter.

- Open Sheet in each reading direction. Check the end edge. Press Escape and check opener focus.
- Veto AlertDialog confirmation. Check the draft and focus. Cancel and check that the opener receives focus.
- Send the same notice key twice and another key once. Check each named live region and keep the dialog focused.
