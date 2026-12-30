//! Run the shared `Tree` acceptance scenarios against the live Web host.

use std::future::{ready, Future};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveTreePanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

struct WebTree<'a> {
    page: &'a Page<'a>,
}

impl WebTree<'_> {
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
                            if (!el) return false; \
                            const r = el.getBoundingClientRect(); \
                            return r.width > 0 && r.height > 0 && !el.hidden; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected visible #{id}: {error}"));
    }

    fn verify_absent(&self, id: &str) {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("absent #{id}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!("document.getElementById('{id}') === null"))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected absent #{id}: {error}"));
    }

    fn verify_text(&self, id: &str, expected: &str) {
        self.wait_for_element(id);
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} text == {expected:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(document.getElementById('{id}')?.textContent ?? '').trim()"
                    ))
                    .map(|value| (value.as_str() == Some(expected)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} text {expected:?}: {error}"));
    }

    fn right_click_id(&self, id: &str) {
        self.wait_for_element(id);
        let before = self.frame_seq();
        self.page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) throw new Error('Missing #{id}'); \
                    el.scrollIntoView({{ block: 'start' }}); \
                    el.dispatchEvent(new MouseEvent('contextmenu', {{ bubbles: true, cancelable: true, button: 2 }})); \
                }})()"
            ))
            .unwrap_or_else(|error| panic!("Right-click #{id}: {error}"));
        self.wait_for_frame_after(before);
        self.settle();
    }

    fn focus_id(&self, id: &str) {
        self.scroll_into_view(id);
        self.page
            .eval(&format!("document.getElementById('{id}')?.focus()"))
            .unwrap_or_else(|error| panic!("Focus #{id}: {error}"));
    }

    fn press_key_on_focused(&self, key: &str, expect_frame: bool) {
        let before = self.frame_seq();
        self.page
            .eval(&format!(
                "(() => {{ \
                    const el = document.activeElement; \
                    if (!el) throw new Error('No activeElement'); \
                    el.dispatchEvent(new KeyboardEvent('keydown', {{ key: '{key}', bubbles: true, cancelable: true }})); \
                }})()"
            ))
            .unwrap_or_else(|error| panic!("Press key {key}: {error}"));
        if expect_frame {
            self.wait_for_frame_after(before);
        }
        self.settle();
    }

    fn active_element_id(&self) -> Option<String> {
        self.page
            .eval("document.activeElement?.id ?? ''")
            .ok()
            .and_then(|value| value.as_str().map(String::from))
            .filter(|id| !id.is_empty())
    }
}

impl LiveTreePanel for WebTree<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Click(id) => self.click_id(id),
            Input::ToggleTheme => self.click_id("catalog-theme"),
        }
        ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Visible(id) => self.verify_visible(id),
            Check::Absent(id) => self.verify_absent(id),
            Check::Text(id, expected) => self.verify_text(id, expected),
            Check::ThemeDark(expected) => {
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
        click(page, "Tree");
        read(page, "panel-title", "Tree");
        let mut driver = WebTree { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn initial_hierarchy_renders() {
    run_web_case(Scenario::InitialHierarchy);
}

#[test]
fn expand_select_and_collapse_src_works() {
    run_web_case(Scenario::ExpandSelectAndCollapseSrc);
}

#[test]
fn nested_paths_and_story_branch_work() {
    run_web_case(Scenario::NestedPathsAndStoryBranch);
}

#[test]
fn collapse_and_reexpand_crates_works() {
    run_web_case(Scenario::CollapseAndReexpandCrates);
}

#[test]
fn select_root_and_theme_toggle_work() {
    run_web_case(Scenario::SelectRootAndThemeToggle);
}

#[test]
fn context_menu_and_keyboard_navigation_work() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "Tree");
        read(page, "panel-title", "Tree");
        let driver = WebTree { page };

        // Keyboard navigation: Right expands src, Right focuses tree.rs, Down/Up move focus.
        driver.focus_id("tree-select-src");
        driver.press_key_on_focused("ArrowRight", true);
        driver.verify_visible("tree-select-tree-rs");

        driver.focus_id("tree-select-src");
        driver.press_key_on_focused("ArrowRight", false);
        assert_eq!(
            driver.active_element_id().as_deref(),
            Some("tree-select-tree-rs")
        );

        driver.press_key_on_focused("ArrowDown", false);
        assert_eq!(
            driver.active_element_id().as_deref(),
            Some("tree-select-mod-rs")
        );

        driver.press_key_on_focused("ArrowUp", false);
        assert_eq!(
            driver.active_element_id().as_deref(),
            Some("tree-select-tree-rs")
        );

        // Space selects focused file, Enter triggers Rename command.
        driver.press_key_on_focused(" ", true);
        driver.verify_text("tree-index", "Selected Index: 4");
        driver.focus_id("tree-select-tree-rs");
        driver.press_key_on_focused("Enter", true);
        driver.verify_text(
            "tree-last-action",
            "Renaming: tree.rs (gpui-component/crates/component/src/tree.rs)",
        );
        driver.verify_text("tree-action-count", "Commands: 1");

        // Right-click on file opens context menu with Open and Copy submenu.
        driver.right_click_id("tree-select-tree-rs");
        driver.verify_visible("tree-open");
        driver.verify_visible("tree-rename");
        driver.verify_visible("tree-copy");
        driver.verify_visible("tree-delete");
        driver.click_id("tree-copy");
        driver.verify_visible("tree-copy-name");
        driver.verify_visible("tree-copy-path");
        driver.click_id("tree-copy-path");
        driver.verify_absent("tree-open");
        driver.verify_text(
            "tree-last-action",
            "Copying path: gpui-component/crates/component/src/tree.rs",
        );
        driver.verify_text("tree-action-count", "Commands: 2");

        // Right-click on folder omits Open, and Escape closes the menu.
        driver.right_click_id("tree-select-src");
        driver.verify_absent("tree-open");
        driver.verify_visible("tree-rename");
        driver.press_key_on_focused("Escape", true);
        driver.verify_absent("tree-rename");

        // Left arrow collapses expanded folder.
        driver.focus_id("tree-select-src");
        driver.press_key_on_focused("ArrowLeft", true);
        driver.verify_absent("tree-select-tree-rs");
    });
}
