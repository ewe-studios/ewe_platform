[Coverage index](README.md)

# 07 Dismiss a dialog

[Story](../../stories/07-interrupt/STORY.md) · [Catalog outcomes](../../stories/07-interrupt/catalog.md) · [Approved layouts](../../design/component-explorer.md)

[Feature 01-outcome](../../stories/07-interrupt/features/01-outcome.md) · [Plan 01-outcome-share](../../stories/07-interrupt/plans/01-outcome-share.md) · [Plan 01-outcome](../../stories/07-interrupt/plans/01-outcome.md)

Existing evidence is available in the [family headless checks](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs#L509). Match each assertion to a row before closing it.

## Panels

[Alert](#alert) · [AlertDialog](#alertdialog) · [Dialog](#dialog) · [HoverCard](#hovercard) · [Notification](#notification) · [Popover](#popover) · [Progress](#progress) · [Sheet](#sheet) · [Shimmer](#shimmer) · [Skeleton](#skeleton) · [Spinner](#spinner) · [Tooltip](#tooltip)

### Alert

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L69) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L55) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L69).

Catalog outcome. Dismiss the banner and verify it leaves the view once.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [alert_story.rs:65](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L65-L79)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [alert_story.rs:77](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L77)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Workspace settings saved` [alert_story.rs:78](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L78)
- [ ] **Variants** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [alert_story.rs:82](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L82-L126)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (4 sites). [alert_story.rs:91](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L91)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Scheduled maintenance` [alert_story.rs:92](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L92) · `Transfer submitted` [alert_story.rs:103](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L103) · `Unable to process your payment.` [alert_story.rs:124](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L124)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_close` [alert_story.rs:93](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L93)
- [ ] **Banner** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [alert_story.rs:129](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L129-L181)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (5 sites). [alert_story.rs:147](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L147)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_close` [alert_story.rs:142](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L142)
- [ ] **Custom icon** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [alert_story.rs:184](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L184-L196)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [alert_story.rs:194](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L194)
    - `icon(IconName::Calendar)`. [alert_story.rs:195](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L195)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Two events overlap by 30 minutes` [alert_story.rs:193](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L193)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### AlertDialog

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L70) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L54) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L70).

Catalog outcome. Try the vetoed action and verify the dialog remains open. Accept cancellation and verify it closes once.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [alert_dialog_story.rs:60](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L60-L98)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (2 sites). [alert_dialog_story.rs:65](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L65)
    - `danger()`. [alert_dialog_story.rs:93](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L93)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Discard Draft` [alert_dialog_story.rs:65](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L65) · `Cancel` [alert_dialog_story.rs:88](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L88) · `Discard` [alert_dialog_story.rs:93](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L93)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_cancel` [alert_dialog_story.rs:70](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L70)
- [ ] **Imperative API** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [alert_dialog_story.rs:100](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L100-L121)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [alert_dialog_story.rs:101](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L101)
    - `icon(Icon::new(IconName::Info).text_color(cx.theme().danger))`. [alert_dialog_story.rs:105](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L105)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Delete File` [alert_dialog_story.rs:101](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L101) · `Delete File` [alert_dialog_story.rs:106](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L106)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [alert_dialog_story.rs:101](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L101)
- [ ] **Icon** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [alert_dialog_story.rs:122](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L122-L159)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (2 sites). [alert_dialog_story.rs:124](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L124)
    - `primary()`. [alert_dialog_story.rs:149](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L149)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Request Permission` [alert_dialog_story.rs:124](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L124) · `Allow` [alert_dialog_story.rs:149](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L149) · `Deny` [alert_dialog_story.rs:154](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L154)
- [ ] **Destructive** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [alert_dialog_story.rs:161](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L161-L196)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (3 sites). [alert_dialog_story.rs:165](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L165)
    - `danger()` (2 sites). [alert_dialog_story.rs:165](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L165)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Delete Account` [alert_dialog_story.rs:165](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L165) · `Cancel` [alert_dialog_story.rs:182](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L182) · `Delete` [alert_dialog_story.rs:191](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L191)
- [ ] **Without title** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [alert_dialog_story.rs:198](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L198-L208)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [alert_dialog_story.rs:199](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L199)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Continue without Title` [alert_dialog_story.rs:199](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L199)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [alert_dialog_story.rs:199](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L199)
- [ ] **Custom footer** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [alert_dialog_story.rs:209](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L209-L234)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [alert_dialog_story.rs:210](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L210)
    - `primary()`. [alert_dialog_story.rs:223](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L223)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Show Session Expiry` [alert_dialog_story.rs:210](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L210) · `Session Expired` [alert_dialog_story.rs:218](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L218) · `Sign in` [alert_dialog_story.rs:223](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L223)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [alert_dialog_story.rs:221](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L221)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [alert_dialog_story.rs:210](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L210)
