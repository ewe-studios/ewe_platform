use std::future::{ready, Future};
use std::time::Duration;

use foundation_ui_native::desktop::HeadlessDesktop;

use super::super::super::protocol::{
    Action, AnimationTime, Detail, Preset, Preview, ProgressPanel, Size,
};
use crate::simulated_progress::open_preview;

pub(crate) struct DesktopProgress(HeadlessDesktop);

impl DesktopProgress {
    pub(crate) async fn setup(server: bool) -> Self {
        Self(open_preview(server).await)
    }
}

fn preset_suffix(preset: Preset) -> &'static str {
    match preset {
        Preset::Empty => "0",
        Preset::Quarter => "25",
        Preset::ThreeQuarters => "75",
        Preset::Full => "100",
    }
}

fn size_name(size: Size) -> &'static str {
    match size {
        Size::ExtraSmall => "progress-xsmall",
        Size::Small => "progress-small",
        Size::Medium => "progress-medium",
        Size::Large => "progress-large",
    }
}

impl ProgressPanel for DesktopProgress {
    fn act(&mut self, action: Action) -> impl Future<Output = ()> {
        let app = &mut self.0;
        let name = match action {
            Action::PreviewPreset(preset) => {
                let name = format!("gallery-progress-value-{}", preset_suffix(preset));
                assert!(app.enter_named(&name), "Activate {name}");
                return ready(());
            }
            Action::Preset(preset) => {
                let name = format!("progress-value-{}", preset_suffix(preset));
                assert!(app.enter_named(&name), "Activate {name}");
                return ready(());
            }
            Action::ClickLoading => {
                let target = app
                    .named_bounds("progress-loading")
                    .expect("Draw Loading")
                    .center();
                app.pointer_press(target);
                app.pointer_release(target);
                app.redraw();
                return ready(());
            }
            Action::PressEnterOnSize(size) => {
                let name = size_name(size);
                assert!(app.focus_named(name), "Focus {name}");
                app.press_key("enter");
                app.redraw();
                return ready(());
            }
            Action::OpenDetail => "Progress",
            Action::ReturnToPreview => "panel-back",
            Action::ToggleLoading => "progress-loading",
            Action::Start => "progress-start",
            Action::Cancel => "progress-cancel",
            Action::Play => "progress-play",
            Action::Reset => "progress-reset",
        };
        assert!(app.enter_named(name), "Activate {name}");
        if matches!(action, Action::ReturnToPreview) {
            app.redraw();
        }
        ready(())
    }

    fn advance(&mut self, time: AnimationTime) -> impl Future<Output = ()> {
        let app = &mut self.0;
        match time {
            AnimationTime::TwoTicks => app.advance_animation(Duration::from_millis(30)),
            AnimationTime::OneTick | AnimationTime::FullPlayback => {
                let ticks = match time {
                    AnimationTime::OneTick => 1,
                    _ => 50,
                };
                for _ in 0..ticks {
                    app.advance_animation(Duration::from_millis(15));
                    app.redraw();
                }
            }
        }
        ready(())
    }

    fn preview(&mut self) -> impl Future<Output = Preview> {
        ready(Preview {
            linear: self.0.named_text("gallery-progress-linear"),
            radial: self.0.named_text("gallery-progress-radial"),
        })
    }

    fn detail(&mut self) -> impl Future<Output = Detail> {
        let app = &mut self.0;
        ready(Detail {
            linear: app.named_text("progress-linear"),
            radial: app.named_text("progress-radial"),
            upload_label: app.named_text("progress-upload"),
            transfer: app.named_text("progress-transfer"),
            analysis: app.named_text("progress-analysis"),
            upload_value: app.named_text("progress-upload-value"),
            estimate: app.named_text("progress-estimate"),
            description: app.named_text("progress-description"),
            loading_selected: app.selected_flag("progress-loading"),
            presets_selected: Preset::ALL.map(|preset| {
                app.selected_flag(&format!("progress-value-{}", preset_suffix(preset)))
            }),
        })
    }

    fn size_selected(&mut self, size: Size) -> impl Future<Output = Option<bool>> {
        ready(self.0.selected_flag(size_name(size)))
    }

    fn size_focused(&mut self, size: Size) -> impl Future<Output = bool> {
        ready(self.0.focused_name().as_deref() == Some(size_name(size)))
    }
}
