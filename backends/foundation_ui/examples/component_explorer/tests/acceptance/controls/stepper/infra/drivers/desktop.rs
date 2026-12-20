use super::super::super::protocol::{
    Action, Choices, Direction, Mark, Outcome, Size, Step, StepperPanel,
};
use crate::simulated_stepper::{open, GROUPS};
use foundation_ui_native::desktop::HeadlessDesktop;
use std::future::{ready, Future};

pub(crate) struct SimulatedStepper<const SERVER: bool>(DesktopStepper);
pub(crate) struct DesktopStepper(HeadlessDesktop);

impl<const SERVER: bool> SimulatedStepper<SERVER> {
    pub(crate) async fn setup() -> Self {
        Self(DesktopStepper(open(SERVER).await))
    }

    pub(crate) fn driver(&mut self) -> &mut DesktopStepper {
        &mut self.0
    }
}

fn step_name(step: Step) -> &'static str {
    match step {
        Step::First => "stepper-first",
        Step::Second => "stepper-second",
        Step::Third => "stepper-third",
        Step::Order => "stepper-order",
        Step::Shipping => "stepper-shipping",
        Step::Preview => "stepper-preview",
        Step::Finish => "stepper-finish",
        Step::Building => "stepper-building",
        Step::Asterisk => "stepper-asterisk",
        Step::Folder => "stepper-folder",
        Step::Check => "stepper-check",
        Step::CenterFirst => "stepper-center-1",
        Step::CenterSecond => "stepper-center-2",
        Step::CenterThird => "stepper-center-3",
    }
}

fn size_name(size: Size) -> &'static str {
    match size {
        Size::ExtraSmall => "stepper-size-xsmall",
        Size::Small => "stepper-size-small",
        Size::Medium => "stepper-size-medium",
        Size::Large => "stepper-size-large",
    }
}

impl StepperPanel for DesktopStepper {
    fn title(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.named_text("panel-title"))
    }

    fn choices(&mut self) -> impl Future<Output = Choices> {
        ready(Choices {
            groups: GROUPS.map(|group| {
                group
                    .iter()
                    .map(|name| Mark {
                        current: self.0.checked_flag(name),
                        disabled: self.0.checked_control_accessibility_disabled(name),
                    })
                    .collect()
            }),
        })
    }

    fn direction(&mut self) -> impl Future<Output = Option<Direction>> {
        let Some(first) = self.0.named_bounds(step_name(Step::First)) else {
            return ready(None);
        };
        let Some(second) = self.0.named_bounds(step_name(Step::Second)) else {
            return ready(None);
        };
        if first.bottom() <= second.top() {
            return ready(Some(Direction::Vertical));
        }
        ready((first.right() <= second.left()).then_some(Direction::Horizontal))
    }

    fn descriptions(&mut self) -> impl Future<Output = [Vec<Option<String>>; 2]> {
        ready([GROUPS[2], GROUPS[3]].map(|group| {
            group
                .iter()
                .map(|name| self.0.named_text(&format!("{name}-description")))
                .collect()
        }))
    }

    fn size_selected(&mut self, size: Size) -> impl Future<Output = Option<bool>> {
        ready(self.0.selected_flag(size_name(size)))
    }

    async fn act(&mut self, action: Action) -> Outcome {
        let keyboard_activation = match action {
            Action::Click(step) => {
                let name = step_name(step);
                let center = self.0.named_bounds(name).expect("Draw the step").center();
                self.0.pointer_press(center);
                self.0.pointer_release(center);
                None
            }
            Action::Activate(step) => Some(self.0.enter_named(step_name(step))),
            Action::ChangeDirection => Some(self.0.enter_named("stepper-axis")),
            Action::ToggleDisabled => Some(self.0.enter_named("stepper-disabled")),
            Action::Reset => Some(self.0.enter_named("stepper-reset")),
            Action::SelectSize(size) => Some(self.0.enter_named(size_name(size))),
        };
        self.0.redraw();
        let size_selected = match action {
            Action::SelectSize(size) => self.size_selected(size).await,
            _ => None,
        };
        Outcome {
            keyboard_activation,
            surface_error: self.0.surface_error(),
            choices: self.choices().await,
            direction: self.direction().await,
            size_selected,
        }
    }
}
