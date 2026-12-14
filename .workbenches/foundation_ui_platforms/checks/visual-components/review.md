# Review Explorer in one desktop window

Use the approved [Explorer capture checklist](../../design/component-explorer.md#capture-checklist).
Wait for the desktop functional review to pass before opening a window.

## Prepare without opening a window

1. Verify the signed branch revision and record the operating system.
2. Build the guarded review target with the assigned worktree and Cargo storage.
3. Compile the window inspection helper.

```sh
review_files="$PWD/artefacts/native-settings-forms-kiri"
mkdir -p "$review_files/review-swift-module-cache"
swiftc -module-cache-path "$review_files/review-swift-module-cache" \
  .workbenches/foundation_ui_platforms/checks/visual-components/review-window.swift \
  -o "$review_files/review-window"
cargo test --locked --offline --profile uat -p component_explorer \
  --features desktop-acceptance --test desktop_acceptance --no-run
```

## Capture the approved review

1. Select Local delivery or set `EWE_EXPLORER_REVIEW_SERVER` to the approved running server.
2. Set a fresh directory for this capture run.
3. Start the guarded review target.
4. Read `paths.tsv` and check the saved window images.

```sh
EWE_EXPLORER_MAC_PANEL=1 \
EWE_EXPLORER_DESKTOP_MODE=review \
EWE_EXPLORER_REVIEW_DIR="$review_files/review-local-wide" \
EWE_EXPLORER_REVIEW_WINDOW_HELPER="$review_files/review-window" \
EWE_EXPLORER_REVIEW_REVISION="$(git rev-parse HEAD)" \
  cargo test --locked --offline --profile uat -p component_explorer \
  --features desktop-acceptance --test desktop_acceptance
```

The target opens one nonactivating macOS panel and verifies its window identifier.
It captures the Components and Stories galleries with overlapping scroll positions.
It opens all 84 component details and all 28 story details through their named actions.
The report maps every image to its section, route name, and gallery scroll offset when applicable.
It records the revision, delivery mode, window identifier, theme, and default text size.
The sweep also captures the open Share dialog and its access menu.
The window closes when the sweep finishes.

Review the initial state of every detail in the resulting images.
Use the guarded interactive checks for mixed Checkbox, locked Switch, and Reveal Tab Focus.
Set `EWE_EXPLORER_REVIEW_SIZE` to a width and height in points, such as `640x760`.
Set the platform theme before each run. Use separate capture folders for different sizes and themes.
Open each mode in sequence.

The named action wait uses `EWE_EXPLORER_DESKTOP_TIMEOUT_SECONDS`.
The default timeout is 90 seconds, as in the guarded desktop runner.
Set `EWE_EXPLORER_REVIEW_POLL_MS` to change the busy check interval from 20 milliseconds.
Each setting requires a positive integer.
Set `EWE_EXPLORER_REVIEW_DRIVER_HASH` when using a harness patch.
The report records this hash with the signed application revision.
