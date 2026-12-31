//! Drive the Textarea gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{Input, Rect, SizeOption, TextareaPanel, TokenKindOption};

pub(super) struct SimulatedTextarea<const SERVER: bool>(DesktopTextarea);

pub(super) struct DesktopTextarea {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedTextarea<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(2800.)));
        Self(DesktopTextarea { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopTextarea {
        &mut self.0
    }
}

fn size_id(option: SizeOption) -> &'static str {
    match option {
        SizeOption::XSmall => "textarea-size-xsmall",
        SizeOption::Small => "textarea-size-small",
        SizeOption::Medium => "textarea-size-medium",
        SizeOption::Large => "textarea-size-large",
    }
}

fn token_btn_id(kind: TokenKindOption) -> &'static str {
    match kind {
        TokenKindOption::Command => "textarea-tokens-cmd",
        TokenKindOption::Image => "textarea-tokens-img",
        TokenKindOption::Skill => "textarea-tokens-skill",
        TokenKindOption::Mention => "textarea-tokens-mention",
    }
}

impl TextareaPanel for DesktopTextarea {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenTextarea => self.app.enter_named("Textarea"),
            Input::OpenSizeMenu => self.app.enter_named("textarea-size"),
            Input::SelectSize(opt) => self.app.enter_named(size_id(opt)),
            Input::FocusField(id) => self.app.focus_named(id),
            Input::TypeText(text) => {
                for ch in text.chars() {
                    self.app.press_key(&ch.to_string());
                }
                true
            }
            Input::PressKey(key) => {
                self.app.press_key(key);
                true
            }
            Input::ClickButton(id) => self.app.enter_named(id),
            Input::SecondaryClick(id) => {
                let Some(bounds) = self.app.named_bounds(id) else {
                    return ready(false);
                };
                self.app.pointer_secondary_click(bounds.center());
                true
            }
            Input::InsertToken(kind) => self.app.enter_named(token_btn_id(kind)),
            Input::TapTokenChip(index) => self
                .app
                .enter_named(&format!("textarea-tokens-chip-{index}")),
            Input::PasteText(id, text) => {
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

    fn draft(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.draft_value(name))
    }

    fn placeholder(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.named_input_placeholder(name))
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

    fn menu_mark(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.named_menu_mark(name))
    }

    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.image_source(name))
    }
}
