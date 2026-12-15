[Coverage index](README.md)

# 06 Browse visual information

[Story](../../stories/06-understand/STORY.md) · [Catalog outcomes](../../stories/06-understand/catalog.md) · [Approved layouts](../../design/component-explorer.md)

[Feature 01-outcome](../../stories/06-understand/features/01-outcome.md) · [Plan 01-outcome](../../stories/06-understand/plans/01-outcome.md)

Existing evidence is available in the [family headless checks](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L59). Match each assertion to a row before closing it.

## Panels

[Avatar](#avatar) · [Badge](#badge) · [Carousel](#carousel) · [Chart](#chart) · [DescriptionList](#descriptionlist) · [Icon](#icon) · [Image](#image) · [Marker](#marker) · [Tag](#tag)

### Avatar

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L72) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L70) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L60).

Catalog outcome. Remove the image and see JL. Enable ellipsis on the over-limit group and see it.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Image** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [avatar_story.rs:80](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L80-L89)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (2 sites). [avatar_story.rs:87](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L87)
- [ ] **Fallback** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [avatar_story.rs:92](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L92-L101)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (3 sites). [avatar_story.rs:95](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L95)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [avatar_story.rs:99](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L99)
- [ ] **Group** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [avatar_story.rs:104](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L104-L121)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (2 sites). [avatar_story.rs:112](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L112)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (2) [avatar_story.rs:113](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L113)
- [ ] **Custom shape** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [avatar_story.rs:124](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L124-L131)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(px(100.))`. [avatar_story.rs:129](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L129)
    - `rounded(px(20.))`. [avatar_story.rs:130](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L130)
- [ ] **Custom style** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [avatar_story.rs:134](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L134-L143)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(px(100.))`. [avatar_story.rs:139](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L139)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 1 candidate sites. [avatar_story.rs:14](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L14)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Badge

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L73) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L54) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L61).

Catalog outcome. Compare counts 3 and 103. Verify the second caps and the dot has no visible number.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Icon** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [badge_story.rs:64](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L64-L77)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (4 sites). [badge_story.rs:68](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L68)
- [ ] **Count** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [badge_story.rs:80](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L80-L95)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (4 sites). [badge_story.rs:83](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L83)
- [ ] **Badge icon** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [badge_story.rs:98](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L98-L121)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (4 sites). [badge_story.rs:102](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L102)
    - `icon(IconName::Check)`. [badge_story.rs:103](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L103)
    - `icon(IconName::Star)`. [badge_story.rs:114](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L114)
- [ ] **Dot** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [badge_story.rs:124](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L124-L130)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (2 sites). [badge_story.rs:125](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L125)
- [ ] **Color** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [badge_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L133-L157)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (4 sites). [badge_story.rs:137](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L137)
- [ ] **Nested** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [badge_story.rs:160](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L160-L218)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (12 sites). [badge_story.rs:163](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L163)
    - `large()` (3 sites). [badge_story.rs:163](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L163)
    - `icon(IconName::Check)`. [badge_story.rs:166](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L166)
    - `icon(IconName::Star)`. [badge_story.rs:184](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L184)
    - `icon(IconName::Asterisk)`. [badge_story.rs:199](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L199)
    - `icon(IconName::Sun)`. [badge_story.rs:210](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L210)
    - `small()`. [badge_story.rs:213](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L213)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Carousel

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L78) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L151) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L62).

