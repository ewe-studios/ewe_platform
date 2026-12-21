---
id: desktop-navigation-focus
trigger: workbench
scope: desktop workspace focus, link role, and text selection
---

# Check desktop workspace navigation

Use the assigned worktree and the configured Cargo storage.

```sh
cargo test --locked --offline --profile uat -p foundation_ui_native \
  --features desktop-headless-tests --test desktop_visual_components navigation_focus
```

The simulated desktop runs these checks.

- Open an Accordion item. Check its trigger and enabled child in the Tab order.
- Close a Collapsible around its focused child. Check that focus returns to the opener.
- Compare measured right-to-left Breadcrumb order, divider text, and route role.
- Move Tabs focus past a locked option. Press Space to select. Return to a panel and check its last focus.
- Select the Welcome introduction. Scroll the document and copy from the simulated clipboard.

See the [workspace catalog](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/catalog.md) and [issue #2367](https://github.com/ewe-studios/ewe_platform/issues/2367).
