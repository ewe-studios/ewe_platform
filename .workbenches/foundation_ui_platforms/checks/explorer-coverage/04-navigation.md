[Coverage index](README.md)

# 04 Return to my workspace

[Story](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/STORY.md) · [Catalog outcomes](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/catalog.md) · [Approved layouts](../../design/component-explorer.md)

[Feature 01-outcome](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/features/01-outcome.md) · [Plan 01-outcome-explorer](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md) · [Plan 01-outcome-gallery](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-gallery.md) · [Plan 01-outcome](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome.md)

The [Sample route migration](../explorer-test-migration/sample-routes.md) maps current evidence.
The original evidence is in the [family headless checks](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L40). Match each assertion to a row before closing it.

## Panels

[Accordion](#accordion) · [Breadcrumb](#breadcrumb) · [Collapsible](#collapsible) · [Dock](#dock) · [GridLayout](#gridlayout) · [GroupBox](#groupbox) · [Resizable](#resizable) · [Separator](#separator) · [Shell](#shell) · [Sidebar](#sidebar) · [StatusBar](#statusbar) · [Tabs](#tabs) · [Welcome](#welcome) · [RevealTabFocus](#revealtabfocus)

### Accordion

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L68) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L141) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L38).

Catalog outcome. Open the rich item → its switch is reachable. Activate the disabled item → its content stays closed.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [accordion_story.rs:192](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L192-L257)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `bordered(self.bordered)`. [accordion_story.rs:197](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L197)
    - `with_size(self.size)`. [accordion_story.rs:198](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L198)
    - `disabled(self.disabled)`. [accordion_story.rs:199](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L199)
    - `multiple(self.multiple)`. [accordion_story.rs:200](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L200)
    - `icon(IconName::Info)`. [accordion_story.rs:203](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L203)
    - `icon(IconName::Inbox)`. [accordion_story.rs:213](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L213)
    - `icon(IconName::Moon)`. [accordion_story.rs:238](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L238)
    - `disabled(true)`. [accordion_story.rs:248](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L248)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Is it accessible?` [accordion_story.rs:204](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L204) · `Can it hold any content?` [accordion_story.rs:214](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L214) · `Switch` [accordion_story.rs:227](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L227) · `Or a Checkbox` [accordion_story.rs:231](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L231) · `Is it animated?` [accordion_story.rs:239](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L239) · `Disabled item` [accordion_story.rs:247](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L247)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (4) [accordion_story.rs:201](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L201) · option-or-generator (3) [accordion_story.rs:203](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L203)
- [ ] **Custom style** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [accordion_story.rs:260](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L260-L315)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius_lg * 2.)`. [accordion_story.rs:265](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L265)
    - `multiple(self.multiple)`. [accordion_story.rs:271](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L271)
    - `disabled(self.disabled)`. [accordion_story.rs:272](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L272)
    - `outline()`. [accordion_story.rs:278](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L278)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (3) [accordion_story.rs:273](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L273)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 1 candidate sites. [accordion_story.rs:51](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L51)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Breadcrumb

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L74) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/breadcrumb_story.rs#L51) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L39).

Compare the [two Kit paths](../../stories/53-breadcrumb/checks/04-acceptance/visuals.md) before selection.
Default reads Home, Documents and Projects. Interactive adds Current.
Only Interactive Documents, Projects and Current update the report. Home leaves the last report unchanged.
Reject an initial report, a Reset button or a path that ends in Report.
Use the [interaction cases](../../stories/53-breadcrumb/checks/04-acceptance/gallery.feature).

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [breadcrumb_story.rs:56](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/breadcrumb_story.rs#L56-L64)
- [ ] **Interactive** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [breadcrumb_story.rs:67](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/breadcrumb_story.rs#L67-L99)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [breadcrumb_story.rs:96](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/breadcrumb_story.rs#L96)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [breadcrumb_story.rs:77](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/breadcrumb_story.rs#L77)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Collapsible

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L82) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L585) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L40).

