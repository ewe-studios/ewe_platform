[Coverage index](README.md)

# 03 Correct a value

[Story](../../stories/03-enter/STORY.md) · [Catalog outcomes](../../stories/03-enter/catalog.md) · [Approved layouts](../../design/component-explorer.md)

[Feature 01-outcome](../../stories/03-enter/features/01-outcome.md) · [Plan 01-outcome](../../stories/03-enter/plans/01-outcome.md)

Existing evidence is available in the [family headless checks](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L315). Match each assertion to a row before closing it.

## Panels

[Calendar](#calendar) · [ColorPicker](#colorpicker) · [DatePicker](#datepicker) · [Form](#form) · [Input](#input) · [InputGroup](#inputgroup) · [NumberInput](#numberinput) · [OtpInput](#otpinput) · [Questionnaire](#questionnaire) · [Rating](#rating) · [Speech](#speech) · [Stepper](#stepper) · [Textarea](#textarea) · [TimeField](#timefield)

### Calendar

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L77) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/calendar_story.rs#L61) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L24).

Catalog outcome. Select a day in the next visible month → it is selected. Click a disabled day → selection stays.

**Verified on 15 December 2026.** The compact Calendar detail shows three independent reference examples above the two-month travel example.
The [signed desktop revision](https://github.com/ewe-studios/ewe_platform/commit/428342b6c0b55fe3a073c70ad04f61d7e0e057c5) passes 67 headless and 44 integration tests on macOS with zero ignored.
The [Calendar record](../explorer-calendar/progress.md#inline-layout) identifies the Local and signed Server results.
The latest [recurring-date test](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L831) also passes the Friday to Monday and Monday to Friday keyboard checks in both modes.

See the [wide light capture](../../design/explorer-review/foundation/1320x1000-light/components/Calendar.png), [narrow light capture](../../design/explorer-review/foundation/640x760-light/components/Calendar.png), [wide dark capture](../../design/explorer-review/foundation/1320x1000-dark/components/Calendar.png), and [narrow dark capture](../../design/explorer-review/foundation/640x760-dark/components/Calendar.png).
The [three-month and disabled-date view](../../design/explorer-review/foundation/1320x1000-light/components/Calendar-scrolled.png) and [end of the narrow page](../../design/explorer-review/foundation/640x760-light/components/Calendar-end.png) show the lower examples.
The capture files are in [signed commit 26a1836ea](https://github.com/ewe-studios/ewe_platform/commit/26a1836ea578c2a58eb937a88e35802fd7984798).

- [x] **Single month** (Verified local evidence). Select a valid date in a standalone one-month calendar. Verify selection, reset, focus and Back. [Passing single-month test](https://github.com/ewe-studios/ewe_platform/blob/428342b6c0b55fe3a073c70ad04f61d7e0e057c5/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L717-L747). [calendar_story.rs:66](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/calendar_story.rs#L66-L69)
- [x] **Multiple months** (Verified local evidence). Reach the third month through horizontal scrolling. Select one date. Verify independent selection, reset and wheel axes. [Passing three-month test](https://github.com/ewe-studios/ewe_platform/blob/428342b6c0b55fe3a073c70ad04f61d7e0e057c5/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L750-L828). [calendar_story.rs:72](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/calendar_story.rs#L72-L80)
  - [x] **Three-month configuration.** The configured count maps to February, March and April. The [layout test](https://github.com/ewe-studios/ewe_platform/blob/428342b6c0b55fe3a073c70ad04f61d7e0e057c5/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L670-L714) checks both viewports.
    - `number_of_months(3)`. [calendar_story.rs:78](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/calendar_story.rs#L78)
- [x] **Disabled dates** (Verified local evidence). Test recurring disabled Sundays, Wednesdays, and Saturdays by pointer and keyboard. Keep the accepted date unchanged. [Passing recurring-date test](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L831). [calendar_story.rs:83](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/calendar_story.rs#L83-L86)
  - [x] Try each configured recurring rule independently. The test rejects all three weekdays in two weeks. Arrow input skips Wednesday and both weekend days. [calendar_story.rs:44](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/calendar_story.rs#L44)

- [ ] **Panel-level audit.** Previous and next month, month selection, and year selection remain open. See [issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435).

- [ ] Verify the matching gallery preview and detail states in Local and signed Server modes. The inline tests verify the detail. Use the [finish rule](README.md#finish-rule).

### ColorPicker

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L83) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/color_picker_story.rs#L72) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L25).

Catalog outcome. Choose a color in each variant → each control shows its selected value. Hover a second color → no commit.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Theme Color** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [color_picker_story.rs:84](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/color_picker_story.rs#L84-L154)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius_lg)` (2 sites). [color_picker_story.rs:92](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/color_picker_story.rs#L92)
    - `with_size(self.size)`. [color_picker_story.rs:114](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/color_picker_story.rs#L114)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [color_picker_story.rs:116](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/color_picker_story.rs#L116)
- [ ] **Color Select** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [color_picker_story.rs:157](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/color_picker_story.rs#L157-L172)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (2 sites). [color_picker_story.rs:166](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/color_picker_story.rs#L166)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Pick a color` [color_picker_story.rs:170](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/color_picker_story.rs#L170)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### DatePicker

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L87) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L174) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L26).

Catalog outcome. Select one end of an empty range → range stays incomplete. Select a valid second end → complete range.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [date_picker_story.rs:197](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L197-L214)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [date_picker_story.rs:204](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L204)
- [ ] **Date and time** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [date_picker_story.rs:217](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L217-L248)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (3 sites). [date_picker_story.rs:226](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L226)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `With seconds` [date_picker_story.rs:233](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L233) · `12-hour clock` [date_picker_story.rs:240](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L240)
- [ ] **Disabled dates** (Needs audit). Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [date_picker_story.rs:251](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L251-L270)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (3 sites). [date_picker_story.rs:258](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L258)
- [ ] **Date range** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [date_picker_story.rs:273](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L273-L283)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [date_picker_story.rs:278](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L278)
    - `number_of_months(2)`. [date_picker_story.rs:280](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L280)
- [ ] **Empty range** (Needs audit). Trigger the state, verify explanatory text and semantics, then run recovery or clear the state where supported. [date_picker_story.rs:286](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L286-L296)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [date_picker_story.rs:291](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L291)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Range mode picker` [date_picker_story.rs:293](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L293)
- [ ] **Year range** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [date_picker_story.rs:299](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L299-L309)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [date_picker_story.rs:304](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L304)
    - `number_of_months(1)`. [date_picker_story.rs:306](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L306)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Select birthday` [date_picker_story.rs:308](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L308)
- [ ] **Custom style** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [date_picker_story.rs:312](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L312-L323)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [date_picker_story.rs:318](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L318)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Without appearance` [date_picker_story.rs:321](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L321)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Form

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L96) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L116) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L27).

Catalog outcome. Focus Email and enter a value → Bio and birthday retain their values. Change label placement → the Email name remains.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

Directly composed examples and controls.

- [ ] **Reference behavior.** The toolbar changes size, horizontal layout, and column count. Exercise the applicable controls and assert the described result. [form_story.rs:147](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L147)
- [ ] **Reference behavior.** The form uses a name prefix, email, bio, birthday, newsletter switch, theme color, and future events checkbox. Exercise the applicable controls and assert the described result. [form_story.rs:176](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L176)
- [ ] **Horizontal layout.** Change this option and retain the field drafts. [form_story.rs:147](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L147)
- [ ] **Multiple columns.** Change this option and retain the field drafts. [form_story.rs:147](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L147)
- [ ] **Size.** Change this option and retain the field drafts. [form_story.rs:147](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L147)
- [ ] **Name prefix.** Edit the field. Verify its accessible name, value, and next focus target. [form_story.rs:176](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L176)
- [ ] **Email.** Edit the field. Verify its accessible name, value, and next focus target. [form_story.rs:176](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L176)
- [ ] **Bio.** Edit the field. Verify its accessible name, value, and next focus target. [form_story.rs:176](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L176)
- [ ] **Birthday.** Edit the field. Verify its accessible name, value, and next focus target. [form_story.rs:176](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L176)
- [ ] **Newsletter.** Edit the field. Verify its accessible name, value, and next focus target. [form_story.rs:176](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L176)
- [ ] **Theme color.** Edit the field. Verify its accessible name, value, and next focus target. [form_story.rs:176](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L176)
- [ ] **Future event checkbox.** Edit the field. Verify its accessible name, value, and next focus target. [form_story.rs:176](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs#L176)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Input

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L102) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L467) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L28).

Catalog outcome. Type digits into the phone field → the formatted readout adds punctuation and the raw readout contains only digits.

**Desktop behavior on 15 December 2026.** The [Input checks](../desktop-input-review/check.md) pass in Local and signed Server modes.
The [result record](../desktop-input-review/progress.md) distinguishes behavior from layout and size checks.
The size control and the other open examples still need verification.

- [x] **Default** (Verified desktop behavior). Clear the prefilled text. Return focus to the example. Keep the typed email address and announce the email role. [input_story.rs:480](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L480-L492)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (2 sites). [input_story.rs:485](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L485)
- [x] **States** (Verified desktop behavior). Reject focus on the disabled input. Keep the read-only value. Reveal and mask the sample password without losing text. [input_story.rs:495](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L495-L514)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (3 sites). [input_story.rs:500](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L500)
    - `disabled(true)`. [input_story.rs:501](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L501)
    - `readonly(true)`. [input_story.rs:506](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L506)
- [x] **Content type** (Verified desktop behavior). Edit twelve named fields independently. Verify email, telephone and address roles. Check masked passwords and card security codes before and after editing. [input_story.rs:517](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L517-L524)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [input_story.rs:523](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L523)
- [ ] **Alignment** (Partial desktop evidence). Both fields accept edits and reset. Compare the centered and right-aligned text at each size. [input_story.rs:527](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L527-L547)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (2 sites). [input_story.rs:537](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L537)
- [ ] **Prefix and suffix** (Partial desktop evidence). Verify filtering and a separate search draft. Compare leading icons and each trailing action in the captures. [input_story.rs:550](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L550-L571)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (3 sites). [input_story.rs:555](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L555)
    - `prefix(Icon::new(IconName::Search).small())`. [input_story.rs:557](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L557)
    - `small()` (2 sites). [input_story.rs:557](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L557)
    - `prefix(div().child(Icon::new(IconName::Search).small()))`. [input_story.rs:563](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L563)
    - `suffix(Button::new("info").text().icon(IconName::Info).xsmall())` (2 sites). [input_story.rs:564](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L564)
    - `icon(IconName::Info)` (2 sites). [input_story.rs:564](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L564)
    - `xsmall()` (2 sites). [input_story.rs:564](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L564)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (2) [input_story.rs:564](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L564)
- [x] **Composed states** (Verified desktop behavior). Clear the editable example. Keep focus there. The locked example rejects focus and its clear command. [input_story.rs:574](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L574-L601)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (2 sites). [input_story.rs:579](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L579)
    - `prefix(Icon::new(IconName::Search).small())` (2 sites). [input_story.rs:581](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L581)
    - `small()` (2 sites). [input_story.rs:581](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L581)
    - `suffix( Button::new("complete-input-info") .text() .icon(IconName::Info) .xsmall(), )`. [input_story.rs:582](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L582)
    - `icon(IconName::Info)` (2 sites). [input_story.rs:585](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L585)
    - `xsmall()` (2 sites). [input_story.rs:586](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L586)
    - `disabled(true)`. [input_story.rs:593](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L593)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (2) [input_story.rs:584](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L584) · computed configuration (1) [input_story.rs:595](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L595)
- [x] **Currency** (Verified desktop behavior). Type 12345.6789. Keep 12345.678 as the draft and show 12,345.678. [input_story.rs:604](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L604-L610)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [input_story.rs:607](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L607)
- [x] **Phone mask** (Verified desktop behavior). Ignore letters and extra digits. Replace the last digit. Verify both the raw and formatted values. [input_story.rs:613](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L613-L624)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [input_story.rs:616](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L616)
- [x] **Mask pattern** (Verified desktop behavior). Keep letters in the outside groups. Accept digits and letters in the middle group. Ignore invalid edits and preserve partial groups. [input_story.rs:627](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L627-L638)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [input_story.rs:630](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L630)
- [x] **Validation** (Verified desktop behavior). Reject the letter in 12x.5. Keep 12.5 without changing the currency draft. [input_story.rs:641](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L641-L644)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [input_story.rs:644](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L644)
- [x] **Clear on Escape** (Verified desktop behavior). Submit once, edit and press Escape. Repeat with keyboard and pointer actions. Keep focus, the saved text and the phone number. [input_story.rs:647](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L647-L654)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [input_story.rs:652](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L652)
- [x] **Focused value** (Verified desktop behavior). Follow the draft and phone fields before submission. Hide private text when the password or a button has focus. [input_story.rs:657](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L657-L665)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [input_story.rs:664](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L664)
- [ ] **Custom appearance** (Partial desktop evidence). The custom input accepts edits and resets. Compare the font, border and background. [input_story.rs:668](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L668-L686)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [input_story.rs:683](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L683)
- [x] **Context menu** (Verified desktop behavior). Press Shift+F10. Run the custom command, copy the draft and paste after a new letter. Escape dismisses the menu. [input_story.rs:689](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L689-L701)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [input_story.rs:694](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L694)
  - [x] **Named choices.** The [menu check](../desktop-input-review/check.md#additional-field-examples) verifies each action and focus return.
    - [x] `Custom Action` (`menu`). [input_story.rs:696](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L696)
    - [x] `Copy` (`menu`). [input_story.rs:698](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L698)
    - [x] `Paste` (`menu`). [input_story.rs:699](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L699)
- [ ] **Text color** (Partial desktop evidence). The accent field accepts edits and resets. Compare color and contrast in both themes. [input_story.rs:704](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L704-L711)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [input_story.rs:709](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L709)
- [x] **Atomic inline tokens** (Verified desktop behavior). Select the full image reference. Copy its text, delete it and undo. Save and restore both identifiers. Check locked modes. [input_story.rs:713](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L713-L715)
- [ ] **List** (Partial desktop evidence). Filter and choose suggestions. Check Down, Up, Enter, Escape and free text. Simulated remote lookup remains open. [input_story.rs:717](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L717-L729)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [input_story.rs:727](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L727)
- [x] **Completion** (Verified desktop behavior). Type a dollar sign to show variable choices. Enter accepts a choice. With no menu, Enter submits the text. [input_story.rs:732](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L732-L735)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 2 candidate sites. [input_story.rs:11](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L11)
  - 2 candidate sites. [input_completion.rs:287](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_completion.rs#L287)
  - 15 candidate sites. [input_tokens.rs:37](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_tokens.rs#L37)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### InputGroup

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L103) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L209) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L29).

Catalog outcome. Activate Select all → the input text becomes selected. Activate a disabled Search action → no action.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [input_group_story.rs:236](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L236-L242)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `align(Align::InlineEnd)`. [input_group_story.rs:240](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L240)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Search components` [input_group_story.rs:238](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L238)
- [ ] **Text** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [input_group_story.rs:245](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L245-L266)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `align(Align::InlineEnd)` (4 sites). [input_group_story.rs:250](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L250)
    - `icon(IconName::Star)`. [input_group_story.rs:252](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L252)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Website` [input_group_story.rs:248](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L248) · `Amount` [input_group_story.rs:257](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L257) · `domain` [input_group_story.rs:260](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L260) · `username` [input_group_story.rs:263](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L263)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [input_group_story.rs:254](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L254)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [input_group_story.rs:255](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L255)
- [ ] **Buttons** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [input_group_story.rs:267](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L267-L290)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `readonly(true)`. [input_group_story.rs:269](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L269)
    - `align(Align::InlineEnd)` (2 sites). [input_group_story.rs:271](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L271)
    - `icon(if self.copied { IconName::Check } else { IconName::Copy })`. [input_group_story.rs:273](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L273)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Documentation URL` [input_group_story.rs:270](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L270) · `Select all` [input_group_story.rs:276](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L276) · `Password` [input_group_story.rs:281](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L281)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - computed configuration (1) [input_group_story.rs:284](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L284)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [input_group_story.rs:275](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L275)
- [ ] **Keyboard shortcut and loading** (Needs audit). Run the initial, intermediate, and final states. Check the visible result and announcements or reduced motion where used. [input_group_story.rs:296](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L296-L311)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `align(Align::InlineEnd)` (2 sites). [input_group_story.rs:301](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L301)
    - `readonly(true)`. [input_group_story.rs:307](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L307)
    - `small()`. [input_group_story.rs:309](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L309)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Search` [input_group_story.rs:299](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L299) · `Search in progress` [input_group_story.rs:308](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L308)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [input_group_story.rs:303](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L303)
- [ ] **Validation and disabled** (Needs audit). Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [input_group_story.rs:313](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L313-L332)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `disabled(true)` (2 sites). [input_group_story.rs:322](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L322)
    - `align(Align::InlineEnd)`. [input_group_story.rs:325](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L325)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Email address` [input_group_story.rs:317](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L317) · `Disabled input` [input_group_story.rs:323](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L323) · `Search` [input_group_story.rs:326](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L326) · `Disabled invalid input` [input_group_story.rs:329](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L329)
- [ ] **Textarea toolbars** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [input_group_story.rs:334](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L334-L351)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `align(Align::BlockStart)`. [input_group_story.rs:338](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L338)
    - `icon(IconName::Copy)`. [input_group_story.rs:342](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L342)
    - `align(Align::BlockEnd)`. [input_group_story.rs:346](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L346)
    - `secondary()`. [input_group_story.rs:349](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L349)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Script text` [input_group_story.rs:337](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L337) · `Run` [input_group_story.rs:349](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L349)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [input_group_story.rs:343](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L343)
- [ ] **Chat textarea** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [input_group_story.rs:355](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L355-L373)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `align(Align::BlockStart)`. [input_group_story.rs:360](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L360)
    - `align(Align::BlockEnd)`. [input_group_story.rs:361](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L361)
    - `icon(IconName::Plus)`. [input_group_story.rs:364](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L364)
    - `primary()`. [input_group_story.rs:367](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L367)
    - `disabled(message.trim().is_empty() || characters > 280)`. [input_group_story.rs:368](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L368)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Message` [input_group_story.rs:358](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L358) · `Send` [input_group_story.rs:367](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L367)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (2) [input_group_story.rs:359](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L359)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [input_group_story.rs:366](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L366)
- [ ] **Sizes** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [input_group_story.rs:374](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L374-L380)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(*size)`. [input_group_story.rs:376](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L376)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [input_group_story.rs:375](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L375) · dynamic-label-or-id (1) [input_group_story.rs:377](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L377)
- [ ] **Alignment** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [examples.rs:119](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L119-L161)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `align(Align::InlineEnd)`. [examples.rs:138](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L138)
    - `align(Align::BlockStart)`. [examples.rs:147](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L147)
    - `align(Align::BlockEnd)`. [examples.rs:157](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L157)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Inline start` [examples.rs:123](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L123) · `align-start` [examples.rs:126](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L126) · `Inline end` [examples.rs:132](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L132) · `align-end` [examples.rs:135](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L135) · `Block start` [examples.rs:142](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L142) · `align-top` [examples.rs:145](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L145) · `Block end` [examples.rs:151](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L151) · `align-bottom` [examples.rs:154](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L154)
- [ ] **Icons** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [examples.rs:165](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L165-L196)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `align(Align::InlineEnd)` (2 sites). [examples.rs:183](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L183)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `icon-email` [examples.rs:170](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L170) · `icon-verified` [examples.rs:176](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L176) · `icon-multiple` [examples.rs:188](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L188)
- [ ] **Tooltips** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [examples.rs:200](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L200-L229)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `align(Align::InlineEnd)`. [examples.rs:219](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L219)
    - `icon(IconName::Info)`. [examples.rs:222](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L222)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [examples.rs:216](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L216) · dynamic-label-or-id (2) [examples.rs:217](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L217)
- [ ] **Dropdown menus** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [examples.rs:238](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L238-L281)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `align(Align::InlineEnd)` (2 sites). [examples.rs:241](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L241)
    - `checked(label == scope)`. [examples.rs:266](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L266)
    - `checked(label == country)`. [examples.rs:277](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L277)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `dropdown-file` [examples.rs:240](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L240) · `dropdown-search` [examples.rs:260](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L260) · `phone` [examples.rs:271](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L271)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - literal-data-list (3) [examples.rs:243](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L243) · dynamic-label-or-id (3) [examples.rs:245](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L245)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [examples.rs:245](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L245)
- [ ] **Popover** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [examples.rs:286](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L286-L296)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `icon(IconName::Info)`. [examples.rs:291](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L291)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `popover-url` [examples.rs:287](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L287)
- [ ] **Labels and descriptions** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [examples.rs:300](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L300-L322)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `align(Align::BlockStart)`. [examples.rs:311](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L311)
    - `icon(IconName::Info)`. [examples.rs:316](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L316)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Username` [examples.rs:302](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L302) · `label-username` [examples.rs:305](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L305) · `label-email` [examples.rs:309](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L309)
- [ ] **Text and icon actions** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [examples.rs:326](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L326-L376)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `align(Align::BlockEnd)`. [examples.rs:334](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L334)
    - `small()` (3 sites). [examples.rs:337](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L337)
    - `secondary()`. [examples.rs:349](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L349)
    - `icon(IconName::Copy)`. [examples.rs:362](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L362)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `button-actions` [examples.rs:332](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L332) · `Clear` [examples.rs:338](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L338) · `Reset` [examples.rs:350](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L350)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [examples.rs:339](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L339)
- [ ] **Spinner placement** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [examples.rs:380](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L380-L410)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `readonly(true)` (3 sites). [examples.rs:386](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L386)
    - `align(Align::InlineEnd)` (2 sites). [examples.rs:389](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L389)
    - `small()` (3 sites). [examples.rs:390](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L390)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `loading-end` [examples.rs:385](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L385) · `loading-start` [examples.rs:394](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L394) · `loading-text` [examples.rs:401](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L401)
- [ ] **Textarea variants** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [examples.rs:421](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L421-L467)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `align(Align::BlockStart)`. [examples.rs:432](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L432)
    - `align(Align::BlockEnd)` (2 sites). [examples.rs:441](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L441)
    - `disabled(true)`. [examples.rs:458](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L458)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Without addons` [examples.rs:423](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L423) · `textarea-plain` [examples.rs:426](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L426) · `textarea-header` [examples.rs:429](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L429) · `textarea-footer` [examples.rs:437](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L437) · `Invalid` [examples.rs:448](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L448) · `textarea-invalid` [examples.rs:451](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L451) · `Disabled` [examples.rs:454](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L454) · `textarea-disabled` [examples.rs:457](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L457) · `Post` [examples.rs:463](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L463)
- [ ] **Comment composer** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [examples.rs:472](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L472-L514)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `align(Align::BlockEnd)`. [examples.rs:481](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L481)
    - `small()` (2 sites). [examples.rs:489](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L489)
    - `disabled(value.is_empty())`. [examples.rs:491](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L491)
    - `primary()`. [examples.rs:499](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L499)
    - `disabled(value.trim().is_empty())`. [examples.rs:501](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L501)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `comment` [examples.rs:479](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L479) · `Cancel` [examples.rs:490](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L490) · `Post` [examples.rs:500](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L500)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [examples.rs:511](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L511)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [examples.rs:492](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L492)
- [ ] **Auto-growing textarea** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [examples.rs:527](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L527-L567)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `align(Align::BlockEnd)`. [examples.rs:543](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L543)
    - `primary()`. [examples.rs:548](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L548)
    - `icon(IconName::ArrowUp)`. [examples.rs:550](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L550)
    - `disabled(state.read(cx).value().trim().is_empty())`. [examples.rs:551](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L551)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Auto-growing draft` [examples.rs:537](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L537) · `Submit` [examples.rs:549](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L549)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [examples.rs:564](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L564)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [examples.rs:552](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L552)
- [ ] **Form composition** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [examples.rs:571](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L571-L584)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `primary()`. [examples.rs:579](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L579)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Contact details` [examples.rs:573](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L573) · `Display name` [examples.rs:575](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L575) · `Profile display name` [examples.rs:575](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L575) · `Email` [examples.rs:576](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L576) · `profile-email` [examples.rs:577](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L577) · `Save contact` [examples.rs:579](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L579)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [examples.rs:579](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L579) · option-or-generator (1) [examples.rs:584](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L584)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [examples.rs:580](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L580)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 14 candidate sites. [input_group_story.rs:89](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L89)
  - 7 candidate sites. [examples.rs:47](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L47)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### NumberInput

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L115) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L206) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L30).

Catalog outcome. Step to the upper range bound → the value reaches the bound and another step leaves it there.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [number_input_story.rs:214](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L214-L218)
- [ ] **Disabled** (Needs audit). Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [number_input_story.rs:221](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L221-L229)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `disabled(true)`. [number_input_story.rs:228](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L228)
- [ ] **Suffix** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [number_input_story.rs:232](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L232-L241)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `small()`. [number_input_story.rs:239](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L239)
    - `suffix(Button::new("info").text().icon(IconName::Info).xsmall())`. [number_input_story.rs:240](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L240)
    - `icon(IconName::Info)`. [number_input_story.rs:240](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L240)
    - `xsmall()`. [number_input_story.rs:240](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L240)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - dynamic-label-or-id (1) [number_input_story.rs:240](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L240)
- [ ] **Range** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [number_input_story.rs:244](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L244-L248)
- [ ] **Number format** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [number_input_story.rs:251](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L251-L255)
- [ ] **Custom style** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [number_input_story.rs:258](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/number_input_story.rs#L258-L268)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### OtpInput

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L116) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L125) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L31).

Catalog outcome. Enter a code across a group boundary → entry continues. Type into disabled cells → no change.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [otp_input_story.rs:147](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L147-L153)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [otp_input_story.rs:150](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L150)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [otp_input_story.rs:151](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L151)
- [ ] **Grouping** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [otp_input_story.rs:156](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L156-L169)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)` (2 sites). [otp_input_story.rs:163](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L163)
- [ ] **Custom size** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [otp_input_story.rs:172](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L172-L178)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(px(55.))`. [otp_input_story.rs:177](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L177)
- [ ] **Disabled** (Needs audit). Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [otp_input_story.rs:181](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L181-L187)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [otp_input_story.rs:185](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L185)
    - `disabled(true)`. [otp_input_story.rs:186](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/otp_input_story.rs#L186)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Questionnaire

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L120) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L507) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L32).

Catalog outcome. Apply a server error → the target item displays it. Fix its answer → the previous answers remain in the submission.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Complete flow** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [questionnaire_story.rs:834](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L834-L837)
- [ ] **Validation and external errors** (Needs audit). Trigger the state, verify explanatory text and semantics, then run recovery or clear the state where supported. [questionnaire_story.rs:840](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L840-L904)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()` (2 sites). [questionnaire_story.rs:852](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L852)
    - `primary()`. [questionnaire_story.rs:880](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L880)
    - `with_choices(["team"])`. [questionnaire_story.rs:888](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L888)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Apply server error` [questionnaire_story.rs:853](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L853) · `Clear error` [questionnaire_story.rs:869](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L869) · `Fix and submit again` [questionnaire_story.rs:881](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L881)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [questionnaire_story.rs:854](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L854)
- [ ] **Navigation state** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [questionnaire_story.rs:907](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L907-L949)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [questionnaire_story.rs:912](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L912)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Reset complete flow` [questionnaire_story.rs:913](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L913)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (2) [questionnaire_story.rs:929](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L929)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [questionnaire_story.rs:914](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L914)
- [ ] **Shortcuts and keyboard** (Needs audit). Run the documented key sequence. Check focus, the action count, and focus restoration. [questionnaire_story.rs:952](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L952-L984)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [questionnaire_story.rs:983](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L983)
- [ ] **Controlled current, conditional items, and custom actions** (Needs audit). Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [questionnaire_story.rs:987](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L987-L1016)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `outline()`. [questionnaire_story.rs:995](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L995)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Jump to runtime question` [questionnaire_story.rs:996](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L996)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [questionnaire_story.rs:997](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L997)
- [ ] **Card and Dialog composition** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [questionnaire_story.rs:1019](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L1019-L1023)
- [ ] **Custom choice composition** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [questionnaire_story.rs:1026](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L1026-L1029)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 21 candidate sites. [questionnaire_story.rs:68](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L68)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Rating

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L122) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L53) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L33).

