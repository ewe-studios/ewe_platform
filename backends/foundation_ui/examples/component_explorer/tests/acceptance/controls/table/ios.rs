//! Run the shared `Table` acceptance scenarios against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    live_protocol::{Check, Input, LiveTablePanel, Rect},
    live_spec::{run_scenario, Scenario},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

struct IosTable<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosTable<'_> {
    fn is_visible_element(state: &IosElementState) -> bool {
        state.exists
            && (state.hittable || !state.enabled)
            && state.frame.is_some_and(|frame| {
                frame.y >= 0.0
                    && frame.y < MAX_VIEWPORT_HEIGHT
                    && frame.width > 0.0
                    && frame.height > 0.0
            })
    }

    fn is_tappable_element(state: &IosElementState) -> bool {
        state.exists
            && state.hittable
            && state.frame.is_some_and(|frame| {
                frame.y >= 0.0
                    && frame.y < MAX_VIEWPORT_HEIGHT
                    && frame.width > 0.0
                    && frame.height > 0.0
            })
    }

    async fn scroll_to_element(&mut self, id: &str, require_hittable: bool) -> bool {
        let ready = if require_hittable {
            Self::is_tappable_element
        } else {
            Self::is_visible_element
        };
        if let Ok(state) = self.driver.read_element(id).await {
            if ready(&state) {
                return true;
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let direction = match self.driver.read_element(id).await {
                Ok(state) if ready(&state) => return true,
                Ok(state) if state.exists && state.frame.is_some_and(|frame| frame.y < 0.0) => {
                    "down"
                }
                _ => "up",
            };
            let _ = self.driver.scroll(direction, None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if ready(&state) {
                    return true;
                }
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if ready(&state) {
                    return true;
                }
            }
        }
        false
    }

    async fn wait_for_text(&mut self, id: &str, expected: &str) {
        let _ = self.scroll_to_element(id, false).await;
        let description = format!("iOS #{id} text == {expected:?}");
        self.driver
            .wait_for_element(id, &description, |state| {
                state.exists
                    && (state.label.trim() == expected
                        || state.value.as_deref().map(str::trim) == Some(expected))
            })
            .await
            .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
    }

    async fn verify_checkable_menu(
        &mut self,
        menu_id: &str,
        item_ids: &[&str],
        expected: &[(&str, bool)],
    ) {
        let _ = self.scroll_to_element(menu_id, false).await;
        let mut ids = Vec::with_capacity(item_ids.len() * 2 + 1);
        ids.push(menu_id.to_owned());
        for &id in item_ids {
            ids.push(id.to_owned());
            ids.push(format!("{id}-check"));
        }
        let id_refs: Vec<&str> = ids.iter().map(String::as_str).collect();
        let description = format!("iOS {menu_id} entries {expected:?}");
        self.driver
            .wait_for_elements(&id_refs, &description, |states| {
                if states.len() != id_refs.len() || !states[0].exists {
                    return false;
                }
                expected.iter().enumerate().all(|(i, (label, checked))| {
                    let state = &states[1 + i * 2];
                    let check_icon = &states[2 + i * 2];
                    let text = state.label.replace('✓', "");
                    let is_checked =
                        check_icon.exists || state.selected || state.label.contains('✓');
                    state.exists && text.trim() == *label && is_checked == *checked
                })
            })
            .await
            .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
    }
}

