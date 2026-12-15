---
id: desktop-panel-input
trigger: workbench
scope: Desktop phone input, InputGroup, Command, and grouped Combobox
---

# Check desktop panel input

Use the assigned worktree and configured Cargo storage.

```sh
cargo test --locked --offline --profile uat -p foundation_ui_native \
  --features desktop-headless-tests --test integration panel_input
```

- Type ten phone digits. Read the raw application value and the formatted native value.
- Use Select all in the input group. Type a new value. Click the disabled Search action.
- Open Command with Down. Search for text with no match. Measure the results before and after.
- Search the grouped Combobox. Read the group label. Try to activate a disabled match.

See the [Settings catalog](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/02-choose/catalog.md), [Forms catalog](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/03-enter/catalog.md), and [issue #2385](https://github.com/ewe-studios/ewe_platform/issues/2385).