- [ ] **Custom content** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [alert_dialog_story.rs:235](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L235-L271)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (2 sites). [alert_dialog_story.rs:237](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L237)
    - `primary()`. [alert_dialog_story.rs:265](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L265)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Install Update` [alert_dialog_story.rs:237](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L237) · `Later` [alert_dialog_story.rs:260](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L260) · `Update` [alert_dialog_story.rs:265](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L265)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_cancel` [alert_dialog_story.rs:238](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L238)
- [ ] **Keyboard** (Needs audit). Run the documented key sequence. Check focus, the action count, and focus restoration. [alert_dialog_story.rs:272](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L272-L287)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [alert_dialog_story.rs:273](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L273)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Review Notice` [alert_dialog_story.rs:273](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L273) · `Important Notice` [alert_dialog_story.rs:277](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L277)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [alert_dialog_story.rs:273](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L273)
- [ ] **Confirm mode** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [alert_dialog_story.rs:288](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L288-L299)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [alert_dialog_story.rs:289](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L289)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Open Confirmation` [alert_dialog_story.rs:289](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L289) · `Are you sure?` [alert_dialog_story.rs:294](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L294)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [alert_dialog_story.rs:289](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L289)
- [ ] **Prevent close** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [alert_dialog_story.rs:300](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L300-L325)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [alert_dialog_story.rs:301](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L301)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Close During Sync` [alert_dialog_story.rs:301](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L301) · `Sync in progress` [alert_dialog_story.rs:305](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L305)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [alert_dialog_story.rs:301](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L301) · `on_cancel` [alert_dialog_story.rs:318](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs#L318)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Dialog

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L89) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L620) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L71).

Catalog outcome. Type a draft, open the form and cancel. Compare the original text and focused command.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [dialog_story.rs:172](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L172-L262)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (3 sites). [dialog_story.rs:176](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L176)
    - `primary()`. [dialog_story.rs:254](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L254)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Open Dialog` [dialog_story.rs:176](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L176) · `Date of Birth` [dialog_story.rs:224](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L224) · `Open Other Dialog` [dialog_story.rs:233](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L233) · `Other Dialog` [dialog_story.rs:238](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L238) · `Cancel` [dialog_story.rs:249](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L249) · `Confirm` [dialog_story.rs:255](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L255)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [dialog_story.rs:235](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L235)
- [ ] **Without title** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [dialog_story.rs:315](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L315-L332)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [dialog_story.rs:319](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L319)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Dialog without Title` [dialog_story.rs:320](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L320)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [dialog_story.rs:321](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L321)
- [ ] **Custom actions** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [dialog_story.rs:339](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L339-L392)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (2 sites). [dialog_story.rs:343](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L343)
    - `rounded(cx.theme().radius_lg)` (2 sites). [dialog_story.rs:348](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L348)
    - `primary()`. [dialog_story.rs:379](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L379)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Custom Buttons` [dialog_story.rs:344](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L344) · `Later` [dialog_story.rs:375](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L375) · `Restart Now` [dialog_story.rs:379](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L379)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [dialog_story.rs:371](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L371)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [dialog_story.rs:345](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L345) · `on_cancel` [dialog_story.rs:386](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L386)
- [ ] **Scrollable** (Needs audit). Reach the target through the relevant input. Check the visible range, active item, focus, and retained position. [dialog_story.rs:399](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L399-L428)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (2 sites). [dialog_story.rs:403](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L403)
    - `primary()`. [dialog_story.rs:423](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L423)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Scrollable Dialog` [dialog_story.rs:404](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L404) · `Dialog with scrollbar` [dialog_story.rs:412](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L412) · `Cancel` [dialog_story.rs:419](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L419) · `Confirm` [dialog_story.rs:423](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L423)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [dialog_story.rs:414](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L414)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [dialog_story.rs:405](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L405)
- [ ] **Data table** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [dialog_story.rs:435](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L435-L465)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [dialog_story.rs:439](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L439)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Table Dialog` [dialog_story.rs:440](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L440) · `Dialog with Table` [dialog_story.rs:451](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L451)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [dialog_story.rs:441](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L441)
- [ ] **Padding** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [dialog_story.rs:469](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L469-L484)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [dialog_story.rs:473](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L473)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Custom Paddings` [dialog_story.rs:474](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L474) · `Custom Dialog Title` [dialog_story.rs:477](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L477)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [dialog_story.rs:475](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L475)
- [ ] **Custom style** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [dialog_story.rs:488](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L488-L504)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [dialog_story.rs:492](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L492)
    - `rounded(cx.theme().radius_lg)`. [dialog_story.rs:497](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L497)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Custom Dialog Style` [dialog_story.rs:493](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L493) · `Custom Dialog Title` [dialog_story.rs:500](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L500)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [dialog_story.rs:494](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L494)
