# Button gallery example

## Context

The Kit gallery registers [ButtonStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L76) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Button gallery example

  Rule: Press me keeps its busy state

    Scenario: Try the busy Press me example
      Given Loading is on in Options
      When I activate Press me while it loads
      Then Press me keeps its busy state

  Rule: Only a ready custom button responds to the pointer

    Scenario Outline: Custom color · ready · <step>
      Given Disabled and Loading are clear
      And the pointer starts <position>
      When I <action>
      Then all three faces use magenta at <opacity> opacity

      Examples:
        | step | position | action | opacity |
        | Enter | outside | move the pointer inside | 10% |
        | Press | inside | press and hold the pointer | 20% |
        | Release | held inside | release the pointer inside | 10% |
        | Leave | inside after release | move the pointer outside | 20% |

    Scenario Outline: Custom color · disabled · <step>
      Given Disabled is checked and Loading is clear
      And the pointer starts <position>
      When I <action>
      Then Custom Button stays at 15% magenta opacity
      And Outline Button and Icon Button stay at 10% magenta opacity
      And no button accepts an action

      Examples:
        | step | position | action |
        | Enter | outside | move the pointer inside |
        | Press | inside | press and hold the pointer |
        | Release | held inside | release the pointer inside |
        | Leave | inside after release | move the pointer outside |

    Scenario Outline: Custom color · loading · <step>
      Given Loading is checked and Disabled is clear
      And the pointer starts <position>
      When I <action>
      Then all three faces keep the resting 20% magenta fill
      And each shows a spinner and rejects activation

      Examples:
        | step | position | action |
        | Enter | outside | move the pointer inside |
        | Press | inside | press and hold the pointer |
        | Release | held inside | release the pointer inside |
        | Leave | inside after release | move the pointer outside |
```

## Verbs (actions)

I activate Press me while it loads.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I activate Press me while it loads, Press me keeps its busy state.

## Invariants

The loading indicator stays visible until I clear Loading.
The two joined groups stay available during Loading.
Options and Selection group share Disabled, Loading, Selected and Compact.
Only the heart overrides Size. Small Button follows Size.
An activation adds no receipt, status line or counter. Save belongs to the separate application example.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Icons | Use leading Check for Confirm, Close for Abort and Maximize for Maximize. Check also precedes Link and Text Button. Preserve the composed ChevronDown and Eye pair. |
| Progress and Dropdown | Place progress rings before the labels. A trailing Caret uses 75 percent of the normal foreground opacity. |
| Icon-only | Show Search, Info, Close, Search, Search and ArrowLeft in order. The first and last specify LoaderCircle for loading. |
| Custom size and Custom color | Keep Heart in the compact button and Bell before Icon Button in the custom palette. |

### Light · Pressed style, Variants, Icons, Progress, Outline, Dropdown, Horizontal group heading

[![Light · Pressed style, Variants, Icons, Progress, Outline, Dropdown, Horizontal group heading](../../../design/explorer-review/reference/light/10-button.jpg)](../../../design/explorer-review/reference/light/10-button.jpg)

### Light · Dropdown, Horizontal group, Vertical group, Selection group, Icon-only, Custom size, Custom color

[![Light · Dropdown, Horizontal group, Vertical group, Selection group, Icon-only, Custom size, Custom color](../../../design/explorer-review/reference/light/10-button-page2.jpg)](../../../design/explorer-review/reference/light/10-button-page2.jpg)

### Dark · Pressed style, Variants, Icons, Progress, Outline, Dropdown, Horizontal group heading

[![Dark · Pressed style, Variants, Icons, Progress, Outline, Dropdown, Horizontal group heading](../../../design/explorer-review/reference/dark/10-button.jpg)](../../../design/explorer-review/reference/dark/10-button.jpg)

<!-- end Kit sections -->

## Verification

Run all 42 examples in Local and signed Server modes.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Pressed style.** Press the shadowed button and observe the shadow disappear. Release it and verify the normal style returns. [button_story.rs:144](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L144-L153)
- **Variants.** Activate each enabled variant. Check disabled and selected examples independently. [button_story.rs:156](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L156-L267)
- **Icons.** Compare icon placement and icon-only naming. Activate the enabled controls by keyboard. [button_story.rs:270](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L270-L353)
- **Progress.** Compare the four determinate values. Check each ring, accessible value and exact `Installing...` label. [button_story.rs:356](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L356-L386)
- **Outline.** Compare the outlined states by style. Check selection, disabling, and keyboard focus. [button_story.rs:389](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L389-L489)
- **Dropdown.** Compare the caret styles and activate each bound button. Verify a menu action only where the source binds one. [button_story.rs:492](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L492-L559)
- **Horizontal group.** Activate each segment and verify the pressed state and adjacency. Toggle the shared Selected flag separately. [button_story.rs:562](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L562-L590)
- **Vertical group.** Activate each segment and verify the pressed state and vertical focus order. Toggle the shared Selected flag separately. [button_story.rs:593](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L593-L622)
- **Selection group.** Choose different group entries and check that the intended selection changes once. [button_story.rs:625](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L625-L659)
- **Icon-only.** Compare the six symbols without visible labels. Info follows Loading. These examples have no click handler. [button_story.rs:662](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L662-L719)
- **Custom size.** Compare the custom dimensions against the reference and verify the full press target. [button_story.rs:722](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L722-L733)
- **Custom color.** Compare focus and [five pointer states](../checks/04-acceptance/visuals.md#custom-color-pointer-comparison) on each face in both themes. [button_story.rs:736](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L736-L769)

[Section measurements and visual checks](../checks/04-acceptance/visuals.md)
