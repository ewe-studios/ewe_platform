---
id: desktop-overlay-triggers
trigger: workbench
scope: Named HoverCard, Tooltip, and Popover input
---

# Check desktop overlay triggers

Run the simulated desktop overlay input tests.

```sh
cargo test --locked --offline --profile uat -p foundation_ui_native \
  --features desktop-headless-tests --test desktop_language overlay_triggers
```

Enter the HoverCard trigger with the pointer. Move onto its content and then leave both.
Check that the card stays open during the crossover.
Focus the Tooltip trigger with Tab. Escape must hide the hint and keep focus on the trigger.
Open the Popover and focus its cancel button. Escape must send one cancel and return focus to the trigger.

[Results](progress.md) · [Findings](learnings.md)