- [ ] **Custom content** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [dialog_story.rs:508](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L508-L556)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (2 sites). [dialog_story.rs:512](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L512)
    - `primary()`. [dialog_story.rs:546](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L546)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Custom Width (400px)` [dialog_story.rs:513](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L513) · `Cancel` [dialog_story.rs:538](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L538) · `Done` [dialog_story.rs:547](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L547)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [dialog_story.rs:514](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L514)
- [ ] **Selectable text** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [dialog_story.rs:562](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L562-L610)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (2 sites). [dialog_story.rs:568](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L568)
    - `primary()`. [dialog_story.rs:605](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L605)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `TextView Dialog` [dialog_story.rs:569](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L569) · `Cancel` [dialog_story.rs:601](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L601) · `Confirm` [dialog_story.rs:605](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L605)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 11 candidate sites. [dialog_story.rs:689](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dialog_story.rs#L689)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### HoverCard

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L99) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L25) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L72).

Catalog outcome. Open the long card and read its last line without scrolling the parent.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [hover_card_story.rs:42](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L42-L71)
- [ ] **Rich Content** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [hover_card_story.rs:75](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L75-L112)
- [ ] **Long Content** (Needs audit). Reach the target through the relevant input. Check the visible range, active item, focus, and retained position. [hover_card_story.rs:122](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L122-L189)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(radius)`. [hover_card_story.rs:162](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L162)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [hover_card_story.rs:153](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L153)
- [ ] **Timing** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [hover_card_story.rs:194](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L194-L214)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (2 sites). [hover_card_story.rs:204](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L204)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Fast Open (200ms)` [hover_card_story.rs:204](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L204) · `Slow Open (1000ms)` [hover_card_story.rs:211](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L211)
- [ ] **Position** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [hover_card_story.rs:219](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L219-L272)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (6 sites). [hover_card_story.rs:233](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L233)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Top Left` [hover_card_story.rs:233](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L233) · `Top Center` [hover_card_story.rs:239](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L239) · `Top Right` [hover_card_story.rs:245](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L245) · `Bottom Left` [hover_card_story.rs:256](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L256) · `Bottom Center` [hover_card_story.rs:262](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L262) · `Bottom Right` [hover_card_story.rs:268](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L268)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 5 candidate sites. [hover_card_story.rs:31](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L31)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Notification

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L114) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L61) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L73).

Catalog outcome. Trigger the same key twice and a different key once. Check one entry for each key and keep the current focus.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [notification_story.rs:132](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L132-L141)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [notification_story.rs:136](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L136)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Show Notification` [notification_story.rs:137](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L137)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [notification_story.rs:138](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L138)
- [ ] **Types** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [notification_story.rs:144](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L144-L201)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `info()`. [notification_story.rs:148](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L148)
    - `success()`. [notification_story.rs:162](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L162)
    - `warning()`. [notification_story.rs:176](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L176)
    - `danger()`. [notification_story.rs:190](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L190)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Info` [notification_story.rs:149](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L149) · `Success` [notification_story.rs:163](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L163) · `Warning` [notification_story.rs:177](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L177) · `Error` [notification_story.rs:191](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L191)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [notification_story.rs:150](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L150)
