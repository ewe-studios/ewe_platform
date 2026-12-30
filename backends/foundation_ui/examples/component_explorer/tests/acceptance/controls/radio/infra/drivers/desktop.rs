use super::super::super::protocol::{
    AccessibleRadio, Choice, Control, Description, Focus, GroupReading, Key, LayoutReading,
    Orientation, RadioPanel, RenderedChoice, Size,
};
use crate::simulated_radio::{click, open};
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{Bounds, Pixels, Size as ViewportSize};
use std::future::{ready, Future};

pub(in crate::radio) struct SimulatedRadio<const SERVER: bool> {
    driver: DesktopRadio,
}

pub(in crate::radio) struct DesktopRadio {
    app: HeadlessDesktop,
    comparison_viewport: Option<ViewportSize<Pixels>>,
}

impl<const SERVER: bool> SimulatedRadio<SERVER> {
    pub(in crate::radio) async fn setup() -> Self {
        Self {
            driver: DesktopRadio {
                app: open(SERVER).await,
                comparison_viewport: None,
            },
        }
    }

    pub(in crate::radio) fn with_comparison_viewport(mut self, width: f32, height: f32) -> Self {
        self.driver.comparison_viewport = Some(size(px(width), px(height)));
        self
    }

    pub(in crate::radio) fn driver(&mut self) -> &mut DesktopRadio {
        &mut self.driver
    }
}

const CHOICES: [Choice; 6] = [
    Choice::Standard,
    Choice::Express,
    Choice::Pickup,
    Choice::Monthly,
    Choice::Yearly,
    Choice::Lifetime,
];

fn choice_name(choice: Choice) -> &'static str {
    match choice {
        Choice::Standard => "radio-standard",
        Choice::Express => "radio-express",
        Choice::Pickup => "radio-pickup",
        Choice::Monthly => "radio-monthly",
        Choice::Yearly => "radio-yearly",
        Choice::Lifetime => "radio-lifetime",
    }
}

fn size_name(size: Size) -> &'static str {
    match size {
        Size::ExtraSmall => "radio-size-xsmall",
        Size::Small => "radio-size-small",
        Size::Medium => "radio-size-medium",
        Size::Large => "radio-size-large",
    }
}

fn control_name(control: Control) -> &'static str {
    match control {
        Control::Components => "catalog-components",
        Control::Card => "Radio",
        Control::PreviewExpress => "gallery-radio-express",
        Control::Choice(choice) => choice_name(choice),
        Control::Size(size) => size_name(size),
        Control::Back => "panel-back",
        Control::Reset => "radio-reset",
    }
}

fn accessible_radios(app: &HeadlessDesktop) -> Vec<AccessibleRadio> {
    let tree: serde_json::Value = serde_json::from_str(
        &app.current_accessibility_tree()
            .expect("Read the desktop accessibility tree"),
    )
    .expect("Decode the desktop accessibility tree");

    tree["nodes"]
        .as_object()
        .expect("Read the desktop accessibility nodes")
        .values()
        .map(|node| &node["aria"])
        .filter(|aria| aria["role"] == "RadioButton")
        .filter_map(|aria| {
            Some(AccessibleRadio {
                name: aria["label"].as_str()?.to_owned(),
                checked: match aria["toggled"].as_str() {
                    Some("True") => Some(true),
                    Some("False") => Some(false),
                    _ => None,
                },
            })
        })
        .collect()
}

fn visible_bounds(app: &HeadlessDesktop, choices: [Choice; 3]) -> Option<[Bounds<Pixels>; 3]> {
    let [Some(first), Some(second), Some(third)] = choices.map(|choice| {
        app.named_bounds(choice_name(choice))
            .filter(|bounds| bounds.size.width > px(0.) && bounds.size.height > px(0.))
    }) else {
        return None;
    };
    Some([first, second, third])
}

