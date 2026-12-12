---
workbench: foundation_ui_platforms
created: 2026-12-13
status: active
stack: [rust, swift, kotlin, javascript]
---

# Foundation user interfaces across platforms

## Purpose

[Give people the same application outcomes on each platform](GOAL.md).
The owner approves the plan and implementation on 13 December 2026.
The owner requests a separate worktree and an independent review without tools.
Approval covers the work. Each result still needs evidence.

## Terms

- User interface (UI) means the controls and content that people use.
- GPUI is the Rust window and rendering library for desktop applications.
- Internationalization (i18n) lets applications use different languages and local conventions.
- A host presents a view and reports actions. A primitive describes one basic operation.
- A component combines primitives into a control. A named target identifies a control across updates.

## Inputs

Read the local Kit checkout at `/Volumes/MacSSD/GitSources/src.Rust/src.gpui/gpui-kit`.
Use revision `e4017e99e9bf629be9122f70dd29906b9c702b71`.
Use the [study](../ewe_desktop_ui/research/gpui-kit.md), [Base](../ewe_desktop_ui/research/gpui-kit-base.md),
[Components](../ewe_desktop_ui/research/gpui-kit-components.md) and [language study](../ewe_desktop_ui/research/gpui-kit-i18n.md).
Read each demonstration before assigning an outcome. A demonstration supplies examples. A host test supplies evidence.

## Design

```mermaid
flowchart TD
    A[Application state and named actions] --> B[Foundation primitives and components]
    B --> C[Resolve author messages in one language]
    C --> D[Verified view or named update]
    D --> W[Browser controls]
    D --> I[Apple controls]
    D --> K[Android controls]
    D --> G[Desktop GPUI controls]
    W & I & K & G --> E[Structured action]
    E --> A
```

Each host renders the same named state and returns one action for each accepted input.

Keep the committed value in the application. Keep focus, composition and transient gestures on the host.
Use browser elements, SwiftUI or UIKit, Android Compose or platform controls, and desktop GPUI.
Prefer the native capability that supplies the required semantics. Document missing behavior and test any substitute.
Keep Kit types out of shared libraries. Check existing Foundation capabilities before adding a type.

## Order

| Step | User outcome | First evidence |
| --- | --- | --- |
| 01 | [Read in my language](stories/01-read-in-my-language/STORY.md) | Change a command while the file name stays intact |
| 02 | Act and choose | Activate once and keep a disabled choice unchanged |
| 03 | Enter and correct a value | Keep entered values during correction |
| 04 | Navigate and arrange a workspace | Restore the selected view and focus |
| 05 | Inspect a collection | Follow a selection across pages |
| 06 | Understand images and data | Read an alternative when content fails |
| 07 | Handle interruptions | Return focus after dismissal |
| 08 | Communicate and edit | Recover a draft and retry a failed attachment |

## Verification

Write one Rust specification per outcome. Run every scenario through each host in local and server modes.
Keep technical setup in the drivers. Use role, accessible name, state, focus and action counts as observations.
Verify both themes, text direction, scaling and assistive input. Record missing host evidence explicitly.
Use isolated graphical sessions. Never take control of the owner's pointer.
See [release conditions](RELEASE.md), [progress](progress.md) and [findings](learnings.md).
