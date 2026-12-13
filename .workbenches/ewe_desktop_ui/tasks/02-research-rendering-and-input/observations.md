# Raw rendering and input observations

Recorded 2026-12-08. Owner review is pending.

## Host inventory

Run from the assigned checkout.

```sh
DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer xcrun simctl list devices booted
DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer xcrun simctl listapps booted |
  rg 'CFBundleIdentifier = "io\.ewe\.example\.Todo(OnDevice|Server)";'
"$(mise where http:android-sdk)/platform-tools/adb" devices -l
```

- The simulator lists iPhone 17e as booted under iOS 27.0.
- The simulator lists `io.ewe.example.TodoOnDevice` and `io.ewe.example.TodoServer` as installed.
- Android Debug Bridge (ADB) prints its device list header with no devices below it.
- The simulator inventory shows the installed applications. No application launch or input check ran in this inventory.

## Source trace

| Path | Observed in source | Open evidence |
| --- | --- | --- |
| Shared | `full_view` lowers the view into operations. `NativeCore::trigger` passes an input to the host. The frame listener receives output frames. [Full view](../../../../backends/foundation_ui_runtime/src/view/render.rs#L214) · [Lowering](../../../../backends/foundation_ui_runtime/src/view/lower.rs#L237) · [Native core](../../../../backends/foundation_ui_native/src/core.rs#L367) | Which observations require the rendered window as well as a frame? |
| Browser | One runtime applies frames. Another sends view actions. The browser test uses the repository browser interfaces. [Frames](../../../../backends/foundation_wasm_jsruntime/runtimes/foundation-ui-frames.js#L496) · [Actions](../../../../backends/foundation_wasm_jsruntime/runtimes/foundation-ui-actions.js#L230) · [Todo test](../../../../backends/foundation_ui_native/examples/ui_todo/tests/todo_browser_tests.rs) | Reproduce keyboard, style, and motion observations for the story fixtures. |
| iOS | The screen displays view content and connects input to the host. The Todo tests use `XCUIApplication` and interact with application controls. [Screen rendering](../../../../mobile/ios/Sources/EweUI/Screen.swift#L104) · [Screen input](../../../../mobile/ios/Sources/EweUI/Screen.swift#L132) · [Host](../../../../mobile/ios/Sources/EweUI/Host.swift#L74) · [Todo tests](../../../../backends/foundation_ui_native/examples/ui_todo/ios/todo_on_device/UITests/TodoTests.swift) | Reproduce the visible border, modal, and slide on a simulator. |
| Android | The screen renders view content and forwards events through the bridge. The Rust device interface can wait for accessibility nodes and tap controls. [Screen rendering](../../../../mobile/android/ui/src/main/kotlin/ewe/ui/compose/EweScreen.kt#L225) · [Screen input](../../../../mobile/android/ui/src/main/kotlin/ewe/ui/compose/EweScreen.kt#L258) · [Event bridge](../../../../mobile/android/core/src/main/kotlin/ewe/ui/runtime/EventBridge.kt#L55) · [Rust device Screen](../../../../backends/foundation_ui_native/src/tasks/device/android.rs#L23) · [Todo screen task](../../../../backends/foundation_ui_native/examples/ui_todo/tools/tasks/src/android_screen.rs) | Run the existing task on an Android device or emulator. |
| Desktop | The command builds and launches the targets it knows. The standalone counter opens a native window and handles input within GPUI. [Command build](../../../../bin/ewe_ui/src/operations.rs#L120) · [Command launch](../../../../bin/ewe_ui/src/operations.rs#L188) · [Counter source](../../../../backends/foundation_ui/examples/gpui/src/main.rs) | Identify the desktop translation from shared Foundation operations into a native GPUI window. |

The counter supplies native platform evidence. It uses its own GPUI view and does not consume the Foundation wire frames in this trace.
Sending an action to the native core and receiving a frame shows the action and response at that boundary.
A rendered-window observation also needs the target to apply the frame and expose the resulting content.

## Desktop interfaces at the pinned revision

- `.id` names the GPUI element. `.aria_label` gives it a spoken name for assistive software. The counter uses both. [Counter controls](../../../../backends/foundation_ui/examples/gpui/src/main.rs#L45)
- `.accessibility_id` supplies an automation identifier. The pinned source defines this separately from the label. [Zed div methods](https://github.com/zed-industries/zed/blob/46375fbf64574f01dc08fd2d2998aa7bbb7f0377/crates/gpui/src/elements/div.rs#L1353-L1382)
- The window code handles accessibility click, focus, and blur. Text editing needs separate evidence. [Zed window actions](https://github.com/zed-industries/zed/blob/46375fbf64574f01dc08fd2d2998aa7bbb7f0377/crates/gpui/src/window.rs#L7684-L7744)
- The GPUI test context uses a test platform. The visual test context uses a macOS renderer. [Zed test platform](https://github.com/zed-industries/zed/blob/46375fbf64574f01dc08fd2d2998aa7bbb7f0377/crates/gpui/src/app/test_context.rs#L183-L205) · [Zed visual context](https://github.com/zed-industries/zed/blob/46375fbf64574f01dc08fd2d2998aa7bbb7f0377/crates/gpui/src/app/visual_test_context.rs#L34-L97)
- A debug accessibility tree shows the nodes available to the test interface. Operating system inspection shows the nodes exported from a running window.
- The earlier counter report records a macOS accessibility tree observation, pointer activation, and keyboard activation. Windows and Linux observations remain open in that report. [Recorded counter result](../../../../specifications/92-desktop-renderer-decision/features/01-backend-evaluation/feature.md#macos-counter-result)

These observations leave the driver decision open.

## What the current interfaces can verify

- **Hello.** The browser test can read visible text. An iPhone test can read a displayed label. The macOS counter exposes a heading and a button.
- **Greeting.** The browser and mobile tests can enter text, activate a control, and read the resulting message. A role and label cannot establish border color.
- **Gallery.** A test can activate an arrow or a thumbnail. Checking a slide requires observations during the transition. The final selected image alone cannot establish motion.

The wire format already names desktop. The Rust native core accepts iOS and Android.
A desktop host still needs to apply Foundation operations to GPUI elements and return input through the action binding.
The standalone counter draws its own view. A shared Hello demonstration must reach the window from a Foundation view.
[Wire platforms](../../../../backends/foundation_ui_wire/schema/common.fbs) · [Native platforms](../../../../backends/foundation_ui_native/src/core.rs#L19)

The browser crate already exposes click, key press, and screenshot operations. Todo uses them with a running server.
[Browser controls](../../../../backends/foundation_browser/src/locator.rs#L168) · [Screenshot](../../../../backends/foundation_browser/src/browser.rs#L209) · [Todo keyboard test](../../../../backends/foundation_ui_native/examples/ui_todo/tests/todo_browser_tests.rs#L352)
