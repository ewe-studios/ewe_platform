//! Run the shared Radio executable specification against the live Web host.

use std::future::{ready, Future};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    protocol::{
        AccessibleRadio, Choice, Control, Description, Focus, GroupReading, Key, LayoutReading,
        Orientation, RadioPanel, RenderedChoice, Size,
    },
    spec::RadioSpec,
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

const CHOICES: [Choice; 6] = [
    Choice::Standard,
    Choice::Express,
    Choice::Pickup,
    Choice::Monthly,
    Choice::Yearly,
    Choice::Lifetime,
];

fn choice_name(choice: Choice) -> &'static str {
    match choice {
        Choice::Standard => "radio-standard",
        Choice::Express => "radio-express",
        Choice::Pickup => "radio-pickup",
        Choice::Monthly => "radio-monthly",
        Choice::Yearly => "radio-yearly",
        Choice::Lifetime => "radio-lifetime",
    }
}

fn size_name(size: Size) -> &'static str {
    match size {
        Size::ExtraSmall => "radio-size-xsmall",
        Size::Small => "radio-size-small",
        Size::Medium => "radio-size-medium",
        Size::Large => "radio-size-large",
    }
}

fn size_label(size: Size) -> &'static str {
    match size {
        Size::ExtraSmall => "Size: XSmall",
        Size::Small => "Size: Small",
        Size::Medium => "Size: Medium",
        Size::Large => "Size: Large",
    }
}

fn control_name(control: Control) -> &'static str {
    match control {
        Control::Components => "catalog-components",
        Control::Card => "Radio",
        Control::PreviewExpress => "gallery-radio-express",
        Control::Choice(choice) => choice_name(choice),
        Control::Size(size) => size_name(size),
        Control::Back => "panel-back",
        Control::Reset => "radio-reset",
    }
}

struct WebRadio<'a> {
    page: &'a Page<'a>,
    comparison_viewport: Option<(u32, u32)>,
}

impl<'a> WebRadio<'a> {
    fn new(page: &'a Page<'a>, comparison_viewport: Option<(u32, u32)>) -> Self {
        Self {
            page,
            comparison_viewport,
        }
    }

    fn frame_seq(&self) -> u64 {
        self.page
            .eval("window.__primalFrames?.seq ?? 0")
            .ok()
            .and_then(|value| value.as_u64())
            .unwrap_or(0)
    }

    fn wait_for_frame_after(&self, before: u64) {
        let _ = block_on_future_scoped(self.page.wait_for_observation(
            &format!("frame seq > {before}"),
            TIMEOUT,
            POLL,
            || Ok((self.frame_seq() > before).then_some(())),
        ));
    }

    fn settle(&self) {
        let _ = self.page.wait_for_reactive(25, 2000);
    }

