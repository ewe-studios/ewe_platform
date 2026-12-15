[Coverage index](README.md)

# 02 Change a setting

[Story](../../stories/02-choose/STORY.md) · [Catalog outcomes](../../stories/02-choose/catalog.md) · [Approved layouts](../../design/component-explorer.md)

[Feature 01-outcome](../../stories/02-choose/features/01-outcome.md) · [Plan 01-outcome](../../stories/02-choose/plans/01-outcome.md)

Existing evidence is available in the [family headless checks](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L114). Match each assertion to a row before closing it.

## Panels

[Button](#button) · [Checkbox](#checkbox) · [Combobox](#combobox) · [Command](#command) · [DropdownButton](#dropdownbutton) · [Kbd](#kbd) · [Menu](#menu) · [NativeMenu](#nativemenu) · [Radio](#radio) · [Select](#select) · [Settings](#settings) · [Slider](#slider) · [Switch](#switch) · [Toggle](#toggle) · [Toolbar](#toolbar)

### Button

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L76) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L82) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L9).

Catalog outcome. Switch to loading and activate the sample. Check the loading indicator and zero activation while busy.

**Verified local evidence.** Save accepts one activation, blocks another while busy, and finishes in both delivery modes. See the [existing save outcome test](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L114).
**Baseline gap.** Revision `be398a401` shows the save sample alone. It fails four checks for the reference examples.

**Current evidence.** The [Button acceptance record](../explorer-button/progress.md) links four passing desktop checks.
Each check uses Local and signed Server actions. Keep each row open until its pixel comparison is complete.

- [ ] **Pressed style** (Needs audit). Press the shadowed button and observe the shadow disappear. Release it and verify the normal style returns. [button_story.rs:144](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L144-L153)
  - [ ] **Toolbar Disabled.** Toggle this option. Verify its own affected examples and keep the other settings at their previous values. [button_story.rs:128](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L128)
  - [ ] **Toolbar Loading.** Toggle this option. Verify its own affected examples and keep the other settings at their previous values. [button_story.rs:129](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L129)
  - [ ] **Toolbar Selected.** Toggle this option. Verify its own affected examples and keep the other settings at their previous values. [button_story.rs:130](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L130)
  - [ ] **Toolbar Compact.** Toggle this option. Verify its own affected examples and keep the other settings at their previous values. [button_story.rs:131](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L131)
  - [ ] **Toolbar Shadow.** Toggle this option. Verify its own affected examples and keep the other settings at their previous values. [button_story.rs:132](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L132)
  - [ ] **Toolbar Multiple selection.** Toggle this option. Verify its own affected examples and keep the other settings at their previous values. [button_story.rs:134](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L134)
  - [ ] **Press me** (`custom-pressed-style`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:145](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L145)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `active(|this| this.shadow_none())`. [button_story.rs:148](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L148)
    - `disabled(disabled)`. [button_story.rs:149](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L149)
    - `selected(selected)`. [button_story.rs:150](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L150)
    - `loading(loading)`. [button_story.rs:151](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L151)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Press me` [button_story.rs:146](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L146)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [button_story.rs:152](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L152)
- [ ] **Variants** (Needs audit). Activate each enabled variant. Check disabled and selected examples independently. [button_story.rs:156](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L156-L267)
  - [ ] **Default** (`button-0`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:160](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L160)
  - [ ] **Primary** (`button-1`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:170](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L170)
  - [ ] **Secondary** (`button-2`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:181](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L181)
  - [ ] **Danger** (`button-4`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:192](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L192)
  - [ ] **Warning** (`button-4-warning`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:203](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L203)
  - [ ] **Success** (`button-4-success`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:214](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L214)
  - [ ] **Info** (`button-5-info`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:225](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L225)
  - [ ] **Ghost** (`button-5-ghost`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:236](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L236)
  - [ ] **Link** (`button-5-link`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:247](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L247)
  - [ ] **Text** (`button-5-text`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:258](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L258)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `disabled(disabled)` (10 sites). [button_story.rs:162](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L162)
    - `selected(selected)` (10 sites). [button_story.rs:163](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L163)
    - `loading(loading)` (10 sites). [button_story.rs:164](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L164)
    - `primary()`. [button_story.rs:171](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L171)
    - `secondary()`. [button_story.rs:182](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L182)
    - `danger()`. [button_story.rs:193](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L193)
    - `warning()`. [button_story.rs:204](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L204)
    - `success()`. [button_story.rs:215](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L215)
    - `info()`. [button_story.rs:226](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L226)
    - `ghost()`. [button_story.rs:237](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L237)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Default` [button_story.rs:161](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L161) · `Primary` [button_story.rs:172](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L172) · `Secondary` [button_story.rs:183](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L183) · `Danger` [button_story.rs:194](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L194) · `Warning` [button_story.rs:205](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L205) · `Success` [button_story.rs:216](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L216) · `Info` [button_story.rs:227](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L227) · `Ghost` [button_story.rs:238](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L238) · `Link` [button_story.rs:249](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L249) · `Text` [button_story.rs:260](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L260)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (10) [button_story.rs:165](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L165) · dynamic-label-or-id (1) [button_story.rs:259](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L259)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [button_story.rs:166](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L166)
- [ ] **Icons** (Needs audit). Compare icon placement and icon-only naming. Activate the enabled controls by keyboard. [button_story.rs:270](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L270-L353)
  - [ ] **Confirm** (`button-icon-1`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:273](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L273)
  - [ ] **Abort** (`button-icon-2`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:284](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L284)
  - [ ] **Maximize** (`button-icon-3`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:295](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L295)
  - [ ] **ChevronDown** (`button-icon-4`). Verify the glyph, accessible name, keyboard focus, and enabled action. [button_story.rs:306](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L306)
  - [ ] **Confirm** (`button-icon-5-ghost`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:322](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L322)
  - [ ] **Link** (`button-icon-6-link`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:333](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L333)
  - [ ] **Text Button** (`button-icon-6-text`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:344](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L344)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (3 sites). [button_story.rs:274](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L274)
    - `icon(IconName::Check)` (4 sites). [button_story.rs:276](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L276)
    - `disabled(disabled)` (7 sites). [button_story.rs:277](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L277)
    - `selected(selected)` (7 sites). [button_story.rs:278](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L278)
    - `loading(loading)` (7 sites). [button_story.rs:279](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L279)
    - `icon(IconName::Close)`. [button_story.rs:287](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L287)
    - `icon(Icon::new(IconName::Maximize))`. [button_story.rs:298](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L298)
    - `ghost()`. [button_story.rs:323](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L323)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Confirm` [button_story.rs:275](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L275) · `Abort` [button_story.rs:286](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L286) · `Maximize` [button_story.rs:297](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L297) · `Link` [button_story.rs:336](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L336) · `Text Button` [button_story.rs:347](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L347)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (7) [button_story.rs:280](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L280) · dynamic-label-or-id (1) [button_story.rs:345](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L345)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [button_story.rs:281](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L281)
- [ ] **Progress** (Needs audit). Compare the four determinate values. Check each ring, accessible value, and Installing label. [button_story.rs:356](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L356-L386)
  - [ ] **Installing...** (`progress-button-1`). Verify the ring displays 25 percent and exposes that value with the Installing label. [button_story.rs:362](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L362)
  - [ ] **Installing...** (`progress-button-2`). Verify the ring displays 35 percent and exposes that value with the Installing label. [button_story.rs:372](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L372)
  - [ ] **Installing...** (`progress-button-3`). Verify the ring displays 68 percent and exposes that value with the Installing label. [button_story.rs:377](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L377)
  - [ ] **Installing...** (`progress-button-4`). Verify the ring displays 85 percent and exposes that value with the Installing label. [button_story.rs:382](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L382)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `primary()`. [button_story.rs:363](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L363)
    - `icon(ProgressCircle::new("circle-progress-2").value(35.))`. [button_story.rs:373](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L373)
    - `icon(ProgressCircle::new("circle-progress-3").value(68.))`. [button_story.rs:378](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L378)
    - `icon(ProgressCircle::new("circle-progress-4").value(85.))`. [button_story.rs:383](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L383)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Installing...` [button_story.rs:369](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L369)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - computed configuration (1) [button_story.rs:364](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L364)
