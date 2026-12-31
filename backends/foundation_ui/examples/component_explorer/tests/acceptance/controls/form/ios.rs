//! Run the shared Form executable specification against the live iOS Simulator.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use super::{
    protocol::{FormPanel, FormSizeOption, Input, Rect},
    spec::FormSpec,
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;

fn size_id(option: FormSizeOption) -> &'static str {
    match option {
        FormSizeOption::XSmall => "form-size-xsmall",
        FormSizeOption::Small => "form-size-small",
        FormSizeOption::Medium => "form-size-medium",
        FormSizeOption::Large => "form-size-large",
    }
}

struct IosForm<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosForm<'_> {
    fn is_visible_element(
        state: &foundation_ui_native::infrastructure::testing::ios::IosElementState,
    ) -> bool {
        state.exists
            && state.hittable
            && state
                .frame
                .is_some_and(|frame| frame.y >= 0.0 && frame.width > 0.0 && frame.height > 0.0)
    }

    async fn scroll_to_element(&mut self, id: &str) -> bool {
        if let Ok(state) = self.driver.read_element(id).await {
            if Self::is_visible_element(&state) {
                return true;
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let direction = match self.driver.read_element(id).await {
                Ok(state) if Self::is_visible_element(&state) => return true,
                Ok(state) if state.exists && state.frame.is_some_and(|frame| frame.y < 0.0) => {
                    "down"
                }
                _ => "up",
            };
            let _ = self.driver.scroll(direction, None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_visible_element(&state) {
                    return true;
                }
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_visible_element(&state) {
                    return true;
                }
            }
        }
        false
    }

    async fn tap_id(&mut self, id: &str) -> bool {
        if !self.scroll_to_element(id).await {
            return false;
        }
        if self.driver.tap(id).await.is_err() {
            return false;
        }
        let _ = self.driver.wait_settled().await;
        true
    }
}

