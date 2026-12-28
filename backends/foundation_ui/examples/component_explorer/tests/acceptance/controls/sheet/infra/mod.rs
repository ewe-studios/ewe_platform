//! Drive the Sheet gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{point, px, size, HeadlessDesktop};

use super::protocol::{Input, Rect, SheetPanel};

pub(super) struct SimulatedSheet<const SERVER: bool>(DesktopSheet);

pub(super) struct DesktopSheet {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedSheet<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopSheet { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopSheet {
        &mut self.0
    }
}

fn type_into_field(app: &mut HeadlessDesktop, id: &str, text: &str) {
    assert!(app.focus_named(id), "Focus {id}");
    let existing = app.draft_value(id).map_or(0, |value| value.chars().count());
    for _ in 0..existing {
        app.press_key("backspace");
    }
    for ch in text.chars() {
        app.press_key(&ch.to_string());
    }
    app.press_key("enter");
}

impl SheetPanel for DesktopSheet {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenSheetPanel => self.app.enter_named("Sheet"),
            Input::OpenOptions => self.app.enter_named("sheet-options"),
            Input::ToggleOverlayClosable => {
                self.app.enter_named("sheet-option-overlay-closable")
            }
            Input::OpenLeft => self.app.enter_named("sheet-open-left"),
            Input::OpenTop => self.app.enter_named("sheet-open-top"),
            Input::OpenRight => {
                if self.app.focused_name().as_deref() == Some("sheet-focus-input") {
                    self.app.invoke_named("sheet-open-right")
                } else {
                    self.app.enter_named("sheet-open-right")
                }
            }
            Input::OpenBottom => self.app.enter_named("sheet-open-bottom"),
            Input::OpenScrollable => self.app.enter_named("sheet-open-scrollable"),
            Input::TypeName(text) => {
                type_into_field(&mut self.app, "sheet-name-input", text);
                true
            }
            Input::SearchFood(query) => {
                type_into_field(&mut self.app, "sheet-food-search", query);
                true
            }
            Input::SelectSushi => self.app.enter_named("sheet-food-row-43"),
            Input::LikeSushi => self.app.enter_named("sheet-food-like-43"),
            Input::TestNotification => self.app.enter_named("sheet-test-notification"),
            Input::OpenConfirmDialog => self.app.enter_named("sheet-open-confirm-dialog"),
            Input::ConfirmOk => self.app.enter_named("sheet-confirm-ok"),
            Input::ConfirmSheet => self.app.enter_named("sheet-confirm"),
            Input::CancelSheet => self.app.enter_named("sheet-cancel"),
            Input::PressEscape => {
                self.app.press_key("escape");
                true
            }
            Input::ClickBackdrop => {
                let Some(panel) = self.app.named_bounds("sheet-panel") else {
                    return ready(false);
                };
                let outside = if f32::from(panel.left()) > 20.0 {
                    point(px(10.0), px(200.0))
                } else {
                    point(px(1100.0), px(200.0))
                };
                self.app.pointer_press(outside);
                self.app.pointer_release(outside);
                true
            }
            Input::ScrollToBottomLine => {
                if let Some(bounds) = self.app.named_bounds("sheet-body") {
                    self.app
                        .scroll_to_offset("sheet-body", px(f32::from(bounds.size.height) * 20.0));
                    true
                } else {
                    false
                }
            }
            Input::FocusDraftAndType(text) => {
                type_into_field(&mut self.app, "sheet-focus-input", text);
                true
            }
            Input::TestAction => self.app.enter_named("sheet-test-action"),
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

    fn viewport(&mut self) -> impl Future<Output = Rect> {
        ready(Rect {
            left: 0.0,
            top: 0.0,
            width: 1141.0,
            height: 1399.0,
        })
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.app.named_bounds(name).is_some())
    }

    fn is_focused(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.app.focused_name().as_deref() == Some(name))
    }

    fn is_checked(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.app.checked_flag(name))
    }

    fn input_value(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.draft_value(name))
    }

    fn count_prefix(&mut self, prefix: &str) -> impl Future<Output = usize> {
        ready(
            self.app
                .displayed_descendants("sheet-food-list")
                .into_iter()
                .filter(|(id, _)| id.starts_with(prefix))
                .count(),
        )
    }
}
