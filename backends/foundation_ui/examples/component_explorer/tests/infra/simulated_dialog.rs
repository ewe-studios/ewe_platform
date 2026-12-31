//! Connect Dialog actions and observations to the simulated desktop.

use foundation_ui_native::desktop::{point, px, HeadlessDesktop};
use gpui::{size, Bounds, Modifiers, Pixels, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};
use std::future::{ready, Future};

use crate::dialog::protocol::{Action, DialogPanel, Key, Layout, Target};

pub(crate) struct DesktopDialog {
    app: HeadlessDesktop,
    draft: Option<String>,
}

impl DesktopDialog {
    pub(crate) async fn setup(server: bool, width: Option<f32>) -> Self {
        let mut app = crate::explorer(server).await;
        assert!(app.enter_named("Dialog"), "Open Dialog");
        app.redraw();
        assert_eq!(app.surface_error(), None);
        if let Some(width) = width {
            app.resize(size(px(width), px(720.)));
        }
        Self { app, draft: None }
    }

    fn bounds(&self, target: Target) -> Bounds<Pixels> {
        self.app
            .named_bounds(name(target))
            .unwrap_or_else(|| panic!("Measure {target:?}"))
    }

    fn first_row(&self) -> Bounds<Pixels> {
        self.app
            .named_bounds("dialog-row-1")
            .expect("Measure row 1")
    }

    fn last_row(&self) -> Option<Bounds<Pixels>> {
        self.app.named_bounds("dialog-row-14")
    }
}

pub(crate) fn wheel_rows(app: &mut HeadlessDesktop, viewport: Bounds<Pixels>) {
    for _ in 0..4 {
        if app
            .named_bounds("dialog-row-14")
            .is_some_and(|row| inside_viewport(row, viewport))
        {
            break;
        }
        app.scroll_event(ScrollEvent {
            position: viewport.center(),
            delta: ScrollDelta::Pixels(gpui::point(px(0.), px(-480.))),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        app.redraw();
    }
}

fn inside_viewport(row: Bounds<Pixels>, viewport: Bounds<Pixels>) -> bool {
    row.top() >= viewport.top() && row.bottom() <= viewport.bottom()
}

fn name(target: Target) -> &'static str {
    match target {
        Target::Open => "dialog-open",
        Target::Other => "dialog-other-open",
        Target::Untitled => "dialog-untitled",
        Target::Restart => "dialog-custom",
        Target::Reset => "dialog-reset",
        Target::Scroll => "dialog-scroll",
        Target::Table => "dialog-table",
        Target::SelectableText => "dialog-text",
        Target::Padding => "dialog-padding",
        Target::Style => "dialog-style",
        Target::Compact => "dialog-width",
        Target::Content => "dialog-content",
        Target::Title => "dialog-title",
        Target::HeaderClose => "dialog-header-close",
        Target::Draft => "dialog-draft",
        Target::DraftStatus => "dialog-draft-status",
        Target::Reply => "dialog-form-input",
        Target::Birth => "dialog-birth",
        Target::Cancel => "dialog-close",
        Target::Confirm => "dialog-confirm",
        Target::Result => "dialog-result",
        Target::Count => "dialog-count",
        Target::Rows => "dialog-rows",
        Target::Notes => "dialog-notes",
        Target::Brief => "dialog-brief",
        Target::TableRow2 => "dialog-table-row-2",
        Target::Message => "dialog-message",
        Target::Options => "dialog-options",
        Target::OptionsMenu => "dialog-options-menu",
        Target::OptOverlay => "dialog-option-overlay",
        Target::OptClosable => "dialog-option-closable",
        Target::OptCloseButton => "dialog-option-close-button",
        Target::OptKeyboard => "dialog-option-keyboard",
        Target::EntranceSlide => "dialog-entrance-slide",
        Target::EntranceFade => "dialog-entrance-fade",
        Target::EntranceFadeSlide => "dialog-entrance-fade-slide",
        Target::EntranceNone => "dialog-entrance-none",
        Target::RunAction => "dialog-run-action",
        Target::ActionNotice => "dialog-action-ran",
        Target::ShareOpen => "dialog-share-open",
        Target::ShareBody => "dialog-share-body",
        Target::ShareFile => "dialog-share-file",
        Target::ShareRecipient => "dialog-share-recipient",
        Target::ShareAccess => "dialog-share-access",
        Target::ShareChoices => "dialog-share-choices",
        Target::ShareView => "dialog-share-view",
        Target::ShareEdit => "dialog-share-edit",
        Target::ShareNote => "dialog-share-note",
        Target::ShareClose => "dialog-share-close",
        Target::ShareCancel => "dialog-share-cancel",
        Target::ShareConfirm => "dialog-share-confirm",
        Target::ShareConfirmed => "dialog-share-confirmed",
        Target::ShareSavedNote => "dialog-share-saved-note",
        Target::ShareReset => "dialog-share-reset",
        Target::OpenHeading => "dialog-open-heading",
        Target::CustomHeading => "dialog-custom-heading",
        Target::ScrollHeading => "dialog-scroll-heading",
        Target::TableHeading => "dialog-table-heading",
        Target::UntitledHeading => "dialog-untitled-heading",
        Target::PaddingHeading => "dialog-padding-heading",
        Target::StyleHeading => "dialog-style-heading",
        Target::WidthHeading => "dialog-width-heading",
        Target::TextHeading => "dialog-text-heading",
        Target::FocusHeading => "dialog-focus-heading",
    }
}

fn stroke(key: Key) -> &'static str {
    match key {
        Key::X => "x",
        Key::Escape => "escape",
        Key::Home => "home",
        Key::End => "end",
        Key::Tab => "tab",
        Key::ShiftTab => "shift-tab",
        Key::SelectAll if cfg!(target_os = "macos") => "cmd-a",
        Key::SelectAll => "ctrl-a",
        Key::Copy if cfg!(target_os = "macos") => "cmd-c",
        Key::Copy => "ctrl-c",
    }
}