Catalog outcome. Expand a nested row → its parent stays open. Close the parent → nested controls become unavailable.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Basic** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [collapsible_story.rs:205](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L205-L249)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `ghost()`. [collapsible_story.rs:223](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L223)
    - `xsmall()`. [collapsible_story.rs:224](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L224)
    - `icon(IconName::ChevronsUpDown)`. [collapsible_story.rs:225](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L225)
    - `small()`. [collapsible_story.rs:235](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L235)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [collapsible_story.rs:240](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L240)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [collapsible_story.rs:227](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L227)
- [ ] **Row trigger** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [collapsible_story.rs:256](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L256-L278)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [collapsible_story.rs:261](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L261)
- [ ] **Bottom trigger** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [collapsible_story.rs:286](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L286-L364)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (3 sites). [collapsible_story.rs:296](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L296)
    - `xsmall()` (2 sites). [collapsible_story.rs:305](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L305)
    - `rounded(cx.theme().radius_full())`. [collapsible_story.rs:353](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L353)
    - `icon(if open { IconName::ChevronUp } else { IconName::ChevronDown })`. [collapsible_story.rs:355](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L355)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Billing` [collapsible_story.rs:305](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L305)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [collapsible_story.rs:298](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L298) · option-or-generator (1) [collapsible_story.rs:328](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L328)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [collapsible_story.rs:361](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L361)
- [ ] **Settings** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [collapsible_story.rs:371](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L371-L419)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [collapsible_story.rs:382](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L382)
    - `icon(chevron(self.is_open(SETTINGS), cx))`. [collapsible_story.rs:385](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L385)
    - `rounded(cx.theme().radius_lg)`. [collapsible_story.rs:392](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L392)
    - `checked(self.checked.contains(key))`. [collapsible_story.rs:404](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L404)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Notification settings` [collapsible_story.rs:386](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L386)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (2) [collapsible_story.rs:395](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L395) · dynamic-label-or-id (1) [collapsible_story.rs:403](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L403)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [collapsible_story.rs:387](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L387)
- [ ] **Row actions** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [collapsible_story.rs:427](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L427-L495)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [collapsible_story.rs:432](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L432)
    - `ghost()` (2 sites). [collapsible_story.rs:450](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L450)
    - `xsmall()` (3 sites). [collapsible_story.rs:451](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L451)
    - `icon(IconName::Plus)`. [collapsible_story.rs:452](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L452)
    - `rounded(radius)` (2 sites). [collapsible_story.rs:466](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L466)
    - `icon(IconName::Ellipsis)`. [collapsible_story.rs:490](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L490)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [collapsible_story.rs:456](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L456)
- [ ] **Nested** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [collapsible_story.rs:500](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L500-L533)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [collapsible_story.rs:505](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L505)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - literal-data-list (1) [collapsible_story.rs:523](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L523) · option-or-generator (1) [collapsible_story.rs:524](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L524)
- [ ] **Profile** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [collapsible_story.rs:540](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L540-L575)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [collapsible_story.rs:545](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L545)
    - `xsmall()` (2 sites). [collapsible_story.rs:558](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L558)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [collapsible_story.rs:563](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L563)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 8 candidate sites. [collapsible_story.rs:163](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/collapsible_story.rs#L163)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Dock

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L91) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L217) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L41).

Catalog outcome. Drag Explorer to an edge → it moves to a split. Collapse and reopen the bottom dock → its tabs return.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

Directly composed examples and controls.