Catalog outcome. Select a new star → its value becomes selected. Click a disabled star → its value stays.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [rating_story.rs:64](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L64-L83)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [rating_story.rs:75](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L75)
    - `max(5)`. [rating_story.rs:77](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L77)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [rating_story.rs:78](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L78)
- [ ] **Disabled** (Needs audit). Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [rating_story.rs:86](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L86-L93)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [rating_story.rs:88](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L88)
    - `max(5)`. [rating_story.rs:91](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L91)
    - `disabled(true)`. [rating_story.rs:92](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L92)
- [ ] **Color** (Needs audit). Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [rating_story.rs:96](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L96-L102)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [rating_story.rs:98](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L98)
    - `max(5)`. [rating_story.rs:101](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L101)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Speech

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L136) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/speech_story.rs#L259) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L34).

Catalog outcome. Start an injected recognizer and cancel → no final text enters the field.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **With a custom recognizer** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [speech_story.rs:266](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/speech_story.rs#L266-L272)
- [ ] **System recognizer** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [speech_story.rs:275](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/speech_story.rs#L275-L281)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.
  - 1 candidate sites. [speech_story.rs:20](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/speech_story.rs#L20)

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Stepper

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L139) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L66) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L35).

Catalog outcome. Select the second step → it becomes current. Change orientation → the same step stays current.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Horizontal Stepper** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [stepper_story.rs:89](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L89-L104)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [stepper_story.rs:92](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L92)
    - `disabled(self.disabled)`. [stepper_story.rs:93](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L93)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [stepper_story.rs:100](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L100)