- [ ] **Outline** (Needs audit). Compare the outlined states by style. Check selection, disabling, and keyboard focus. [button_story.rs:389](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L389-L489)
  - [ ] **Primary Button** (`button-outline-1`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:393](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L393)
  - [ ] **Normal Button** (`button-outline-2`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:404](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L404)
  - [ ] **Danger Button** (`button-outline-4-danger`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:414](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L414)
  - [ ] **Warning Button** (`button-outline-4-warning`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:425](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L425)
  - [ ] **Success Button** (`button-outline-4-success`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:436](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L436)
  - [ ] **Info Button** (`button-outline-5-info`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:447](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L447)
  - [ ] **Ghost Button** (`button-outline-5-ghost`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:458](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L458)
  - [ ] **Link Button** (`button-outline-5-link`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:469](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L469)
  - [ ] **Text Button** (`button-outline-5-text`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:480](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L480)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `primary()`. [button_story.rs:394](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L394)
    - `outline()` (9 sites). [button_story.rs:395](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L395)
    - `disabled(disabled)` (9 sites). [button_story.rs:397](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L397)
    - `selected(selected)` (9 sites). [button_story.rs:398](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L398)
    - `loading(loading)` (9 sites). [button_story.rs:399](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L399)
    - `danger()`. [button_story.rs:415](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L415)
    - `warning()`. [button_story.rs:426](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L426)
    - `success()`. [button_story.rs:437](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L437)
    - `info()`. [button_story.rs:448](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L448)
    - `ghost()`. [button_story.rs:459](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L459)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Primary Button` [button_story.rs:396](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L396) · `Normal Button` [button_story.rs:406](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L406) · `Danger Button` [button_story.rs:417](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L417) · `Warning Button` [button_story.rs:428](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L428) · `Success Button` [button_story.rs:439](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L439) · `Info Button` [button_story.rs:450](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L450) · `Ghost Button` [button_story.rs:461](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L461) · `Link Button` [button_story.rs:472](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L472) · `Text Button` [button_story.rs:483](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L483)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (9) [button_story.rs:400](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L400) · dynamic-label-or-id (1) [button_story.rs:481](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L481)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [button_story.rs:401](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L401)
- [ ] **Dropdown** (Needs audit). Compare the caret styles and activate each bound button. Verify a menu action only where the source binds one. [button_story.rs:492](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L492-L559)
  - [ ] **Primary Button** (`button-dropdown-caret-primary`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:496](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L496)
  - [ ] **Default Button** (`button-dropdown-caret-default`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:507](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L507)
  - [ ] **Secondary Button** (`button-outline-3`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:517](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L517)
  - [ ] **Ghost Button** (`button-dropdown-caret-ghost`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:528](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L528)
  - [ ] **Link Button** (`button-dropdown-caret-link`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:539](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L539)
  - [ ] **Small Button** (`button-dropdown-caret-small`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:550](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L550)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `primary()`. [button_story.rs:497](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L497)
    - `disabled(disabled)` (6 sites). [button_story.rs:500](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L500)
    - `selected(selected)` (6 sites). [button_story.rs:501](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L501)
    - `loading(loading)` (6 sites). [button_story.rs:502](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L502)
    - `secondary()`. [button_story.rs:518](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L518)
    - `ghost()`. [button_story.rs:529](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L529)
    - `outline()`. [button_story.rs:551](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L551)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Primary Button` [button_story.rs:499](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L499) · `Default Button` [button_story.rs:508](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L508) · `Secondary Button` [button_story.rs:519](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L519) · `Ghost Button` [button_story.rs:531](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L531) · `Link Button` [button_story.rs:542](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L542) · `Small Button` [button_story.rs:553](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L553)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (6) [button_story.rs:503](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L503)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [button_story.rs:504](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L504)
- [ ] **Horizontal group** (Needs audit). Activate each segment and verify click feedback and adjacency. Toggle the shared Selected flag separately. [button_story.rs:562](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L562-L590)
  - [ ] **One** (`button-one`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:567](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L567)
  - [ ] **Two** (`button-two`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:575](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L575)
  - [ ] **Three** (`button-three`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:583](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L583)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [button_story.rs:564](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L564)
    - `disabled(disabled)` (4 sites). [button_story.rs:565](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L565)
    - `selected(selected)` (3 sites). [button_story.rs:570](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L570)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `One` [button_story.rs:568](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L568) · `Two` [button_story.rs:576](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L576) · `Three` [button_story.rs:584](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L584)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (3) [button_story.rs:571](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L571)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [button_story.rs:572](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L572)
- [ ] **Vertical group** (Needs audit). Activate each segment and verify click feedback and vertical focus order. Toggle the shared Selected flag separately. [button_story.rs:593](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L593-L622)
  - [ ] **One** (`button-vertical-one`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:599](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L599)
  - [ ] **Two** (`button-vertical-two`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:607](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L607)
  - [ ] **Three** (`button-vertical-three`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:615](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L615)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [button_story.rs:595](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L595)
    - `disabled(disabled)` (4 sites). [button_story.rs:597](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L597)
    - `selected(selected)` (3 sites). [button_story.rs:602](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L602)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `One` [button_story.rs:600](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L600) · `Two` [button_story.rs:608](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L608) · `Three` [button_story.rs:616](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L616)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (3) [button_story.rs:603](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L603)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [button_story.rs:604](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L604)