- [ ] **Reference behavior.** Seven sample panes are Explorer, Search, Outline, Editor, Preview, Terminal, and Problems. Exercise the applicable controls and assert the described result. [dock_story.rs:37](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L37)
- [ ] **Reference behavior.** The sample dock demonstrates grouped and split tabs, drag and drop, resizing, closing, and side dock collapse. Exercise the applicable controls and assert the described result. [dock_story.rs:128](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L128)
- [ ] **Reference behavior.** The toolbar saves and restores layouts. Options control style, locks, close buttons, the collapsed bar, divider lines, and dock visibility. Exercise the applicable controls and assert the described result. [dock_story.rs:232](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L232)
- [ ] **Explorer.** Open this pane. Check the title, group, and close policy. [dock_story.rs:37](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L37)
- [ ] **Search.** Open this pane. Check the title, group, and close policy. [dock_story.rs:37](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L37)
- [ ] **Outline.** Open this pane. Check the title, group, and close policy. [dock_story.rs:37](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L37)
- [ ] **Editor.** Open this pane. Check the title, group, and close policy. [dock_story.rs:37](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L37)
- [ ] **Preview.** Open this pane. Check the title, group, and close policy. [dock_story.rs:37](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L37)
- [ ] **Terminal.** Open this pane. Check the title, group, and close policy. [dock_story.rs:37](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L37)
- [ ] **Problems.** Open this pane. Check the title, group, and close policy. [dock_story.rs:37](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L37)
- [ ] **Save layout.** Exercise this operation and verify persisted pane positions and active tabs. [dock_story.rs:232](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L232)
- [ ] **Restore layout.** Exercise this operation and verify persisted pane positions and active tabs. [dock_story.rs:232](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L232)
- [ ] **Automatic panel style.** Change this option and verify resulting layout and interaction. [dock_story.rs:256](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L256)
- [ ] **Tab bar style.** Change this option and verify resulting layout and interaction. [dock_story.rs:256](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L256)
- [ ] **Layout lock.** Change this option and verify resulting layout and interaction. [dock_story.rs:256](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L256)
- [ ] **Tab close buttons.** Change this option and verify resulting layout and interaction. [dock_story.rs:256](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L256)
- [ ] **Collapsed bottom bar.** Change this option and verify resulting layout and interaction. [dock_story.rs:256](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L256)
- [ ] **Divider lines.** Change this option and verify resulting layout and interaction. [dock_story.rs:256](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L256)
- [ ] **Dock visibility.** Change this option and verify resulting layout and interaction. [dock_story.rs:256](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L256)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 6 candidate sites. [dock_story.rs:264](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L264)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### GridLayout

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L97) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/grid_layout_story.rs#L304) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L42).

Catalog outcome. Enable one column → tiles reflow without duplicates. Disable editing → a drag changes no tile.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Dashboard** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [grid_layout_story.rs:312](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/grid_layout_story.rs#L312-L356)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(radius)`. [grid_layout_story.rs:331](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/grid_layout_story.rs#L331)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - helper-call (1) [grid_layout_story.rs:323](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/grid_layout_story.rs#L323) · option-or-generator (2) [grid_layout_story.rs:326](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/grid_layout_story.rs#L326)
- [ ] **Drag Handle** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [grid_layout_story.rs:359](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/grid_layout_story.rs#L359-L385)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(radius)`. [grid_layout_story.rs:369](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/grid_layout_story.rs#L369)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [grid_layout_story.rs:366](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/grid_layout_story.rs#L366)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### GroupBox

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L98) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L67) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L43).

Catalog outcome. Check the Email notifications group → its title and switch names are available. Inspect an untitled group → its child names remain.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [group_box_story.rs:74](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L74-L105)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `checked(self.email_options[0])`. [group_box_story.rs:80](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L80)
    - `checked(self.email_options[1])`. [group_box_story.rs:89](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L89)
    - `checked(self.email_options[2])`. [group_box_story.rs:98](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L98)
    - `primary()`. [group_box_story.rs:104](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L104)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Email notifications` [group_box_story.rs:76](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L76) · `All activity` [group_box_story.rs:79](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L79) · `Product updates` [group_box_story.rs:88](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L88) · `Account activity` [group_box_story.rs:97](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L97) · `Save preferences` [group_box_story.rs:104](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L104)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [group_box_story.rs:81](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L81)
- [ ] **Filled** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [group_box_story.rs:108](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L108-L141)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `checked(self.profile_private)`. [group_box_story.rs:120](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L120)
    - `checked(self.private_contributions)`. [group_box_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L133)
    - `primary()`. [group_box_story.rs:140](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L140)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Contributions & activity` [group_box_story.rs:112](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L112) · `Save` [group_box_story.rs:140](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L140)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [group_box_story.rs:121](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L121)
