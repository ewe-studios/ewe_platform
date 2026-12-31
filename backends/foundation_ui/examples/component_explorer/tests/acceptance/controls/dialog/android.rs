//! Run the shared Dialog executable specification on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use super::{
    dsl::{Example, Step},
    protocol::{Action, DialogPanel, Key as ProtocolKey, Layout, Target},
    spec::{dialog_examples, DialogSpec},
};
use crate::support::android::AndroidExplorerDriver;

fn target_id(target: Target) -> &'static str {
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

struct AndroidDialog {
    driver: AndroidExplorerDriver,
    draft: Option<String>,
}

impl AndroidDialog {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Dialog")
            .unwrap_or_else(|error| panic!("Open Dialog panel on Android: {error}"));
        Self {
            driver,
            draft: None,
        }
    }
    fn scroll_rows_until(&self, row_id: &str, scroll_up: bool) -> bool {
        let Ok(Some(rows)) = self.driver.bounds(target_id(Target::Rows)) else {
            return false;
        };
        let x = rows.center().0;
        let top_y = (rows.top + 40).min(rows.bottom - 20);
        let bottom_y = (rows.bottom - 40).max(top_y + 10);
        let (start_y, end_y) = if scroll_up {
            (top_y, bottom_y)
        } else {
            (bottom_y, top_y)
        };
        for _ in 0..12 {
            if self.driver.is_visible(row_id).unwrap_or(false) {
                break;
            }
            let _ = self.driver.ui().swipe(x, start_y, x, end_y, 150);
            let _ = self.driver.wait_for_settled();
        }
        true
    }
}