Catalog outcome. Press Right or Next on item one and see item two. Press Previous and see item one.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Basic** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [carousel_story.rs:162](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L162-L190)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (3 sites). [carousel_story.rs:179](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L179)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [carousel_story.rs:181](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L181)
- [ ] **Custom controls** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [carousel_story.rs:193](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L193-L224)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (2 sites). [carousel_story.rs:214](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L214)
- [ ] **Multiple items** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [carousel_story.rs:227](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L227-L252)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (2 sites). [carousel_story.rs:250](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L250)
- [ ] **Vertical** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [carousel_story.rs:255](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L255-L278)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (2 sites). [carousel_story.rs:276](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L276)
- [ ] **Looping** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [carousel_story.rs:281](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L281-L300)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (2 sites). [carousel_story.rs:298](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L298)
- [ ] **Controlled** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [carousel_story.rs:303](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L303-L351)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (2 sites). [carousel_story.rs:320](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L320)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Go to first` [carousel_story.rs:329](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L329) · `Go to last` [carousel_story.rs:341](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L341)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [carousel_story.rs:330](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs#L330)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Chart

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L79) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1668) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L63).

Catalog outcome. Compare bar signs and radar series. Update one series and verify the corresponding summary changes.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

Directly composed examples and controls.

- [ ] **Chart group 1.** Verify group order and scroll to its cards. [chart_story.rs:1606](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1606)
  - [ ] `AreaStacked`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1606](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1606)
- [ ] **Chart group 2.** Verify group order and scroll to its cards. [chart_story.rs:1607](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1607)
  - [ ] `Pie`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1607](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1607)
  - [ ] `PieDonut`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1607](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1607)
  - [ ] `PiePadAngle`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1607](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1607)
  - [ ] `PieLabel`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1607](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1607)
- [ ] **Chart group 3.** Verify group order and scroll to its cards. [chart_story.rs:1608](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1608)
  - [ ] `Radar`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1608](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1608)
  - [ ] `RadarMultiple`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1608](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1608)
  - [ ] `RadarDots`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1608](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1608)
  - [ ] `RadarLinesOnly`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1608](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1608)
- [ ] **Chart group 4.** Verify group order and scroll to its cards. [chart_story.rs:1609](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609)
  - [ ] `Bar`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1609](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609)
  - [ ] `BarMixed`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1609](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609)
  - [ ] `BarStacked`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1609](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609)
  - [ ] `BarRounded`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1609](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609)
  - [ ] `BarBottomAligned`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1609](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609)
  - [ ] `BarTopAligned`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1609](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609)
  - [ ] `BarLeftAligned`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1609](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609)
  - [ ] `BarRightAligned`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1609](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609)
  - [ ] `BarNegative`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1609](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609)
  - [ ] `BarGradientBottom`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1609](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609)
  - [ ] `BarGradientTop`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1609](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609)
  - [ ] `BarGradientLeft`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1609](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609)
  - [ ] `BarGradientRight`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1609](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609)
  - [ ] `BarGradientPerBar`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1609](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609)
  - [ ] `BarGradientDiagonal`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1609](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609)
- [ ] **Chart group 5.** Verify group order and scroll to its cards. [chart_story.rs:1626](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1626)
  - [ ] `Line`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1626](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1626)
  - [ ] `LineLinear`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1626](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1626)
  - [ ] `LineStepAfter`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1626](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1626)
  - [ ] `LineDots`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1626](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1626)
- [ ] **Chart group 6.** Verify group order and scroll to its cards. [chart_story.rs:1627](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1627)
  - [ ] `Area`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1627](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1627)
  - [ ] `AreaLinear`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1627](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1627)
  - [ ] `AreaGradient`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1627](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1627)
  - [ ] `AreaInProgress`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1627](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1627)
- [ ] **Chart group 7.** Verify group order and scroll to its cards. [chart_story.rs:1628](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1628)
  - [ ] `Candlestick`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1628](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1628)
  - [ ] `CandlestickNarrow`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1628](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1628)
  - [ ] `CandlestickWide`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1628](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1628)
  - [ ] `CandlestickTickMargin`. Check geometry, labels, guides, and enabled datum interaction. [chart_story.rs:1628](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1628)
- [ ] **Chart group 8.** Verify group order and scroll to its cards. [chart_story.rs:1634](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1634)
  - [ ] 2025 Annual (FY 2025). Load the matching fixture and verify the nodes, flows, and guide content. [tsla-income-statement.json:5](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/fixtures/tsla-income-statement.json#L5)
  - [ ] 2024 Annual (FY 2024). Load the matching fixture and verify the nodes, flows, and guide content. [tsla-income-statement.json:179](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/fixtures/tsla-income-statement.json#L179)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 75 candidate sites. [chart_story.rs:520](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L520)
  - 2 candidate sites. [stacked_bar_chart.rs:34](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/stacked_bar_chart.rs#L34)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### DescriptionList

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L88) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L107) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L64).

Catalog outcome. Toggle Vertical and Bordered. Check the same pairs and separator remain in order.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

Directly composed examples and controls.

- [ ] **Reference behavior.** The toolbar changes size, vertical layout, and borders. Exercise the applicable controls and assert the described result. [description_list_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L133)
- [ ] **Reference behavior.** The list uses three columns with data-driven Markdown labels, values, spans, and separators. Exercise the applicable controls and assert the described result. [description_list_story.rs:146](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L146)
- [ ] **Vertical layout.** Apply this option and compare layout and accessible label/value order. [description_list_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L133)
- [ ] **Bordered layout.** Apply this option and compare layout and accessible label/value order. [description_list_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L133)
- [ ] **Size change.** Apply this option and compare layout and accessible label/value order. [description_list_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L133)
- [ ] **Markdown labels.** Verify this data-driven entry renders in the correct place. [description_list_story.rs:146](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L146)
- [ ] **Markdown values.** Verify this data-driven entry renders in the correct place. [description_list_story.rs:146](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L146)
- [ ] **Column spans.** Verify this data-driven entry renders in the correct place. [description_list_story.rs:146](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L146)
- [ ] **Separators.** Verify this data-driven entry renders in the correct place. [description_list_story.rs:146](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/description_list_story.rs#L146)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Icon

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L100) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L78) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L65).

Catalog outcome. Supply the inline search glyph and verify its rendering. Check the Search action remains named when the glyph changes.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **SVG bytes** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [icon_story.rs:85](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L85-L144)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `small()`. [icon_story.rs:96](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L96)
    - `large()`. [icon_story.rs:100](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L100)
    - `icon(Search)` (3 sites). [icon_story.rs:105](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L105)
    - `loading(true)`. [icon_story.rs:116](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L116)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Search` [icon_story.rs:106](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L106) · `Searching` [icon_story.rs:117](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L117) · `Actions` [icon_story.rs:121](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L121)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [icon_story.rs:123](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L123)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [icon_story.rs:107](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L107)
