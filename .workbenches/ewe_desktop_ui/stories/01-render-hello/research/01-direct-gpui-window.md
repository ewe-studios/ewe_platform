---
status: approved
approved: true
approved-by: user
approval-quote: "ok, approving research and stories, lets commit nad sign, then lets write the tests for the executable specification"
session-id: 01a20c97-a390-7911-819a-b54cd6877fce
approval-time: 2026-12-08T15:13:08.595Z
content-sha256: 062524ed45fdaf060aab5a22eb80a646e9040ecb7ccdd351b79670e81cfddaea
---

# Direct GPUI window evidence

Recovered from the owner discussion.

How much does the standalone Zed user interface framework (GPUI) counter prove for opening the shared Hello view?

The example pins `gpui` and `gpui_platform` to Zed revision `46375fbf64574f01dc08fd2d2998aa7bbb7f0377`.
It creates a native window with a GPUI view and its own count. [Manifest, lines 8–12](../../../../../backends/foundation_ui/examples/gpui/Cargo.toml) · [Counter source, lines 88–123](../../../../../backends/foundation_ui/examples/gpui/src/main.rs)

The recorded Apple silicon macOS run verified launch, pointer input, keyboard activation, an accessibility click, and a reset on relaunch.
The accessibility tree exposed the heading, count, and button. The test target contains zero automated tests.
VoiceOver, Windows, Linux, packaged installation, and the window error exit remain open. [Counter walkthrough](../../../../../specifications/92-desktop-renderer-decision/gpui-counter-walkthrough.md#7-repeat-the-check) · [Recorded macOS result](../../../../../specifications/92-desktop-renderer-decision/features/01-backend-evaluation/feature.md#macos-counter-result)

The owner selected direct Zed GPUI, with `gpui-pre` as a fallback if a required fix exists only there.
The earlier comparison found the macOS display timing fix upstream. The reported downstream differences concern packaging, dependency compatibility, and macro imports.
That comparison does not establish parity for every downstream change or prove support on every target. [Upstream timing fix](https://github.com/zed-industries/zed/pull/67486) · [Compared Zed revisions](https://github.com/zed-industries/zed/compare/46375fbf64574f01dc08fd2d2998aa7bbb7f0377...a36d4850f3c087bfef8a3552e2e15d72d97efdf4)

Opening the counter confirms that the tested upstream pin can display an interactive native window on macOS.
The shared Hello view still needs an Ewe host to draw Foundation output. Its browser and iOS results need their own evidence.

The owner also specified that `web()` is the required method in the proposed `RenderPlatform` trait.
The default `mobile()` and `desktop()` methods each call `web()`. An author can override either method independently.
This answers how a one-view application can share the same presentation. The counter provides no evidence for that trait.

[Related feature](../features/01-display-shared-text.md)