- [ ] **Icon Stepper** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [stepper_story.rs:107](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L107-L125)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [stepper_story.rs:110](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L110)
    - `disabled(self.disabled)`. [stepper_story.rs:111](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L111)
    - `icon(IconName::Calendar)`. [stepper_story.rs:115](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L115)
    - `icon(IconName::Inbox)`. [stepper_story.rs:117](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L117)
    - `icon(IconName::Frame)`. [stepper_story.rs:118](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L118)
    - `icon(IconName::Info)`. [stepper_story.rs:119](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L119)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [stepper_story.rs:121](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L121)
- [ ] **Vertical Stepper** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [stepper_story.rs:128](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L128-L156)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `vertical()`. [stepper_story.rs:130](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L130)
    - `with_size(self.size)`. [stepper_story.rs:131](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L131)
    - `disabled(self.disabled)`. [stepper_story.rs:132](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L132)
    - `icon(IconName::Building2)`. [stepper_story.rs:138](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L138)
    - `icon(IconName::Asterisk)`. [stepper_story.rs:142](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L142)
    - `icon(IconName::Folder)`. [stepper_story.rs:146](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L146)
    - `icon(IconName::CircleCheck)`. [stepper_story.rs:149](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L149)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [stepper_story.rs:152](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L152)
- [ ] **Text Center** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [stepper_story.rs:159](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L159-L189)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [stepper_story.rs:161](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L161)
    - `disabled(self.disabled)`. [stepper_story.rs:162](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L162)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [stepper_story.rs:185](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L185)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### Textarea

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L144) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L272) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L36).