impl FormPanel for IosForm<'_> {
    async fn act(&mut self, input: Input) -> bool {
        match input {
            Input::OpenForm => self.driver.open_panel("Form").await.is_ok(),
            Input::ToggleTheme => {
                if self.driver.tap("ewe-appearance-toggle").await.is_ok() {
                    let _ = self.driver.wait_settled().await;
                    true
                } else {
                    false
                }
            }
            Input::OpenSizeMenu => self.tap_id("form-size").await,
            Input::SelectSize(opt) => self.tap_id(size_id(opt)).await,
            Input::OpenOptions => self.tap_id("form-options").await,
            Input::ToggleHorizontal => self.tap_id("form-option-horizontal").await,
            Input::ToggleColumns => self.tap_id("form-option-columns").await,
            Input::OpenTitleSelect => self.tap_id("form-title-select-trigger").await,
            Input::SelectTitle(title) => self.tap_id(&format!("form-title-select-{title}")).await,
            Input::TypeInto(id, text) => {
                if !self.scroll_to_element(id).await {
                    return false;
                }
                let _ = self.driver.clear_text(id).await;
                let ok = self.driver.type_text(id, text).await.is_ok();
                let _ = self.driver.wait_settled().await;
                ok
            }
            Input::AppendInto(id, suffix) => {
                if !self.scroll_to_element(id).await {
                    return false;
                }
                let existing = self
                    .driver
                    .read_element(id)
                    .await
                    .ok()
                    .and_then(|state| state.value)
                    .unwrap_or_default();
                let combined = format!("{existing}{suffix}");
                let _ = self.driver.clear_text(id).await;
                let ok = self.driver.type_text(id, &combined).await.is_ok();
                let _ = self.driver.wait_settled().await;
                ok
            }
            Input::OpenBirthday => self.tap_id("form-birthday-open").await,
            Input::SelectBirthdayDay(y, m, d) => {
                self.tap_id(&format!("form-birthday-{y:04}-{m:02}-{d:02}"))
                    .await
            }
            Input::ToggleNewsletter => self.tap_id("form-newsletter").await,
            Input::ToggleFutureEvents => self.tap_id("form-future-events").await,
            Input::OpenColor => self.tap_id("form-theme-color").await,
            Input::SelectColorSwatch(id) => self.tap_id(id).await,
        }
    }

    async fn text(&mut self, name: &str) -> Option<String> {
        let mut state = self.driver.read_element(name).await.ok()?;
        if !state.exists {
            let _ = self.scroll_to_element(name).await;
            state = self.driver.read_element(name).await.ok()?;
            if !state.exists {
                return None;
            }
        }
        let text = if state.label.trim().is_empty() {
            state.value.unwrap_or_default()
        } else {
            state.label
        };
        Some(text.trim().to_owned())
    }

    async fn draft(&mut self, name: &str) -> Option<String> {
        let mut state = self.driver.read_element(name).await.ok()?;
        if !state.exists {
            let _ = self.scroll_to_element(name).await;
            state = self.driver.read_element(name).await.ok()?;
            if !state.exists {
                return None;
            }
        }
        state.value.or(Some(state.label))
    }

    async fn placeholder(&mut self, name: &str) -> Option<String> {
        let mut state = self.driver.read_element(name).await.ok()?;
        if !state.exists {
            let _ = self.scroll_to_element(name).await;
            state = self.driver.read_element(name).await.ok()?;
            if !state.exists {
                return None;
            }
        }
        state.value.or(Some(state.label))
    }

    async fn bounds(&mut self, name: &str) -> Option<Rect> {
        let description = format!("iOS element #{name} bounds");
        let state = match self
            .driver
            .wait_for_element(name, &description, |state| {
                state.exists && state.frame.is_some()
            })
            .await
        {
            Ok(state) => state,
            Err(_) => {
                let _ = self.scroll_to_element(name).await;
                self.driver
                    .wait_for_element(name, &description, |state| {
                        state.exists && state.frame.is_some()
                    })
                    .await
                    .ok()?
            }
        };
        let frame = state.frame?;
        #[allow(
            clippy::cast_possible_truncation,
            reason = "iOS element frame points fit cleanly in f32"
        )]
        Some(Rect {
            left: frame.x as f32,
            top: frame.y as f32,
            width: frame.width as f32,
            height: frame.height as f32,
        })
    }

    async fn has_node(&mut self, name: &str) -> bool {
        self.driver
            .read_element(name)
            .await
            .is_ok_and(|state| state.exists)
    }

    async fn is_checked(&mut self, name: &str) -> Option<bool> {
        let mut state = self.driver.read_element(name).await.ok()?;
        if !state.exists {
            let _ = self.scroll_to_element(name).await;
            state = self.driver.read_element(name).await.ok()?;
            if !state.exists {
                return None;
            }
        }
        if state.selected {
            return Some(true);
        }
        match state.value.as_deref() {
            Some("1" | "true" | "on") => Some(true),
            _ => Some(false),
        }
    }

    async fn is_dark(&mut self) -> bool {
        self.driver
            .read_element("ewe-appearance-toggle")
            .await
            .is_ok_and(|state| state.exists && state.label.to_ascii_lowercase().contains("light"))
    }

    fn fill_color(&mut self, _name: &str) -> impl Future<Output = Option<[f32; 4]>> {
        ready(None)
    }

    fn border_color(&mut self, _name: &str) -> impl Future<Output = Option<[f32; 4]>> {
        ready(None)
    }

    fn enforces_desktop_px(&self) -> bool {
        false
    }

    fn supports_paint_inspection(&self) -> bool {
        false
    }
}

macro_rules! register_ios_case {
    ($mode:expr, $scenario:ident) => {
        #[valtron_test]
        fn $scenario() {
            block_on_future_scoped(async {
                let mut driver = IosExplorerDriver::start($mode)
                    .await
                    .unwrap_or_else(|error| panic!("Start iOS Explorer ({:?}): {error}", $mode));
                let mut panel = IosForm {
                    driver: &mut driver,
                };
                FormSpec::new(&mut panel).$scenario().await;
                driver.finish().await.expect("Finish iOS Explorer session");
            });
        }
    };
}

macro_rules! register_ios_modes {
    ($($scenario:ident),+ $(,)?) => {
        mod server_rendered {
            use super::*;

            $(register_ios_case!(VisualRenderMode::ServerRendered, $scenario);)+
        }

        mod on_device {
            use super::*;

            $(register_ios_case!(VisualRenderMode::OnDevice, $scenario);)+
        }
    };
}

register_ios_modes!(
    open_and_inspect_initial_values,
    title_options_and_selection,
    horizontal_and_multiple_columns,
    linked_choices_birthday_and_color,
    sizes_scale_email_height,
    headings_and_descriptions,
);
