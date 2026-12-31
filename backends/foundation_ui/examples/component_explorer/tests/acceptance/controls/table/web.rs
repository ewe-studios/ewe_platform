//! Run the shared `Table` acceptance scenarios against the live Web host.

use std::future::{ready, Future};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveTablePanel, Rect, TableSection},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

struct WebTable<'a> {
    page: &'a Page<'a>,
}

impl WebTable<'_> {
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
                            if (!el || el.closest('[hidden], [inert]')) return false; \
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

    fn verify_hidden_or_absent(&self, id: &str) {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} hidden or absent"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{id}'); \
                            if (!el) return true; \
                            return Boolean(el.closest('[hidden]')) || getComputedStyle(el).display === 'none'; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} hidden or absent: {error}"));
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
                    const checked = Boolean(document.getElementById(ids[i] + '-check'))
                        || el.getAttribute('aria-pressed') === 'true'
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

    fn parse_rgb(&self, id: &str, property: &str) -> [u8; 3] {
        let value = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return null; \
                    const raw = getComputedStyle(el).{property}; \
                    const m = raw.match(/rgba?\\((\\d+),\\s*(\\d+),\\s*(\\d+)/); \
                    return m ? [Number(m[1]), Number(m[2]), Number(m[3])] : null; \
                }})()"
            ))
            .unwrap_or_else(|error| panic!("Read {property} on #{id}: {error}"));
        let arr = value
            .as_array()
            .unwrap_or_else(|| panic!("Expected RGB array for #{id} {property}, got {value}"));
        [
            u8::try_from(arr[0].as_u64().unwrap()).expect("RGB red fits in u8"),
            u8::try_from(arr[1].as_u64().unwrap()).expect("RGB green fits in u8"),
            u8::try_from(arr[2].as_u64().unwrap()).expect("RGB blue fits in u8"),
        ]
    }

    fn row_id(section: TableSection, row: usize) -> String {
        match section {
            TableSection::Default => format!("table-default-row-{row}"),
            TableSection::Bordered => format!("table-bordered-row-{row}"),
        }
    }
}

impl LiveTablePanel for WebTable<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::OpenSizeMenu => self.click_id("table-size"),
            Input::ChooseSize(size) => self.click_id(size.id()),
            Input::HoverRow(section, row) => {
                let id = Self::row_id(section, row);
                self.scroll_into_view(&id);
                self.page
                    .locator(&format!("#{id}"))
                    .hover()
                    .unwrap_or_else(|error| panic!("Hover #{id}: {error}"));
                self.settle();
            }
            Input::HoverAway => {
                self.scroll_into_view("panel-title");
                self.page
                    .locator("#panel-title")
                    .hover()
                    .unwrap_or_else(|error| panic!("Hover away onto #panel-title: {error}"));
                self.settle();
            }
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
            Check::ElementVisible(id) => self.verify_visible(id),
            Check::ElementPresent(id, expected) => self.verify_present(id, expected),
            Check::ElementHiddenOrAbsent(id) => self.verify_hidden_or_absent(id),
            Check::TextEquals(id, expected) => {
                self.scroll_into_view(id);
                read(self.page, id, expected);
            }
            Check::MenuChecked(menu_id, item_ids, expected) => {
                self.verify_checkable_menu(menu_id, item_ids, expected);
            }
            Check::TagSemanticColor(row, kind) => {
                let id = format!("table-default-row-{row}-tag");
                self.scroll_into_view(&id);
                let [r, g, b] = self.parse_rgb(&id, "borderColor");
                match kind {
                    "green" => assert!(
                        g > r && g > b,
                        "Expected green border on #{id}: {r},{g},{b}"
                    ),
                    "amber" => assert!(
                        r > g && g > b,
                        "Expected amber border on #{id}: {r},{g},{b}"
                    ),
                    "red" => assert!(r > g && r > b, "Expected red border on #{id}: {r},{g},{b}"),
                    _ => panic!("Unknown semantic color {kind}"),
                }
            }
            Check::BorderedRowsStriped => {
                for row in 1..=6 {
                    let id = Self::row_id(TableSection::Bordered, row);
                    self.scroll_into_view(&id);
                    let rgb = self.parse_rgb(&id, "backgroundColor");
                    let expected = if row % 2 == 0 {
                        [250, 250, 250]
                    } else {
                        [255, 255, 255]
                    };
                    assert_eq!(rgb, expected, "Bordered row {row} stripe fill");
                }
            }
            Check::HoveredRowHighlighted(section, row) => {
                let id = Self::row_id(section, row);
                let rgb = self.parse_rgb(&id, "backgroundColor");
                assert_ne!(
                    rgb,
                    [255, 255, 255],
                    "Hovered {id} should highlight above plain white"
                );
            }
            Check::UnhoveredRowRestored(section, row) => {
                let id = Self::row_id(section, row);
                let rgb = self.parse_rgb(&id, "backgroundColor");
                let expected = if matches!(section, TableSection::Bordered) && row % 2 == 0 {
                    [250, 250, 250]
                } else {
                    [255, 255, 255]
                };
                assert_eq!(rgb, expected, "Unhovered {id} background restored");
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

    fn bounds(&mut self, id: &str) -> impl Future<Output = Option<Rect>> {
        self.scroll_into_view(id);
        let value = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return null; \
                    const r = el.getBoundingClientRect(); \
                    return {{ left: r.left, top: r.top, width: r.width, height: r.height }}; \
                }})()"
            ))
            .ok();
        #[allow(clippy::cast_possible_truncation)]
        let rect = value.and_then(|v| {
            Some(Rect {
                left: v.get("left")?.as_f64()? as f32,
                top: v.get("top")?.as_f64()? as f32,
                width: v.get("width")?.as_f64()? as f32,
                height: v.get("height")?.as_f64()? as f32,
            })
        });
        ready(rect)
    }
}

fn run_web_case(scenario: Scenario) {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "Table");
        read(page, "panel-title", "Table");
        let mut driver = WebTable { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn all_cards_and_variants_render() {
    run_web_case(Scenario::AllCardsAndVariants);
}

#[test]
fn rows_status_and_bordered_content_render() {
    run_web_case(Scenario::RowsStatusAndBorderedContent);
}

#[test]
fn size_menu_scales_rows_and_keeps_tag_height() {
    run_web_case(Scenario::SizeMenuAndDensityScaling);
}

#[test]
fn stripes_and_hover_render() {
    run_web_case(Scenario::StripesAndHover);
}

#[test]
fn theme_toggle_switches_appearance_and_restores() {
    run_web_case(Scenario::ThemeToggle);
}
