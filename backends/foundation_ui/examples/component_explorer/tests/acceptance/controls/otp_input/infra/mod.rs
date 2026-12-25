//! Drive the `OtpInput` gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{Input, OtpInputPanel, OtpSizeOption, Rect};

pub(super) struct SimulatedOtpInput<const SERVER: bool>(DesktopOtpInput);

pub(super) struct DesktopOtpInput {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedOtpInput<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopOtpInput { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopOtpInput {
        &mut self.0
    }
}

fn size_id(option: OtpSizeOption) -> &'static str {
    match option {
        OtpSizeOption::XSmall => "otp-input-size-xsmall",
        OtpSizeOption::Small => "otp-input-size-small",
        OtpSizeOption::Medium => "otp-input-size-medium",
        OtpSizeOption::Large => "otp-input-size-large",
    }
}

impl OtpInputPanel for DesktopOtpInput {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenOtpInput => self.app.enter_named("OtpInput"),
            Input::OpenSizeMenu => self.app.enter_named("otp-input-size"),
            Input::SelectSize(option) => self.app.enter_named(size_id(option)),
            Input::OpenOptions => self.app.enter_named("otp-input-options"),
            Input::ToggleMasked => self.app.enter_named("otp-input-option-masked"),
            Input::ClickCell(id) => self.app.enter_named(id),
            Input::TypeKeys(keys) => {
                for ch in keys.chars() {
                    self.app.press_key(&ch.to_string());
                }
                true
            }
            Input::PressKey(key) => {
                self.app.press_key(key);
                true
            }
            Input::PasteInto(id, text) => {
                if !self.app.focus_named(id) {
                    return ready(false);
                }
                self.app.seed_clipboard(text);
                #[cfg(target_os = "macos")]
                self.app.press_key("cmd-v");
                #[cfg(not(target_os = "macos"))]
                self.app.press_key("ctrl-v");
                true
            }
        };
        self.app.redraw();
        ready(ok)
    }

    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(
            self.app
                .named_text(name)
                .or_else(|| self.app.hidden_text(name)),
        )
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        ready(self.app.named_bounds(name).map(|b| Rect {
            left: f32::from(b.left()),
            top: f32::from(b.top()),
            width: f32::from(b.size.width),
            height: f32::from(b.size.height),
        }))
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.app.named_bounds(name).is_some())
    }

    fn enabled(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.app.named_enabled(name))
    }

    fn is_checked(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.app.checked_flag(name))
    }

    fn focused(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.app.focused_name())
    }

    fn menu_mark(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.named_menu_mark(name))
    }

    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.image_source(name))
    }
}