- [ ] **Selection group** (Needs audit). Choose different group entries and check that the intended selection changes once. [button_story.rs:625](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L625-L659)
  - [ ] **Disabled** (`disabled-toggle-button`). Toggle this group entry. Check that its selected state matches the affected examples. [button_story.rs:633](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L633)
  - [ ] **Loading** (`loading-toggle-button`). Toggle this group entry. Check that its selected state matches the affected examples. [button_story.rs:638](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L638)
  - [ ] **Selected** (`selected-toggle-button`). Toggle this group entry. Check that its selected state matches the affected examples. [button_story.rs:643](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L643)
  - [ ] **Compact** (`compact-toggle-button`). Toggle this group entry. Check that its selected state matches the affected examples. [button_story.rs:648](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L648)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [button_story.rs:629](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L629)
    - `multiple(toggle_multiple)`. [button_story.rs:631](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L631)
    - `selected(disabled)`. [button_story.rs:635](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L635)
    - `selected(loading)`. [button_story.rs:640](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L640)
    - `selected(selected)`. [button_story.rs:645](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L645)
    - `selected(compact)`. [button_story.rs:650](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L650)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Disabled` [button_story.rs:634](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L634) · `Loading` [button_story.rs:639](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L639) · `Selected` [button_story.rs:644](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L644) · `Compact` [button_story.rs:649](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L649)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [button_story.rs:652](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L652)
- [ ] **Icon-only** (Needs audit). Activate named icons by keyboard and pointer. Check disabled controls and exposed names. [button_story.rs:662](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L662-L719)
  - [ ] **Search** (`icon-button-primary`). Verify the glyph, accessible name, keyboard focus, and enabled action. [button_story.rs:665](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L665)
  - [ ] **Info** (`icon-button-secondary`). Verify the glyph, accessible name, keyboard focus, and enabled action. [button_story.rs:675](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L675)
  - [ ] **Close** (`icon-button-danger`). Verify the glyph, accessible name, keyboard focus, and enabled action. [button_story.rs:684](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L684)
  - [ ] **Search** (`icon-button-small-primary`). Verify the glyph, accessible name, keyboard focus, and enabled action. [button_story.rs:693](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L693)
  - [ ] **Search** (`icon-button-outline`). Verify the glyph, accessible name, keyboard focus, and enabled action. [button_story.rs:702](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L702)
  - [ ] **ArrowLeft** (`icon-button-ghost`). Verify the glyph, accessible name, keyboard focus, and enabled action. [button_story.rs:711](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L711)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `icon(IconName::Search)` (3 sites). [button_story.rs:666](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L666)
    - `primary()` (2 sites). [button_story.rs:668](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L668)
    - `disabled(disabled)` (6 sites). [button_story.rs:669](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L669)
    - `selected(selected)` (6 sites). [button_story.rs:670](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L670)
    - `loading(loading)` (6 sites). [button_story.rs:671](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L671)
    - `icon(IconName::Info)`. [button_story.rs:676](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L676)
    - `loading(true)`. [button_story.rs:677](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L677)
    - `icon(IconName::Close)`. [button_story.rs:685](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L685)
    - `danger()`. [button_story.rs:686](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L686)
    - `outline()`. [button_story.rs:704](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L704)
    - `icon(IconName::ArrowLeft)`. [button_story.rs:712](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L712)
    - `ghost()`. [button_story.rs:714](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L714)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (6) [button_story.rs:672](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L672)
- [ ] **Custom size** (Needs audit). Compare the custom dimensions against the reference and verify the full press target. [button_story.rs:722](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L722-L733)
  - [ ] **Heart** (`icon-button-9`). Verify the glyph, accessible name, keyboard focus, and enabled action. [button_story.rs:725](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L725)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `icon(IconName::Heart)`. [button_story.rs:726](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L726)
    - `ghost()`. [button_story.rs:728](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L728)
    - `disabled(disabled)`. [button_story.rs:729](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L729)
    - `selected(selected)`. [button_story.rs:730](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L730)
    - `loading(loading)`. [button_story.rs:731](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L731)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [button_story.rs:732](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L732)
- [ ] **Custom color** (Needs audit). Check the custom-color control in both themes and compare its focus and press states. [button_story.rs:736](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L736-L769)
  - [ ] **Custom Button** (`button-6-custom`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:738](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L738)
  - [ ] **Outline Button** (`button-outline-6-custom`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:748](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L748)
  - [ ] **Icon Button** (`button-outline-6-custom-1`). Verify this visual treatment, focus, and its bound activation in each applicable state. [button_story.rs:759](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L759)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `disabled(disabled)` (3 sites). [button_story.rs:741](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L741)
    - `selected(selected)` (3 sites). [button_story.rs:742](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L742)
    - `loading(loading)` (3 sites). [button_story.rs:743](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L743)
    - `outline()` (2 sites). [button_story.rs:749](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L749)
    - `icon(IconName::Bell)`. [button_story.rs:761](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L761)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Custom Button` [button_story.rs:740](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L740) · `Outline Button` [button_story.rs:751](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L751) · `Icon Button` [button_story.rs:763](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L763)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (3) [button_story.rs:744](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L744)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [button_story.rs:745](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L745)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Checkbox

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L80) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L65) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L10).

Catalog outcome. Select one file and observe mixed. Activate All files and observe each file checked.