    fn is_enabled(&self, id: &str) -> bool {
        self.page
            .eval(&format!(
                "(() => {{ const el = document.getElementById('{id}'); \
                 return !!el && !el.disabled && el.getAttribute('aria-disabled') !== 'true'; }})()"
            ))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false)
    }

    fn element_exists(&self, id: &str) -> bool {
        self.page
            .eval(&format!("document.getElementById('{id}') !== null"))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false)
    }

    fn wait_for_checked(&self, id: &str, expected: bool) {
        let _ = block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} checked={expected}"),
            TIMEOUT,
            POLL,
            || Ok((self.read_checked(id) == Some(expected)).then_some(())),
        ));
    }

    fn wait_for_group_selection(&self, choice: Choice) {
        let group: &[Choice] = match choice {
            Choice::Standard | Choice::Express | Choice::Pickup => {
                &[Choice::Standard, Choice::Express, Choice::Pickup]
            }
            Choice::Monthly | Choice::Yearly | Choice::Lifetime => {
                &[Choice::Monthly, Choice::Yearly, Choice::Lifetime]
            }
        };
        let _ = block_on_future_scoped(self.page.wait_for_observation(
            &format!("group selection {choice:?}"),
            TIMEOUT,
            POLL,
            || {
                let all_match = group.iter().all(|&item| {
                    let expected = item == choice;
                    self.read_checked(choice_name(item)) == Some(expected)
                });
                Ok(all_match.then_some(()))
            },
        ));
    }

    fn wait_for_visible(&self, id: &str) -> bool {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("visible #{id}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{id}'); \
                            if (!el || el.closest('[hidden], [inert]')) return false; \
                            const r = el.getBoundingClientRect(); \
                            return r.width > 0 && r.height > 0; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .is_ok()
    }

    fn wait_for_element(&self, id: &str) -> bool {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("element #{id}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!("document.getElementById('{id}') !== null"))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .is_ok()
    }

    fn read_checked(&self, id: &str) -> Option<bool> {
        self.page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return null; \
                    if (el.tagName === 'INPUT') return Boolean(el.checked); \
                    const aria = el.getAttribute('aria-checked'); \
                    if (aria === 'true') return true; \
                    if (aria === 'false') return false; \
                    return null; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_bool())
    }

    fn read_disabled(&self, id: &str) -> Option<bool> {
        self.page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return null; \
                    return Boolean(el.disabled || el.getAttribute('aria-disabled') === 'true'); \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_bool())
    }

    fn read_accessible_radios(&self) -> Vec<AccessibleRadio> {
        let script = r"(() => {
            const root = document.getElementById('panel-content') || document.body;
            const nodes = root.querySelectorAll('input[type=radio], [role=radio]');
            return Array.from(nodes).map((el) => {
                let name = el.getAttribute('aria-label') || '';
                if (!name && el.id) {
                    const label = document.querySelector(`label[for='${el.id}']`);
                    if (label) name = label.textContent.trim();
                }
                if (!name && el.closest('label')) {
                    name = el.closest('label').textContent.trim();
                }
                const checked = el.tagName === 'INPUT'
                    ? Boolean(el.checked)
                    : (el.getAttribute('aria-checked') === 'true'
                        ? true
                        : el.getAttribute('aria-checked') === 'false'
                            ? false
                            : null);
                return { name, checked };
            });
        })()";
        self.page
            .eval(script)
            .ok()
            .and_then(|value| value.as_array().cloned())
            .unwrap_or_default()
            .into_iter()
            .filter_map(|entry| {
                Some(AccessibleRadio {
                    name: entry.get("name")?.as_str()?.to_owned(),
                    checked: entry.get("checked").and_then(serde_json::Value::as_bool),
                })
            })
            .collect()
    }

    fn read_surface_error(&self) -> Option<String> {
        self.page
            .eval(
                "(() => { \
                    const el = document.getElementById('surface-error'); \
                    if (!el) return null; \
                    const text = (el.textContent || '').trim(); \
                    return text.length > 0 ? text : null; \
                })()",
            )
            .ok()
            .and_then(|value| value.as_str().map(ToOwned::to_owned))
    }

    fn read_group_orientation(&self, choices: [Choice; 3]) -> Option<Orientation> {
        let ids: Vec<&str> = choices.into_iter().map(choice_name).collect();
        let script = format!(
            r"(() => {{
                const ids = ['{}', '{}', '{}'];
                const rects = ids.map((id) => {{
                    const el = document.getElementById(id);
                    if (!el) return null;
                    const r = el.getBoundingClientRect();
                    return (r.width > 0 && r.height > 0) ? r : null;
                }});
                if (rects.some((r) => r === null)) return null;
                const [a, b, c] = rects;
                if (a.bottom <= b.top + 1 && b.bottom <= c.top + 1) return 'vertical';
                if (a.right <= b.left + 1 && b.right <= c.left + 1 && Math.abs(a.top - c.top) <= 4) {{
                    return 'horizontal';
                }}
                return null;
            }})()",
            ids[0], ids[1], ids[2]
        );
        match self
            .page
            .eval(&script)
            .ok()
            .and_then(|value| value.as_str().map(ToOwned::to_owned))
            .as_deref()
        {
            Some("vertical") => Some(Orientation::Vertical),
            Some("horizontal") => Some(Orientation::Horizontal),
            _ => None,
        }
    }

    fn billing_fits_panel(&self) -> bool {
        let script = r"(() => {
            const panel = document.getElementById('panel-content');
            if (!panel) return false;
            const pr = panel.getBoundingClientRect();
            const ids = ['radio-monthly', 'radio-yearly', 'radio-lifetime'];
            return ids.every((id) => {
                const el = document.getElementById(id);
                if (!el) return false;
                const r = el.getBoundingClientRect();
                return r.width > 0 && r.height > 0 && r.left >= pr.left - 1 && r.right <= pr.right + 1;
            });
        })()";
        self.page
            .eval(script)
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false)
    }
}

