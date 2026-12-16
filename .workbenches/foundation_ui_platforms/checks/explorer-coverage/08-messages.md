[Coverage index](README.md)

# 08 Recover a message

[Story](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/08-edit/STORY.md) · [Catalog outcomes](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/08-edit/catalog.md) · [Approved layouts](../../design/component-explorer.md)

[Feature 01-outcome](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/08-edit/features/01-outcome.md) · [Plan 01-outcome](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/08-edit/plans/01-outcome.md)

The [owned workflow migration](../explorer-test-migration/owned-outcomes.md) maps the current evidence.
The original evidence is in the [family headless checks](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L509). Match each assertion to a row before closing it.

## Panels

[Attachment](#attachment) · [Bubble](#bubble) · [Clipboard](#clipboard) · [Diff](#diff) · [EditorDiff](#editordiff) · [Editor](#editor) · [Message](#message) · [MessageScroller](#messagescroller)

### Attachment

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L71) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L54) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L81).

Catalog outcome. Retry once, remove the file and deliver the late result. The file stays absent and the draft stays editable.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Composer** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [attachment_story.rs:84](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L84-L145)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_edge_fade(cx.theme().background)`. [attachment_story.rs:92](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L92)
- [ ] **Lifecycle** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [attachment_story.rs:148](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L148-L199)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (4) [attachment_story.rs:175](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L175) · computed configuration (1) [attachment_story.rs:176](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L176)
- [ ] **Preview card** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [attachment_story.rs:202](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L202-L232)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `axis(Axis::Vertical)`. [attachment_story.rs:211](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L211)
    - `ghost()`. [attachment_story.rs:224](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L224)
    - `xsmall()`. [attachment_story.rs:225](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L225)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Open` [attachment_story.rs:226](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L226)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (2) [attachment_story.rs:218](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L218)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [attachment_story.rs:212](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L212)
- [ ] **Sizes** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [attachment_story.rs:235](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L235-L257)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `large()`. [attachment_story.rs:242](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L242)
    - `small()`. [attachment_story.rs:252](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L252)
    - `xsmall()`. [attachment_story.rs:256](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L256)
- [ ] **Custom style** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [attachment_story.rs:260](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L260-L298)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius)` (2 sites). [attachment_story.rs:271](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L271)
    - `axis(Axis::Vertical)`. [attachment_story.rs:292](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L292)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (2) [attachment_story.rs:283](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L283)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 4 candidate sites. [attachment_story.rs:59](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L59)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Bubble

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L75) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L63) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L82).

Compare the [ten Kit sections](../../stories/78-bubble/checks/04-acceptance/visuals.md) and the [interaction cases](../../stories/78-bubble/checks/04-acceptance/gallery.feature).
The thumbs-up stays at two after activation. The sparkle stays at one. Reject a selected state and a Reset command.
Show more reveals two additional sentences. Show less restores the opening line.
Check the read tooltip and the failure details separately.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Variants** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [bubble_story.rs:68](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L68-L103)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(BubbleVariant::Secondary)`. [bubble_story.rs:76](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L76)
    - `with_variant(BubbleVariant::Muted)`. [bubble_story.rs:81](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L81)
    - `with_variant(BubbleVariant::Tinted)`. [bubble_story.rs:86](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L86)
    - `with_variant(BubbleVariant::Outline)`. [bubble_story.rs:91](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L91)
    - `with_variant(BubbleVariant::Destructive)`. [bubble_story.rs:96](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L96)
    - `with_variant(BubbleVariant::Ghost)`. [bubble_story.rs:101](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L101)
- [ ] **Alignment** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [bubble_story.rs:106](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L106-L120)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(BubbleVariant::Secondary)`. [bubble_story.rs:113](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L113)
- [ ] **Reactions** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [bubble_story.rs:123](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L123-L153)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(BubbleVariant::Outline)`. [bubble_story.rs:131](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L131)
    - `ghost()`. [bubble_story.rs:136](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L136)
    - `small()`. [bubble_story.rs:137](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L137)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `👍 2` [bubble_story.rs:138](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L138)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - computed configuration (1) [bubble_story.rs:134](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L134)