- [ ] **Outlined** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [group_box_story.rs:144](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L144-L160)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [group_box_story.rs:147](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L147)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Appearance` [group_box_story.rs:148](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L148) · `Light` [group_box_story.rs:151](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L151) · `Dark` [group_box_story.rs:152](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L152) · `System` [group_box_story.rs:153](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L153)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [group_box_story.rs:155](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L155)
- [ ] **Without Title** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [group_box_story.rs:163](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L163-L177)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [group_box_story.rs:164](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L164)
    - `checked(self.compact_private)`. [group_box_story.rs:170](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L170)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [group_box_story.rs:171](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L171)
- [ ] **Custom Style** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [group_box_story.rs:180](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L180-L205)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [group_box_story.rs:182](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L182)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `This is a custom style` [group_box_story.rs:186](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L186)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Resizable

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L123) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L64) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L44).

Catalog outcome. Press Compact left → the left panel shrinks to the requested size within its bounds. Reset → it returns to its original size.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Nested Panels** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [resizable_story.rs:71](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L71-L110)
- [ ] **Growing Panel** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [resizable_story.rs:113](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L113-L134)
- [ ] **Flex Behavior** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [resizable_story.rs:149](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L149-L217)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (2 sites). [resizable_story.rs:160](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L160)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (2) [resizable_story.rs:161](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L161)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [resizable_story.rs:166](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L166)
- [ ] **Programmatic Resize** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [resizable_story.rs:224](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L224-L296)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `small()` (4 sites). [resizable_story.rs:235](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L235)
    - `with_state(&self.programmatic_state)`. [resizable_story.rs:282](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L282)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Compact left → 100` [resizable_story.rs:236](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L236) · `Reset left → 200` [resizable_story.rs:246](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L246) · `Compact right → 80` [resizable_story.rs:256](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L256) · `Reset right → 200` [resizable_story.rs:266](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L266)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [resizable_story.rs:237](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L237)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Separator

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L127) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/separator_story.rs#L42) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L45).

Catalog outcome. Tab through the contextual links → no stop on the separator. Inspect a labelled separator → its text is visible.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Horizontal** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [separator_story.rs:47](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/separator_story.rs#L47-L61)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `With Label` [separator_story.rs:58](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/separator_story.rs#L58) · `Dashed With Label` [separator_story.rs:60](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/separator_story.rs#L60)
- [ ] **Vertical** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [separator_story.rs:64](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/separator_story.rs#L64-L75)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Solid` [separator_story.rs:72](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/separator_story.rs#L72) · `Dashed` [separator_story.rs:74](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/separator_story.rs#L74)
- [ ] **In Context** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [separator_story.rs:78](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/separator_story.rs#L78-L101)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Shell

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L130) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1374) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L46).

Catalog outcome. Choose a feed → one feed panel becomes active. Re-select a feed → the view count stays stable.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Rust** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [shell_story.rs:1395](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1395-L1402)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [shell_story.rs:1396](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1396)
- [ ] **JavaScript · gpui-shell** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [shell_story.rs:1407](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1407-L1427)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `xsmall()`. [shell_story.rs:1418](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1418)
    - `outline()`. [shell_story.rs:1419](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1419)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Reload script` [shell_story.rs:1420](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1420)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [shell_story.rs:1408](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1408)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [shell_story.rs:1421](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1421)
- [ ] **Render frequency** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [shell_story.rs:1432](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1432-L1462)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (2) [shell_story.rs:1442](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1442) · option-or-generator (1) [shell_story.rs:1458](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1458)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [shell_story.rs:1453](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1453)
- [ ] **Native motion · gpui-shell** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [shell_story.rs:1465](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1465-L1480)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `xsmall()`. [shell_story.rs:1472](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1472)
    - `outline()`. [shell_story.rs:1473](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1473)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Reload motion` [shell_story.rs:1474](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1474)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [shell_story.rs:1470](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1470)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [shell_story.rs:1475](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1475)
- [ ] **Where the boundary is** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [shell_story.rs:1483](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1483-L1509)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 1 candidate sites. [shell_story.rs:1316](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1316)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Sidebar

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L133) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L433) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L47).

Catalog outcome. Select a nested item → breadcrumb updates. Collapse and reopen → the same route stays active.