- [ ] **Title and description** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [notification_story.rs:204](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L204-L265)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `info()`. [notification_story.rs:208](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L208)
    - `success()`. [notification_story.rs:223](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L223)
    - `warning()`. [notification_story.rs:238](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L238)
    - `danger()`. [notification_story.rs:253](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L253)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Info` [notification_story.rs:209](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L209) · `All changes saved` [notification_story.rs:216](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L216) · `Success` [notification_story.rs:224](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L224) · `Payment received` [notification_story.rs:231](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L231) · `Warning` [notification_story.rs:239](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L239) · `Connection unstable` [notification_story.rs:246](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L246) · `Error` [notification_story.rs:254](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L254) · `Request failed` [notification_story.rs:261](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L261)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [notification_story.rs:210](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L210)
- [ ] **Unique** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [notification_story.rs:268](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L268-L285)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [notification_story.rs:272](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L272)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Unique Notification` [notification_story.rs:273](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L273)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [notification_story.rs:274](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L274) · `on_close` [notification_story.rs:279](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L279)
- [ ] **Keyed** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [notification_story.rs:288](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L288-L317)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (2 sites). [notification_story.rs:295](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L295)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `A Notification` [notification_story.rs:296](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L296) · `B Notification` [notification_story.rs:308](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L308)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [notification_story.rs:297](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L297)
- [ ] **Action** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [notification_story.rs:320](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L320-L352)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [notification_story.rs:324](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L324)
    - `primary()`. [notification_story.rs:336](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L336)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Notification with Title` [notification_story.rs:325](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L325) · `Uh oh! Something went wrong.` [notification_story.rs:332](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L332) · `Retry` [notification_story.rs:337](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L337)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - computed configuration (1) [notification_story.rs:334](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L334)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [notification_story.rs:326](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L326)
- [ ] **Lifecycle** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [notification_story.rs:355](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L355-L381)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [notification_story.rs:359](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L359)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Click vs Close` [notification_story.rs:360](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L360) · `on_click vs on_close` [notification_story.rs:370](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L370)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [notification_story.rs:361](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L361) · `on_close` [notification_story.rs:375](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L375)
- [ ] **Placement per notification** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [notification_story.rs:384](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L384-L399)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [notification_story.rs:388](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L388)
    - `placement(placement)`. [notification_story.rs:395](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L395)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [notification_story.rs:386](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L386) · dynamic-label-or-id (1) [notification_story.rs:389](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L389)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [notification_story.rs:390](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L390)
- [ ] **System notification** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [notification_story.rs:404](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L404-L449)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (2 sites). [notification_story.rs:413](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L413)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `System only` [notification_story.rs:414](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L414) · `Build finished` [notification_story.rs:421](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L421) · `In-app and system` [notification_story.rs:433](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L433)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [notification_story.rs:415](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L415)
- [ ] **Custom content** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [notification_story.rs:452](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L452-L466)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [notification_story.rs:456](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L456)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Show Custom Notification` [notification_story.rs:457](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L457)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [notification_story.rs:458](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L458)
- [ ] **Manual close** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [notification_story.rs:471](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L471-L497)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (2 sites). [notification_story.rs:475](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L475)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Show` [notification_story.rs:476](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L476) · `Dismiss All` [notification_story.rs:493](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L493)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [notification_story.rs:477](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L477)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 4 candidate sites. [notification_story.rs:84](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs#L84)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Popover

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L118) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L228) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L74).

Catalog outcome. Close the form and verify the trigger is focused. Open near a boundary and verify the body stays available.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [popover_story.rs:244](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L244-L269)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (2 sites). [popover_story.rs:249](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L249)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Popover` [popover_story.rs:249](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L249) · `Default Open` [popover_story.rs:265](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L265)
- [ ] **Form** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [popover_story.rs:272](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L272-L287)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [popover_story.rs:278](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L278)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Popup Form` [popover_story.rs:278](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L278)
- [ ] **List** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [popover_story.rs:290](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L290-L306)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [popover_story.rs:301](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L301)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Popup List` [popover_story.rs:301](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L301)
- [ ] **Right click** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [popover_story.rs:309](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L309-L335)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [popover_story.rs:314](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L314)
    - `primary()`. [popover_story.rs:323](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L323)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Right Click Popover` [popover_story.rs:314](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L314) · `Dismiss` [popover_story.rs:324](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L324)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [popover_story.rs:326](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L326)
- [ ] **Custom style** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [popover_story.rs:338](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L338-L353)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [popover_story.rs:342](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L342)
    - `rounded(cx.theme().radius.half())`. [popover_story.rs:349](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L349)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Style Popover` [popover_story.rs:342](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L342)
- [ ] **Async submenu** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [popover_story.rs:356](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L356-L394)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [popover_story.rs:360](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L360)
  - [ ] **Named choices.** Exercise each choice that is interactive. Record its selected value, dismissal, or disabled state.
    - [ ] `Copy` (`menu`). [popover_story.rs:389](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L389)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Async Menu` [popover_story.rs:361](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L361) · `Loading...` [popover_story.rs:366](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L366)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (2) [popover_story.rs:378](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L378)