- [ ] **Group** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [bubble_story.rs:156](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L156-L188)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(BubbleVariant::Secondary)` (2 sites). [bubble_story.rs:166](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L166)
- [ ] **Links and buttons** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [bubble_story.rs:191](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L191-L224)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(BubbleVariant::Outline)`. [bubble_story.rs:197](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L197)
    - `with_variant(BubbleVariant::Muted)`. [bubble_story.rs:211](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L211)
    - `ghost()`. [bubble_story.rs:218](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L218)
    - `small()`. [bubble_story.rs:219](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L219)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Open report` [bubble_story.rs:220](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L220)
- [ ] **Collapsible content** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [bubble_story.rs:227](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L227-L259)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(BubbleVariant::Muted)`. [bubble_story.rs:232](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L232)
    - `ghost()`. [bubble_story.rs:248](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L248)
    - `small()`. [bubble_story.rs:249](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L249)
    - `icon(IconName::ChevronsUpDown)`. [bubble_story.rs:250](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L250)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [bubble_story.rs:251](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L251)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [bubble_story.rs:252](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L252)
- [ ] **Tooltip** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [bubble_story.rs:262](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L262-L280)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `ghost()`. [bubble_story.rs:274](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L274)
    - `xsmall()`. [bubble_story.rs:275](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L275)
    - `icon(IconName::CircleCheck)`. [bubble_story.rs:276](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L276)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - computed configuration (1) [bubble_story.rs:272](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L272)
- [ ] **Popover** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [bubble_story.rs:283](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L283-L309)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(BubbleVariant::Destructive)`. [bubble_story.rs:290](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L290)
    - `ghost()`. [bubble_story.rs:297](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L297)
    - `xsmall()`. [bubble_story.rs:298](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L298)
    - `icon(IconName::Info)`. [bubble_story.rs:299](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L299)
    - `rounded(cx.theme().radius_full())`. [bubble_story.rs:300](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L300)
- [ ] **Rich content** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [bubble_story.rs:312](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L312-L340)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius)`. [bubble_story.rs:325](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L325)
    - `with_variant(BubbleVariant::Secondary)`. [bubble_story.rs:336](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L336)
- [ ] **Custom style** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [bubble_story.rs:343](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L343-L356)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius)`. [bubble_story.rs:350](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L350)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Clipboard

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L81) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/clipboard_story.rs#L57) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L83).

Catalog outcome. Change the field, copy it and compare text and the confirmation state.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [clipboard_story.rs:64](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/clipboard_story.rs#L64-L84)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Copy value` [clipboard_story.rs:70](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/clipboard_story.rs#L70)
- [ ] **With Input** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [clipboard_story.rs:87](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/clipboard_story.rs#L87-L101)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - computed configuration (1) [clipboard_story.rs:91](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/clipboard_story.rs#L91)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Diff

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L90) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L347) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L84).

Catalog outcome. Choose Next change and inspect the highlighted location. Load an unchanged file and check both commands are disabled.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

Directly composed examples and controls.