**Desktop behavior.** [Nine checks pass on macOS](../desktop-checkbox-review/progress.md#results).
Seven checks exercise Local and signed Server modes. The link rejection fixture and integration check run locally.
See the [inspection limits](../desktop-checkbox-review/learnings.md) for disabled state and browser requests.
Keep each example open until the visual review meets the [finish rule](README.md#finish-rule).

- [ ] **Default**. Review the rendered example at both widths in light and dark themes. [checkbox_story.rs:77](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L77-L98)
  - [x] Product updates starts clear. Remember this device starts selected.
  - [x] Click each label and press Space. Only the target changes, once per input.
  - [x] **Source settings.** The following expressions set the shared size and initial state.
    - `with_size(self.size)` (2 sites). [checkbox_story.rs:81](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L81)
    - `checked(self.check1)`. [checkbox_story.rs:82](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L82)
    - `checked(self.check2)`. [checkbox_story.rs:92](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L92)
  - [x] **Label mapping.** The following labels identify the controls above.
    - `Product updates` [checkbox_story.rs:83](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L83) · `Remember this device` [checkbox_story.rs:93](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L93)
  - [x] **Desktop action.** The [acceptance checks](../desktop-checkbox-review/progress.md#results) verify the changes from `on_click` [checkbox_story.rs:84](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L84)
- [ ] **Without label**. Review the rendered example at both widths in light and dark themes. [checkbox_story.rs:101](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L101-L111)
  - [x] The clear checkbox has no visible text. Its accessible name is “Select item”.
  - [x] Click the indicator and press Space to restore the initial state.
  - [x] **Source settings.** The following expressions set the shared size and initial state.
    - `with_size(self.size)`. [checkbox_story.rs:105](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L105)
    - `checked(self.check3)`. [checkbox_story.rs:106](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L106)
  - [x] **Desktop action.** The [acceptance checks](../desktop-checkbox-review/progress.md#results) verify the changes from `on_click` [checkbox_story.rs:107](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L107)
- [ ] **Indeterminate**. Review the rendered example at both widths in light and dark themes. [checkbox_story.rs:114](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L114-L148)
  - [x] All project files starts mixed. Only `README.md` starts selected.
  - [x] Select all and clear all. Select `Cargo.toml`, `main.rs` and `README.md` individually.
  - [x] Check that Notes and Photos retain independent values through Back and the related story.
  - [x] **Source settings.** The following expressions set the shared size and initial state.
    - `with_size(self.size)` (2 sites). [checkbox_story.rs:121](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L121)
    - `checked(self.files.iter().all(|checked| *checked))`. [checkbox_story.rs:123](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L123)
    - `checked(self.files[ix])`. [checkbox_story.rs:139](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L139)
  - [x] **Label mapping.** The following labels identify the controls above.
    - `All files` [checkbox_story.rs:122](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L122)
  - [x] **File generation.** The list supplies three independently selectable rows.
    - literal-data-list (1) [checkbox_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L133) · option-or-generator (1) [checkbox_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L133) · dynamic-label-or-id (1) [checkbox_story.rs:138](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L138)
  - [x] **Desktop action.** The [acceptance checks](../desktop-checkbox-review/progress.md#results) verify the changes from `on_change` [checkbox_story.rs:128](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L128)
- [ ] **Disabled**. Review the rendered example at both widths in light and dark themes. [checkbox_story.rs:151](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L151-L172)
  - [x] Checked and Locked file stay selected. Unchecked stays clear.
  - [x] Check the disabled accessibility flag, refused focus and zero accepted changes after a click.
  - [x] **Source settings.** The following expressions set the shared size and initial state.
    - `with_size(self.size)` (2 sites). [checkbox_story.rs:160](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L160)
    - `checked(true)`. [checkbox_story.rs:162](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L162)
    - `disabled(true)` (2 sites). [checkbox_story.rs:163](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L163)
    - `checked(false)`. [checkbox_story.rs:169](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L169)
  - [x] **Label mapping.** The following labels identify the controls above.
    - `Checked` [checkbox_story.rs:161](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L161) · `Unchecked` [checkbox_story.rs:168](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L168)
- [ ] **Labels**. Review the rendered example at both widths in light and dark themes. [checkbox_story.rs:175](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L175-L227)
  - [x] Toggle Automatic updates and check its supporting text.
  - [x] Toggle the long device notification label and verify its full accessible name.
  - [x] Toggle Accept the terms independently of its help link.
  - [x] Check one recorded request per click or Enter on the terms link. Keep the selection and count unchanged.
  - [x] Check zero requests for an unknown key, an unregistered name, a disabled link and a rejected action locally.
  - [x] **Source settings.** The following expressions set the shared size and initial state.
    - `with_size(self.size)` (3 sites). [checkbox_story.rs:183](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L183)
    - `checked(self.check4)`. [checkbox_story.rs:185](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L185)
    - `checked(self.check6)`. [checkbox_story.rs:202](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L202)
    - `checked(self.check5)`. [checkbox_story.rs:213](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L213)
  - [x] **Label mapping.** The following labels identify the controls above.
    - `Automatic updates` [checkbox_story.rs:186](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L186) · `Notify me when a new device signs in to my account` [checkbox_story.rs:203](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L203) · `Accept the terms` [checkbox_story.rs:214](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L214)
  - [x] **Desktop action.** The [acceptance checks](../desktop-checkbox-review/progress.md#results) verify the changes from `on_click` [checkbox_story.rs:193](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/checkbox_story.rs#L193)

- [x] **Size controls.** Measure XSmall, Small, Medium and Large on the checkbox without text. Keep selection and count unchanged.
- [x] **Reset.** Restore Medium, the initial file selections and zero accepted changes.
- [x] **Preview.** Select Notes in the preview and verify mixed selection in the detail. Back restores the card focus and search.
- [ ] Check label wrapping, disabled appearance and inline link placement in the captures.
- [ ] Verify spoken feedback and actual browser handoff on desktop.
- [ ] Verify web and mobile behavior separately.

- [ ] Compare detail and preview captures in both delivery modes. Apply the [finish rule](README.md#finish-rule).

### Combobox

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L84) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L520) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L11).

Catalog outcome. Search for Broccoli in the food groups. It appears disabled and does not enter the selection.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [combobox_story.rs:529](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L529-L537)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Select framework...` [combobox_story.rs:534](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L534)
- [ ] **Multiple** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [combobox_story.rs:540](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L540-L548)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Select frameworks...` [combobox_story.rs:545](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L545)
- [ ] **Groups** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [combobox_story.rs:551](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L551-L559)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Select item...` [combobox_story.rs:556](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L556)
- [ ] **Disabled items** (Needs audit). Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [combobox_story.rs:562](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L562-L570)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Select item...` [combobox_story.rs:567](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L567)
- [ ] **Icons** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [combobox_story.rs:573](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L573-L624)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `small()`. [combobox_story.rs:602](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L602)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Select industry category` [combobox_story.rs:578](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L578)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - helper-call (1) [combobox_story.rs:580](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L580) · dynamic-label-or-id (1) [combobox_story.rs:584](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L584) · option-or-generator (3) [combobox_story.rs:599](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L599)
- [ ] **Check icon** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [combobox_story.rs:627](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L627-L636)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Select framework...` [combobox_story.rs:632](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L632)
- [ ] **Footer** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [combobox_story.rs:639](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L639-L675)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `ghost()`. [combobox_story.rs:650](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L650)
    - `icon(Icon::new(IconName::Plus))`. [combobox_story.rs:652](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L652)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Select university` [combobox_story.rs:645](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L645) · `New university` [combobox_story.rs:651](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L651)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [combobox_story.rs:647](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L647)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [combobox_story.rs:656](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L656)
- [ ] **Custom trigger** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [combobox_story.rs:678](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L678-L736)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `small()`. [combobox_story.rs:705](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L705)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Select framework` [combobox_story.rs:683](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L683)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - helper-call (1) [combobox_story.rs:685](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L685) · dynamic-label-or-id (2) [combobox_story.rs:688](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L688) · option-or-generator (2) [combobox_story.rs:708](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L708)
- [ ] **Badges** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [combobox_story.rs:739](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L739-L820)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius.half())`. [combobox_story.rs:774](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L774)
    - `ghost()`. [combobox_story.rs:784](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L784)
    - `xsmall()` (2 sites). [combobox_story.rs:785](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L785)
    - `icon( Icon::new(IconName::Close).xsmall(), )`. [combobox_story.rs:786](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L786)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Select frameworks` [combobox_story.rs:744](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L744)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - helper-call (1) [combobox_story.rs:746](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L746) · option-or-generator (2) [combobox_story.rs:767](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L767)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [combobox_story.rs:790](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L790)
- [ ] **Maximum selections** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [combobox_story.rs:823](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L823-L831)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Select up to 2 frameworks` [combobox_story.rs:828](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L828)
- [ ] **Pinned items** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [combobox_story.rs:834](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L834-L842)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Select framework...` [combobox_story.rs:839](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L839)
- [ ] **Rich items** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [combobox_story.rs:845](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L845-L853)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Select framework...` [combobox_story.rs:850](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L850)
- [ ] **Overflow** (Needs audit). Reach the target through the relevant input. Check the visible range, active item, focus, and retained position. [combobox_story.rs:856](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L856-L904)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius.half())` (2 sites). [combobox_story.rs:880](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L880)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Select frameworks` [combobox_story.rs:861](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L861)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - helper-call (1) [combobox_story.rs:863](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L863) · option-or-generator (2) [combobox_story.rs:877](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L877)
- [ ] **Count** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [combobox_story.rs:907](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L907-L955)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Select frameworks` [combobox_story.rs:912](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L912)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - helper-call (1) [combobox_story.rs:914](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L914)
- [ ] **Values** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [combobox_story.rs:958](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L958-L990)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (2) [combobox_story.rs:978](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L978)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 6 candidate sites. [combobox_story.rs:129](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L129)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Command

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L85) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L602) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L12).