**Desktop behavior, 15 December 2026.** All eight [Sidebar tests](https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs) pass on macOS in local and signed server modes.
The shared runner records seven passes in `reference-followup-sidebar-popover-focused.log`.
The project check passes after the fix in `reference-followup-datatable-expanded-verification.log`.
The focused repeat passes all eight tests together in 108.11 seconds. See `reference-followup-fresh-sidebar.log`, lines 3 to 222.
See the [test results](../desktop-sidebar-review/progress.md) and [findings](../desktop-sidebar-review/learnings.md).
The [migration record](../explorer-test-migration/sidebar.md) maps these checks to shared examples and desktop integration.

- The disclosure control expands a group independently of selection until the user enables click to open.
- Context commands preserve the current route.
- Dynamic children and the notification switch keep independent states.
- The selected nested route survives collapse, preview and return.
- The active route stays reachable across placement and mode changes at both tested widths.
- Platform routes respond to selection. Locked controls reject activation.
- The workspace shows its summary and lets the user select a company.
- The project prompt rejects an empty name. Create adds one named route. Reset removes it.

Keep the [finish rule](README.md#finish-rule) open for light and dark captures at both widths.

Directly composed examples and controls.

- [ ] **Reference behavior.** Options choose Icon, Offcanvas, or Fixed mode, right-side placement, click to open, and dynamic children. Exercise the applicable controls and assert the described result. [sidebar_story.rs:108](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- [ ] **Reference behavior.** The page includes data cards, menu items, nested submenus, a switch, and a new project prompt. Exercise the applicable controls and assert the described result. [sidebar_story.rs:151](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L151)
- [ ] **Icon mode.** Change this option and verify reachability and selected route. [sidebar_story.rs:108](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- [ ] **Offcanvas mode.** Change this option and verify reachability and selected route. [sidebar_story.rs:108](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- [ ] **Fixed mode.** Change this option and verify reachability and selected route. [sidebar_story.rs:108](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- [ ] **Right side.** Change this option and verify reachability and selected route. [sidebar_story.rs:108](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- [ ] **Click to open.** Change this option and verify reachability and selected route. [sidebar_story.rs:108](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- [ ] **Dynamic children.** Change this option and verify reachability and selected route. [sidebar_story.rs:108](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- [ ] **Primary items.** Operate this item and verify the local route, value, or created entry. [sidebar_story.rs:550](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L550)
- [ ] **Nested items.** Operate this item and verify the local route, value, or created entry. [sidebar_story.rs:550](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L550)
- [ ] **Dynamic children.** Operate this item and verify the local route, value, or created entry. [sidebar_story.rs:550](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L550)
- [ ] **Nested switch.** Operate this item and verify the local route, value, or created entry. [sidebar_story.rs:550](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L550)
- [ ] **New project.** Operate this item and verify the local route, value, or created entry. [sidebar_story.rs:550](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L550)

- [x] **Panel-level source audit.** The [heading and options](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L75-L147) use the active group and six settings.
- [x] The [cards and activity list](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L149-L251) each contain three records.
- [x] The [generated routes](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L265-L404) include four groups, fourteen children and three project rows. Quantum and Travel are disabled.
- [x] The [company menu](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L492-L544) lists three companies. The expanded header and footer contain text.
- [x] The [first parent and first children](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L550-L600) expose context actions. The first children share one switch value.
- [x] The [project group](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L605-L660) adds two optional children. The bell and settings symbols have no separate actions.
- [x] The [breadcrumb](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L674-L710) has Home and parent actions. Fixed mode omits the collapse control.
- [ ] Compare the header, footer, badge, context link, icons and active heading at both widths. Verify the About link destination separately.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### StatusBar

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L138) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L58) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L48).

Catalog outcome. Add both end slots → center text moves to the middle. Remove one slot → it follows the documented alignment.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Editor** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [status_bar_story.rs:65](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L65-L142)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `ghost()` (4 sites). [status_bar_story.rs:75](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L75)
    - `xsmall()` (6 sites). [status_bar_story.rs:76](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L76)
    - `icon(IconName::Github)`. [status_bar_story.rs:77](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L77)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `main` [status_bar_story.rs:78](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L78) · `Ln 12, Col 34` [status_bar_story.rs:116](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L116) · `UTF-8` [status_bar_story.rs:127](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L127) · `Rust` [status_bar_story.rs:136](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L136)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [status_bar_story.rs:80](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L80)
- [ ] **Application** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [status_bar_story.rs:145](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L145-L178)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `xsmall()` (2 sites). [status_bar_story.rs:155](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L155)
    - `ghost()`. [status_bar_story.rs:168](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L168)
    - `icon(IconName::Bell)`. [status_bar_story.rs:170](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L170)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `3` [status_bar_story.rs:171](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L171)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [status_bar_story.rs:173](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L173)
- [ ] **Alignment** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [status_bar_story.rs:182](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L182-L207)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Tabs

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L142) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L154) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L49).

Catalog outcome. With More enabled, narrow the strip and select an overflow item → one selection. Try Profile → no selection.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Tabs** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tabs_story.rs:208](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L208-L255)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [tabs_story.rs:211](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L211)
    - `ghost()` (4 sites). [tabs_story.rs:225](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L225)
    - `xsmall()` (4 sites). [tabs_story.rs:226](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L226)
    - `icon(IconName::ArrowLeft)`. [tabs_story.rs:227](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L227)
    - `icon(IconName::ArrowRight)`. [tabs_story.rs:233](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L233)
    - `disabled(true)`. [tabs_story.rs:237](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L237)
    - `icon(IconName::Inbox)`. [tabs_story.rs:247](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L247)
    - `icon(IconName::Ellipsis)`. [tabs_story.rs:252](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L252)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Account` [tabs_story.rs:236](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L236) · `Profile` [tabs_story.rs:237](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L237) · `Documents` [tabs_story.rs:238](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L238) · `Mail` [tabs_story.rs:239](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L239) · `Appearance` [tabs_story.rs:240](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L240) · `Settings` [tabs_story.rs:241](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L241) · `About` [tabs_story.rs:242](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L242) · `License` [tabs_story.rs:243](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L243)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [tabs_story.rs:212](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L212) · option-or-generator (1) [tabs_story.rs:213](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L213) · computed configuration (2) [tabs_story.rs:220](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L220)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [tabs_story.rs:215](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L215)
- [ ] **Underline Tabs** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tabs_story.rs:258](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L258-L277)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [tabs_story.rs:262](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L262)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [tabs_story.rs:263](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L263) · option-or-generator (1) [tabs_story.rs:264](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L264)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [tabs_story.rs:266](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L266)
- [ ] **Pill Tabs** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tabs_story.rs:280](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L280-L299)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [tabs_story.rs:284](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L284)
    - `disabled(true)`. [tabs_story.rs:292](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L292)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Account` [tabs_story.rs:291](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L291) · `Profile` [tabs_story.rs:292](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L292) · `Documents & Files` [tabs_story.rs:293](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L293) · `Mail` [tabs_story.rs:294](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L294) · `Appearance` [tabs_story.rs:295](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L295) · `Settings` [tabs_story.rs:296](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L296) · `About` [tabs_story.rs:297](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L297) · `License` [tabs_story.rs:298](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L298)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [tabs_story.rs:285](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L285) · option-or-generator (1) [tabs_story.rs:286](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L286)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [tabs_story.rs:288](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L288)
- [ ] **Outline Tabs** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tabs_story.rs:302](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L302-L321)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [tabs_story.rs:305](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L305)
    - `with_size(self.size)`. [tabs_story.rs:306](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L306)
    - `disabled(true)`. [tabs_story.rs:314](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L314)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Account` [tabs_story.rs:313](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L313) · `Profile` [tabs_story.rs:314](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L314) · `Documents & Files` [tabs_story.rs:315](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L315) · `Mail` [tabs_story.rs:316](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L316) · `Appearance` [tabs_story.rs:317](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L317) · `Settings` [tabs_story.rs:318](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L318) · `About` [tabs_story.rs:319](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L319) · `License` [tabs_story.rs:320](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L320)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [tabs_story.rs:307](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L307) · option-or-generator (1) [tabs_story.rs:308](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L308)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [tabs_story.rs:310](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L310)
- [ ] **Segmented Tabs** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tabs_story.rs:324](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L324-L339)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [tabs_story.rs:328](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L328)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [tabs_story.rs:329](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L329) · option-or-generator (1) [tabs_story.rs:330](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L330) · literal-data-list (1) [tabs_story.rs:338](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L338)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [tabs_story.rs:332](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L332)
- [ ] **Folder Tabs** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tabs_story.rs:342](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L342-L390)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius_lg)`. [tabs_story.rs:347](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L347)
    - `with_size(self.size)`. [tabs_story.rs:353](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L353)
    - `ghost()` (2 sites). [tabs_story.rs:375](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L375)
    - `xsmall()` (2 sites). [tabs_story.rs:376](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L376)
    - `icon(IconName::Close)`. [tabs_story.rs:377](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L377)
    - `suffix( Button::new("folder-new-tab") .ghost() .xsmall() .mx_1() .icon(IconName::Plus), )`. [tabs_story.rs:381](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L381)
    - `icon(IconName::Plus)`. [tabs_story.rs:386](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L386)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (2) [tabs_story.rs:354](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L354) · option-or-generator (2) [tabs_story.rs:355](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L355) · literal-data-list (1) [tabs_story.rs:361](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L361) · computed configuration (1) [tabs_story.rs:373](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L373)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [tabs_story.rs:357](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L357)