impl RadioPanel for WebRadio<'_> {
    fn activate(&mut self, control: Control) -> impl Future<Output = bool> {
        let id = control_name(control);
        let activated = match control {
            Control::Components => {
                if !self.element_exists("Radio") && self.element_exists(id) {
                    click(self.page, id);
                    let _ = self.wait_for_element("Radio");
                    self.settle();
                }
                true
            }
            Control::Card => {
                if !self.wait_for_element(id) {
                    return ready(false);
                }
                click(self.page, id);
                read(self.page, "panel-title", "Radio");
                let _ = self.wait_for_element("radio-standard");
                self.settle();
                true
            }
            Control::Back => {
                if !self.wait_for_visible(id) || !self.is_enabled(id) {
                    return ready(false);
                }
                click(self.page, id);
                let _ = self.wait_for_visible("Radio");
                self.settle();
                true
            }
            Control::Size(size) => {
                if !self.element_exists(id) && self.element_exists("radio-size") {
                    click(self.page, "radio-size");
                    let _ = self.wait_for_element(id);
                }
                if !self.element_exists(id) || !self.is_enabled(id) {
                    return ready(false);
                }
                click(self.page, id);
                read(self.page, "radio-size", size_label(size));
                self.settle();
                true
            }
            Control::Choice(choice) => {
                if !self.element_exists(id) || !self.is_enabled(id) {
                    return ready(false);
                }
                let before = self.frame_seq();
                click(self.page, id);
                self.wait_for_frame_after(before);
                self.wait_for_group_selection(choice);
                self.settle();
                true
            }
            Control::PreviewExpress => {
                if !self.element_exists(id) || !self.is_enabled(id) {
                    return ready(false);
                }
                let before = self.frame_seq();
                click(self.page, id);
                self.wait_for_frame_after(before);
                self.wait_for_checked(id, true);
                self.settle();
                true
            }
            Control::Reset => {
                if !self.element_exists(id) || !self.is_enabled(id) {
                    return ready(false);
                }
                let before = self.frame_seq();
                click(self.page, id);
                self.wait_for_frame_after(before);
                self.wait_for_group_selection(Choice::Standard);
                self.wait_for_group_selection(Choice::Yearly);
                self.settle();
                true
            }
        };
        ready(activated)
    }

    fn filter_gallery(&mut self, query: &str) -> impl Future<Output = ()> {
        if self.wait_for_element("component-search") {
            let before = self.frame_seq();
            let input = self.page.locator("#component-search");
            input.fill(query).unwrap();
            let _ = input.press("Enter");
            self.wait_for_frame_after(before);
            self.settle();
        }
        ready(())
    }

    fn click_choice(&mut self, choice: Choice) -> impl Future<Output = ()> {
        let id = choice_name(choice);
        if self.is_enabled(id) {
            let before = self.frame_seq();
            click(self.page, id);
            self.wait_for_frame_after(before);
            self.wait_for_group_selection(choice);
            self.settle();
        }
        ready(())
    }

    fn focus_choice(&mut self, choice: Choice) -> impl Future<Output = bool> {
        let id = choice_name(choice);
        let ok = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return false; \
                    el.focus(); \
                    return document.activeElement?.id === '{id}'; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        ready(ok)
    }

    async fn press_key(&mut self, key: Key) {
        match key {
            Key::ShiftTab => {
                let _ = self.page.eval(
                    "(() => { \
                        const selector = 'a[href], button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex]'; \
                        const tabbable = Array.from(document.querySelectorAll(selector)).filter((el) => { \
                            if (el.tabIndex < 0 || el.closest('[hidden], [inert]')) return false; \
                            const r = el.getBoundingClientRect(); \
                            return r.width > 0 && r.height > 0; \
                        }); \
                        const index = tabbable.indexOf(document.activeElement); \
                        if (index > 0) tabbable[index - 1].focus({ preventScroll: true }); \
                    })()",
                );
            }
            other => {
                let key_name = match other {
                    Key::Down => "ArrowDown",
                    Key::Tab => "Tab",
                    Key::Right => "ArrowRight",
                    Key::Up => "ArrowUp",
                    Key::ShiftTab => unreachable!(),
                };
                if let Some(active_id) = self
                    .page
                    .eval("document.activeElement?.id || ''")
                    .ok()
                    .and_then(|value| value.as_str().map(ToOwned::to_owned))
                    .filter(|id| !id.is_empty())
                {
                    let _ = self.page.locator(&format!("#{active_id}")).press(key_name);
                }
            }
        }
        if matches!(key, Key::Down | Key::Right | Key::Up) {
            if let Some(Focus::Choice(choice)) = self.focus().await {
                self.wait_for_group_selection(choice);
            }
        }
        self.settle();
    }

    fn use_comparison_viewport(&mut self) -> impl Future<Output = ()> {
        let (width, height) = self
            .comparison_viewport
            .expect("Configure a comparison viewport for the Radio case");
        self.page.set_viewport(width, height).unwrap();
        self.settle();
        ready(())
    }

    fn groups(&mut self) -> impl Future<Output = GroupReading> {
        ready(GroupReading {
            choices: CHOICES.map(|choice| {
                let id = choice_name(choice);
                RenderedChoice {
                    choice,
                    checked: self.read_checked(id),
                    disabled: self.read_disabled(id),
                }
            }),
            accessible: self.read_accessible_radios(),
            error: self.read_surface_error(),
        })
    }

    fn layout(&mut self) -> impl Future<Output = LayoutReading> {
        ready(LayoutReading {
            delivery: self.read_group_orientation([
                Choice::Standard,
                Choice::Express,
                Choice::Pickup,
            ]),
            billing: self.read_group_orientation([
                Choice::Monthly,
                Choice::Yearly,
                Choice::Lifetime,
            ]),
            billing_fits_panel: self.billing_fits_panel(),
        })
    }

    fn descriptions(&mut self) -> impl Future<Output = [Description; 3]> {
        ready(
            [
                "radio-standard-description",
                "radio-express-description",
                "radio-pickup-description",
            ]
            .map(|id| {
                let value = self
                    .page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{id}'); \
                            if (!el) return null; \
                            const r = el.getBoundingClientRect(); \
                            return {{ text: (el.textContent || '').trim(), visible: r.width > 0 && r.height > 0 }}; \
                        }})()"
                    ))
                    .ok();
                Description {
                    text: value
                        .as_ref()
                        .and_then(|entry| entry.get("text"))
                        .and_then(serde_json::Value::as_str)
                        .map(ToOwned::to_owned),
                    visible: value
                        .as_ref()
                        .and_then(|entry| entry.get("visible"))
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(false),
                }
            }),
        )
    }

    fn focus(&mut self) -> impl Future<Output = Option<Focus>> {
        let active_id = self
            .page
            .eval("document.activeElement?.id || ''")
            .ok()
            .and_then(|value| value.as_str().map(ToOwned::to_owned));
        let Some(name) = active_id.filter(|id| !id.is_empty()) else {
            return ready(None);
        };
        if name == control_name(Control::Card) {
            return ready(Some(Focus::Card));
        }
        ready(
            CHOICES
                .into_iter()
                .find(|&choice| name == choice_name(choice))
                .map(Focus::Choice),
        )
    }

    fn preview_express_checked(&mut self) -> impl Future<Output = Option<bool>> {
        ready(self.read_checked(control_name(Control::PreviewExpress)))
    }

    fn size_selected(&mut self, size: Size) -> impl Future<Output = Option<bool>> {
        let expected = size_label(size);
        let selected = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const trigger = document.getElementById('radio-size'); \
                    if (!trigger) return null; \
                    return (trigger.textContent || '').trim() === '{expected}'; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_bool());
        ready(selected)
    }

    fn section_text(&mut self, id: &str) -> impl Future<Output = Option<String>> {
        let text = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return null; \
                    return (el.textContent || '').trim(); \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_str().map(ToOwned::to_owned));
        ready(text)
    }
}