Catalog outcome. Search for an unmatched ticker. The empty message appears and dialog height stays fixed.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Inline** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [command_story.rs:614](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L614-L625)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_confirm` [command_story.rs:619](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L619)
- [ ] **Dialog** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [command_story.rs:628](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L628-L709)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [command_story.rs:634](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L634)
    - `large()`. [command_story.rs:660](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L660)
    - `bordered(false)`. [command_story.rs:661](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L661)
    - `rounded(cx.theme().radius_lg)`. [command_story.rs:662](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L662)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Open Menu` [command_story.rs:635](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L635) · `Type a command or search...` [command_story.rs:663](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L663)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (2) [command_story.rs:671](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L671) · literal-data-list (1) [command_story.rs:697](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L697)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [command_story.rs:636](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L636) · `on_confirm` [command_story.rs:664](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L664)
- [ ] **Quick actions** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [command_story.rs:712](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L712-L724)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `searchable(false)`. [command_story.rs:716](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L716)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_confirm` [command_story.rs:719](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L719)
- [ ] **Scrollable** (Needs audit). Reach the target through the relevant input. Check the visible range, active item, focus, and retained position. [command_story.rs:727](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L727-L739)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_confirm` [command_story.rs:733](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L733)
- [ ] **Variable-height rows** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [command_story.rs:742](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L742-L755)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_confirm` [command_story.rs:750](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L750)
- [ ] **Search panel** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [command_story.rs:758](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L758-L770)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [command_story.rs:765](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L765)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Search Stocks` [command_story.rs:766](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L766)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [command_story.rs:767](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L767)
- [ ] **Last confirmed** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [command_story.rs:774](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L774-L776)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 22 candidate sites. [command_story.rs:70](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L70)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### DropdownButton

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L92) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L76) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L13).

Catalog outcome. Click the primary Export action, then open the chevron. Check separate outcomes and choose the report once.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Basic split** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [dropdown_button_story.rs:137](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L137-L161)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [dropdown_button_story.rs:139](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L139)
    - `primary()`. [dropdown_button_story.rs:140](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L140)
    - `disabled(self.disabled)`. [dropdown_button_story.rs:155](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L155)
    - `selected(selected)`. [dropdown_button_story.rs:156](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L156)
  - [ ] **Named choices.** Exercise each choice that is interactive. Record its selected value, dismissal, or disabled state.
    - [ ] `Export all rows (.csv)` (`menu`). [dropdown_button_story.rs:158](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L158)
    - [ ] `Download report (.pdf)` (`menu`). [dropdown_button_story.rs:159](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L159)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Export` [dropdown_button_story.rs:143](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L143)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [dropdown_button_story.rs:144](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L144)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [dropdown_button_story.rs:145](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L145)
- [ ] **Inner button options** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [dropdown_button_story.rs:164](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L164-L189)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [dropdown_button_story.rs:166](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L166)
    - `outline()`. [dropdown_button_story.rs:167](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L167)
    - `loading(loading)`. [dropdown_button_story.rs:173](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L173)
    - `disabled(disabled)`. [dropdown_button_story.rs:184](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L184)
  - [ ] **Named choices.** Exercise each choice that is interactive. Record its selected value, dismissal, or disabled state.
    - [ ] `Save as new file…` (`menu`). [dropdown_button_story.rs:186](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L186)
    - [ ] `Save as template…` (`menu`). [dropdown_button_story.rs:187](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L187)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Save` [dropdown_button_story.rs:170](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L170)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [dropdown_button_story.rs:172](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L172)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [dropdown_button_story.rs:174](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L174)
- [ ] **Inherited styling** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [dropdown_button_story.rs:192](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L192-L220)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `ghost()`. [dropdown_button_story.rs:197](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L197)
    - `small()`. [dropdown_button_story.rs:198](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L198)
    - `selected(selected)`. [dropdown_button_story.rs:208](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L208)
    - `disabled(disabled)`. [dropdown_button_story.rs:209](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L209)
  - [ ] **Named choices.** Exercise each choice that is interactive. Record its selected value, dismissal, or disabled state.
    - [ ] `Quarterly Report.gpui` (`menu`). [dropdown_button_story.rs:211](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L211)
    - [ ] `Watchlist Layout.gpui` (`menu`). [dropdown_button_story.rs:215](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L215)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Open latest` [dropdown_button_story.rs:196](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L196)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [dropdown_button_story.rs:199](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L199)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Kbd

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L104) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/kbd_story.rs#L44) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L14).

Catalog outcome. Render the plus and minus chords and Escape. Check that each displays its own key.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [kbd_story.rs:51](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/kbd_story.rs#L51-L68)
- [ ] **Outlined** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [kbd_story.rs:71](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/kbd_story.rs#L71-L83)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (3 sites). [kbd_story.rs:80](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/kbd_story.rs#L80)
- [ ] **Label** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [kbd_story.rs:86](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/kbd_story.rs#L86-L99)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [kbd_story.rs:98](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/kbd_story.rs#L98)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Menu

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L109) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L112) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L15).

Catalog outcome. Open the menu and invoke Search. Compare its named action to Search invoked from the active shortcut.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Popup Menu** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [menu_story.rs:131](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L131-L292)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (2 sites). [menu_story.rs:138](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L138)
    - `with_size(Size::Medium)`. [menu_story.rs:166](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L166)
    - `icon(IconName::Close)`. [menu_story.rs:260](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L260)
    - `danger()` (3 sites). [menu_story.rs:261](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L261)
    - `icon(IconName::Delete)` (2 sites). [menu_story.rs:273](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L273)
    - `disabled(true)`. [menu_story.rs:288](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L288)
  - [ ] **Named choices.** Exercise each choice that is interactive. Record its selected value, dismissal, or disabled state.
    - [ ] `Copy` (`menu`). [menu_story.rs:153](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L153)
    - [ ] `Cut` (`menu`). [menu_story.rs:154](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L154)
    - [ ] `Paste` (`menu`). [menu_story.rs:155](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L155)
    - [ ] `Links` (`submenu`). [menu_story.rs:215](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L215)
    - [ ] `Other Links` (`submenu`). [menu_story.rs:226](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L226)
    - [ ] `Nested` (`submenu`). [menu_story.rs:230](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L230)
    - [ ] `Deeper` (`submenu`). [menu_story.rs:233](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L233)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Edit` [menu_story.rs:139](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L139) · `Destructive Actions` [menu_story.rs:246](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L246)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (7) [menu_story.rs:145](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L145)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [menu_story.rs:145](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L145)
