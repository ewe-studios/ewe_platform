# android_inprocess_apk_runner

Worktree: .worktrees/foundation_inspect

Workbench: foundation_inspect

## Assignment

Build, install, and launch a live Android APK embedding InProcessAndroidWindowObserver.kt on emulator-5554 and verify synchronized MobileControlTree JSON (password redacted), PixelCopy lossless PNG, and Choreographer frame streaming.

## 1 · completed

Built, installed, and launched live Android APK io.ewe.inspect.live embedding InProcessAndroidWindowObserver.kt on emulator-5554. Verified synchronized MobileControlTree JSON (16 nodes, 5 focus-order nodes, password redacted), PixelCopy lossless PNG (1080x2400, 113992B), and Choreographer 3-frame burst with zero consent dialogs.

Evidence: io.ewe.inspect.live/.MainActivity running on emulator-5554; /tmp/android-inprocess-frame.json (16 nodes, 0 secret occurrences); /tmp/android-inprocess-frame.png (1080x2400 RGBA, 113992B); /tmp/android-stream-summary.json (3 captured, 0 dropped)
