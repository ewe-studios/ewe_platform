//! Drive the Questionnaire gallery through `HeadlessDesktop` in local and signed server modes.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{Input, QuestionnairePanel, Rect, SizeChoice};

pub(super) struct SimulatedQuestionnaire<const SERVER: bool>(DesktopQuestionnaire);

pub(super) struct DesktopQuestionnaire {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedQuestionnaire<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopQuestionnaire { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopQuestionnaire {
        &mut self.0
    }
}

fn choice_id(choice: SizeChoice) -> &'static str {
    match choice {
        SizeChoice::XSmall => "questionnaire-size-xsmall",
        SizeChoice::Small => "questionnaire-size-small",
        SizeChoice::Medium => "questionnaire-size-medium",
        SizeChoice::Large => "questionnaire-size-large",
    }
}

impl QuestionnairePanel for DesktopQuestionnaire {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenQuestionnaire => self.app.enter_named("Questionnaire"),
            Input::OpenSizeMenu => self.app.enter_named("questionnaire-size"),
            Input::SelectSize(choice) => self.app.enter_named(choice_id(choice)),
            Input::Enter(name) => self.app.enter_named(name),
            Input::Focus(name) => self.app.focus_named(name),
            Input::TypeText(name, text) => {
                if self.app.focus_named(name) {
                    for ch in text.chars() {
                        if ch == ' ' {
                            self.app.press_key("space");
                        } else {
                            self.app.press_key(&ch.to_string());
                        }
                    }
                    true
                } else {
                    false
                }
            }
            Input::PressKey(key) => {
                self.app.press_key(key);
                true
            }
            Input::AdvanceMs(ms) => {
                self.app.advance_animation(Duration::from_millis(ms));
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

    fn value(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.named_value(name))
    }

    fn draft(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.draft_value(name))
    }

    fn enabled(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.app.named_enabled(name))
    }

    fn checked(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(
            self.app
                .selected_flag(name)
                .or_else(|| self.app.checked_flag(name)),
        )
    }

    fn focused(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.app.focused_name())
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.app.named_bounds(name).is_some())
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        ready(self.app.named_bounds(name).map(|b| Rect {
            left: f32::from(b.left()),
            top: f32::from(b.top()),
            width: f32::from(b.size.width),
            height: f32::from(b.size.height),
        }))
    }

    fn menu_checked(&mut self, choice: SizeChoice) -> impl Future<Output = Option<bool>> {
        ready(self.app.checked_flag(choice_id(choice)))
    }
}
