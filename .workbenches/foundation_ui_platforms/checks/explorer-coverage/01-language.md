[Coverage index](README.md)

# 01 Read in my language

[Story](../../stories/01-read-in-my-language/STORY.md) · [Catalog outcomes](../../stories/01-read-in-my-language/catalog.md) · [Approved layouts](../../design/component-explorer.md)

[Feature 01-command](../../stories/01-read-in-my-language/features/01-command.md) · [Feature 02-catalog](../../stories/01-read-in-my-language/features/02-catalog.md) · [Plan 01-command](../../stories/01-read-in-my-language/plans/01-command.md) · [Plan 02-catalog](../../stories/01-read-in-my-language/plans/02-catalog.md)

The [Sample route migration](../explorer-test-migration/sample-routes.md) maps current evidence.
The original evidence is in the [family headless checks](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L16). Match each assertion to a row before closing it.

## Panels

[Label](#label) · [LayoutDirection](#layoutdirection) · [LiveRegion](#liveregion) · [ThemeColors](#themecolors)

### Label

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L105) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L92) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L5).

Catalog outcome. Search for `中文` in `AAA中文BB`. Check the two matched characters. Enable masking and check that the text is absent from accessibility.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [label_story.rs:114](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L114-L129)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `secondary("Optional")`. [label_story.rs:123](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L123)
    - `secondary("Administrator")`. [label_story.rs:127](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L127)
- [ ] **Highlighting** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [label_story.rs:132](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L132-L173)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `checked(self.masked)`. [label_story.rs:148](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L148)
    - `rounded(cx.theme().radius_lg)`. [label_story.rs:160](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L160)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Mask` [label_story.rs:147](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L147)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [label_story.rs:149](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L149)
- [ ] **Layout** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [label_story.rs:176](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L176-L203)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius_lg)`. [label_story.rs:189](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L189)
- [ ] **Masked** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [label_story.rs:206](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L206-L248)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius_lg)`. [label_story.rs:216](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L216)
    - `ghost()`. [label_story.rs:237](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L237)
    - `icon(if self.masked { IconName::EyeOff } else { IconName::Eye })`. [label_story.rs:238](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L238)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [label_story.rs:243](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/label_story.rs#L243)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### LayoutDirection

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L106) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L75) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L6).

Catalog outcome. Flip direction and check the save and cancel order and logical start edge. Keep the named selected tab.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Direction** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [layout_direction_story.rs:83](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L83-L114)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [layout_direction_story.rs:99](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L99)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [layout_direction_story.rs:100](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L100)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [layout_direction_story.rs:105](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L105)
- [ ] **Arabic Form** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [layout_direction_story.rs:117](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L117-L199)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `prefix(IconName::Search)`. [layout_direction_story.rs:139](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L139)
    - `checked(self.notifications)`. [layout_direction_story.rs:159](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L159)
    - `checked(self.remember)`. [layout_direction_story.rs:175](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L175)
    - `primary()`. [layout_direction_story.rs:185](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L185)
    - `outline()`. [layout_direction_story.rs:186](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L186)
    - `ghost()`. [layout_direction_story.rs:189](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L189)
    - `icon(if rtl { IconName::ChevronLeft } else { IconName::ChevronRight })`. [layout_direction_story.rs:192](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L192)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `الحساب` [layout_direction_story.rs:129](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L129) · `الملف الشخصي` [layout_direction_story.rs:130](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L130) · `الإعدادات` [layout_direction_story.rs:131](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L131) · `تذكرني` [layout_direction_story.rs:174](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L174) · `حفظ` [layout_direction_story.rs:185](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L185) · `إلغاء` [layout_direction_story.rs:186](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L186) · `التالي` [layout_direction_story.rs:190](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L190)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [layout_direction_story.rs:125](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L125)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### LiveRegion

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L108) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/live_region_story.rs#L46) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L7).

Catalog outcome. Press Save and then Fail Save. Observe each message once and check that each focused trigger stays in place.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Polite** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [live_region_story.rs:64](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/live_region_story.rs#L64-L80)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Save` [live_region_story.rs:72](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/live_region_story.rs#L72)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [live_region_story.rs:72](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/live_region_story.rs#L72)
- [ ] **Assertive** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [live_region_story.rs:83](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/live_region_story.rs#L83-L98)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Fail Save` [live_region_story.rs:91](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/live_region_story.rs#L91)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [live_region_story.rs:91](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/live_region_story.rs#L91)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### ThemeColors

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L145) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L704) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L8).

Catalog outcome. Preview a different theme. Check its sample colors and the current shell theme. Apply it and check the shell update.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

Directly composed examples and controls.

- [ ] **Reference behavior.** The theme builds color families and palette groups from data. Exercise the applicable controls and assert the described result. [color_theme_story.rs:572](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L572)
- [ ] **Reference behavior.** Set Theme gets its choices from the theme registry. Options show inherited colors and expand all groups. Exercise the applicable controls and assert the described result. [color_theme_story.rs:736](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L736)
- [ ] **Theme color families.** Open this generated group and verify swatch names and readable values. [color_theme_story.rs:572](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L572)
- [ ] **Palette groups.** Open this generated group and verify swatch names and readable values. [color_theme_story.rs:572](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L572)
- [ ] **Set Theme.** Select a registry theme and verify the swatches and UI update. [color_theme_story.rs:736](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L736)
- [ ] **Inherited Colors.** Toggle this option and verify the displayed groups. [color_theme_story.rs:788](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L788)
- [ ] **Expand All.** Toggle this option and verify the displayed groups. [color_theme_story.rs:788](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L788)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 9 candidate sites. [color_theme_story.rs:403](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L403)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

## Story routes

- [ ] **focused-command.** Change the language while File has focus. Keep focus on the same command and show its translated name. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/language.rs#L131)
- [ ] **missing-command.** Choose a language with a missing command translation. Use the fallback label and keep the command usable. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/language.rs#L136)
- [ ] **updated-list.** Apply the file update, then change language. Keep the new list and translate commands. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/language.rs#L141)
- [ ] **concurrent-list.** Overlap the file update and language change in each arrival order. Keep the newest files and the focused command. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/language.rs#L146)
- [ ] **photo-order.** Change language and photo count. Read the number and noun in the correct locale order. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/language.rs#L151)
- [ ] **private-name.** Change language with a personal file name present. Keep its original value and translate only application text. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/language.rs#L156)
- [ ] **missing-counter.** Choose the unsupported counter translation. Show the fallback phrase with the correct count. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/language.rs#L161)

- [ ] For each route, open its card, run its outcome, and use Back. Check the retained filter, scroll, and focus in both modes.
