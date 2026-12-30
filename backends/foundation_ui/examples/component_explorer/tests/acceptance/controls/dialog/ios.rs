//! Run the shared Dialog executable specification against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    dsl::{Example, Step},
    protocol::{Action, DialogPanel, Key as ProtocolKey, Layout, Target},
    spec::{dialog_examples, DialogSpec},
};
use crate::support::ios::IosExplorerDriver;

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

const MAX_SCROLL_STEPS: usize = 8;

struct IosDialog<'a> {
    driver: &'a mut IosExplorerDriver,
    draft: Option<String>,
}

impl IosDialog<'_> {
    fn is_visible_element(state: &IosElementState) -> bool {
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
        self.driver
            .read_element(id)
            .await
            .is_ok_and(|state| state.exists)
    }
}

impl DialogPanel for IosDialog<'_> {
    async fn act(&mut self, action: Action) {
        match action {
            Action::Enter(target) | Action::Click(target) => {
                let id = target_id(target);
                let _ = self.scroll_to_element(id).await;
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap {id}: {error}"));
            }
            Action::ClickBackdrop => {
                let _ = self.driver.tap("ewe-modal-backdrop").await;
            }
            Action::Focus(target) => {
                let id = target_id(target);
                let _ = self.scroll_to_element(id).await;
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Focus {id}: {error}"));
            }
            Action::Type(target, text) => {
                let id = target_id(target);
                let _ = self.scroll_to_element(id).await;
                self.driver
                    .type_text(id, text)
                    .await
                    .unwrap_or_else(|error| panic!("Type {text:?} into {id}: {error}"));
                let _ = self.driver.press_key("enter").await;
            }
            Action::Key(key) => {
                let key_name = match key {
                    ProtocolKey::X => "x",
                    ProtocolKey::Escape => "escape",
                    ProtocolKey::Home => "home",
                    ProtocolKey::End => "end",
                    ProtocolKey::Tab => "tab",
                    ProtocolKey::ShiftTab => "shift-tab",
                    ProtocolKey::SelectAll => "cmd-a",
                    ProtocolKey::Copy => "cmd-c",
                };
                let _ = self.driver.press_key(key_name).await;
                if matches!(key, ProtocolKey::X) {
                    self.draft = self
                        .driver
                        .read_element(target_id(Target::Draft))
                        .await
                        .ok()
                        .and_then(|state| state.value);
                }
            }
            Action::Wheel => {
                let _ = self.driver.scroll("up", Some("dialog-rows")).await;
            }
        }
        let _ = self.driver.wait_settled().await;
    }

    async fn closed(&mut self) -> bool {
        self.driver
            .wait_for_element("dialog-content", "iOS dialog-content absent", |state| {
                !state.exists
            })
            .await
            .is_ok()
    }

    async fn visible(&mut self, target: Target) -> bool {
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
                | Target::ShareOpen
                | Target::ShareConfirmed
                | Target::ShareSavedNote
                | Target::RunAction
                | Target::ActionNotice
        ) {
            let _ = self.scroll_to_element(id).await;
        }
        self.driver
            .read_element(id)
            .await
            .is_ok_and(|state| state.exists)
    }

    async fn focused(&mut self, target: Target) -> bool {
        let id = target_id(target);
        let _ = self.scroll_to_element(id).await;
        self.driver
            .read_element(id)
            .await
            .is_ok_and(|state| state.exists && state.enabled && state.hittable)
    }

    async fn checked(&mut self, target: Target) -> Option<bool> {
        let id = target_id(target);
        let _ = self.scroll_to_element(id).await;
        self.driver
            .read_element(id)
            .await
            .ok()
            .map(|state| state.selected)
    }

    async fn draft(&mut self, target: Target) -> Option<String> {
        let id = target_id(target);
        let _ = self.scroll_to_element(id).await;
        self.driver
            .read_element(id)
            .await
            .ok()
            .and_then(|state| state.value)
    }

    async fn saved_draft_preserved(&mut self) -> bool {
        let id = target_id(Target::Draft);
        let _ = self.scroll_to_element(id).await;
        let initial = self.draft.as_deref().expect("Capture the unsent draft");
        let current = self
            .driver
            .read_element(id)
            .await
            .ok()
            .and_then(|state| state.value);
        current.as_deref() == Some(initial)
    }

    async fn text(&mut self, target: Target) -> Option<String> {
        let id = target_id(target);
        let _ = self.scroll_to_element(id).await;
        self.driver.read_element(id).await.ok().map(|state| {
            if state.label.is_empty() {
                state.value.unwrap_or_default()
            } else {
                state.label
            }
        })
    }

    async fn selected(&mut self, target: Target) -> Option<bool> {
        let id = target_id(target);
        let _ = self.scroll_to_element(id).await;
        self.driver
            .read_element(id)
            .await
            .ok()
            .map(|state| state.selected)
    }

    async fn clipboard(&mut self) -> Option<String> {
        self.driver
            .read_element(target_id(Target::Message))
            .await
            .ok()
            .map(|state| state.label)
    }

    async fn layout(&mut self, expected: Layout) -> bool {
        match expected {
            Layout::FirstRowVisible => self
                .driver
                .read_element("dialog-row-1")
                .await
                .is_ok_and(|state| state.exists),
            Layout::LastRowVisible => self
                .driver
                .read_element("dialog-row-14")
                .await
                .is_ok_and(|state| state.exists),
            Layout::CancelReachable | Layout::ConfirmReachable => {
                let target = match expected {
                    Layout::CancelReachable => Target::Cancel,
                    _ => Target::Confirm,
                };
                self.driver
                    .read_element(target_id(target))
                    .await
                    .is_ok_and(|state| state.exists && state.hittable)
            }
        }
    }
}

fn run_ios_case(mode: VisualRenderMode, example: &Example, name: &str) {
    block_on_future_scoped(async {
        let mut driver = IosExplorerDriver::start(mode)
            .await
            .unwrap_or_else(|error| panic!("Start iOS Explorer ({mode:?}): {error}"));
        driver
            .open_panel("Dialog")
            .await
            .expect("Open Dialog panel on iOS");
        let mut panel = IosDialog {
            driver: &mut driver,
            draft: None,
        };
        DialogSpec::new(&mut panel)
            .act_and_observe(example, name)
            .await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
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
            run_ios_case($mode, &$example, stringify!($name));
        }
    };
}

macro_rules! ios_mode {
    ($mod_name:ident, $mode:expr, $($example:ident($fixture:ident) { $($name:tt),+ })+) => {
        mod $mod_name {
            use super::*;

            $($(register_case!($mode, $example, $name);)+)+
        }
    };
}

macro_rules! register_ios_modes {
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

        ios_mode!(server_rendered, VisualRenderMode::ServerRendered, $($example($fixture) { $($name),+ })+);
        ios_mode!(on_device, VisualRenderMode::OnDevice, $($example($fixture) { $($name),+ })+);
    };
}

dialog_examples!(register_ios_modes);