- [ ] **Reference behavior.** Eleven samples cover a pull request, added and deleted files, Unicode, long lines, a large file, a rename, a missing final newline, file mode, a merge conflict, and a source file. Exercise the applicable controls and assert the described result. [diff_story.rs:35](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35)
- [ ] **Reference behavior.** Controls select unified or split display, go to the previous or next change, and search. Exercise the applicable controls and assert the described result. [diff_story.rs:216](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L216)
- [ ] **Reference behavior.** Options control context and expansion, word/character/whole-line highlighting, hunk separators, change indicators, tint, emphasis, and wrapping. Exercise the applicable controls and assert the described result. [diff_story.rs:261](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261)
- [ ] **Pull request.** Open this example. Check the changed content, file state, and line navigation. [diff_story.rs:35](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35)
- [ ] **Added file.** Open this example. Check the changed content, file state, and line navigation. [diff_story.rs:35](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35)
- [ ] **Deleted file.** Open this example. Check the changed content, file state, and line navigation. [diff_story.rs:35](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35)
- [ ] **Unicode.** Open this example. Check the changed content, file state, and line navigation. [diff_story.rs:35](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35)
- [ ] **Long lines.** Open this example. Check the changed content, file state, and line navigation. [diff_story.rs:35](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35)
- [ ] **Large file.** Open this example. Check the changed content, file state, and line navigation. [diff_story.rs:35](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35)
- [ ] **Renamed file.** Open this example. Check the changed content, file state, and line navigation. [diff_story.rs:35](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35)
- [ ] **Missing final newline.** Open this example. Check the changed content, file state, and line navigation. [diff_story.rs:35](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35)
- [ ] **File mode.** Open this example. Check the changed content, file state, and line navigation. [diff_story.rs:35](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35)
- [ ] **Merge conflict.** Open this example. Check the changed content, file state, and line navigation. [diff_story.rs:35](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35)
- [ ] **Source file.** Open this example. Check the changed content, file state, and line navigation. [diff_story.rs:35](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35)
- [ ] **Unified.** Exercise this command and check the visible change or found text. [diff_story.rs:216](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L216)
- [ ] **Split.** Exercise this command and check the visible change or found text. [diff_story.rs:216](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L216)
- [ ] **Previous change.** Exercise this command and check the visible change or found text. [diff_story.rs:216](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L216)
- [ ] **Next change.** Exercise this command and check the visible change or found text. [diff_story.rs:216](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L216)
- [ ] **Search.** Exercise this command and check the visible change or found text. [diff_story.rs:216](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L216)
- [ ] **Context.** Change this option and check the same diff remains readable. [diff_story.rs:261](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261)
- [ ] **Expand or collapse.** Change this option and check the same diff remains readable. [diff_story.rs:261](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261)
- [ ] **Word highlight.** Change this option and check the same diff remains readable. [diff_story.rs:261](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261)
- [ ] **Character highlight.** Change this option and check the same diff remains readable. [diff_story.rs:261](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261)
- [ ] **Whole-line highlight.** Change this option and check the same diff remains readable. [diff_story.rs:261](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261)
- [ ] **Hunk separator.** Change this option and check the same diff remains readable. [diff_story.rs:261](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261)
- [ ] **Change indicator.** Change this option and check the same diff remains readable. [diff_story.rs:261](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261)
- [ ] **Tint.** Change this option and check the same diff remains readable. [diff_story.rs:261](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261)
- [ ] **Emphasis.** Change this option and check the same diff remains readable. [diff_story.rs:261](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261)
- [ ] **Wrap.** Change this option and check the same diff remains readable. [diff_story.rs:261](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 17 candidate sites. [diff_story.rs:37](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L37)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### EditorDiff

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L93) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L267) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L85).

Catalog outcome. Scroll Original and see Modified follow. Change gutter layout and confirm the source and line alignment remain.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

Directly composed examples and controls.

- [ ] **Reference behavior.** The toolbar changes gutter sides and icons before line numbers. Both editor states receive the changes. Exercise the applicable controls and assert the described result. [editor_diff_story.rs:181](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L181)
- [ ] **Reference behavior.** The main view renders an editable two-sided example. Exercise the applicable controls and assert the described result. [editor_diff_story.rs:267](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L267)
- [ ] **Gutters face the center.** Choose this gutter setup. Check both editor views. [editor_diff_story.rs:181](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L181)
- [ ] **Gutters on the left.** Choose this gutter setup. Check both editor views. [editor_diff_story.rs:181](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L181)
- [ ] **Icons before line numbers.** Choose this gutter setup. Check both editor views. [editor_diff_story.rs:181](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L181)
- [ ] **Left editor.** Edit this side and verify that the resulting diff and caret update. [editor_diff_story.rs:267](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L267)
- [ ] **Right editor.** Edit this side and verify that the resulting diff and caret update. [editor_diff_story.rs:267](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L267)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 6 candidate sites. [editor_diff_story.rs:22](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L22)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Editor

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L94) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L461) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L86).

Catalog outcome. Edit text, change its font size and undo. Verify the prior text returns and focus stays with the editor.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

Directly composed examples and controls.

- [ ] **Reference behavior.** Options set font family, size, and completion highlighting. Exercise the applicable controls and assert the described result. [editor_story.rs:370](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L370)
- [ ] **Reference behavior.** Three tabs show Code, Decorations, and Completions. Completions invites typing fl or log. Exercise the applicable controls and assert the described result. [editor_story.rs:470](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L470)
- [ ] **Font family.** Change this setting and verify the active editor reflects it. [editor_story.rs:370](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L370)
- [ ] **Font size.** Change this setting and verify the active editor reflects it. [editor_story.rs:370](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L370)
- [ ] **Completion highlight.** Change this setting and verify the active editor reflects it. [editor_story.rs:370](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L370)
- [ ] **Code.** Open this tab and exercise the example. For Completions, type fl and log. [editor_story.rs:470](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L470)
- [ ] **Decorations.** Open this tab and exercise the example. For Completions, type fl and log. [editor_story.rs:470](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L470)
- [ ] **Completions.** Open this tab and exercise the example. For Completions, type fl and log. [editor_story.rs:470](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L470)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 11 candidate sites. [editor_story.rs:16](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_story.rs#L16)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Message

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L111) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L59) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L87).

