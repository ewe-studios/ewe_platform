# Desktop Progress findings

## What changes when the user changes the size or value?

The [initial state and playback loop](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L44-L90) start at 25 percent and Medium.
Play resets the value to zero. Each 15 millisecond interval adds two percentage points until the value reaches 100 percent.

The [shared toolbar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L580-L618) offers XSmall, Small, Medium and Large.
The [story toolbar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L100-L149) offers four values and a separate Loading option.
The [circle](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/progress/progress_circle.rs#L174-L188) applies the selected size before the explicit style.
The [story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L195-L239) sets `size_20` after the size option.
The selected option changes. The final circle stays 80 pixels wide. The test checks both results.

The [upload](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L150-L194) keeps the numeric header during loading.
The transfer amount stays at 24.8 megabytes (MB) of 96 MB.
The estimate changes to “Calculating…”. The circle hides its percentage and reports “Preparing analysis…”.
The rounded border and muted background need visual comparison.

## Desktop behavior

The [original Explorer check](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L288-L297) requires Start to show 60 percent.
The [owned workflow migration](../explorer-test-migration/owned-outcomes.md) maps the current checks.
Reset returns to Sample upload. These commands have separate outcomes from initial entry and Play.

The [timer](../../../../backends/foundation_ui_native/src/desktop/host/progress.rs) uses the desktop executor clock.
The executor runs deferred actions. Each step uses the visible Advance control in the current named region.
An old timer checks the original region instance before it acts. Replacement or removal invalidates that instance.

The [panel](../../../../backends/foundation_ui/examples/component_explorer/src/panels/overlays.rs) uses selected buttons for the toolbar choices.
The reference uses menus. The desktop places the percentage beside the ring.
The loading controls use a single linear sweep and a repeating spinner. Continuous linear motion needs a separate check.

The [reference bar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/progress/progress.rs#L154-L180) repeats a one second sweep when motion is enabled.
The [reference circle](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/progress/progress_circle.rs#L187-L201) repeats a one second arc.
The desktop spinner uses dots. The check does not establish a match for these animations.

## Selected Button check

The desktop stores the selected state of a Button separately from the checked state of a toggle.
The three tests originally read the toggle field.
The [desktop decoder](../../../../backends/foundation_ui_native/src/desktop/view.rs#L893-L905) stores the Button property in `tab_selected`.
The [headless reader](../../../../backends/foundation_ui_native/src/desktop/host/headless.rs#L242-L255) returns this property through `selected_flag`.
Five assertions now read this field. The actions and visible results stay the same.
