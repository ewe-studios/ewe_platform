//! Translate Button gallery controls and inputs for the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};
use std::future::{ready, Future};

use crate::{
    button::variants::protocol::{
        ButtonSize, ButtonVariantsPanel, Control, Example, GalleryOption, GroupChoice, InputResult,
        Key, Progress, Text, Variant,
    },
    simulated_button::{click, open_gallery},
};

pub(crate) const REVIEW_WIDTHS: [f32; 2] = [1320., 640.];

pub(crate) struct DesktopButtonVariants(HeadlessDesktop);

impl DesktopButtonVariants {
    pub(crate) async fn open(server: bool, widths: &[f32]) -> Self {
        let mut desktop = open_gallery(server).await;
        for &width in widths {
            desktop.resize(size(px(width), px(760.)));
        }
        Self(desktop)
    }
}

impl ButtonVariantsPanel for DesktopButtonVariants {
    fn focus(&mut self, control: Control) -> impl Future<Output = InputResult> {
        ready(self.0.focus_named(control_name(control)).into())
    }

    async fn press(&mut self, key: Key) {
        self.0.press_key(match key {
            Key::Enter => "enter",
            Key::Space => "space",
            Key::Tab => "tab",
            Key::ShiftTab => "shift-tab",
        });
        self.0.redraw();
    }

    fn enter(&mut self, control: Control) -> impl Future<Output = InputResult> {
        let accepted = self.0.enter_named(control_name(control));
        self.0.redraw();
        ready(accepted.into())
    }

    fn invoke(&mut self, control: Control) -> impl Future<Output = InputResult> {
        let invoked = self.0.invoke_named(control_name(control));
        self.0.redraw();
        ready(invoked.into())
    }

    async fn reveal_final_example(&mut self) {
        scroll_to_final_example(&mut self.0);
    }

    async fn click_final_example(&mut self) {
        click(
            &mut self.0,
            control_name(Control::Example(Example::CustomOutlineWithIcon)),
        );
    }

    fn is_focused(&mut self, control: Control) -> impl Future<Output = bool> {
        ready(self.0.focused_name().as_deref() == Some(control_name(control)))
    }

    fn selection(&mut self, control: Control) -> impl Future<Output = Option<bool>> {
        ready(self.0.selected_flag(control_name(control)))
    }

    fn text(&mut self, text: Text) -> impl Future<Output = Option<String>> {
        let name = match text {
            Text::Label(control) => control_name(control),
            Text::LastAction => "button-demo-last-action",
            Text::ExampleCount => "button-demo-activation-count",
            Text::SaveCount => "button-activation-count",
        };
        ready(self.0.named_text(name))
    }
}

pub(crate) fn scroll_to_final_example(desktop: &mut HeadlessDesktop) {
    let scroll = desktop
        .named_bounds("panel-detail-scroll")
        .expect("Measure the detail scroll region");
    let final_example = control_name(Control::Example(Example::CustomOutlineWithIcon));
    for _ in 0..12 {
        let button = desktop
            .named_bounds(final_example)
            .expect("Measure the final example");
        if scroll.contains(&button.center()) {
            break;
        }
        desktop.scroll_event(ScrollEvent {
            position: scroll.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-320.))),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        desktop.redraw();
    }
}

pub(crate) fn control_name(control: Control) -> &'static str {
    match control {
        Control::Variant(variant) => match variant {
            Variant::Default => "button-0",
            Variant::Primary => "button-1",
            Variant::Secondary => "button-2",
            Variant::Danger => "button-4",
            Variant::Warning => "button-4-warning",
            Variant::Success => "button-4-success",
            Variant::Info => "button-5-info",
            Variant::Ghost => "button-5-ghost",
            Variant::Link => "button-5-link",
            Variant::Text => "button-5-text",
            Variant::OutlinePrimary => "button-outline-1",
            Variant::OutlineNormal => "button-outline-2",
            Variant::OutlineDanger => "button-outline-4-danger",
            Variant::OutlineWarning => "button-outline-4-warning",
            Variant::OutlineSuccess => "button-outline-4-success",
            Variant::OutlineInfo => "button-outline-5-info",
            Variant::OutlineGhost => "button-outline-5-ghost",
            Variant::OutlineLink => "button-outline-5-link",
            Variant::OutlineText => "button-outline-5-text",
        },
        Control::Example(example) => match example {
            Example::PressMe => "custom-pressed-style",
            Example::IconConfirm => "button-icon-1",
            Example::IconAbort => "button-icon-2",
            Example::IconMaximize => "button-icon-3",
            Example::IconCustomChild => "button-icon-4",
            Example::IconGhostConfirm => "button-icon-5-ghost",
            Example::IconLink => "button-icon-6-link",
            Example::IconText => "button-icon-6-text",
            Example::CaretPrimary => "button-dropdown-caret-primary",
            Example::CaretDefault => "button-dropdown-caret-default",
            Example::CaretSecondary => "button-outline-3",
            Example::CaretGhost => "button-dropdown-caret-ghost",
            Example::CaretLink => "button-dropdown-caret-link",
            Example::CaretSmall => "button-dropdown-caret-small",
            Example::HorizontalOne => "button-one",
            Example::HorizontalTwo => "button-two",
            Example::HorizontalThree => "button-three",
            Example::VerticalOne => "button-vertical-one",
            Example::VerticalTwo => "button-vertical-two",
            Example::VerticalThree => "button-vertical-three",
            Example::Search => "icon-button-primary",
            Example::Info => "icon-button-secondary",
            Example::Close => "icon-button-danger",
            Example::SmallSearch => "icon-button-small-primary",
            Example::OutlineSearch => "icon-button-outline",
            Example::GhostBack => "icon-button-ghost",
            Example::Favorite => "icon-button-9",
            Example::Custom => "button-6-custom",
            Example::CustomOutline => "button-outline-6-custom",
            Example::CustomOutlineWithIcon => "button-outline-6-custom-1",
        },
        Control::Progress(progress) => match progress {
            Progress::Percent25 => "circle-progress-1",
            Progress::Percent35 => "circle-progress-2",
            Progress::Percent68 => "circle-progress-3",
            Progress::Percent85 => "circle-progress-4",
        },
        Control::Option(option) => match option {
            GalleryOption::Disabled => "button-option-disabled",
            GalleryOption::Loading => "button-option-loading",
            GalleryOption::Selected => "button-option-selected",
            GalleryOption::Compact => "button-option-compact",
            GalleryOption::Shadow => "button-option-shadow",
            GalleryOption::Multiple => "button-option-multiple",
        },
        Control::Choice(choice) => match choice {
            GroupChoice::Disabled => "disabled-toggle-button",
            GroupChoice::Selected => "selected-toggle-button",
            GroupChoice::Compact => "compact-toggle-button",
        },
        Control::Size(size) => match size {
            ButtonSize::ExtraSmall => "button-size-xs",
            ButtonSize::Small => "button-size-small",
            ButtonSize::Medium => "button-size-medium",
            ButtonSize::Large => "button-size-large",
        },
        Control::Reset => "button-demo-reset",
    }
}
