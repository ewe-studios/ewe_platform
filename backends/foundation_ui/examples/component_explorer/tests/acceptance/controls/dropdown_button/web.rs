//! Run the shared `DropdownButton` executable specification against the live Web host.

use std::future::Future;

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    dsl::{DropdownButtonSpec, Step},
    protocol::{Check, DropdownButtonPanel, Group, Input},
    spec::{
        DEFAULT_GALLERY, DISMISS_OPEN_MENUS, EXPORT_PRIMARY_AND_MENU, OUTSIDE_CLICK_DISMISSES_MENU,
        RECENT_PRIMARY_AND_MENU, SAVE_PRIMARY_AND_MENU, TOOLBAR_COMPACT_AND_ALL_SIZES,
        TOOLBAR_DISABLED_BLOCKS_CONTROLS, TOOLBAR_LOADING_ONLY_SAVE_BUSY,
        TOOLBAR_SELECTED_AND_SHADOW, TOOLBAR_SIZE_SELECTION,
    },
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

const OPTION_IDS: [&str; 5] = [
    "dropdown-option-disabled",
    "dropdown-option-loading",
    "dropdown-option-selected",
    "dropdown-option-compact",
    "dropdown-option-shadow",
];

const SIZE_IDS: [&str; 4] = [
    "dropdown-size-xs",
    "dropdown-size-small",
    "dropdown-size-medium",
    "dropdown-size-large",
];

struct WebDropdownButton<'a> {
    page: &'a Page<'a>,
}

