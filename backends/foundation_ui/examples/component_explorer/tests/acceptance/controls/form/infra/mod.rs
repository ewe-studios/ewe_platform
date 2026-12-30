//! Drive the Form gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{FormPanel, FormSizeOption, Input, Rect};

pub(super) struct SimulatedForm<const SERVER: bool>(DesktopForm);

pub(super) struct DesktopForm {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedForm<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopForm { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopForm {
        &mut self.0
    }
}

fn size_id(option: FormSizeOption) -> &'static str {
    match option {
        FormSizeOption::XSmall => "form-size-xsmall",
        FormSizeOption::Small => "form-size-small",
        FormSizeOption::Medium => "form-size-medium",
        FormSizeOption::Large => "form-size-large",
    }
}

fn type_replacing(app: &mut HeadlessDesktop, id: &str, text: &str) -> bool {
    if !app.focus_named(id) {
        return false;
    }
    let existing = app.draft_value(id).map_or(0, |v| v.chars().count());
    for _ in 0..existing {
        app.press_key("backspace");
    }
    for ch in text.chars() {
        app.press_key(&ch.to_string());
    }
    true
}

impl FormPanel for DesktopForm {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenForm => self.app.enter_named("Form"),
            Input::ToggleTheme => self.app.invoke_named("catalog-theme"),
            Input::OpenSizeMenu => self.app.enter_named("form-size"),
            Input::SelectSize(opt) => self.app.enter_named(size_id(opt)),
            Input::OpenOptions => self.app.enter_named("form-options"),
            Input::ToggleHorizontal => self.app.enter_named("form-option-horizontal"),
            Input::ToggleColumns => self.app.enter_named("form-option-columns"),
            Input::OpenTitleSelect => self.app.enter_named("form-title-select-trigger"),
            Input::SelectTitle(title) => {
                self.app.enter_named(&format!("form-title-select-{title}"))
            }
            Input::TypeInto(id, text) => type_replacing(&mut self.app, id, text),
            Input::AppendInto(id, suffix) => {
                if !self.app.focus_named(id) {
                    return ready(false);
                }
                for ch in suffix.chars() {
                    self.app.press_key(&ch.to_string());
                }
                true
            }
            Input::OpenBirthday => self.app.enter_named("form-birthday-open"),
            Input::SelectBirthdayDay(y, m, d) => self
                .app
                .enter_named(&format!("form-birthday-{y:04}-{m:02}-{d:02}")),
            Input::ToggleNewsletter => self.app.enter_named("form-newsletter"),
            Input::ToggleFutureEvents => self.app.enter_named("form-future-events"),
            Input::OpenColor => self.app.enter_named("form-theme-color"),
            Input::SelectColorSwatch(id) => self.app.enter_named(id),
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

    fn draft(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.draft_value(name))
    }

    fn placeholder(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.named_input_placeholder(name))
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        ready(self.app.named_bounds(name).map(|b| Rect {
            left: f32::from(b.left()),
            top: f32::from(b.top()),
            width: f32::from(b.size.width),
            height: f32::from(b.size.height),
        }))
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.app.named_bounds(name).is_some())
    }

    fn is_checked(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.app.checked_flag(name))
    }

    fn is_dark(&mut self) -> impl Future<Output = bool> {
        ready(self.app.is_dark())
    }

    fn fill_color(&mut self, name: &str) -> impl Future<Output = Option<[f32; 4]>> {
        let Some(bounds) = self.app.named_bounds(name) else {
            return ready(None);
        };
        let scale = self.app.scale_factor();
        let target = bounds.scale(scale);
        let fill = self.app.painted_quads().into_iter().find_map(|quad| {
            let matches = (quad.bounds.origin.x.0 - target.origin.x.0).abs() <= 2.0
                && (quad.bounds.origin.y.0 - target.origin.y.0).abs() <= 2.0
                && (quad.bounds.size.width.0 - target.size.width.0).abs() <= 2.0
                && (quad.bounds.size.height.0 - target.size.height.0).abs() <= 2.0;
            if !matches {
                return None;
            }
            let rgba = quad.background.as_solid()?.to_rgb();
            (rgba.a > 0.0).then_some([rgba.r, rgba.g, rgba.b, rgba.a])
        });
        ready(fill)
    }

    fn border_color(&mut self, name: &str) -> impl Future<Output = Option<[f32; 4]>> {
        let Some(bounds) = self.app.named_bounds(name) else {
            return ready(None);
        };
        let scale = self.app.scale_factor();
        let target = bounds.scale(scale);
        let quad = self.app.painted_quads().into_iter().find(|quad| {
            (quad.bounds.origin.x.0 - target.origin.x.0).abs() <= 2.0
                && (quad.bounds.origin.y.0 - target.origin.y.0).abs() <= 2.0
                && (quad.bounds.size.width.0 - target.size.width.0).abs() <= 2.0
                && (quad.bounds.size.height.0 - target.size.height.0).abs() <= 2.0
                && quad.border_widths.top.0 > 0.0
        });
        ready(quad.map(|q| {
            let rgba = q.border_color.to_rgb();
            [rgba.r, rgba.g, rgba.b, rgba.a]
        }))
    }
}