- [ ] **Boundary** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [popover_story.rs:397](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L397-L435)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius)`. [popover_story.rs:415](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L415)
    - `small()`. [popover_story.rs:424](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L424)
    - `outline()`. [popover_story.rs:424](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L424)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Open` [popover_story.rs:424](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L424)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (3) [popover_story.rs:405](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L405)
- [ ] **Anchor** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [popover_story.rs:438](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L438-L479)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `checked(self.arrow)`. [popover_story.rs:443](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L443)
    - `small()`. [popover_story.rs:474](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L474)
    - `outline()`. [popover_story.rs:474](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L474)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Arrow` [popover_story.rs:442](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L442)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (2) [popover_story.rs:440](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L440) · option-or-generator (2) [popover_story.rs:464](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L464)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_change` [popover_story.rs:444](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L444)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Progress

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L119) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L100) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L75).

Catalog outcome. Start upload progress and compare the linear and radial values. Check that a cancellation changes the named status.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Upload** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [progress_story.rs:150](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L150-L192)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius_lg)`. [progress_story.rs:159](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L159)
    - `loading(self.loading)`. [progress_story.rs:177](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L177)
- [ ] **Circular** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [progress_story.rs:195](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L195-L240)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius_lg)`. [progress_story.rs:205](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L205)
    - `with_size(self.size)`. [progress_story.rs:209](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L209)
    - `loading(self.loading)`. [progress_story.rs:211](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L211)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [progress_story.rs:213](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L213)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 2 candidate sites. [progress_story.rs:119](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L119)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Sheet

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L131) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L375) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L76).

Catalog outcome. Open and close the end sheet in both directions and compare its edge and focus.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Placement** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [sheet_story.rs:414](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L414-L447)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (4 sites). [sheet_story.rs:418](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L418)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Left Sheet...` [sheet_story.rs:419](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L419) · `Top Sheet...` [sheet_story.rs:427](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L427) · `Right Sheet...` [sheet_story.rs:435](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L435) · `Bottom Sheet...` [sheet_story.rs:443](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L443)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [sheet_story.rs:420](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L420)
- [ ] **Scrollable Sheet** (Needs audit). Reach the target through the relevant input. Check the visible range, active item, focus, and retained position. [sheet_story.rs:450](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L450-L464)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [sheet_story.rs:452](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L452)
    - `repeat(150)`. [sheet_story.rs:460](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L460)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Scrollable Sheet...` [sheet_story.rs:453](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L453) · `Scrollable Sheet` [sheet_story.rs:459](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L459)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [sheet_story.rs:454](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L454)
- [ ] **Focus back test** (Needs audit). Run the documented key sequence. Check focus, the action count, and focus restoration. [sheet_story.rs:467](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L467-L483)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [sheet_story.rs:472](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L472)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Test Action` [sheet_story.rs:473](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L473)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [sheet_story.rs:475](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L475)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 2 candidate sites. [sheet_story.rs:191](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L191)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Shimmer

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L132) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L59) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L77).

Catalog outcome. Replay the sweep once, then enable reduced motion and verify the same label stays static.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [shimmer_story.rs:70](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L70-L79)
- [ ] **Color** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [shimmer_story.rs:82](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L82-L95)
- [ ] **Duration** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [shimmer_story.rs:98](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L98-L114)
- [ ] **Spread** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [shimmer_story.rs:117](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L117-L125)
- [ ] **Direction** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [shimmer_story.rs:128](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L128-L134)
- [ ] **Play once** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [shimmer_story.rs:137](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L137-L154)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Replay` [shimmer_story.rs:149](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L149)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [shimmer_story.rs:144](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L144)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [shimmer_story.rs:150](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L150)
- [ ] **Reusable style** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [shimmer_story.rs:157](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L157-L169)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_shimmer_style(shared_style)` (2 sites). [shimmer_story.rs:164](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L164)
- [ ] **Typography and wrapping** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [shimmer_story.rs:172](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L172-L195)
- [ ] **Marker** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [shimmer_story.rs:198](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L198-L208)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `loading(true)`. [shimmer_story.rs:204](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L204)
    - `with_loading_style(MarkerLoadingStyle::Shimmer)`. [shimmer_story.rs:205](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L205)
    - `with_shimmer_style(shared_style)`. [shimmer_story.rs:206](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L206)
- [ ] **Attachment** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [shimmer_story.rs:211](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L211-L227)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_shimmer_style(shared_style)`. [shimmer_story.rs:221](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L221)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (2) [shimmer_story.rs:219](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L219)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Skeleton

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L134) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/skeleton_story.rs#L51) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L78).

