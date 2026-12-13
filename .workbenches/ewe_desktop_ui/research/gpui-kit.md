---
status: draft
review: pending-owner-discussion
---

# GPUI Kit and the Ewe desktop renderer

The owner wants to know which GPUI Kit capabilities could help Ewe build shared user interfaces and native desktop views.
The proposal below is for discussion after [Browse an image gallery](../stories/03-browse-image-gallery/STORY.md).

| Section | Question |
| --- | --- |
| [Source and scope](#source-and-scope) | Which revisions support the findings? |
| [How the crates work together](#how-the-crates-work-together) | What does each crate provide? |
| [Base capabilities](gpui-kit-base.md) | What behavior can a desktop view reuse? |
| [Component inventory](gpui-kit-components.md) | Which complete controls and support modules does Kit provide? |
| [Fit with the current renderer](#fit-with-the-current-renderer) | Where can a desktop adapter fit? |
| [Support plan](#support-plan) | How do the four hosts present the same behavior? |
| [Gallery example](#gallery-example) | What happens when I select the third thumbnail? |
| [Checks and decisions](#checks-and-decisions) | What must we verify or agree before implementation? |
| [Translation catalogs and render-time language](gpui-kit-i18n.md) | Can one message reach all four hosts in the selected language? |

## Source and scope

Read on 2026-12-12. The Kit checkout is `/Volumes/MacSSD/GitSources/src.Rust/src.gpui/gpui-kit`.
Its clean revision is `e4017e99e9bf629be9122f70dd29906b9c702b71`, dated 2026-12-12 at 16:52 +08:00.
The review covers only `crates/base`, `crates/story`, `crates/assets`, `crates/component`, and `crates/fps`.
Each manifest in scope declares version `0.13.0`.
The Ewe source references describe `b86020e4626ec909e8dd9ee5e43c0df540fcf904` in the `gpui-renderer` worktree.

### Terms

| Term | Meaning |
| --- | --- |
| GPUI | The Rust user interface framework that Zed develops. Kit builds on its window, element, and entity types. |
| Entity | A value that GPUI holds and updates through a context. An entity can also emit events. |
| Frame | A Foundation message that contains operations for a receiving view. A GPUI draw frame is one window draw. |
| User interface (UI) | The controls and content that the user sees and operates. |
| WebAssembly (Wasm) | A binary target that a browser can run. |
| Frames per second (FPS) | The number of display updates per second. |
| Heads-up display (HUD) | A diagnostic overlay that presents live measurements above application content. |
| Scalable Vector Graphics (SVG) | A vector image format used here for icons. |

The study verifies source paths, declared modules, and asset counts. Build and live host results remain pending.

### Repeat the source audit

Run these commands in Z shell (Zsh) on the Mac that holds the Kit checkout. The first two checks must pass.

```sh
cd /Volumes/MacSSD/GitSources/src.Rust/src.gpui/gpui-kit
test "$(git rev-parse HEAD)" = e4017e99e9bf629be9122f70dd29906b9c702b71 || exit 1
test -z "$(git status --porcelain)" || exit 1
git show -s --format='%H %aI %s' HEAD
rg -n '^(name|version|default|gpui-pre|gpui-fast) *=' crates/{base,story,assets,component,fps}/Cargo.toml
rg -n '^(pub )?mod [a-z0-9_]+;' crates/base/src/lib.rs
rg -n '^(pub )?mod [a-z0-9_]+;' crates/component/src/lib.rs
rg -n 'StoryContainer::panel' crates/story/src/gallery.rs
git ls-files 'crates/assets/assets/icons/*.svg' | wc -l
awk 'NF && !seen[$0]++ { n++ } END { print n }' crates/assets/default-icons.txt
rg -n 'assert_eq!.*106' crates/assets/tests/icons.rs
rg -n 'FrameTimingCollector|frame_trace|profiler' crates/fps/{Cargo.toml,src/lib.rs,src/monitor.rs}
```

Expect 81 Base file modules and 86 Component file modules. Component has 71 public and 15 private file modules.
Expect 1,830 tracked SVGs and 106 distinct default paths.
Run these commands in the Ewe worktree to compare the window and renderer entry points.

```sh
ewe_revision=b86020e4626ec909e8dd9ee5e43c0df540fcf904
git show "${ewe_revision}:Cargo.toml" | rg -n '^gpui(_platform|_platform_apple)? ='
git show "${ewe_revision}:backends/foundation_ui_runtime/src/view/platform.rs" |
  rg -n 'trait RenderPlatform|match ctx.platform'
git show "${ewe_revision}:backends/foundation_ui_native/src/desktop/host.rs" |
  rg -n 'fn run_window|fn activate|fn apply_update|fn element'
git show "${ewe_revision}:backends/foundation_ui_native/src/desktop/view.rs" |
  rg -n 'fn from_frame|fn decode_selector|fn validate_names|UiOperationT::CreateNode'
```

## How the crates work together

The following findings describe the inspected source.

| Crate | Role and entry point |
| --- | --- |
| `gpui-base` | Owns behavior, focus, accessibility, motion, input, and reusable layout. `init` installs global defaults and bindings. `Root` hosts window content and plugins. [Exports and initialization](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/src/lib.rs#L99-L284). |
| `gpui-component` | Supplies styled controls. Its `init` initializes Base and turns on Component services. Its root plugin adds window presentation and layers such as dialogs and tooltips. [Initialization](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/lib.rs#L128-L154) · [Root plugin](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/root.rs#L18-L25). |
| `gpui-component-story` | Runs the interactive component gallery. The executable installs assets, initializes Kit, and can open a story by name. A `Story` returns a GPUI view. The gallery registers named stories, filters them, and retains the selected panel. [Executable](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/main.rs#L5-L24) · [Story interface](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/mod.rs#L191-L235) · [Gallery](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/gallery.rs#L34-L168). |
| `gpui-kit-assets` | Generates icon names and native asset sources at build time. Native `Assets` embeds the default list. `AllAssets` includes the full catalog. `icon_assets!` selects a smaller embedded set. [Build script](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/assets/build.rs#L19-L120) · [Asset guide](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/assets/README.md). |
| `gpui-fps` | Enables the GPUI profiler and provides a per-window monitor and overlay. It filters a process-wide trace by window. It reports draw time, the 95th percentile, dropped frames, invalidations, and available process counters. [Monitor and trace ownership](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/fps/src/lib.rs#L50-L159) · [Metric definitions](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/fps/README.md#L150-L234). |

The assets guide quotes a size measurement for a 101-icon default bundle. The current list and test count are 106.
The catalog pin lists 1,818 Lucide icons. The remaining 12 are retained Kit icons.
Wasm uses an endpoint, a pending request set, a byte cache, and an on-demand load. The selected icon macro can embed static bytes on Wasm.
The assets have separate code and artwork license terms. [Icon count test](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/assets/tests/icons.rs#L54-L72) · [Lucide pin](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/assets/lucide.json) · [Wasm loader](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/assets/src/wasm_assets.rs#L31-L107) · [Artwork license](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/assets/LICENSE-LUCIDE).

The FPS headline defaults to a sustainable draw rate estimate capped by the display refresh rate when available.
The alternate headline shows measured presentation rate.
Process resource counters vary by platform. The browser has frame timing only.
The helper retains a small monitor entity for each window that uses it. A caller can own its monitor directly.
[Overlay and metrics](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/fps/README.md#L16-L51) · [Window retention](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/fps/src/lib.rs#L82-L106).

## Fit with the current renderer

### Observations

- `RenderPlatform` selects web, mobile, or desktop on the receiving host. Android and iOS use the same mobile method. Action origin and scope govern routing separately. [Platform dispatch](../../../backends/foundation_ui_runtime/src/view/platform.rs#L25-L100).
- `NativeCore` opens registered views and sends structured action input. The desktop host opens the window, shows launch artwork, decodes frames, applies updates, and routes events from named controls. [Core](../../../backends/foundation_ui_native/src/core.rs#L309-L435) · [Window setup](../../../backends/foundation_ui_native/src/desktop/host.rs#L286-L378) · [Desktop view](../../../backends/foundation_ui_native/src/desktop/view.rs#L75-L205).
- The desktop decoder accepts a defined set of node kinds. At this revision, a generic shared image node is outside that set. The GPUI image call in the launch screen shows the bundled startup image. [Node admission](../../../backends/foundation_ui_native/src/desktop/view.rs#L463-L483) · [Launch image](../../../backends/foundation_ui_native/src/desktop/host.rs#L1002-L1015).
- Ewe pins GPUI, its platform crate, and its Apple platform crate to git revision `fea8ce27073b335f000ebc81ffcea82dd0711a47`. Base, Component, Assets, and FPS default to `gpui-pre` and reference workspace engine dependencies. Distinct Cargo package sources can give GPUI types different Rust identities. [Ewe engine pin](../../../Cargo.toml#L83-L85) · [Kit engine features](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/Cargo.toml#L17-L25) · [Type identity example](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/fps/README.md#L37-L51).

### Proposed desktop design

Keep the shared view, named targets, action routing, and domain state in Foundation.
Add a desktop-only adapter inside the existing GPUI host when the agreed capability needs one.
The adapter maps a verified view and its named controls to GPUI elements. It translates interaction into the existing Foundation event path.
Size, color, focus appearance, and spacing come from the Ewe theme. The renderer maps only the tokens a control needs.
The host owns native focus and short-lived interaction state. The consumer or action state owns the committed selection. A retained widget entity follows the named mount lifetime.

```mermaid
flowchart LR
    A[Shared view and actions] --> F[Verified Foundation frame]
    F --> D[Desktop view and named targets]
    D --> G[GPUI host adapter]
    D --> T[Ewe theme utilities]
    T --> G
    G --> W[Desktop window]
    W --> E[Structured event]
    E --> A
```

The desktop adapter presents verified state and returns actions through Foundation.

Run a dependency proof first. Resolve one GPUI package identity across Ewe and Kit before passing an `App` or `Window` between them.
Confirm the package name, source, and version. A Rust dependency alias can hide a different package identity.
If the existing Ewe pin cannot compile the Kit surface, compare retaining Ewe and writing on GPUI directly with an approved common engine pin.
Try Base behaviors with Ewe styling first, such as button activation or focus. Consider a single styled Component after a need is clear.
Initialize Base once on the application context. Evaluate a window Root only for features that require root plugins or overlays.
Keep Story examples and FPS instrumentation as development references. Use a separate development feature if the group adopts the FPS overlay.

| Area | Candidate boundary |
| --- | --- |
| Buttons and choice controls | Adapt a supported named node to a Base control. Use its activation and focus behavior, apply Ewe styles, and send the existing tap or change event. [Desktop control rendering](../../../backends/foundation_ui_native/src/desktop/host.rs#L882-L956). |
| Text input | Keep edit and submit actions at the existing host boundary. A retained Base input would need proof for composition, Unicode editing, and focus after a named change. [Host event path](../../../backends/foundation_ui_native/src/desktop/host.rs#L512-L560). |
| Dialogs and layered views | Evaluate Base focus management with the existing Foundation overlay and modal nodes. Mount a Kit root plugin only if the adapter can keep one owner for focus and dismissal. [Overlay and modal renderer](../../../backends/foundation_ui_native/src/desktop/host.rs#L726-L778). |
| Larger collections and rich regions | Keep virtualization, docking, editors, and charts local to a desktop view until there is a shared typed contract for their data and events. |
| Theme and assets | Map used tokens from Ewe’s generated theme. Register an explicit set of icons for the desktop host when a component needs them. [Desktop style adapter](../../../backends/foundation_ui_native/src/desktop/style.rs#L1-L89). |

## Support plan

The current boundaries below come from the checked-in host code. The actions in the last column are proposals.

| Host | Existing path | Proposed support and evidence |
| --- | --- | --- |
| Web | The browser runtime applies frame operations to the Document Object Model (DOM). Its action manager routes input. [Frame applier](../../../backends/foundation_wasm_jsruntime/runtimes/foundation-ui-frames.js#L789-L858) · [Actions](../../../backends/foundation_wasm_jsruntime/runtimes/foundation-ui-actions.js#L124-L158). | Keep browser semantics for buttons, images, focus, and keyboard. Honor the browser motion preference. Run the common scenarios in Chromium. |
| Android | The frame applier updates the node store. Jetpack Compose renders nodes and routes input. [Frame applier](../../../mobile/android/core/src/main/kotlin/ewe/ui/runtime/FrameApplier.kt#L64-L172) · [Screen renderer](../../../mobile/android/ui/src/main/kotlin/ewe/ui/compose/EweScreen.kt#L120-L260). | Use Compose semantics and touch controls. Test image loading, a named thumbnail tap, and output on the Android host. |
| iOS | The node store receives frames. SwiftUI renders the node and sends actions through the host. [Node store](../../../mobile/ios/Sources/EweUI/NodeStore.swift#L76-L153) · [Screen renderer](../../../mobile/ios/Sources/EweUI/Screen.swift#L38-L107). | Use SwiftUI controls and accessibility. Exercise Reduce Motion and verify the view in the iOS host. |
| Desktop | The Rust host validates Foundation frames and renders GPUI in a native window. [GPUI renderer](../../../backends/foundation_ui_native/src/desktop/host.rs#L673-L777). | Keep the wire format and renderer entry points. Check a compatible Kit dependency and one named control on macOS, Linux X11, Linux Wayland, and Windows. |

The Kit manifests and source show portions that compile conditionally for Wasm and code paths for Android or iOS.
Browser and mobile runtime compatibility remains unverified. Base documents macOS, Linux, and Windows as desktop targets.
The Story uses native shell and networking paths conditionally. The highlighter uses a tree-sitter or Syntect feature, or a fallback.
Native menus use macOS and Windows implementations with a drawn fallback. The system speech recognizer has macOS and Windows implementations.
[Base platform list](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/README.md#L307-L314) · [Story dependencies](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/Cargo.toml#L41-L58) · [Highlighter options](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/highlighter/mod.rs#L11-L48) · [Native menus](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/native_menu/mod.rs#L216-L237) · [Speech platforms](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/speech/system/mod.rs#L1-L39).

## Gallery example

**Observed in Kit.** Carousel has retained GPUI state and named elements. Its user selection emits `CarouselEvent::Change(index)`.
The programmatic setter updates selection without emitting that event. The Story demonstrates both paths.
Carousel supports an axis, optional wrapping, and by default selects the first item when the list has an item.
[Carousel state](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/carousel/state.rs#L88-L199) · [User selection](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/carousel/state.rs#L251-L290) · [Story example](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/carousel_story.rs#L43-L82).

**Proposed application.** I select the third thumbnail. The consumer receives the image identity and supplies it as the new selection.
The browser, Android, iOS, and desktop show the third image and mark the matching thumbnail.
A desktop adapter could map the Kit index to an image identity in the current mounted list and send the existing action.
Match each reply to the mount and selection request. Apply only a current reply or a newer authoritative revision.
Kit changes its own selection first. If the latest action fails, restore the last confirmed image without emitting another event.
Use names such as `gallery-current` and `gallery-thumbnail-dunes` for view targets. An internal carousel index can identify an item within one render.
Keep the image order in the consumer. The Gallery disables and fades Previous at the first image and Next at the last.
Both arrows are disabled and faded when one image is available.
[Gallery feature and arrow rules](../stories/03-browse-image-gallery/features/01-show-and-browse-the-gallery.md#scenarios) · [Child selection research](../stories/03-browse-image-gallery/research/01-child-selection.md).

## Checks and decisions

| Risk or decision | Evidence to obtain |
| --- | --- |
| Engine identity and platform features | In an approved proof, check the resolved package sources and versions with `cargo tree -d` and `cargo tree -e features`. Compile an adapter that passes Ewe's GPUI context to Kit. Check Apple runtime shaders, Linux display features, and Windows linkage. |
| Style and accessibility | Check keyboard activation, visible focus, disabled behavior, accessible names, light and dark appearance, and reduced motion in the existing desktop observers. Check browser and mobile semantics in each host. |
| State, updates, and lifecycle | Send two quick selections and reverse their replies. Also fail the earlier action after the second succeeds. Check that the latest confirmed image and focus survive. Repeat after a close or remount. |
| Images and motion | Reuse the shared image and resource path when the gallery implements it. Test the named image and thumbnail updates and observe ordered slide frames where required. |
| Cost and platform services | Measure binary size with and without the chosen assets and dependencies. If using FPS measurements, compare the same workload with capture instrumentation off and on. Keep target-specific menus, speech, and system counters as explicit capabilities. |
| Product dependency decision | After the gallery, decide which single behavior merits a proof. Choose Base, a styled Component, or Ewe's current GPUI once the proof shows its costs and supported targets. |

The current workbench provides registered `hello_spec`, `greeting_spec`, and `inspection_spec` targets.
The gallery plan calls for a host module per target and records the revision, result, and capture. Follow its scenario mapping when it has a test target.
[Registered tests](../../../backends/foundation_ui_native/Cargo.toml#L143-L162) · [Gallery checks](../stories/03-browse-image-gallery/plans/01-show-and-browse-the-gallery.md#acceptance-and-implementation-order) · [Scenario parity](../checks/03-scenario-parity/check.md).

Owner discussion is pending for the GPUI Kit dependency choice and any feature specification that uses it.
