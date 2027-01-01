//! Run the shared `Notification` acceptance scenarios against the live Web host.

use std::future::{ready, Future};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveNotificationPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

const PLACEMENT_IDS: [&str; 8] = [
    "notif-menu-place-top-left",
    "notif-menu-place-top-center",
    "notif-menu-place-top-right",
    "notif-menu-place-left-center",
    "notif-menu-place-right-center",
    "notif-menu-place-bottom-left",
    "notif-menu-place-bottom-center",
    "notif-menu-place-bottom-right",
];

const MAX_ITEM_IDS: [&str; 5] = [
    "notif-menu-max-1",
    "notif-menu-max-2",
    "notif-menu-max-3",
    "notif-menu-max-5",
    "notif-menu-max-10",
];

struct WebNotification<'a> {
    page: &'a Page<'a>,
}

impl WebNotification<'_> {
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

    fn scroll_into_view(&self, id: &str) {
        self.wait_for_element(id);
        self.page
            .locator(&format!("#{id}"))
            .scroll_into_view()
            .unwrap_or_else(|error| panic!("Scroll #{id} into view: {error}"));
    }

    fn click_id(&self, id: &str) {
        self.scroll_into_view(id);
        let before = self.frame_seq();
        self.page
            .locator(&format!("#{id}"))
            .click()
            .unwrap_or_else(|error| panic!("Click #{id}: {error}"));
        self.wait_for_frame_after(before);
        self.settle();
    }

    fn dismiss_card(&self, card_id: &str, close_id: &str) {
        self.wait_for_element(card_id);
        self.page
            .locator(&format!("#{card_id}"))
            .hover()
            .unwrap_or_else(|error| panic!("Hover #{card_id}: {error}"));
        self.wait_for_element(close_id);
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("revealed #{close_id}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{close_id}'); \
                            if (!el) return false; \
                            const cs = getComputedStyle(el); \
                            return parseFloat(cs.opacity) > 0.5 && cs.pointerEvents !== 'none'; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Wait for revealed #{close_id}: {error}"));
        let before = self.frame_seq();
        self.page
            .locator(&format!("#{close_id}"))
            .click()
            .unwrap_or_else(|error| panic!("Click #{close_id}: {error}"));
        self.wait_for_frame_after(before);
        self.settle();
    }

    fn verify_visible(&self, id: &str) {
        self.scroll_into_view(id);
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("visible #{id}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{id}'); \
                            if (!el) return false; \
                            const r = el.getBoundingClientRect(); \
                            return r.width > 0 && r.height > 0; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected visible #{id}: {error}"));
    }

    fn verify_present(&self, id: &str, expected: bool) {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} present == {expected}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(document.getElementById('{id}') !== null) === {expected}"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} present={expected}: {error}"));
    }

    fn verify_hidden_from_display(&self, id: &str) {
        let script = format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                if (!el) return true; \
                const style = getComputedStyle(el); \
                const r = el.getBoundingClientRect(); \
                return style.display === 'none' || (r.width === 0 && r.height === 0); \
            }})()"
        );
        let hidden = self
            .page
            .eval(&script)
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        assert!(
            hidden,
            "Expected synthetic timer node #{id} to stay hidden from Web display"
        );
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
                    const labelEl = document.getElementById(ids[i] + '-label');
                    const rawText = labelEl ? labelEl.textContent : (el.getAttribute('aria-label') || el.textContent || '');
                    const text = rawText.replace('✓', '').trim();
                    const checkEl = document.getElementById(ids[i] + '-check');
                    const checked = Boolean(checkEl)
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
        .unwrap_or_else(|error| panic!("Expected {menu_id} {expected:?}: {error}"));
    }
}

impl LiveNotificationPanel for WebNotification<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::OpenPlacement => self.click_id("notif-placement-btn"),
            Input::ChoosePlacement(option) => self.click_id(option.menu_id()),
            Input::OpenMaxItems => self.click_id("notif-max-btn"),
            Input::ChooseMaxItems(option) => self.click_id(option.menu_id()),
            Input::Tap(id) => self.click_id(id),
            Input::DismissCard(card_id, close_id) => self.dismiss_card(card_id, close_id),
            Input::ToggleTheme => self.click_id("catalog-theme"),
        }
        ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Title(expected) => read(self.page, "panel-title", expected),
            Check::Description(expected) => {
                self.scroll_into_view("panel-description");
                read(self.page, "panel-description", expected);
            }
            Check::PlacementLabel(expected) => {
                self.scroll_into_view("notif-placement-btn");
                read(self.page, "notif-placement-btn", expected);
            }
            Check::MaxItemsLabel(expected) => {
                self.scroll_into_view("notif-max-btn");
                read(self.page, "notif-max-btn", expected);
            }
            Check::ElementVisible(id) => self.verify_visible(id),
            Check::ElementPresent(id, expected) => self.verify_present(id, expected),
            Check::ElementHiddenFromDisplay(id) => self.verify_hidden_from_display(id),
            Check::PlacementMenu(expected) => {
                self.verify_checkable_menu("notif-placement-menu", &PLACEMENT_IDS, expected);
            }
            Check::MaxItemsMenu(expected) => {
                self.verify_checkable_menu("notif-max-menu", &MAX_ITEM_IDS, expected);
            }
            Check::MenusClosed => {
                self.verify_present("notif-placement-menu", false);
                self.verify_present("notif-max-menu", false);
            }
            Check::TextEquals(id, expected) => {
                self.scroll_into_view(id);
                read(self.page, id, expected);
            }
            Check::IsDark(expected) => {
                let script = format!(
                    "(() => {{ \
                        const htmlTheme = document.documentElement.dataset.theme; \
                        const baseDark = htmlTheme === 'dark' || document.documentElement.classList.contains('dark'); \
                        const opposite = document.getElementById('component-catalog')?.classList.contains('gallery-opposite') ?? false; \
                        return (baseDark !== opposite) === {expected}; \
                    }})()"
                );
                block_on_future_scoped(self.page.wait_for_observation(
                    &format!("theme dark == {expected}"),
                    TIMEOUT,
                    POLL,
                    || {
                        self.page
                            .eval(&script)
                            .map(|value| (value.as_bool() == Some(true)).then_some(()))
                    },
                ))
                .unwrap_or_else(|error| panic!("Expected theme dark={expected}: {error}"));
            }
        }
        ready(())
    }
}

fn run_web_case(scenario: Scenario) {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "Notification");
        read(page, "panel-title", "Notification");
        let mut driver = WebNotification { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn all_cards_and_variants_render() {
    run_web_case(Scenario::AllCardsAndVariants);
}

#[test]
fn default_and_semantic_types_render_and_dismiss() {
    run_web_case(Scenario::DefaultAndSemanticTypes);
}

#[test]
fn unique_keyed_and_max_items_limits_work() {
    run_web_case(Scenario::UniqueKeyedAndLimits);
}

#[test]
fn action_lifecycle_placement_custom_and_manual_work() {
    run_web_case(Scenario::ActionLifecyclePlacementCustomAndManual);
}

#[test]
fn theme_toggle_switches_appearance_and_restores() {
    run_web_case(Scenario::ThemeToggle);
}
