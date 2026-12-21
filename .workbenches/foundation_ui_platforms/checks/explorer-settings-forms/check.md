---
id: explorer-settings-forms
trigger: workbench
scope: Local and Server desktop Explorer panel outcomes for Settings and Forms
---

# Check the Explorer Settings and Forms panels

Use the assigned worktree and configured Cargo storage.

```sh
cargo test --locked --offline --profile uat -p component_explorer --test integration
cargo test --locked -j 2 -p component_explorer \
  --features desktop-headless-acceptance --test desktop_headless -- \
  settings_workflows:: settings_forms_integration:: calendar:: calendar_integration::
```

- Compare the mounted card keys to the 84 reference names. Fail on a missing, extra, or repeated key.
- Open each Settings and Forms component. Check its named controls and result in both delivery modes.
- Check original case routes and return to the selected catalog section.
- Change an InputGroup draft. Check that the gallery preview shows it after Back.
- Check the minimum and maximum field widths and the minimum height in the detail and quantity case.
  Resize to a narrow window and check containment.
- Check that February and March dates follow the weekday columns. Move focus across the month boundary and skip the disabled date.
  In a 640 by 760 pixel window, wheel to March 31 and select it. Wheel back to Back and check card focus.
- Select a category in each catalog section. Switch sections and check that each selection stays active.
- Check that an older Android connection can use Menu. Check that Combobox shows an update notice.

The [Settings and Forms migration](../explorer-test-migration/settings-forms.md) lists the original and current tests.
The desktop acceptance target uses a simulated window. It sends keys and pointer actions to that window.

See the [Settings catalog](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/02-choose/catalog.md), [Forms catalog](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/03-enter/catalog.md), and [Explorer task brief](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md#phase-2-task-brief).
