//! Connect the examples to the simulated desktop in either delivery mode.

use foundation_ui_native::desktop::HeadlessDesktop;
use gpui::{Pixels, Point};
use std::future::{ready, Future};

use super::super::super::{
    dsl::Start,
    protocol::{Action, Direction, Field, NumberInputPanel, Target},
};
use crate::simulated_number_input::{observe_draft, open_detail, open_preview, resize};

pub(in crate::number_input) struct DesktopNumberInput {
    host: HeadlessDesktop,
    disabled_center: Option<(String, Point<Pixels>)>,
}

impl DesktopNumberInput {
    pub(in crate::number_input) async fn setup(server: bool, start: Start) -> Self {
        Self {
            host: match start {
                Start::Detail => open_detail(server).await,
                Start::FilteredGallery => open_preview(server).await,
            },
            disabled_center: None,
        }
    }

    fn center(&self, name: &str) -> Point<Pixels> {
        self.host
            .named_bounds(name)
            .unwrap_or_else(|| panic!("Find {name}"))
            .center()
    }

    fn read_draft(&self, field: Field) -> Option<String> {
        let name = field_name(field);
        let (draft, surface_error) = observe_draft(&self.host, name);
        assert_eq!(surface_error, None, "Read the draft for {name}");
        draft
    }
}

fn field_name(field: Field) -> &'static str {
    match field {
        Field::Default => "number-input-default",
        Field::Disabled => "number-input-disabled",
        Field::Suffix => "number-input-suffix",
        Field::Range => "number-input-range",
        Field::Formatted => "number-input-format",
        Field::Custom => "number-input-custom",
        Field::Quantity => "number-input-quantity",
        Field::Preview => "gallery-number-input-quantity",
    }
}

fn target_name(target: Target) -> String {
    match target {
        Target::Input(field) => field_name(field).to_owned(),
        Target::Step(field, direction) => {
            let suffix = match direction {
                Direction::Increase => "increase",
                Direction::Decrease => "decrease",
            };
            format!("{}-{suffix}", field_name(field))
        }
        Target::Detail => "NumberInput".to_owned(),
        Target::Back => "panel-back".to_owned(),
        Target::Help => "number-input-info".to_owned(),
        Target::Reset => "number-input-reset".to_owned(),
    }
}

impl NumberInputPanel for DesktopNumberInput {
    fn act(&mut self, action: Action) -> impl Future<Output = Option<bool>> {
        match action {
            Action::Enter(target) => {
                if matches!(target, Target::Step(Field::Quantity, Direction::Increase)) {
                    resize(&mut self.host, 1320., 1000.);
                    resize(&mut self.host, 640., 760.);
                }
                let accepted = self.host.enter_named(&target_name(target));
                if accepted && matches!(target, Target::Step(..)) {
                    self.host.redraw();
                }
                return ready(Some(accepted));
            }
            Action::Focus(target) => {
                let name = target_name(target);
                if matches!(
                    target,
                    Target::Input(Field::Disabled) | Target::Step(Field::Disabled, _)
                ) {
                    let center = self.center(&name);
                    self.disabled_center = Some((name.clone(), center));
                }
                return ready(Some(self.host.focus_named(&name)));
            }
            Action::Invoke(target) => {
                return ready(Some(self.host.invoke_named(&target_name(target))))
            }
            Action::Click(target) => {
                let name = target_name(target);
                let center = if matches!(
                    target,
                    Target::Input(Field::Disabled) | Target::Step(Field::Disabled, _)
                ) {
                    let (captured_name, center) = self
                        .disabled_center
                        .take()
                        .expect("Measure before rejected focus");
                    assert_eq!(captured_name, name, "Click the measured disabled control");
                    center
                } else {
                    self.center(&name)
                };
                self.host.pointer_press(center);
                self.host.pointer_release(center);
                if matches!(target, Target::Step(Field::Default, Direction::Decrease)) {
                    self.host.redraw();
                }
            }
            Action::Clear(field) => {
                let name = field_name(field);
                assert!(
                    self.host.focus_named(name),
                    "Focus {name} before clearing it"
                );
                let draft = self
                    .read_draft(field)
                    .unwrap_or_else(|| panic!("Read {name} before clearing it"));
                for _ in 0..draft.len() {
                    self.host.press_key("backspace");
                }
            }
            Action::Type(field, text) => {
                crate::type_into(&mut self.host, field_name(field), text);
            }
            Action::Key(key) => {
                self.host.press_key(key);
                if key == "7" {
                    self.host.redraw();
                }
            }
        }
        ready(None)
    }

    fn draft(&mut self, field: Field) -> impl Future<Output = Option<String>> {
        ready(self.read_draft(field))
    }

    fn help_text(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.host.named_text("number-input-help"))
    }

    fn detail_entry_has_focus(&mut self) -> impl Future<Output = bool> {
        ready(self.host.focused_name().as_deref() == Some("NumberInput"))
    }
}
