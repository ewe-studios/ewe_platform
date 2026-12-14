---
id: desktop-public-dialogs-messages-collections
trigger: workbench
scope: Public desktop Dialogs, Messages, and Collections
---

# Check the public desktop controls

Run from the repository root. These tests use the desktop frame and application action path.

```sh
cargo test --locked --profile uat -p foundation_ui_native --features desktop --test desktop_language
```

The suite runs without a visible window. The tests check the decoded view and its named actions.

[Results](progress.md) · [Findings](learnings.md)

Run the consolidated native check to include Visuals, Settings, and Forms.

```sh
cargo test --locked --profile uat -p foundation_ui_native --features desktop \
  --test desktop_language --test desktop_visual_components --test integration \
  --no-fail-fast -- --include-ignored --test-threads=2
```

The existing desktop continuous integration (CI) phase selects these three targets with the desktop feature.
They run independently of the window tests in the same package plan.