- [ ] **Cloning and views** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [icon_story.rs:147](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L147-L156)
- [ ] **Icons** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [icon_story.rs:159](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L159-L169)
- [ ] **Color** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [icon_story.rs:172](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L172-L184)
- [ ] **Icon Buttons** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [icon_story.rs:187](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L187-L220)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `icon( Icon::new(IconName::Heart) .text_color(neutral_500()) .size_6(), )`. [icon_story.rs:195](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L195)
    - `with_variant(ButtonVariant::Ghost)` (3 sites). [icon_story.rs:200](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L200)
    - `icon( Icon::new(IconName::HeartOff) .text_color(cx.theme().red) .size_6(), )`. [icon_story.rs:204](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L204)
    - `icon( Icon::new(IconName::Heart) .text_color(cx.theme().green) .size_6(), )`. [icon_story.rs:213](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L213)
- [ ] **Custom Size** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [icon_story.rs:223](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L223-L233)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [icon_story.rs:228](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L228)
    - `small()`. [icon_story.rs:230](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L230)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `10` [icon_story.rs:232](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L232)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 3 candidate sites. [icon_story.rs:16](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/icon_story.rs#L16)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Image

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L101) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/image_story.rs#L48) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L66).

Catalog outcome. Fail image two and read its description. Choose Next and see image three, then return to image one.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Remote SVG** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [image_story.rs:51](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/image_story.rs#L51-L68)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius_lg)`. [image_story.rs:61](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/image_story.rs#L61)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Marker

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L110) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L56) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L67).

Catalog outcome. Compare loading and idle markers and verify the busy label stays readable.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Variants** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [marker_story.rs:61](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L61-L78)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(MarkerVariant::Separator)`. [marker_story.rs:71](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L71)
    - `with_variant(MarkerVariant::Border)`. [marker_story.rs:76](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L76)
- [ ] **Alignment** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [marker_story.rs:81](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L81-L118)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `icon(MarkerIcon::new().child(Icon::new(IconName::Info)))`. [marker_story.rs:92](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L92)
    - `small()`. [marker_story.rs:106](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L106)
    - `with_variant(MarkerVariant::Separator)`. [marker_story.rs:115](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L115)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Retry` [marker_story.rs:106](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L106)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [marker_story.rs:106](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L106)
- [ ] **Status** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [marker_story.rs:121](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L121-L149)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `icon(MarkerIcon::new().child(Icon::new(IconName::CircleCheck)))`. [marker_story.rs:131](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L131)
    - `icon(MarkerIcon::new().child(Spinner::new().xsmall()))`. [marker_story.rs:136](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L136)
    - `xsmall()`. [marker_story.rs:136](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L136)
    - `icon(MarkerIcon::new().child(Icon::new(IconName::Bell)))`. [marker_story.rs:141](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L141)
    - `icon(MarkerIcon::new().child(Icon::new(IconName::Info)))`. [marker_story.rs:147](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L147)
- [ ] **With icon** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [marker_story.rs:152](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L152-L169)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `icon(MarkerIcon::new().child(Icon::new(IconName::Info)))`. [marker_story.rs:159](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L159)
    - `icon(MarkerIcon::new().child(Icon::new(IconName::Star)))`. [marker_story.rs:164](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L164)
