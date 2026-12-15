---
id: native-settings-forms
trigger: workbench
scope: Settings and Forms in isolated Linux desktop windows
---

# Check Settings and Forms on Linux

Use the nightly Rust toolchain from the repository configuration.
Run in a dedicated Linux fixture with the accessibility bus, Openbox and Sway.
Openbox manages the X11 test window. Sway manages the Wayland test window.
Set `RUNNER_TEMP` to a short private path for the Wayland socket.

1. Build the desktop acceptance test.

   ```sh
   cargo test --locked --profile uat -p component_explorer \
     --test desktop_acceptance --features desktop-acceptance --no-run
   ```

2. Set `probe` to the absolute executable path from the build output.
3. Set `HOME` to the private test directory for each display run.

   ```sh
   export EWE_EXPLORER_DESKTOP_MODE=all
   HOME="$test_home" bash ci/run-desktop-linux.sh x11 "$probe"
   HOME="$test_home" bash ci/run-desktop-linux.sh wayland "$probe"
   ```

Both runs must print the Settings and Forms receipts for Local and Server modes.
Each process must exit with status zero.

[Settings evidence](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/02-choose/evidence.md) · [Forms evidence](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/03-enter/evidence.md)
