---
id: desktop-explorer-components
scope: Explorer component panels and workflow cards
trigger: workbench
---

# Check the desktop Explorer catalog

Use the assigned source tree and Cargo storage. Run the application dispatch and simulated desktop suites.

```sh
cargo test --locked --offline --profile uat -p component_explorer --test integration
cargo test --locked --offline --profile uat -p component_explorer \
  --features desktop-headless-acceptance --test desktop_headless
```

- Verify the 84 active component keys and the 28 case cards in eight groups.
- Open each named case and return to Stories in Local and Server modes.
- Filter Stories and return from a case. Check the query, category and section.
- Check each card for a visible name, description and named action.
- Open and return from each Collections, Dialogs, and Messages component panel.
- Edit the sample clipboard field, then copy it. Check the exact value and the named confirmation.
- Reject a copy command. Check the error and confirm the simulated clipboard stays empty.
- Change sample file access and cancel. Reopen the form and confirm that access remains unchanged.
- Open Share from the gallery and component detail. Check the file size and recipient.
- Check Share at desktop widths of 1320 and 640 pixels. Check action size and focus after Close and Escape.
- Confirm new sample access and a note. Check the local result.
- Use the simulated desktop viewport to check scroll and focus restoration.

See the [approved task brief](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md#phase-2-task-brief).

## Hosted desktop run

Use the existing `check.yaml` workflow with `packages=component_explorer,foundation_ui_native`.
The Windows run uses the regular package tests and both Explorer desktop targets.
The simulated desktop target has no window. The existing live acceptance target uses the isolated runner windows.
The manual review capture remains a separate opt-in mode.

On Dark Tower, run the two Explorer targets in the same command with `desktop-headless-acceptance`.
This configuration also includes the two Integration cases with the native desktop feature.

## Strict Explorer lint

Run the same strict command as the hosted package job. Use the assigned
Cargo registry and lockfile.

```sh
cargo clippy --locked --offline --profile uat --all-targets --no-deps \
  --manifest-path backends/foundation_ui/examples/component_explorer/Cargo.toml \
  --all-features -- -D warnings
```

Run the Explorer integration and simulated desktop checks above after a lint
repair. Also compile the browser acceptance target through the all-target check.