Catalog outcome. Press Enter in ordinary editing → newline. Press Enter in the chat variant → one submit action.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Textarea** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [textarea_story.rs:285](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L285-L317)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [textarea_story.rs:289](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L289)
    - `outline()` (2 sites). [textarea_story.rs:298](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L298)
    - `xsmall()` (2 sites). [textarea_story.rs:299](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L299)
  - [ ] **Label audit.** Resolve these names to distinct controls, states, or supporting text. Add a checkbox for each distinct behavior discovered.
    - `Insert Text` [textarea_story.rs:300](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L300) · `Replace Text` [textarea_story.rs:309](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L309)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [textarea_story.rs:301](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L301)
- [ ] **No Wrap** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [textarea_story.rs:320](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L320-L322)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [textarea_story.rs:322](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L322)
- [ ] **Auto Grow** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [textarea_story.rs:325](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L325-L327)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [textarea_story.rs:327](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L327)
- [ ] **Spell Check** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [textarea_story.rs:330](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L330-L332)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [textarea_story.rs:332](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L332)
- [ ] **Auto Grow with No Wrap** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [textarea_story.rs:335](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L335-L337)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [textarea_story.rs:337](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L337)
- [ ] **Submit on Enter (Chat)** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [textarea_story.rs:340](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L340-L356)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `rounded(cx.theme().radius)`. [textarea_story.rs:350](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L350)
    - `with_size(self.size)`. [textarea_story.rs:355](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L355)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (1) [textarea_story.rs:345](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L345) · dynamic-label-or-id (1) [textarea_story.rs:347](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L347)
