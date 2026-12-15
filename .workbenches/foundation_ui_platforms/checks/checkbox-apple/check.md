---
id: checkbox-apple
trigger: workbench
scope: Apple checkbox frame, native appearance, and change action
---

# Check Checkbox on Apple hosts

Run from the assigned worktree with the installed Xcode tools.

```sh
export DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer
swift test --jobs 2 --filter RendererTests
sim_sdk=$(xcrun --sdk iphonesimulator --show-sdk-path)
swift build --jobs 2 --target EweUI --triple arm64-apple-ios17.0-simulator --sdk "$sim_sdk"
```

The macOS tests must load the mixed flag from both frame encodings.
They must keep the named Checkbox and send one checked value.
The locked Checkbox must send no request.
The simulator build must compile the iOS Checkbox style.

See the [Explorer plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md) and the [check results](progress.md).