- [ ] **Context Menu** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [menu_story.rs:295](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L295-L438)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius_lg)` (3 sites). [menu_story.rs:307](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L307)
  - [ ] **Named choices.** Exercise each choice that is interactive. Record its selected value, dismissal, or disabled state.
    - [ ] `Cut` (`menu`). [menu_story.rs:318](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L318)
    - [ ] `Copy` (`menu`). [menu_story.rs:319](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L319)
    - [ ] `Paste` (`menu`). [menu_story.rs:320](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L320)
    - [ ] `Settings` (`submenu`). [menu_story.rs:332](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L332)
    - [ ] `Info 0` (`menu`). [menu_story.rs:333](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L333)
    - [ ] `Item 1` (`menu`). [menu_story.rs:335](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L335)
    - [ ] `Item 2` (`menu`). [menu_story.rs:336](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L336)
    - [ ] `More` (`submenu`). [menu_story.rs:338](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L338)
    - [ ] `More Item 1` (`menu`). [menu_story.rs:343](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L343)
    - [ ] `More Item 2` (`menu`). [menu_story.rs:344](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L344)
    - [ ] `Even More` (`submenu`). [menu_story.rs:346](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L346)
    - [ ] `Deep Item 1` (`menu`). [menu_story.rs:351](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L351)
    - [ ] `Deep Item 2` (`menu`). [menu_story.rs:355](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L355)
    - [ ] `Deepest` (`submenu`). [menu_story.rs:360](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L360)
    - [ ] `Leaf 1` (`menu`). [menu_story.rs:365](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L365)
    - [ ] `Leaf 2` (`menu`). [menu_story.rs:369](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L369)
    - [ ] `Search All` (`menu`). [menu_story.rs:381](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L381)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `This is a label` [menu_story.rs:322](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L322)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [menu_story.rs:323](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L323)
- [ ] **Scrollable** (Needs audit). Reach the target through the relevant input. Check the visible range, active item, focus, and retained position. [menu_story.rs:441](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L441-L515)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (2 sites). [menu_story.rs:448](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L448)
    - `scrollable(true)` (2 sites). [menu_story.rs:454](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L454)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Scrollable Menu (100 items)` [menu_story.rs:449](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L449) · `Scrollable Menu (5 items)` [menu_story.rs:501](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L501)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (7) [menu_story.rs:456](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L456)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### NativeMenu

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L113) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs#L129) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L16).