impl WebDropdownButton<'_> {
    fn settle(&self) {
        let _ = self.page.wait_for_reactive(25, 2_000);
    }

    fn wait_for_element(&self, id: &str) {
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
        .unwrap_or_else(|error| panic!("Expected element #{id}: {error}"));
    }

    fn click_button(&self, id: &str) {
        self.wait_for_element(id);
        let selector = format!("#{id}");
        let is_disabled = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return false; \
                    return Boolean(el.disabled) || el.getAttribute('aria-disabled') === 'true' || el.classList.contains('button-demo-disabled'); \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        if is_disabled {
            let _ = self
                .page
                .eval(&format!("document.getElementById('{id}')?.click()"));
        } else {
            let control = self.page.locator(&selector);
            control
                .scroll_into_view()
                .unwrap_or_else(|error| panic!("Scroll #{id} into view: {error}"));
            control
                .click()
                .unwrap_or_else(|error| panic!("Click #{id}: {error}"));
        }
        self.settle();
    }

    fn verify_all_menus_closed(&self) {
        let script = r"(() => {
            const ids = [
                'dropdown-export-menu',
                'dropdown-save-menu',
                'dropdown-recent-menu',
                'dropdown-options-menu',
                'dropdown-size-menu',
            ];
            return ids.every((id) => document.getElementById(id) === null);
        })()";
        block_on_future_scoped(self.page.wait_for_observation(
            "all dropdown menus closed",
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(script)
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| {
            let open = self.page.eval(
                r"['dropdown-export-menu','dropdown-save-menu','dropdown-recent-menu','dropdown-options-menu','dropdown-size-menu'].filter((id) => document.getElementById(id) !== null)",
            );
            panic!("Expected all dropdown menus closed (open: {open:?}): {error}");
        });
    }

    fn verify_menu_open(&self, group: Group, expected: &[&str]) {
        let key = group.key();
        let expected_json = serde_json::to_string(expected).unwrap();
        let script = format!(
            r"(() => {{
                const menu = document.getElementById('dropdown-{key}-menu');
                if (!menu) return false;
                const expected = {expected_json};
                for (let i = 0; i < expected.length; i++) {{
                    const item = document.getElementById(`dropdown-{key}-item-${{i}}`);
                    if (!item || item.textContent.trim() !== expected[i]) return false;
                }}
                return document.getElementById(`dropdown-{key}-item-${{expected.length}}`) === null;
            }})()"
        );
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("dropdown-{key}-menu open with {expected:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&script)
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| {
            let observed = self.page.eval(&format!(
                r"(() => {{
                    const menu = document.getElementById('dropdown-{key}-menu');
                    if (!menu) return null;
                    return Array.from(menu.querySelectorAll('button')).map((el) => el.textContent.trim());
                }})()"
            ));
            panic!("Expected dropdown-{key}-menu {expected:?} (observed {observed:?}): {error}");
        });
    }

    fn verify_checkable_menu(&self, menu_id: &str, item_ids: &[&str], expected: &[(&str, bool)]) {
        let ids_json = serde_json::to_string(item_ids).unwrap();
        let expected_json = serde_json::to_string(expected).unwrap();
        let script = format!(
            r"(() => {{
                if (!document.getElementById('{menu_id}')) return false;
                const ids = {ids_json};
                const expected = {expected_json};
                if (ids.length !== expected.length) return false;
                for (let i = 0; i < ids.length; i++) {{
                    const el = document.getElementById(ids[i]);
                    if (!el) return false;
                    const text = el.textContent.replace('✓', '').trim();
                    const checked = el.getAttribute('aria-pressed') === 'true'
                        || el.getAttribute('aria-checked') === 'true'
                        || el.dataset.checked === 'true';
                    if (text !== expected[i][0] || checked !== expected[i][1]) return false;
                }}
                return true;
            }})()"
        );
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("{menu_id} entries {expected:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&script)
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| {
            let observed = self.page.eval(&format!(
                r"(() => {{
                    const ids = {ids_json};
                    return ids.map((id) => {{
                        const el = document.getElementById(id);
                        if (!el) return null;
                        return [
                            el.textContent.trim(),
                            el.getAttribute('aria-pressed'),
                            el.getAttribute('aria-checked'),
                        ];
                    }});
                }})()"
            ));
            panic!("Expected {menu_id} {expected:?} (observed {observed:?}): {error}");
        });
    }

    fn verify_disabled(&self, group: Group, expected: bool) {
        let key = group.key();
        let script = format!(
            r"(() => {{
                const p = document.getElementById('dropdown-{key}-primary');
                const a = document.getElementById('dropdown-{key}-arrow');
                if (!p || !a) return false;
                const isOff = (el) => Boolean(el.disabled)
                    || el.getAttribute('aria-disabled') === 'true'
                    || el.classList.contains('button-demo-disabled');
                return isOff(p) === {expected} && isOff(a) === {expected};
            }})()"
        );
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("dropdown-{key} disabled == {expected}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&script)
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected dropdown-{key} disabled={expected}: {error}"));
    }

    fn verify_busy(&self, group: Group, expected: bool) {
        let key = group.key();
        let script =
            format!("(document.getElementById('dropdown-{key}-loader') !== null) === {expected}");
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("dropdown-{key} busy == {expected}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&script)
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected dropdown-{key} busy={expected}: {error}"));
    }

    fn verify_selected(&self, group: Group, expected: bool) {
        let key = group.key();
        let script = format!(
            r"(() => {{
                const p = document.getElementById('dropdown-{key}-primary');
                const a = document.getElementById('dropdown-{key}-arrow');
                if (!p || !a) return false;
                const isSel = (el) => el.getAttribute('aria-pressed') === 'true'
                    || el.classList.contains('button-demo-selected');
                return isSel(p) === {expected} && isSel(a) === {expected};
            }})()"
        );
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("dropdown-{key} selected == {expected}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&script)
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected dropdown-{key} selected={expected}: {error}"));
    }
}

