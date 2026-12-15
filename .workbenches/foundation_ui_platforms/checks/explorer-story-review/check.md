---
id: explorer-story-review
trigger: workbench
scope: Keep quantity hints and return controls consistent across desktop Stories
---

# Check quantity hints and return controls

Use the assigned Cargo home and target. From the worktree root, run these tests without a desktop window.

```sh
cargo test --locked --offline --profile uat -p component_explorer \
  --features desktop-headless-acceptance --test desktop_headless -- \
  story_review_ settings_and_forms_workflows_retain
cargo test --locked --offline --profile uat -p component_explorer \
  --features desktop-headless-acceptance --test integration -- \
  stories_open_all_twenty_eight invalid_quantities_update
```

## Expected results

| Issue | User action | Result in Local and signed Server modes |
| --- | --- | --- |
| [2447](https://github.com/ewe-studios/ewe_platform/issues/2447) | Inspect the three quantity cards. Open each form. | The hint gives the same limits on the card and in the form. |
| 2447 | Submit 1, 11 and 2000. Correct a value above 2000. | The form accepts these three values. It keeps the customer name during correction. |
| [2451](https://github.com/ewe-studios/ewe_platform/issues/2451) | Open and leave each of the 28 cases. | The updated list shows “Retour aux scénarios”. The other cases show “Back to stories”. Each button restores the Stories gallery. |
| 2451 | Switch between French, Japanese, Arabic and English. Return from the language case. | The button follows the selected language. Keyboard focus returns to the original card. |

See the [review plan](../../stories/04-navigate/plans/01-outcome-explorer.md#desktop-review-corrections).