Catalog outcome. Open the dropdown and choose an enabled nested action. Check its visible report. A disabled item leaves the report intact.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Builder API** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [native_menu_story.rs:143](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs#L143-L158)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - helper-call (1) [native_menu_story.rs:156](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs#L156)
- [ ] **Menu Items** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [native_menu_story.rs:161](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs#L161-L187)
- [ ] **Dropdown** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [native_menu_story.rs:190](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs#L190-L219)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [native_menu_story.rs:205](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs#L205)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Open Menu` [native_menu_story.rs:206](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs#L206)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - helper-call (1) [native_menu_story.rs:215](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs#L215)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [native_menu_story.rs:207](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs#L207)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 1 candidate sites. [native_menu_story.rs:40](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs#L40)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Radio

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L121) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs#L56) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L17).

Catalog outcome. Select Express, then try Pickup. Express stays checked, and focus can return to the group.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Delivery** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [radio_story.rs:68](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs#L68-L118)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (3 sites). [radio_story.rs:78](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs#L78)
    - `disabled(true)`. [radio_story.rs:111](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs#L111)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Standard delivery` [radio_story.rs:80](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs#L80) · `Express delivery` [radio_story.rs:92](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs#L92) · `Store pickup` [radio_story.rs:104](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs#L104)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [radio_story.rs:114](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs#L114)
- [ ] **Billing cycle** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [radio_story.rs:121](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs#L121-L141)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (3 sites). [radio_story.rs:129](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs#L129)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Monthly` [radio_story.rs:129](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs#L129) · `Yearly` [radio_story.rs:130](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs#L130) · `Lifetime` [radio_story.rs:134](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs#L134)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [radio_story.rs:137](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs#L137)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Select

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L126) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L197) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L18).

Catalog outcome. Filter the fruit picker and confirm one item. The trigger displays it. The locked picker stays closed.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Search and clear** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [select_story.rs:221](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L221-L232)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [select_story.rs:228](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L228)
    - `disabled(self.disabled)`. [select_story.rs:231](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L231)
- [ ] **Menu width** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [select_story.rs:235](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L235-L246)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [select_story.rs:241](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L241)
    - `disabled(self.disabled)`. [select_story.rs:242](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L242)
    - `icon(IconName::Search)`. [select_story.rs:243](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L243)
- [ ] **Disabled** (Needs audit). Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [select_story.rs:249](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L249-L258)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [select_story.rs:256](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L256)
    - `disabled(true)`. [select_story.rs:257](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L257)
- [ ] **Title prefix** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [select_story.rs:261](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L261-L272)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [select_story.rs:268](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L268)
    - `disabled(self.disabled)`. [select_story.rs:269](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L269)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `UI` [select_story.rs:270](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L270)
- [ ] **Menu height** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [select_story.rs:275](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L275-L287)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [select_story.rs:282](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L282)
    - `disabled(self.disabled)`. [select_story.rs:283](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L283)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `UI` [select_story.rs:284](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L284)
- [ ] **Search** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [select_story.rs:290](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L290-L302)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [select_story.rs:298](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L298)
    - `disabled(self.disabled)`. [select_story.rs:299](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L299)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Language` [select_story.rs:300](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L300)
- [ ] **Empty** (Needs audit). Trigger the state, verify explanatory text and semantics, then run recovery or clear the state where supported. [select_story.rs:305](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L305-L321)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [select_story.rs:312](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L312)
    - `disabled(self.disabled)`. [select_story.rs:313](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L313)
- [ ] **Custom appearance** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [select_story.rs:324](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L324-L362)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius_lg)`. [select_story.rs:332](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L332)
    - `with_size(self.size)` (2 sites). [select_story.rs:339](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L339)
    - `ghost()`. [select_story.rs:358](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L358)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Send` [select_story.rs:359](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L359)
- [ ] **Values** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [select_story.rs:365](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L365-L388)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 5 candidate sites. [select_story.rs:79](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L79)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Settings

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L128) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L522) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L19).

Catalog outcome. Turn Auto Update on and reset the page. Check that the stored value returns to its default.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

Directly composed examples and controls.

- [ ] **Reference behavior.** General has Appearance, Font, and Other groups. Software Update has Updates. About has Links and additional content. Exercise the applicable controls and assert the described result. [settings_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L133)
- [ ] **Reference behavior.** Toolbar actions open General Font, reveal Line Height or Auto Update, and search for update. Exercise the applicable controls and assert the described result. [settings_story.rs:538](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L538)
- [ ] **Reference behavior.** Preferences and Application are nested settings groups. Exercise the applicable controls and assert the described result. [settings_story.rs:596](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L596)
- [ ] **Appearance.** Open this group and check names, content, and route state. [settings_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L133)
- [ ] **Font.** Open this group and check names, content, and route state. [settings_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L133)
- [ ] **Other.** Open this group and check names, content, and route state. [settings_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L133)
- [ ] **Updates.** Open this group and check names, content, and route state. [settings_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L133)
- [ ] **Links.** Open this group and check names, content, and route state. [settings_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L133)
- [ ] **About content.** Open this group and check names, content, and route state. [settings_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L133)
- [ ] **Open General Font.** Activate this command and verify the selected page and target focus. [settings_story.rs:538](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L538)
- [ ] **Reveal Line Height.** Activate this command and verify the selected page and target focus. [settings_story.rs:538](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L538)
- [ ] **Reveal Auto Update.** Activate this command and verify the selected page and target focus. [settings_story.rs:538](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L538)
- [ ] **Search update.** Activate this command and verify the selected page and target focus. [settings_story.rs:538](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L538)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 40 candidate sites. [settings_story.rs:91](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs#L91)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Slider

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L135) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L276) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L20).

Catalog outcome. Adjust the logarithmic sample through several steps. The displayed value follows its mapping and stays within its bounds.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [slider_story.rs:306](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L306-L335)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius_lg)`. [slider_story.rs:315](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L315)
    - `disabled(self.disabled)`. [slider_story.rs:333](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L333)
- [ ] **Range** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [slider_story.rs:338](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L338-L366)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius_lg)`. [slider_story.rs:347](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L347)
    - `disabled(self.disabled)`. [slider_story.rs:364](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L364)
- [ ] **Reverse** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [slider_story.rs:369](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L369-L399)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `horizontal()`. [slider_story.rs:395](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L395)
    - `disabled(self.disabled)`. [slider_story.rs:397](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L397)
- [ ] **Duration** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [slider_story.rs:402](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L402-L457)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `disabled(self.disabled)`. [slider_story.rs:428](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L428)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (2) [slider_story.rs:431](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L431)
- [ ] **Color temperature** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [slider_story.rs:460](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L460-L522)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `disabled(self.disabled)`. [slider_story.rs:520](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L520)
- [ ] **Color Picker** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [slider_story.rs:525](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L525-L619)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `vertical()` (4 sites). [slider_story.rs:553](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L553)
    - `disabled(self.disabled)` (4 sites). [slider_story.rs:554](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L554)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [slider_story.rs:526](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L526)
- [ ] **Playback speed** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [slider_story.rs:622](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L622-L646)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `horizontal()`. [slider_story.rs:643](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L643)
    - `disabled(self.disabled)`. [slider_story.rs:644](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L644)
- [ ] **Output level** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [slider_story.rs:649](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L649-L670)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `horizontal()`. [slider_story.rs:667](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L667)
    - `disabled(self.disabled)`. [slider_story.rs:668](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs#L668)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Switch

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L140) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L63) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L21).

Catalog outcome. Turn Product updates on and observe one named change. Try a locked switch and observe zero actions.

[Desktop results](../desktop-switch-review/progress.md) · [Source settings and differences](../desktop-switch-review/learnings.md)

The shared [size controls](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L580-L613) change each track.
Leave each group open for visual and spoken checks.

- [ ] **Default**. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [switch_story.rs:76](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L76-L143)
  - [x] Turn Product updates on from the off state in Story 02. The reference starts on.
  - [x] Turn Security alerts on separately.
  - [ ] Check the descriptions below both controls.
  - [x] **Source settings.** The expressions below set the initial values, size and appearance.
    - `rounded(theme.radius_lg)`. [switch_story.rs:85](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L85)
    - `with_size(self.size)` (2 sites). [switch_story.rs:106](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L106)
    - `checked(self.switch1)`. [switch_story.rs:107](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L107)
    - `checked(self.switch2)`. [switch_story.rs:136](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L136)
  - [x] **Desktop action.** Click and Space each change only the target once through `on_click` [switch_story.rs:108](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L108)
- [ ] **Long labels**. Reach the target through the relevant input. Check the visible range, active item, focus, and retained position. [switch_story.rs:146](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L146-L174)
  - [x] Turn automatic transcription on. Press Space to turn it off without moving the row.
  - [x] Keep automatic downloads on and locked. Measure its track at every size.
  - [x] **Source settings.** The expressions below set the initial values, size and appearance.
    - `rounded(theme.radius_lg)`. [switch_story.rs:153](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L153)
    - `with_size(self.size)` (2 sites). [switch_story.rs:157](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L157)
    - `checked(self.long_label_checked)`. [switch_story.rs:159](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L159)
    - `checked(true)`. [switch_story.rs:171](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L171)
    - `disabled(true)`. [switch_story.rs:172](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L172)
  - [x] **Label mapping.** These names identify separate switches.
    - `Automatically transcribe downloaded episodes` [switch_story.rs:158](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L158) · `Automatically download new episodes` [switch_story.rs:170](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L170)
  - [x] **Desktop action.** Click and Space each change only the target once through `on_change` [switch_story.rs:160](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L160)
- [ ] **Disabled**. Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [switch_story.rs:177](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L177-L193)
  - [x] Keep the switch without visible text on. Expose the name “Locked preference”.
  - [x] Keep Airplane mode on and locked.
  - [x] Keep Locked product updates and the weekly summary off.
  - [x] **Source settings.** The expressions below set the initial values, size and appearance.
    - `with_size(self.size)` (2 sites). [switch_story.rs:182](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L182)
    - `checked(self.switch3)`. [switch_story.rs:183](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L183)
    - `disabled(true)` (2 sites). [switch_story.rs:184](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L184)
    - `checked(true)`. [switch_story.rs:191](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L191)
  - [x] **Label mapping.** These names identify separate switches.
    - `Airplane mode` [switch_story.rs:190](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L190)
- [ ] **Color**. Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [switch_story.rs:196](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L196-L227)
  - [x] Turn Success off and back on.
  - [x] Turn Destructive on and compare the active track with Success.
  - [x] Keep Disabled on. The source selects the success color.
  - [x] **Source settings.** The expressions below set the initial values, size and appearance.
    - `with_size(self.size)` (3 sites). [switch_story.rs:200](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L200)
    - `checked(self.switch4)`. [switch_story.rs:201](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L201)
    - `checked(self.switch5)`. [switch_story.rs:212](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L212)
    - `checked(true)`. [switch_story.rs:223](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L223)
    - `disabled(true)`. [switch_story.rs:226](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L226)
  - [x] **Label mapping.** These names identify separate switches.
    - `Success` [switch_story.rs:202](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L202) · `Destructive` [switch_story.rs:213](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L213) · `Disabled` [switch_story.rs:224](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L224)
  - [x] **Desktop action.** Click and Space each change only the target once through `on_click` [switch_story.rs:204](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L204)

- [x] **Panel options.** The [reference state](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/switch_story.rs#L43-L54) supplies the initial values. The [track dimensions](../desktop-switch-review/learnings.md) come from the public reference control.
  - [x] Choose XSmall and Small separately. Both tracks measure 28 × 16 pixels.
  - [x] Choose Medium for 36 × 20 pixels and Large for 44 × 24 pixels.
  - [x] Keep the current values and accepted count when the size changes.
  - [x] Turn Product updates on in the preview. Check the detail, Back, focus and restored selection.
  - [x] Reset values, count and size.
  - [ ] Check spoken announcements and both themes at both widths.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Toggle

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L147) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L60) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L22).

Catalog outcome. Choose Day, then Week. Week alone stays pressed. Bold and Italic can both stay pressed in their group.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [toggle_story.rs:71](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L71-L100)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (2 sites). [toggle_story.rs:83](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L83)
    - `checked(self.single_toggle == 1)`. [toggle_story.rs:84](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L84)
    - `icon(IconName::Star)`. [toggle_story.rs:92](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L92)
    - `checked(self.checked[0])`. [toggle_story.rs:94](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L94)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Preview` [toggle_story.rs:82](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L82)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [toggle_story.rs:85](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L85)
- [ ] **Variants** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [toggle_story.rs:103](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L103-L167)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (2 sites). [toggle_story.rs:116](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L116)
    - `icon(IconName::Bell)` (2 sites). [toggle_story.rs:119](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L119)
    - `checked(self.checked[1])`. [toggle_story.rs:120](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L120)
    - `icon(IconName::Inbox)` (2 sites). [toggle_story.rs:124](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L124)
    - `checked(self.checked[2])`. [toggle_story.rs:125](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L125)
    - `icon(IconName::Check)` (2 sites). [toggle_story.rs:129](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L129)
    - `checked(self.checked[3])`. [toggle_story.rs:130](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L130)
    - `outline()`. [toggle_story.rs:145](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L145)
    - `checked(self.checked[4])`. [toggle_story.rs:150](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L150)
    - `checked(self.checked[5])`. [toggle_story.rs:155](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L155)
    - `checked(self.checked[6])`. [toggle_story.rs:160](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L160)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [toggle_story.rs:132](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L132)
- [ ] **Group** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [toggle_story.rs:170](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L170-L187)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [toggle_story.rs:178](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L178)
    - `with_size(self.size)`. [toggle_story.rs:179](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L179)
    - `checked(self.checked[7])`. [toggle_story.rs:180](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L180)
    - `checked(self.checked[8])`. [toggle_story.rs:181](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L181)
    - `checked(self.checked[9])`. [toggle_story.rs:182](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L182)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Bold` [toggle_story.rs:180](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L180) · `Italic` [toggle_story.rs:181](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L181) · `Code` [toggle_story.rs:182](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L182)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [toggle_story.rs:183](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L183)
- [ ] **Single selection** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [toggle_story.rs:190](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L190-L237)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [toggle_story.rs:200](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L200)
    - `with_size(self.size)` (2 sites). [toggle_story.rs:201](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L201)
    - `checked(self.period == Some(0))`. [toggle_story.rs:202](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L202)
    - `checked(self.period == Some(1))`. [toggle_story.rs:203](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L203)
    - `checked(self.period == Some(2))`. [toggle_story.rs:207](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L207)
    - `checked(self.density == Some(0))`. [toggle_story.rs:221](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L221)
    - `checked(self.density == Some(1))`. [toggle_story.rs:226](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L226)
    - `checked(self.density == Some(2))`. [toggle_story.rs:231](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L231)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Day` [toggle_story.rs:202](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L202) · `Week` [toggle_story.rs:203](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L203) · `Month` [toggle_story.rs:206](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L206) · `Compact` [toggle_story.rs:220](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L220) · `Comfortable` [toggle_story.rs:225](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L225) · `Spacious` [toggle_story.rs:230](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L230)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [toggle_story.rs:209](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L209)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Toolbar

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L148) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L145) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L23).