Catalog outcome. Open a message with an attachment and move by keyboard to Retry. Activate once and keep the draft unchanged.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Alignment** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [message_story.rs:64](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L64-L95)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(BubbleVariant::Secondary)`. [message_story.rs:78](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L78)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (4) [message_story.rs:74](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L74)
- [ ] **Avatar** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [message_story.rs:98](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L98-L142)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(BubbleVariant::Secondary)` (2 sites). [message_story.rs:115](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L115)
    - `with_variant(BubbleVariant::Muted)`. [message_story.rs:127](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L127)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (2) [message_story.rs:111](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L111)
- [ ] **Header and footer** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [message_story.rs:145](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L145-L182)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(BubbleVariant::Secondary)`. [message_story.rs:162](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L162)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (4) [message_story.rs:153](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L153)
- [ ] **Actions** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [message_story.rs:185](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L185-L250)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(BubbleVariant::Muted)`. [message_story.rs:195](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L195)
    - `ghost()` (4 sites). [message_story.rs:204](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L204)
    - `xsmall()` (4 sites). [message_story.rs:205](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L205)
    - `icon(IconName::Copy)`. [message_story.rs:206](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L206)
    - `icon(IconName::Heart)`. [message_story.rs:213](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L213)
    - `icon(IconName::Star)`. [message_story.rs:220](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L220)
    - `with_variant(BubbleVariant::Destructive)`. [message_story.rs:231](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L231)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Retry` [message_story.rs:247](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L247)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (2) [message_story.rs:199](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L199)
- [ ] **Attachment** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [message_story.rs:253](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L253-L306)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `axis(Axis::Vertical)`. [message_story.rs:265](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L265)
    - `with_variant(BubbleVariant::Secondary)`. [message_story.rs:282](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L282)
    - `ghost()`. [message_story.rs:299](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L299)
    - `small()`. [message_story.rs:300](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L300)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Open` [message_story.rs:301](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L301)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (2) [message_story.rs:293](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L293)
- [ ] **Multiple bubbles** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [message_story.rs:309](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L309-L340)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(BubbleVariant::Secondary)`. [message_story.rs:321](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L321)
    - `with_variant(BubbleVariant::Muted)`. [message_story.rs:326](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L326)
    - `ghost()`. [message_story.rs:331](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L331)
    - `xsmall()`. [message_story.rs:332](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L332)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `👍 2` [message_story.rs:333](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L333)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (2) [message_story.rs:315](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L315) · computed configuration (1) [message_story.rs:329](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L329)
- [ ] **Group** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [message_story.rs:343](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L343-L373)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(BubbleVariant::Secondary)` (2 sites). [message_story.rs:357](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L357)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [message_story.rs:353](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L353)
- [ ] **Custom style** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [message_story.rs:376](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L376-L389)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius_lg)`. [message_story.rs:382](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L382)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (2) [message_story.rs:384](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L384)
- [ ] **Ghost surface** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [message_story.rs:392](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L392-L407)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(BubbleVariant::Ghost)`. [message_story.rs:402](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L402)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (2) [message_story.rs:398](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L398)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### MessageScroller

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L112) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L419) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L88).

Catalog outcome. Start a stream while reading earlier messages. Verify one growing response and a stable current row.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Conversation** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [message_scroller_story.rs:446](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L446-L566)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius_4xl())`. [message_scroller_story.rs:484](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L484)
    - `outline()`. [message_scroller_story.rs:511](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L511)
    - `icon(IconName::RotateCw)`. [message_scroller_story.rs:512](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L512)
    - `rounded(cx.theme().radius_full())` (2 sites). [message_scroller_story.rs:513](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L513)
    - `with_list_style(StyleRefinement::default().p_5())`. [message_scroller_story.rs:533](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L533)
    - `with_bottom_fade(cx.theme().background)`. [message_scroller_story.rs:534](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L534)
    - `primary()`. [message_scroller_story.rs:549](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L549)
    - `icon(IconName::ArrowUp)`. [message_scroller_story.rs:550](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L550)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Append` [message_scroller_story.rs:458](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L458) · `Prepend history` [message_scroller_story.rs:465](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L465) · `Scroll to unread` [message_scroller_story.rs:472](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L472)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [message_scroller_story.rs:459](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L459)