- [ ] **Paste Images (Composer)** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [textarea_story.rs:359](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L359-L445)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `small()`. [textarea_story.rs:374](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L374)
    - `ghost()`. [textarea_story.rs:390](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L390)
    - `xsmall()`. [textarea_story.rs:391](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L391)
    - `icon(IconName::Close)`. [textarea_story.rs:392](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L392)
    - `with_size(self.size)`. [textarea_story.rs:412](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L412)
  - [ ] **Helper and data audit.** Read each linked source range and follow its calls. Record each distinct runtime case and exclude support code.
    - option-or-generator (3) [textarea_story.rs:366](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L366) · dynamic-label-or-id (2) [textarea_story.rs:378](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L378)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [textarea_story.rs:393](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L393)
- [ ] **Atomic inline tokens** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [textarea_story.rs:447](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/textarea_story.rs#L447-L449)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

### TimeField

[Kit registration](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L146) · [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/time_field_story.rs#L87) · [Explorer key](../../../../backends/foundation_ui/examples/component_explorer/src/panels/reference.rs#L37).

Catalog outcome. Open the seconds variant → seconds are editable. Edit a disabled segment → no action.

**Needs audit.** Match current Explorer behavior to each matching reference case below.

- [ ] **Default** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [time_field_story.rs:97](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/time_field_story.rs#L97-L109)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [time_field_story.rs:103](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/time_field_story.rs#L103)
- [ ] **With seconds** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [time_field_story.rs:112](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/time_field_story.rs#L112-L114)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [time_field_story.rs:114](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/time_field_story.rs#L114)
- [ ] **12-hour clock** (Needs audit). Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [time_field_story.rs:117](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/time_field_story.rs#L117-L119)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [time_field_story.rs:119](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/time_field_story.rs#L119)
- [ ] **Disabled** (Needs audit). Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [time_field_story.rs:122](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/time_field_story.rs#L122-L126)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [time_field_story.rs:124](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/time_field_story.rs#L124)
    - `disabled(true)`. [time_field_story.rs:125](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/time_field_story.rs#L125)
- [ ] **Invalid** (Needs audit). Trigger the state, verify explanatory text and semantics, then run recovery or clear the state where supported. [time_field_story.rs:129](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/time_field_story.rs#L129-L135)
  - [ ] **Source-setting audit.** Resolve the configuration expressions below to user-visible states or supporting details. Add independent outcome checks only for distinct behavior.
    - `with_size(self.size)`. [time_field_story.rs:133](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/time_field_story.rs#L133)

- [ ] **Panel-level audit.** Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source.

- [ ] Verify the matching detail and preview states in Local and signed Server modes. Use the [finish rule](README.md#finish-rule).

## Story routes

- [ ] **quantity-range.** Submit a quantity outside the range. Retain the edit and show the allowed range and unit. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/order.rs#L44)
- [x] **quantity-correction.** Submit invalid text, correct it, and submit once. Clear the error and keep the accepted value. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/order.rs#L48)
  - [x] The [desktop check](../desktop-input-review/check.md) rejects 2001. It accepts 200 once and keeps the typed name through both submissions.
- [ ] **quantity-trailing-text.** Submit a number followed by extra text. Keep the full draft and show the error. [Explorer case](../../../../backends/foundation_ui/examples/component_explorer/src/order.rs#L52)

- [ ] For each route, open its card, run its outcome, and use Back. Check the retained filter, scroll, and focus in both modes.