impl DropdownButtonPanel for WebDropdownButton<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::ChoosePrimary(group) => {
                self.click_button(&format!("dropdown-{}-primary", group.key()));
            }
            Input::OpenMenu(group) => {
                self.click_button(&format!("dropdown-{}-arrow", group.key()));
            }
            Input::ChooseItem(group, index) => {
                self.click_button(&format!("dropdown-{}-item-{index}", group.key()));
            }
            Input::OpenOptions => self.click_button("dropdown-options"),
            Input::ToggleOption(option) => self.click_button(option.id()),
            Input::OpenSizes => self.click_button("dropdown-size"),
            Input::ChooseSize(size) => self.click_button(size.id()),
            Input::Dismiss => {
                let target = self
                    .page
                    .eval("document.activeElement?.id || ''")
                    .ok()
                    .and_then(|value| value.as_str().map(ToOwned::to_owned))
                    .filter(|id| !id.is_empty())
                    .map_or_else(|| "body".to_owned(), |id| format!("#{id}"));
                let _ = self.page.locator(&target).press("Escape");
                self.settle();
            }
            Input::ClickOutside => {
                self.page
                    .locator("#dropdown-last-prefix")
                    .click()
                    .expect("Click outside open dropdown menu");
                self.settle();
            }
        }
        std::future::ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::LastAction(expected) => read(self.page, "dropdown-last", expected),
            Check::MenuOpen(group, items) => self.verify_menu_open(group, items),
            Check::AllMenusClosed => self.verify_all_menus_closed(),
            Check::OptionsMenu(expected) => {
                self.verify_checkable_menu("dropdown-options-menu", &OPTION_IDS, expected);
            }
            Check::SizesMenu(expected) => {
                self.verify_checkable_menu("dropdown-size-menu", &SIZE_IDS, expected);
            }
            Check::SizeLabel(expected) => read(self.page, "dropdown-size", expected),
            Check::PrimaryLabel(group, expected) => {
                read(
                    self.page,
                    &format!("dropdown-{}-primary", group.key()),
                    expected,
                );
            }
            Check::Disabled(group, expected) => self.verify_disabled(group, expected),
            Check::Busy(group, expected) => self.verify_busy(group, expected),
            Check::Selected(group, expected) => self.verify_selected(group, expected),
        }
        std::future::ready(())
    }
}

fn run_web_scenario(steps: &[Step]) {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "DropdownButton");
        read(page, "panel-title", "DropdownButton");
        let mut driver = WebDropdownButton { page };
        block_on_future_scoped(DropdownButtonSpec::new(&mut driver).run(steps));
    });
}

#[test]
fn default_gallery_renders_split_buttons() {
    run_web_scenario(DEFAULT_GALLERY);
}

#[test]
fn export_primary_and_menu_actions_update_report() {
    run_web_scenario(EXPORT_PRIMARY_AND_MENU);
}

#[test]
fn save_primary_and_menu_actions_update_report() {
    run_web_scenario(SAVE_PRIMARY_AND_MENU);
}

#[test]
fn recent_primary_and_menu_actions_update_report() {
    run_web_scenario(RECENT_PRIMARY_AND_MENU);
}

#[test]
fn escape_dismisses_open_dropdown_menus() {
    run_web_scenario(DISMISS_OPEN_MENUS);
}

#[test]
fn outside_click_dismisses_open_dropdown_menu() {
    run_web_scenario(OUTSIDE_CLICK_DISMISSES_MENU);
}

#[test]
fn toolbar_size_menu_switches_to_large() {
    run_web_scenario(TOOLBAR_SIZE_SELECTION);
}

#[test]
fn toolbar_disabled_blocks_all_split_buttons() {
    run_web_scenario(TOOLBAR_DISABLED_BLOCKS_CONTROLS);
}

#[test]
fn toolbar_loading_marks_only_save_busy_and_keeps_menu_openable() {
    run_web_scenario(TOOLBAR_LOADING_ONLY_SAVE_BUSY);
}

#[test]
fn toolbar_selected_and_shadow_options_toggle_cleanly() {
    run_web_scenario(TOOLBAR_SELECTED_AND_SHADOW);
}

#[test]
fn toolbar_compact_and_all_sizes_toggle_cleanly() {
    run_web_scenario(TOOLBAR_COMPACT_AND_ALL_SIZES);
}
