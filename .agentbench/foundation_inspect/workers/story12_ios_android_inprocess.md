# story12_ios_android_inprocess

Worktree: .worktrees/foundation_inspect

Workbench: foundation_inspect

## Assignment

Implement Story 12 in-process iOS Swift and Android Kotlin window observers (MobileControlTree + lossless PNG + live frame streaming + opt-in external adapters) and verify compilation.

## 1 · completed

Implemented Story 12 in-process iOS Swift (UIWindow + UIGraphicsImageRenderer lossless PNG + CADisplayLink) and Android Kotlin (Window.decorView + PixelCopy lossless PNG + Choreographer) observers plus direct dadb streamScreencapPng adapter.

Evidence: iOS Simulator swiftc -typecheck PASS; macOS swiftc -typecheck PASS; ./gradlew :device-host:compileKotlin :device-host:standaloneJar BUILD SUCCESSFUL; kotlinc InProcessAndroidWindowObserver.kt against android.jar PASS