Catalog outcome. Load the card and verify content replaces the shapes and becomes available in reading order.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Text** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [skeleton_story.rs:58](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/skeleton_story.rs#L58-L77)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius)` (2 sites). [skeleton_story.rs:71](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/skeleton_story.rs#L71)
- [ ] **Card** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [skeleton_story.rs:80](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/skeleton_story.rs#L80-L105)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius)` (3 sites). [skeleton_story.rs:90](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/skeleton_story.rs#L90)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Spinner

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L137) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L53) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L79).

Catalog outcome. Compare the default and alternate glyph during loading. Verify the same named status remains available.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [spinner_story.rs:64](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L64-L67)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [spinner_story.rs:67](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L67)
- [ ] **Color** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [spinner_story.rs:70](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L70-L74)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (2 sites). [spinner_story.rs:73](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L73)
- [ ] **Custom size** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [spinner_story.rs:77](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L77-L80)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(px(64.))`. [spinner_story.rs:80](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L80)
- [ ] **Icon** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [spinner_story.rs:83](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L83-L96)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (2 sites). [spinner_story.rs:88](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L88)
    - `icon(IconName::LoaderCircle)` (2 sites). [spinner_story.rs:89](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L89)
- [ ] **Easing** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [spinner_story.rs:99](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L99-L119)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (3 sites). [spinner_story.rs:104](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L104)
    - `icon(IconName::Loader)` (3 sites). [spinner_story.rs:105](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L105)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Tooltip

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L149) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L69) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L80).

Catalog outcome. Show a tip and remove its trigger. The tip closes and the next control can receive focus.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Button** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tooltip_story.rs:79](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L79-L103)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(ButtonVariant::Primary)`. [tooltip_story.rs:84](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L84)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Search` [tooltip_story.rs:83](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L83) · `Info` [tooltip_story.rs:90](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L90) · `Hover me` [tooltip_story.rs:100](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L100)
- [ ] **Show delay** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tooltip_story.rs:106](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L106-L124)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Immediate` [tooltip_story.rs:110](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L110) · `Default` [tooltip_story.rs:116](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L116) · `Slow` [tooltip_story.rs:121](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L121)
- [ ] **Checkbox** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tooltip_story.rs:127](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L127-L134)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `checked(true)`. [tooltip_story.rs:132](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L132)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Remember me` [tooltip_story.rs:131](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L131)
- [ ] **Radio** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tooltip_story.rs:137](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L137-L144)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `checked(true)`. [tooltip_story.rs:142](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L142)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Radio with tooltip` [tooltip_story.rs:141](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L141)
- [ ] **Switch** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tooltip_story.rs:147](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L147-L153)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `checked(true)`. [tooltip_story.rs:151](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L151)
- [ ] **Toggle** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [tooltip_story.rs:156](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L156-L167)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `icon(IconName::Heart)`. [tooltip_story.rs:164](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L164)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Bold` [tooltip_story.rs:161](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L161)
- [ ] **Clipboard** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tooltip_story.rs:170](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L170-L176)
- [ ] **Custom content** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tooltip_story.rs:179](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L179-L190)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `action(&Info, Some("Tooltip"))`. [tooltip_story.rs:187](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L187)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [tooltip_story.rs:185](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L185)
- [ ] **Removed trigger** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tooltip_story.rs:193](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L193-L220)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `danger()`. [tooltip_story.rs:201](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L201)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Remove me` [tooltip_story.rs:202](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L202) · `Restore button` [tooltip_story.rs:213](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L213)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (2) [tooltip_story.rs:198](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L198)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [tooltip_story.rs:204](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs#L204)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

## Story routes

- [ ] **interrupt-draft.** Open a dialog over a draft and dismiss it. Keep the draft and restore focus to the opener. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/interrupt.rs#L63)
- [ ] **interrupt-cancel-task.** Cancel an in-progress operation once. Preserve its draft and ignore late completion. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/interrupt.rs#L68)
- [ ] **interrupt-announcement.** Dismiss the dialog and announce cancellation once. Keep the opener focused. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/interrupt.rs#L73)

- [ ] For each route, open its card, run its outcome, and use Back. Check the retained filter, scroll, and focus in both modes.