fn reveal_in_detail(app: &mut HeadlessDesktop, target_name: &str) {
    let Some(viewport) = app.named_bounds("panel-detail-scroll") else {
        return;
    };
    for _ in 0..16 {
        let Some(bounds) = app.named_bounds(target_name) else {
            return;
        };
        if viewport.contains(&bounds.center()) {
            return;
        }
        let step = if bounds.top() < viewport.top() {
            260.
        } else {
            -260.
        };
        app.scroll_event(ScrollEvent {
            position: viewport.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(step))),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        app.redraw();
    }
}

fn clear_and_type(app: &mut HeadlessDesktop, id: &str, text: &str) {
    assert!(app.focus_named(id), "Focus {id}");
    let existing = app.draft_value(id).map_or(0, |value| value.chars().count());
    for _ in 0..existing {
        app.press_key("backspace");
    }
    app.type_text(text);
    app.press_key("enter");
}

impl DialogPanel for DesktopDialog {
    fn act(&mut self, action: Action) -> impl Future<Output = ()> {
        match action {
            Action::Enter(target) => {
                assert!(self.app.enter_named(name(target)), "Activate {target:?}");
                self.app.redraw();
                assert_eq!(self.app.surface_error(), None);
            }
            Action::Click(target) => {
                if self.app.named_bounds("dialog-content").is_none()
                    && self.app.named_bounds("dialog-share-body").is_none()
                    && self.app.named_bounds("dialog-options-menu").is_none()
                {
                    reveal_in_detail(&mut self.app, name(target));
                }
                let center = self.bounds(target).center();
                self.app.pointer_press(center);
                self.app.pointer_release(center);
                self.app.redraw();
                assert_eq!(self.app.surface_error(), None);
            }
            Action::ClickBackdrop => {
                let content = self.bounds(Target::Content);
                let outside = if f32::from(content.left()) > 20.0 {
                    point(px(10.0), px(200.0))
                } else {
                    point(px(1100.0), px(200.0))
                };
                self.app.pointer_press(outside);
                self.app.pointer_release(outside);
                self.app.redraw();
                assert_eq!(self.app.surface_error(), None);
            }
            Action::Focus(target) => {
                assert!(self.app.focus_named(name(target)), "Focus {target:?}");
            }
            Action::Type(target, text) => clear_and_type(&mut self.app, name(target), text),
            Action::Key(key) => {
                self.app.press_key(stroke(key));
                if matches!(key, Key::X) {
                    self.draft = self.app.draft_value(name(Target::Draft));
                }
            }
            Action::Wheel => {
                let viewport = self.bounds(Target::Rows);
                wheel_rows(&mut self.app, viewport);
            }
        }
        ready(())
    }

    async fn closed(&mut self) -> bool {
        self.app.redraw();
        !self.visible(Target::Content).await
    }

    fn visible(&mut self, target: Target) -> impl Future<Output = bool> {
        ready(self.app.named_bounds(name(target)).is_some())
    }

    fn focused(&mut self, target: Target) -> impl Future<Output = bool> {
        ready(self.app.focused_name().as_deref() == Some(name(target)))
    }

    fn checked(&mut self, target: Target) -> impl Future<Output = Option<bool>> {
        let target_name = name(target);
        let checked = self.app.checked_flag(target_name).map(|flag| {
            flag || self
                .app
                .named_bounds(&format!("{target_name}-check"))
                .is_some()
        });
        ready(checked)
    }

    fn draft(&mut self, target: Target) -> impl Future<Output = Option<String>> {
        ready(self.app.draft_value(name(target)))
    }

    fn saved_draft_preserved(&mut self) -> impl Future<Output = bool> {
        let initial = self.draft.as_deref().expect("Capture the unsent draft");
        ready(self.app.draft_value(name(Target::Draft)).as_deref() == Some(initial))
    }

    fn text(&mut self, target: Target) -> impl Future<Output = Option<String>> {
        ready(self.app.named_text(name(target)))
    }

    fn selected(&mut self, target: Target) -> impl Future<Output = Option<bool>> {
        ready(self.app.selected_flag(name(target)))
    }

    fn clipboard(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.app.clipboard_text())
    }

    fn layout(&mut self, expected: Layout) -> impl Future<Output = bool> {
        ready(match expected {
            Layout::FirstRowVisible => inside_viewport(self.first_row(), self.bounds(Target::Rows)),
            Layout::LastRowVisible => self
                .last_row()
                .is_some_and(|row| inside_viewport(row, self.bounds(Target::Rows))),
            Layout::CancelReachable | Layout::ConfirmReachable => {
                let target = match expected {
                    Layout::CancelReachable => Target::Cancel,
                    _ => Target::Confirm,
                };
                let body = self.bounds(Target::Content);
                let action = self.bounds(target);
                action.left() >= body.left()
                    && action.bottom() <= body.bottom()
                    && action.bottom() <= px(720.)
            }
        })
    }
}
