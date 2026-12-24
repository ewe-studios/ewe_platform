# android_live_interact_and_diff

Worktree: .worktrees/foundation_inspect

Workbench: foundation_inspect

## Assignment

Boot ewe_inspect_avd, run live Android APK interactive test via real adb tap/text using MobileControlTree bounds, capture before/after PixelCopy PNGs and control trees, verify password redaction and pixel diff.

## 1 · completed

Live Android Emulator interactive proof passed: before (rev 1, 17 nodes) -> real adb input tap from MobileControlTree bounds on live-switch (540,1086) and fix-issues (540,1259) -> after (rev 2, 17 nodes), 0 password leaks, 307,314/2,592,000 PixelCopy PNG pixels changed (11.86%).

Evidence: /tmp/android-interact-proof/{before,after}-frame.{json,png}: status Failing->EditedClear, switch true->false, 0 secret leaks, 1080x2400 lossless PNG pixel diff verified
