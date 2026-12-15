# Desktop Switch findings

## What does each switch change?

[Story 02](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/02-choose/STORY.md) requires Product updates to start off.
The [reference state](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L43-L54) starts it on.
Explorer keeps the story value. One click turns it on.
The adjacent Security alerts switch starts off and has its own value.
The two descriptions explain the settings. They have no separate actions.

The [long labels](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L145-L175) identify separate settings.
The user can turn transcription on. Automatic downloads stay on.
The disabled switch without visible text has the accessible name “Locked preference”.
It and Airplane mode stay on. Locked product updates and the existing weekly summary stay off.

Success starts on and Destructive starts off.
The disabled color example uses the success color and stays on.
The [component](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/switch.rs#L87-L116) sends a single requested value through either callback name.
The Explorer checks the mounted control and accepts a change only when the stored value differs.

## Which settings affect appearance?

The [size menu](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L580-L613) changes all tracks.
Explorer uses four buttons and marks the selected size.
The [track](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/switch.rs#L206-L216) is the colored area behind the moving circle.

| Size | Track in pixels | Circle diameter in pixels |
| --- | --- | --- |
| XSmall and Small | 28 × 16 | 12 |
| Medium | 36 × 20 | 16 |
| Large | 44 × 24 | 20 |

An existing switch without a size setting keeps its 40 × 24 track.
Long text can wrap without shrinking the track. The two settings groups use rounded cards and horizontal separators.
The [public control](../../../../backends/foundation_ui/src/components/switch.rs) omits change actions for locked values.

## Evidence limits

The desktop accessibility tree reports the name, role and current value.
Its diagnostic output omits the disabled flag.
The simulated host reads that flag from the rendered control through AccessKit, the library that supplies accessibility information.
The [desktop framework](https://github.com/zed-industries/gpui/blob/fea8ce27073b335f000ebc81ffcea82dd0711a47/crates/gpui/src/window.rs#L8162-L8204) supplies a pointer click for an accessibility click without a specific listener.
The [tests](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/switch_review.rs) do not measure spoken announcements or count network messages.
See [results and open checks](progress.md).