impl DialogPanel for AndroidDialog {
    fn act(&mut self, action: Action) -> impl Future<Output = ()> {
        match action {
            Action::Enter(target) | Action::Click(target) => {
                let id = target_id(target);
                let _ = self.driver.scroll_to(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap {id}: {error}"));
            }
            Action::ClickBackdrop => {
                if let Ok(Some(content)) = self.driver.bounds(target_id(Target::Content)) {
                    let x = content.center().0;
                    let y = if content.top > 160 {
                        80
                    } else {
                        content.bottom + 120
                    };
                    let _ = self.driver.ui().tap_point(x, y);
                }
            }
            Action::Focus(target) => {
                let id = target_id(target);
                let _ = self.driver.scroll_to(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Focus {id}: {error}"));
            }
            Action::Type(target, text) => {
                let id = target_id(target);
                let _ = self.driver.scroll_to(id);
                self.driver
                    .type_text(id, text)
                    .unwrap_or_else(|error| panic!("Type {text:?} into {id}: {error}"));
                let _ = self.driver.press_key("KEYCODE_ENTER");
            }
            Action::Key(key) => match key {
                ProtocolKey::X => {
                    let _ = self.driver.press_key("KEYCODE_X");
                    self.draft = self.driver.text(target_id(Target::Draft)).ok().flatten();
                }
                ProtocolKey::Escape => {
                    self.driver
                        .press_back()
                        .unwrap_or_else(|error| panic!("Press Back: {error}"));
                }
                ProtocolKey::Home => {
                    if !self.scroll_rows_until("dialog-row-1", true) {
                        let _ = self.driver.press_key("KEYCODE_MOVE_HOME");
                    }
                }
                ProtocolKey::End => {
                    if !self.scroll_rows_until("dialog-row-14", false) {
                        let _ = self.driver.press_key("KEYCODE_MOVE_END");
                    }
                }
                ProtocolKey::Tab | ProtocolKey::ShiftTab => {
                    let _ = self.driver.press_key("KEYCODE_TAB");
                }
                ProtocolKey::SelectAll => {
                    let _ = self.driver.press_key("KEYCODE_A");
                }
                ProtocolKey::Copy => {
                    let _ = self.driver.press_key("KEYCODE_COPY");
                }
            },
            Action::Wheel => {
                if !self.scroll_rows_until("dialog-row-14", false)
                    && self.driver.scroll_to("dialog-row-14").is_err()
                {
                    self.driver
                        .scroll_down()
                        .unwrap_or_else(|error| panic!("Scroll dialog rows down: {error}"));
                }
            }
        }
        let _ = self.driver.wait_for_settled();
        ready(())
    }

    fn closed(&mut self) -> impl Future<Output = bool> {
        ready(self.driver.wait_for_id_absent("dialog-content").is_ok())
    }

    fn visible(&mut self, target: Target) -> impl Future<Output = bool> {
        let id = target_id(target);
        if matches!(
            target,
            Target::OpenHeading
                | Target::CustomHeading
                | Target::ScrollHeading
                | Target::TableHeading
                | Target::UntitledHeading
                | Target::PaddingHeading
                | Target::StyleHeading
                | Target::WidthHeading
                | Target::TextHeading
                | Target::FocusHeading
        ) {
            let _ = self.driver.scroll_to(id);
        }
        ready(self.driver.is_visible(id).unwrap_or(false))
    }

    fn focused(&mut self, target: Target) -> impl Future<Output = bool> {
        let id = target_id(target);
        let focused = self
            .driver
            .node(id)
            .ok()
            .flatten()
            .is_some_and(|node| node.focused);
        ready(focused)
    }

    fn checked(&mut self, target: Target) -> impl Future<Output = Option<bool>> {
        let id = target_id(target);
        let checked = self
            .driver
            .node(id)
            .ok()
            .flatten()
            .map(|node| node.checked || node.selected);
        ready(checked)
    }

    fn draft(&mut self, target: Target) -> impl Future<Output = Option<String>> {
        let id = target_id(target);
        ready(self.driver.text(id).ok().flatten())
    }

    fn saved_draft_preserved(&mut self) -> impl Future<Output = bool> {
        let initial = self.draft.as_deref().expect("Capture the unsent draft");
        let current = self.driver.text(target_id(Target::Draft)).ok().flatten();
        ready(current.as_deref() == Some(initial))
    }

    fn text(&mut self, target: Target) -> impl Future<Output = Option<String>> {
        let id = target_id(target);
        let mut value = self.driver.text(id).ok().flatten();
        if value.is_none()
            && matches!(
                target,
                Target::OpenHeading
                    | Target::CustomHeading
                    | Target::ScrollHeading
                    | Target::TableHeading
                    | Target::UntitledHeading
                    | Target::PaddingHeading
                    | Target::StyleHeading
                    | Target::WidthHeading
                    | Target::TextHeading
                    | Target::FocusHeading
                    | Target::Result
                    | Target::Count
                    | Target::ShareConfirmed
                    | Target::ShareSavedNote
                    | Target::ActionNotice
            )
        {
            let _ = self.driver.scroll_to(id);
            value = self.driver.text(id).ok().flatten();
        }
        ready(value.map(|text| text.trim().to_owned()))
    }

    fn selected(&mut self, target: Target) -> impl Future<Output = Option<bool>> {
        let id = target_id(target);
        let mut node = self.driver.node(id).ok().flatten();
        if node.is_none() {
            if let Ok(Some(content)) = self.driver.bounds(target_id(Target::Content)) {
                let x = content.center().0;
                let cy = content.center().1;
                let top_y = (cy - 180).max(content.top + 80);
                let bottom_y = (cy + 220).min(content.bottom - 40);
                for _ in 0..6 {
                    let _ = self.driver.ui().swipe(x, top_y, x, bottom_y, 200);
                    let _ = self.driver.wait_for_settled();
                    node = self.driver.node(id).ok().flatten();
                    if node.is_some() {
                        break;
                    }
                }
            }
        }
        let selected = node.map(|n| n.selected || n.checked);
        ready(selected)
    }

    fn clipboard(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.driver.text(target_id(Target::Message)).ok().flatten())
    }

    fn layout(&mut self, expected: Layout) -> impl Future<Output = bool> {
        let ok = match expected {
            Layout::FirstRowVisible => self.driver.is_visible("dialog-row-1").unwrap_or(false),
            Layout::LastRowVisible => self.driver.is_visible("dialog-row-14").unwrap_or(false),
            Layout::CancelReachable | Layout::ConfirmReachable => {
                let target = match expected {
                    Layout::CancelReachable => Target::Cancel,
                    _ => Target::Confirm,
                };
                let body = self
                    .driver
                    .bounds(target_id(Target::Content))
                    .ok()
                    .flatten();
                let action = self.driver.bounds(target_id(target)).ok().flatten();
                let viewport = self
                    .driver
                    .dump_hierarchy()
                    .ok()
                    .and_then(|tree| tree.viewport_bounds());
                match (body, action, viewport) {
                    (Some(b), Some(a), Some(vp)) => {
                        a.left >= b.left - 8
                            && a.right <= b.right + 8
                            && a.top >= b.top - 32
                            && a.bottom <= b.bottom + 32
                            && a.left >= vp.left
                            && a.right <= vp.right
                            && a.top >= vp.top
                            && a.bottom <= vp.bottom
                    }
                    _ => false,
                }
            }
        };
        ready(ok)
    }

    fn supports_focus_restore(&self) -> bool {
        false
    }
}

fn run_android_case(mode: VisualRenderMode, example: &Example, name: &str) {
    let mut dialog = AndroidDialog::open(mode);
    block_on_future_scoped(DialogSpec::new(&mut dialog).act_and_observe(example, name));
    dialog
        .driver
        .close()
        .expect("Close Android Component Explorer after scenario");
}

macro_rules! case_name {
    (_) => {
        None
    };
    ($name:ident) => {
        Some(stringify!($name))
    };
}

macro_rules! register_case {
    ($mode:expr, $example:ident, _) => {};
    ($mode:expr, $example:ident, $name:ident) => {
        #[valtron_test]
        fn $name() {
            run_android_case($mode, &$example, stringify!($name));
        }
    };
}

macro_rules! android_mode {
    ($mod_name:ident, $mode:expr, $($example:ident($fixture:ident) { $($name:tt),+ })+) => {
        mod $mod_name {
            use super::*;

            $($(register_case!($mode, $example, $name);)+)+
        }
    };
}

macro_rules! register_android_modes {
    ($($example:ident($fixture:ident) { $($name:tt => $action:expr, $then:expr,)+ })+) => {
        $(
            const $example: Example = Example {
                steps: &[$(Step {
                    name: case_name!($name),
                    action: $action,
                    then: &$then,
                },)+],
            };
        )+

        android_mode!(server_rendered, VisualRenderMode::ServerRendered, $($example($fixture) { $($name),+ })+);
        android_mode!(on_device, VisualRenderMode::OnDevice, $($example($fixture) { $($name),+ })+);
    };
}

dialog_examples!(register_android_modes);