- [ ] **Loading styles** (Needs audit). Run the initial, intermediate, and final states. Check the visible result and announcements or reduced motion where used. [marker_story.rs:172](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L172-L214)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `loading(true)` (4 sites). [marker_story.rs:179](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L179)
    - `with_loading_style(MarkerLoadingStyle::Spinner)`. [marker_story.rs:180](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L180)
    - `with_loading_style(MarkerLoadingStyle::Shimmer)` (3 sites). [marker_story.rs:186](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L186)
    - `icon(MarkerIcon::new().child(Icon::new(IconName::Info)))`. [marker_story.rs:193](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L193)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - computed configuration (1) [marker_story.rs:200](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L200)
- [ ] **Shimmer settings** (Needs audit). Run the initial, intermediate, and final states. Check the visible result and announcements or reduced motion where used. [marker_story.rs:217](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L217-L268)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `loading(true)` (5 sites). [marker_story.rs:226](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L226)
    - `with_loading_style(MarkerLoadingStyle::Shimmer)` (6 sites). [marker_story.rs:227](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L227)
    - `with_shimmer_style( ShimmerStyle::new().duration(Duration::from_millis(900)), )`. [marker_story.rs:228](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L228)
    - `with_shimmer_style(ShimmerStyle::new().spread(0.55))`. [marker_story.rs:237](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L237)
    - `with_shimmer_style(ShimmerStyle::new().reverse(true))`. [marker_story.rs:244](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L244)
    - `with_shimmer_style( ShimmerStyle::new().highlight_color(cx.theme().primary), )`. [marker_story.rs:251](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L251)
    - `with_shimmer_style(ShimmerStyle::new().once(true))`. [marker_story.rs:260](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L260)
    - `loading(false)`. [marker_story.rs:265](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L265)
- [ ] **Separator** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [marker_story.rs:271](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L271-L289)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(MarkerVariant::Separator)` (2 sites). [marker_story.rs:278](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L278)
    - `icon(MarkerIcon::new().child(Icon::new(IconName::Star)))`. [marker_story.rs:287](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L287)
- [ ] **Border** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [marker_story.rs:292](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L292-L310)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_variant(MarkerVariant::Border)` (2 sites). [marker_story.rs:299](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L299)
    - `icon(MarkerIcon::new().child(Icon::new(IconName::Info)))`. [marker_story.rs:300](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L300)
- [ ] **Links and buttons** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [marker_story.rs:313](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L313-L341)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `icon(MarkerIcon::new().child(Icon::new(IconName::Info)))`. [marker_story.rs:322](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L322)
    - `icon(MarkerIcon::new().child(Icon::new(IconName::Star)))`. [marker_story.rs:333](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L333)
    - `ghost()`. [marker_story.rs:337](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L337)
    - `small()`. [marker_story.rs:338](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L338)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Open draft` [marker_story.rs:339](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L339)
- [ ] **Custom style** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [marker_story.rs:344](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L344-L356)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius)`. [marker_story.rs:351](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L351)
    - `icon(MarkerIcon::new().child(Icon::new(IconName::Star)))`. [marker_story.rs:354](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L354)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Tag

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L143) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L48) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L68).

Catalog outcome. Compare filled and outline Danger tags and verify both expose the same text.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tag_story.rs:59](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L59-L73)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (7 sites). [tag_story.rs:62](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L62)
- [ ] **Outline** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tag_story.rs:76](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L76-L106)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (7 sites). [tag_story.rs:79](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L79)
    - `outline()` (7 sites). [tag_story.rs:79](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L79)
- [ ] **Rounded** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tag_story.rs:109](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L109-L148)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (6 sites). [tag_story.rs:114](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L114)
- [ ] **Square** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tag_story.rs:151](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L151-L190)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (6 sites). [tag_story.rs:156](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L156)
    - `rounded(px(0.))` (6 sites). [tag_story.rs:157](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L157)
- [ ] **Colors** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [tag_story.rs:193](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L193-L206)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [tag_story.rs:201](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L201)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [tag_story.rs:199](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L199)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

## Story routes

- [ ] **visual-next-image.** Use the named arrow and keyboard to advance. Match the visible image, caption, and current position. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/visuals.rs#L69)
- [ ] **visual-description.** Read the named image description. Keep the description synchronized with the selected image. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/visuals.rs#L74)
- [ ] **visual-recovery.** Reach an unavailable image. Show the fallback and continue to the next available image. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/visuals.rs#L79)

- [ ] For each route, open its card, run its outcome, and use Back. Check the retained filter, scroll, and focus in both modes.