Catalog outcome. Activate Bold and inspect its pressed state. Move to a picker and use its native choice operation.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [toolbar_story.rs:161](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L161-L250)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [toolbar_story.rs:167](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L167)
    - `disabled(self.disabled)` (7 sites). [toolbar_story.rs:168](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L168)
    - `rounded(cx.theme().radius)`. [toolbar_story.rs:171](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L171)
    - `icon(IconName::Plus)`. [toolbar_story.rs:178](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L178)
    - `icon(AssetIconName::Save)`. [toolbar_story.rs:184](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L184)
    - `checked(self.formats[0])`. [toolbar_story.rs:215](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L215)
    - `checked(self.formats[1])`. [toolbar_story.rs:225](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L225)
    - `checked(self.formats[2])`. [toolbar_story.rs:235](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L235)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Document` [toolbar_story.rs:174](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L174) · `New` [toolbar_story.rs:179](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L179) · `Save` [toolbar_story.rs:185](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L185) · `History` [toolbar_story.rs:192](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L192) · `Formatting` [toolbar_story.rs:210](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L210) · `B` [toolbar_story.rs:214](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L214) · `I` [toolbar_story.rs:224](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L224) · `U` [toolbar_story.rs:234](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L234) · `Font` [toolbar_story.rs:246](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L246)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [toolbar_story.rs:217](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L217)
- [ ] **Mixed controls** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [toolbar_story.rs:253](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L253-L295)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [toolbar_story.rs:259](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L259)
    - `disabled(self.disabled)` (4 sites). [toolbar_story.rs:260](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L260)
    - `rounded(cx.theme().radius)`. [toolbar_story.rs:263](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L263)
    - `prefix(IconName::Search)`. [toolbar_story.rs:266](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L266)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Market` [toolbar_story.rs:272](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L272) · `Order status` [toolbar_story.rs:278](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L278)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 5 candidate sites. [toolbar_story.rs:41](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L41)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

## Story routes

- [ ] **product-updates.** Activate the product updates setting once. Show the accepted value and one action. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/settings.rs#L39)
- [ ] **locked-updates-off.** Activate a locked off setting by pointer and keyboard. Keep it off and send no action. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/settings.rs#L43)
- [ ] **locked-updates-on.** Activate a locked on setting by pointer and keyboard. Keep it on and send no action. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/settings.rs#L47)

- [ ] For each route, open its card, run its outcome, and use Back. Check the retained filter, scroll, and focus in both modes.