- [ ] **Dynamic Tabs** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tabs_story.rs:393](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L393-L466)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [tabs_story.rs:400](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L400)
    - `with_size(self.size)`. [tabs_story.rs:420](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L420)
    - `prefix(Icon::new(IconName::BookOpen))`. [tabs_story.rs:456](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L456)
    - `ghost()`. [tabs_story.rs:460](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L460)
    - `xsmall()`. [tabs_story.rs:461](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L461)
    - `icon(IconName::Close)`. [tabs_story.rs:462](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L462)
    - `selected(self.dynamic_active_tab_ix == ix)`. [tabs_story.rs:464](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L464)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Add Tab` [tabs_story.rs:404](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L404) · `Remove Last` [tabs_story.rs:409](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L409)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (2) [tabs_story.rs:421](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L421) · dynamic-label-or-id (4) [tabs_story.rs:447](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L447) · computed configuration (1) [tabs_story.rs:458](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L458)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [tabs_story.rs:405](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L405)
- [ ] **Filling Space** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [tabs_story.rs:469](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L469-L484)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [tabs_story.rs:476](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L476)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `About` [tabs_story.rs:482](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L482) · `Profile` [tabs_story.rs:483](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L483)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [tabs_story.rs:477](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L477)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [tabs_story.rs:479](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L479)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 2 candidate sites. [tabs_story.rs:180](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L180)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Welcome

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L67) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/welcome_story.rs#L53) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L50).

Catalog outcome. Open Welcome twice → one view shows the introduction. Scroll it → its text remains selectable.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

Directly composed examples and controls.

- [ ] **Reference behavior.** The panel renders the project README as Markdown. Exercise the applicable controls and assert the described result. [welcome_story.rs:53](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/welcome_story.rs#L53)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 1 candidate sites. [welcome_story.rs:59](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/welcome_story.rs#L59)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### RevealTabFocus

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L124) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/reveal_tab_focus_story.rs#L65) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L51) · [Approved source map](../../source-map.md#explorer-reference-update).

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Nested scroll areas** (Needs audit). Tab forward and backward through all 14 fields. Follow focus through nested viewports and keep each field visible. [reveal_tab_focus_story.rs:67](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/reveal_tab_focus_story.rs#L67-L101)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius)`. [reveal_tab_focus_story.rs:88](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/reveal_tab_focus_story.rs#L88)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (3) [reveal_tab_focus_story.rs:80](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/reveal_tab_focus_story.rs#L80)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 2 candidate sites. [reveal_tab_focus_story.rs:36](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/reveal_tab_focus_story.rs#L36)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

## Story routes

- [ ] **workspace-return.** Switch away from a focused workspace view and return. Restore its tab, scroll position, and focus. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/workspace.rs#L120)
- [ ] **workspace-overflow.** Select the same logical tab from overflow. Keep one view and return focus to the remembered item. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/workspace.rs#L127)
- [ ] **workspace-narrow.** Narrow the window with an active tab. Keep the spoken and visible selection through overflow and widening. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/workspace.rs#L134)

- [ ] For each route, open its card, run its outcome, and use Back. Check the retained filter, scroll, and focus in both modes.
