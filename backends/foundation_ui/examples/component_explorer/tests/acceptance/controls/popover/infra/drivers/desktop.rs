//! Apply Popover inputs and read the desktop observations.

use std::future::{ready, Future};
use std::time::Duration;

use foundation_ui_native::desktop::HeadlessDesktop;

use crate::simulated_popover::{bounds, click, enter, panel, redraw, resize, scroll_list_to_end};

use super::super::super::{
    dsl::Start,
    protocol::{Action, Anchor, Control, PopoverPanel},
};

pub(in crate::popover) struct DesktopPopover {
    app: HeadlessDesktop,
}

impl DesktopPopover {
    pub(in crate::popover) async fn setup(server: bool, start: Start) -> Self {
        let app = match start {
            Start::Explorer => crate::explorer(server).await,
            Start::Panel => panel(server).await,
            Start::WidePanel | Start::NarrowPanel => {
                let mut app = panel(server).await;
                let (width, height) = match start {
                    Start::WidePanel => (1320., 1000.),
                    _ => (640., 760.),
                };
                resize(&mut app, width, height);
                app
            }
        };
        Self { app }
    }
}

fn name(control: Control) -> String {
    let id = match control {
        Control::DefaultTrigger => "popover-default",
        Control::Greeting => "popover-open",
        Control::Close => "popover-close",
        Control::Form => "popover-edit",
        Control::DraftInput => "popover-input",
        Control::Submit => "popover-submit",
        Control::List => "popover-list",
        Control::Search => "popover-search",
        Control::ListItem(index) => return format!("popover-item-{index}"),
        Control::ContextTrigger => "popover-right",
        Control::Dismiss => "popover-dismiss",
        Control::Style => "popover-style",
        Control::AsyncMenu => "popover-async",
        Control::Copy => "popover-copy",
        Control::Submenu => "popover-submenu",
        Control::Loading => "popover-loading",
        Control::LoadedItem(index) => return format!("popover-loaded-{index}"),
        Control::Free => "popover-free",
        Control::Bounded => "popover-bounded",
        Control::Arrow => "popover-arrow",
        Control::Placement(anchor) => {
            let edge = match anchor {
                Anchor::TopLeft => "TopLeft",
                Anchor::TopCenter => "TopCenter",
                Anchor::TopRight => "TopRight",
                Anchor::LeftCenter => "LeftCenter",
                Anchor::RightCenter => "RightCenter",
                Anchor::BottomLeft => "BottomLeft",
                Anchor::BottomCenter => "BottomCenter",
                Anchor::BottomRight => "BottomRight",
            };
            return format!("popover-{edge}");
        }
    };
    id.to_owned()
}

impl PopoverPanel for DesktopPopover {
    fn act(&mut self, action: Action) -> impl Future<Output = Option<bool>> {
        match action {
            Action::OpenPanel => return ready(Some(enter(&mut self.app, "Popover"))),
            Action::Enter(control) => return ready(Some(enter(&mut self.app, &name(control)))),
            Action::Click(control) => click(&mut self.app, &name(control)),
            Action::SecondaryClick(control) => {
                let point = bounds(&self.app, &name(control)).center();
                self.app.pointer_secondary_click(point);
                redraw(&mut self.app);
            }
            Action::Escape | Action::Confirm | Action::ContextKey => {
                let key = match action {
                    Action::Escape => "escape",
                    Action::Confirm => "enter",
                    _ => "shift-f10",
                };
                self.app.press_key(key);
                redraw(&mut self.app);
            }
            Action::Type(text) => {
                for character in text.chars() {
                    let mut buffer = [0; 4];
                    self.app.press_key(character.encode_utf8(&mut buffer));
                }
                redraw(&mut self.app);
            }
            Action::ScrollListToEnd => scroll_list_to_end(&mut self.app),
            Action::WaitHalfSecond => {
                self.app.advance_animation(Duration::from_millis(500));
                redraw(&mut self.app);
            }
        }
        ready(None)
    }

    fn is_open(&mut self) -> impl Future<Output = bool> {
        ready(self.app.named_bounds("popover-form").is_some())
    }

    fn shows_text(&mut self, text: &str) -> impl Future<Output = bool> {
        ready(
            self.app
                .current_accessibility_tree()
                .expect("Read the accessibility tree")
                .contains(text),
        )
    }

    fn is_visible(&mut self, control: Control) -> impl Future<Output = bool> {
        ready(self.app.named_bounds(&name(control)).is_some())
    }

    fn has_focus(&mut self, control: Control) -> impl Future<Output = bool> {
        ready(self.app.focused_name().as_deref() == Some(name(control).as_str()))
    }

    fn draft(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.app.draft_value("popover-input"))
    }

    fn result(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.app.named_text("popover-result"))
    }

    fn arrow_enabled(&mut self) -> impl Future<Output = Option<bool>> {
        ready(self.app.checked_flag("popover-arrow"))
    }
}
