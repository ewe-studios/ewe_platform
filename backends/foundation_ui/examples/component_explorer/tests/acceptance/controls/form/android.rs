//! Run the shared Form executable specification on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use super::{
    protocol::{FormPanel, FormSizeOption, Input, Rect},
    spec::FormSpec,
};
use crate::support::android::AndroidExplorerDriver;

fn size_id(option: FormSizeOption) -> &'static str {
    match option {
        FormSizeOption::XSmall => "form-size-xsmall",
        FormSizeOption::Small => "form-size-small",
        FormSizeOption::Medium => "form-size-medium",
        FormSizeOption::Large => "form-size-large",
    }
}

struct AndroidForm {
    driver: AndroidExplorerDriver,
}

impl AndroidForm {
    fn launch(mode: VisualRenderMode) -> Self {
        let driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        Self { driver }
    }

    fn tap_id(&self, id: &str) -> bool {
        let Ok(_) = self.driver.scroll_to(id) else {
            return false;
        };
        if self.driver.tap(id).is_err() {
            return false;
        }
        let _ = self.driver.wait_for_settled();
        true
    }
}

impl FormPanel for AndroidForm {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenForm => self.driver.open_component("Form").is_ok(),
            Input::ToggleTheme => {
                if self.driver.tap("mobile-theme-toggle").is_ok() {
                    let _ = self.driver.wait_for_settled();
                    true
                } else {
                    false
                }
            }
            Input::OpenSizeMenu => self.tap_id("form-size"),
            Input::SelectSize(opt) => self.tap_id(size_id(opt)),
            Input::OpenOptions => self.tap_id("form-options"),
            Input::ToggleHorizontal => self.tap_id("form-option-horizontal"),
            Input::ToggleColumns => self.tap_id("form-option-columns"),
            Input::OpenTitleSelect => self.tap_id("form-title-select-trigger"),
            Input::SelectTitle(title) => self.tap_id(&format!("form-title-select-{title}")),
            Input::TypeInto(id, text) => {
                let _ = self.driver.scroll_to(id);
                let typed = self.driver.type_text(id, text).is_ok();
                let _ = self.driver.wait_for_settled();
                typed
            }
            Input::AppendInto(id, suffix) => {
                let _ = self.driver.scroll_to(id);
                let ok = self.driver.tap(id).is_ok()
                    && self.driver.press_key("KEYCODE_MOVE_END").is_ok()
                    && self.driver.ui().input_text(suffix).is_ok();
                let _ = self.driver.wait_for_settled();
                ok
            }
            Input::OpenBirthday => {
                self.tap_id("form-birthday-open")
                    && self.driver.wait_for_id("form-birthday-popup").is_ok()
            }
            Input::SelectBirthdayDay(y, m, d) => {
                self.tap_id(&format!("form-birthday-{y:04}-{m:02}-{d:02}"))
                    && self
                        .driver
                        .wait_for_id_absent("form-birthday-popup")
                        .is_ok()
            }
            Input::ToggleNewsletter => self.tap_id("form-newsletter"),
            Input::ToggleFutureEvents => self.tap_id("form-future-events"),
            Input::OpenColor => {
                self.tap_id("form-theme-color")
                    && self.driver.wait_for_id("form-color-popup").is_ok()
            }
            Input::SelectColorSwatch(id) => {
                self.tap_id(id) && self.driver.wait_for_id_absent("form-color-popup").is_ok()
            }
        };
        ready(ok)
    }

    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        let _ = self.driver.scroll_to(name);
        ready(
            self.driver
                .text(name)
                .ok()
                .flatten()
                .map(|value| value.trim().to_owned()),
        )
    }

    fn draft(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        let _ = self.driver.scroll_to(name);
        ready(self.driver.text(name).ok().flatten())
    }

    fn placeholder(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        let _ = self.driver.scroll_to(name);
        ready(self.driver.text(name).ok().flatten())
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        let _ = self.driver.scroll_to(name);
        #[allow(
            clippy::cast_precision_loss,
            reason = "Android screen pixel coordinates fit cleanly in f32"
        )]
        ready(self.driver.bounds(name).ok().flatten().map(|b| Rect {
            left: b.left as f32,
            top: b.top as f32,
            width: b.width() as f32,
            height: b.height() as f32,
        }))
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.driver.is_visible(name).unwrap_or(false))
    }

    fn is_checked(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        let _ = self.driver.scroll_to(name);
        ready(self.driver.is_checked(name).ok().flatten())
    }

    fn is_dark(&mut self) -> impl Future<Output = bool> {
        let dark = self
            .driver
            .text("mobile-theme-toggle")
            .ok()
            .flatten()
            .is_some_and(|label| label.trim() == "Light");
        ready(dark)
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

macro_rules! register_android_case {
    ($mode:expr, $scenario:ident) => {
        #[valtron_test]
        fn $scenario() {
            block_on_future_scoped(async {
                let mut panel = AndroidForm::launch($mode);
                FormSpec::new(&mut panel).$scenario().await;
                panel
                    .driver
                    .close()
                    .expect("Close Android Component Explorer after Form scenario");
            });
        }
    };
}

macro_rules! register_android_modes {
    ($($scenario:ident),+ $(,)?) => {
        mod server_rendered {
            use super::*;

            $(register_android_case!(VisualRenderMode::ServerRendered, $scenario);)+
        }

        mod on_device {
            use super::*;

            $(register_android_case!(VisualRenderMode::OnDevice, $scenario);)+
        }
    };
}

register_android_modes!(
    open_and_inspect_initial_values,
    title_options_and_selection,
    horizontal_and_multiple_columns,
    linked_choices_birthday_and_color,
    sizes_scale_email_height,
    headings_and_descriptions,
);