macro_rules! register_web_case {
    ($name:ident => $scenario:ident $(($index:literal))? $(at $width:literal, $height:literal)?) => {
        #[test]
        fn $name() {
            let viewport = register_web_case!(@viewport $($width, $height)?);
            let ctx = foundation_core::env::host();
            let app = component_explorer::server::app(ctx.clone()).unwrap();
            run_browser(app, ctx, |_, page, address| {
                page.goto(address).unwrap();
                wait_until_ready(page);
                let mut driver = WebRadio::new(page, viewport);
                block_on_future_scoped(RadioSpec::new(&mut driver).$scenario($($index)?));
            });
        }
    };
    (@viewport) => { None };
    (@viewport $width:literal, $height:literal) => { Some(($width, $height)) };
}

mod web_server {
    use super::*;

    register_web_case!(read_delivery_descriptions => descriptions_explain_delivery_options);
    register_web_case!(choose_express => express_replaces_standard_and_keeps_billing);
    register_web_case!(click_disabled_pickup => clicking_pickup_keeps_express_and_billing);
    register_web_case!(try_pickup_with_enter => pickup_rejects_keyboard_activation);
    register_web_case!(choose_monthly => changing_billing_keeps_express(0));
    register_web_case!(choose_lifetime => changing_billing_keeps_express(1));
    register_web_case!(choose_yearly => changing_billing_keeps_express(2));
    register_web_case!(choose_standard => standard_replaces_express_and_keeps_billing);
    register_web_case!(down_moves_from_standard_to_express => keyboard_moves_focus_to_the_next_choice(0));
    register_web_case!(tab_moves_to_selected_yearly => keyboard_moves_focus_to_the_next_choice(1));
    register_web_case!(right_moves_from_yearly_to_lifetime => keyboard_moves_focus_to_the_next_choice(2));
    register_web_case!(shift_tab_returns_to_selected_express => keyboard_moves_focus_to_the_next_choice(3));
    register_web_case!(down_skips_disabled_pickup => keyboard_moves_focus_to_the_next_choice(4));
    register_web_case!(up_skips_disabled_pickup => up_skips_pickup_and_keeps_the_billing_choice);
    register_web_case!(choose_extra_small_in_narrow_view => changing_size_preserves_both_choices(0) at 640, 760);
    register_web_case!(choose_small_in_narrow_view => changing_size_preserves_both_choices(1) at 640, 760);
    register_web_case!(choose_medium_in_narrow_view => changing_size_preserves_both_choices(2) at 640, 760);
    register_web_case!(choose_large_in_narrow_view => changing_size_preserves_both_choices(3) at 640, 760);
    register_web_case!(choose_extra_small_in_wide_view => changing_size_preserves_both_choices(0) at 1320, 1000);
    register_web_case!(choose_small_in_wide_view => changing_size_preserves_both_choices(1) at 1320, 1000);
    register_web_case!(choose_medium_in_wide_view => changing_size_preserves_both_choices(2) at 1320, 1000);
    register_web_case!(choose_large_in_wide_view => changing_size_preserves_both_choices(3) at 1320, 1000);
    register_web_case!(orientations_in_narrow_view => the_two_groups_follow_their_orientations at 640, 760);
    register_web_case!(orientations_in_wide_view => the_two_groups_follow_their_orientations at 1320, 1000);
    register_web_case!(billing_fits_in_narrow_view => the_billing_choices_fit_in_the_panel at 640, 760);
    register_web_case!(billing_fits_in_wide_view => the_billing_choices_fit_in_the_panel at 1320, 1000);
    register_web_case!(open_detail_after_preview_selection => opening_detail_keeps_the_preview_choice);
    register_web_case!(go_back_after_detail_selection => going_back_keeps_express_and_restores_card_focus);
    register_web_case!(reopen_detail => reopening_detail_keeps_both_choices);
    register_web_case!(reset_after_reopening => reset_restores_both_defaults);
    register_web_case!(headings_and_descriptions => headings_and_descriptions_match_radio_cards);
    register_web_case!(reset_in_detail => reset_in_detail_restores_both_defaults);
}