impl LiveTablePanel for IosTable<'_> {
    fn supports_hover(&self) -> bool {
        false
    }

    async fn act(&mut self, input: Input) {
        match input {
            Input::Observe | Input::HoverRow(_, _) | Input::HoverAway => {}
            Input::OpenSizeMenu => {
                assert!(
                    self.scroll_to_element("table-size", true).await,
                    "Locate hittable iOS table-size"
                );
                self.driver
                    .tap("table-size")
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS table-size: {error}"));
            }
            Input::ChooseSize(size) => {
                let id = size.id();
                assert!(
                    self.scroll_to_element(id, true).await,
                    "Locate hittable iOS {id}"
                );
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
            }
            Input::ToggleTheme => {
                assert!(
                    self.scroll_to_element("ewe-appearance-toggle", true).await,
                    "Locate hittable iOS ewe-appearance-toggle"
                );
                self.driver
                    .tap("ewe-appearance-toggle")
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS ewe-appearance-toggle: {error}"));
            }
        }
        let _ = self.driver.wait_settled().await;
    }

    async fn verify(&mut self, check: Check) {
        match check {
            Check::Title(expected) => self.wait_for_text("panel-title", expected).await,
            Check::Description(expected) => {
                self.wait_for_text("panel-description", expected).await;
            }
            Check::ElementVisible(id) => {
                let visible = self.scroll_to_element(id, false).await;
                assert!(visible, "Expected iOS element {id} to be visible");
            }
            Check::ElementPresent(id, expected) => {
                if expected {
                    let _ = self.scroll_to_element(id, false).await;
                    self.driver
                        .wait_for_element(id, &format!("iOS #{id} present"), |state| state.exists)
                        .await
                        .unwrap_or_else(|error| panic!("Expected iOS {id} present: {error}"));
                } else {
                    self.driver
                        .wait_for_element(id, &format!("iOS #{id} absent"), |state| !state.exists)
                        .await
                        .unwrap_or_else(|error| panic!("Expected iOS {id} absent: {error}"));
                }
            }
            Check::ElementHiddenOrAbsent(id) => {
                self.driver
                    .wait_for_element(id, &format!("iOS #{id} absent"), |state| {
                        !state.exists || !state.hittable
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected iOS {id} hidden/absent: {error}"));
            }
            Check::TextEquals(id, expected) => self.wait_for_text(id, expected).await,
            Check::MenuChecked(menu_id, item_ids, expected) => {
                self.verify_checkable_menu(menu_id, item_ids, expected)
                    .await;
            }
            Check::TagSemanticColor(row, _) => {
                let id = format!("table-default-row-{row}-tag");
                assert!(
                    self.scroll_to_element(&id, false).await,
                    "Expected iOS tag {id} visible"
                );
            }
            Check::BorderedRowsStriped
            | Check::HoveredRowHighlighted(_, _)
            | Check::UnhoveredRowRestored(_, _) => {}
            Check::IsDark(expected) => {
                let _ = self.scroll_to_element("ewe-appearance-toggle", false).await;
                let description = format!("iOS theme dark == {expected}");
                self.driver
                    .wait_for_element("ewe-appearance-toggle", &description, |state| {
                        state.exists
                            && state.label.to_ascii_lowercase().contains("light") == expected
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
        }
    }

    #[allow(clippy::cast_possible_truncation)]
    async fn bounds(&mut self, id: &str) -> Option<Rect> {
        let _ = self.scroll_to_element(id, false).await;
        let state = self.driver.read_element(id).await.ok()?;
        let frame = state.frame?;
        #[allow(clippy::cast_possible_truncation)]
        Some(Rect {
            left: frame.x as f32,
            top: frame.y as f32,
            width: frame.width as f32,
            height: frame.height as f32,
        })
    }
}

fn run_ios_case(mode: VisualRenderMode, scenario: Scenario) {
    block_on_future_scoped(async move {
        let mut driver = IosExplorerDriver::start(mode)
            .await
            .unwrap_or_else(|error| panic!("Start iOS Explorer ({mode:?}): {error}"));
        driver
            .open_panel("Table")
            .await
            .expect("Open Table panel on iOS");
        let mut panel = IosTable {
            driver: &mut driver,
        };
        run_scenario(&mut panel, scenario).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_table_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_cards_and_variants_render() {
                run_ios_case($mode, Scenario::AllCardsAndVariants);
            }

            #[valtron_test]
            fn rows_status_and_bordered_content_render() {
                run_ios_case($mode, Scenario::RowsStatusAndBorderedContent);
            }

            #[valtron_test]
            fn size_menu_scales_rows_and_keeps_tag_height() {
                run_ios_case($mode, Scenario::SizeMenuAndDensityScaling);
            }

            #[valtron_test]
            fn stripes_and_hover_render() {
                run_ios_case($mode, Scenario::StripesAndHover);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_ios_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

ios_table_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_table_scenarios!(on_device, VisualRenderMode::OnDevice);