fn orientation([first, second, third]: &[Bounds<Pixels>; 3]) -> Option<Orientation> {
    if first.bottom() <= second.top() && second.bottom() <= third.top() {
        Some(Orientation::Vertical)
    } else if first.right() <= second.left()
        && second.right() <= third.left()
        && first.top() == third.top()
    {
        Some(Orientation::Horizontal)
    } else {
        None
    }
}

impl RadioPanel for DesktopRadio {
    fn activate(&mut self, control: Control) -> impl Future<Output = bool> {
        let activated = self.app.enter_named(control_name(control));
        self.app.redraw();
        ready(activated)
    }

    async fn filter_gallery(&mut self, query: &str) {
        crate::type_into(&mut self.app, "component-search", query);
    }

    async fn click_choice(&mut self, choice: Choice) {
        click(&mut self.app, choice_name(choice));
    }

    fn focus_choice(&mut self, choice: Choice) -> impl Future<Output = bool> {
        ready(self.app.focus_named(choice_name(choice)))
    }

    async fn press_key(&mut self, key: Key) {
        self.app.press_key(match key {
            Key::Down => "down",
            Key::Tab => "tab",
            Key::Right => "right",
            Key::ShiftTab => "shift-tab",
            Key::Up => "up",
        });
        self.app.redraw();
    }

    async fn use_comparison_viewport(&mut self) {
        let viewport = self
            .comparison_viewport
            .expect("Configure a comparison viewport for the Radio case");
        self.app.resize(viewport);
    }

    fn groups(&mut self) -> impl Future<Output = GroupReading> {
        ready(GroupReading {
            choices: CHOICES.map(|choice| {
                let name = choice_name(choice);
                RenderedChoice {
                    choice,
                    checked: self.app.checked_flag(name),
                    disabled: self.app.checked_control_accessibility_disabled(name),
                }
            }),
            accessible: accessible_radios(&self.app),
            error: self.app.surface_error(),
        })
    }

    fn layout(&mut self) -> impl Future<Output = LayoutReading> {
        let delivery = visible_bounds(
            &self.app,
            [Choice::Standard, Choice::Express, Choice::Pickup],
        );
        let billing = visible_bounds(
            &self.app,
            [Choice::Monthly, Choice::Yearly, Choice::Lifetime],
        );
        let billing_fits_panel = self
            .app
            .named_bounds("panel-content")
            .zip(billing.as_ref())
            .is_some_and(|(panel, choices)| {
                choices
                    .iter()
                    .all(|choice| choice.left() >= panel.left() && choice.right() <= panel.right())
            });

        ready(LayoutReading {
            delivery: delivery.as_ref().and_then(orientation),
            billing: billing.as_ref().and_then(orientation),
            billing_fits_panel,
        })
    }

    fn descriptions(&mut self) -> impl Future<Output = [Description; 3]> {
        ready(
            [
                "radio-standard-description",
                "radio-express-description",
                "radio-pickup-description",
            ]
            .map(|name| Description {
                text: self.app.named_text(name),
                visible: self.app.named_bounds(name).is_some_and(|bounds| {
                    bounds.size.width > px(0.) && bounds.size.height > px(0.)
                }),
            }),
        )
    }

    fn focus(&mut self) -> impl Future<Output = Option<Focus>> {
        let Some(name) = self.app.focused_name() else {
            return ready(None);
        };
        if name == control_name(Control::Card) {
            return ready(Some(Focus::Card));
        }
        ready(
            CHOICES
                .into_iter()
                .find(|&choice| name == choice_name(choice))
                .map(Focus::Choice),
        )
    }

    fn preview_express_checked(&mut self) -> impl Future<Output = Option<bool>> {
        ready(self.app.checked_flag(control_name(Control::PreviewExpress)))
    }

    fn size_selected(&mut self, size: Size) -> impl Future<Output = Option<bool>> {
        ready(self.app.selected_flag(size_name(size)))
    }

    fn section_text(&mut self, id: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.named_text(id))
    }
}