- [ ] **Streaming responses** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [message_scroller_story.rs:569](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L569-L632)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `disabled(streaming)`. [message_scroller_story.rs:583](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L583)
    - `outline()`. [message_scroller_story.rs:588](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L588)
    - `disabled(!streaming)`. [message_scroller_story.rs:590](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L590)
    - `disabled(streaming || !stream_has_response)`. [message_scroller_story.rs:596](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L596)
    - `ghost()`. [message_scroller_story.rs:603](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L603)
    - `with_list_style(StyleRefinement::default().p_4())`. [message_scroller_story.rs:620](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L620)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Stream response` [message_scroller_story.rs:582](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L582) · `Stop` [message_scroller_story.rs:589](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L589) · `Expand response` [message_scroller_story.rs:595](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L595) · `Reset` [message_scroller_story.rs:604](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L604)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [message_scroller_story.rs:616](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L616)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [message_scroller_story.rs:584](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L584)
- [ ] **Loading earlier messages** (Needs audit). Run the initial, intermediate, and final states. Check the visible result and announcements or reduced motion where used. [message_scroller_story.rs:635](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L635-L677)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [message_scroller_story.rs:654](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L654)
    - `with_list_style(StyleRefinement::default().p_4())`. [message_scroller_story.rs:675](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L675)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Load five earlier` [message_scroller_story.rs:647](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L647) · `Scroll to oldest` [message_scroller_story.rs:655](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L655)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [message_scroller_story.rs:671](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L671)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [message_scroller_story.rs:648](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L648)
- [ ] **Jumping to messages** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [message_scroller_story.rs:680](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L680-L732)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [message_scroller_story.rs:710](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L710)
    - `with_list_style(StyleRefinement::default().p_4())`. [message_scroller_story.rs:730](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L730)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `First message` [message_scroller_story.rs:692](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L692) · `Message 9` [message_scroller_story.rs:701](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L701) · `Latest` [message_scroller_story.rs:711](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L711)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [message_scroller_story.rs:726](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L726)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [message_scroller_story.rs:693](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L693)
- [ ] **Empty conversation** (Needs audit). Trigger the state, verify explanatory text and semantics, then run recovery or clear the state where supported. [message_scroller_story.rs:735](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L735-L795)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius_2xl())`. [message_scroller_story.rs:755](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L755)
    - `with_list_style(StyleRefinement::default().p_4())`. [message_scroller_story.rs:790](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L790)
    - `with_bottom_fade(cx.theme().background)`. [message_scroller_story.rs:791](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L791)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [message_scroller_story.rs:744](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L744) · option-or-generator (3) [message_scroller_story.rs:759](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L759)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [message_scroller_story.rs:745](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L745)
- [ ] **Custom jump button** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [message_scroller_story.rs:798](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L798-L848)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_list_style(StyleRefinement::default().p_4())`. [message_scroller_story.rs:837](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L837)
    - `outline()`. [message_scroller_story.rs:841](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L841)
    - `small()`. [message_scroller_story.rs:841](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L841)
    - `rounded(cx.theme().radius_lg)`. [message_scroller_story.rs:844](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L844)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Reveal jump button` [message_scroller_story.rs:810](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L810) · `Latest` [message_scroller_story.rs:841](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L841)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [message_scroller_story.rs:832](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L832)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [message_scroller_story.rs:811](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L811)
- [ ] **Application-owned controls** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [message_scroller_story.rs:851](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L851-L897)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [message_scroller_story.rs:872](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L872)
    - `disabled(!application_scrolled_up)`. [message_scroller_story.rs:874](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L874)
    - `with_list_style(StyleRefinement::default().p_4())`. [message_scroller_story.rs:895](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L895)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Scroll to first` [message_scroller_story.rs:863](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L863) · `Jump to latest` [message_scroller_story.rs:873](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L873)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [message_scroller_story.rs:889](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L889)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [message_scroller_story.rs:864](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L864)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 1 candidate sites. [message_scroller_story.rs:373](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L373)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

## Story routes

- [ ] **message-retry.** Fail a send, edit the retained draft, and retry. Send the new text once. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/message.rs#L48)
- [ ] **message-remove.** Remove a failed message. Keep nearby controls usable and restore focus to a named target. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/message.rs#L53)
- [ ] **message-held-retry.** Start a retry while the old response is pending. Keep the new attempt and ignore the late reply. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/message.rs#L58)

- [ ] For each route, open its card, run its outcome, and use Back. Check the retained filter, scroll, and focus in both modes.
