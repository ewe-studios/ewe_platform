use super::super::super::protocol::{Action, AvatarPanel, Groups, Portrait, Preview, Size};
use crate::simulated_avatar::open;
use foundation_ui_native::desktop::HeadlessDesktop;
use std::future::{ready, Future};

pub(crate) struct SimulatedAvatar<const SERVER: bool>(DesktopAvatar);

pub(crate) struct DesktopAvatar(HeadlessDesktop);

impl<const SERVER: bool> SimulatedAvatar<SERVER> {
    pub(crate) async fn setup() -> Self {
        Self(DesktopAvatar(open(SERVER).await))
    }

    pub(crate) fn driver(&mut self) -> &mut DesktopAvatar {
        &mut self.0
    }
}

fn size_name(size: Size) -> &'static str {
    match size {
        Size::ExtraSmall => "avatar-size-xsmall",
        Size::Small => "avatar-size-small",
        Size::Medium => "avatar-size-medium",
        Size::Large => "avatar-size-large",
    }
}

fn image_labels(app: &HeadlessDesktop) -> Vec<String> {
    let tree: serde_json::Value = serde_json::from_str(
        &app.current_accessibility_tree()
            .expect("Read the desktop accessibility tree"),
    )
    .expect("Decode the desktop accessibility tree");
    tree["nodes"]
        .as_object()
        .expect("Read the desktop tree nodes")
        .values()
        .filter(|node| node["aria"]["role"] == "Image")
        .filter_map(|node| node["aria"]["label"].as_str().map(str::to_owned))
        .collect()
}

fn visible_members(app: &HeadlessDesktop, group: &str, total: usize) -> Vec<usize> {
    (1..=total)
        .filter(|index| {
            app.named_bounds(&format!("avatar-{group}-{index}"))
                .is_some()
        })
        .collect()
}

impl AvatarPanel for DesktopAvatar {
    fn title(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.named_text("panel-title"))
    }

    async fn perform(&mut self, action: Action) {
        let app = &mut self.0;
        match action {
            Action::ClickRemove => {
                let target = app
                    .named_bounds("avatar-remove")
                    .expect("Draw Remove image")
                    .center();
                app.pointer_press(target);
                app.pointer_release(target);
            }
            Action::RestoreWithEnter => app.press_key("enter"),
            Action::Back => assert!(app.enter_named("panel-back"), "Go back to the gallery"),
            Action::OpenAvatar => assert!(app.enter_named("Avatar"), "Reopen Avatar"),
            Action::FocusRestore => {
                assert!(app.focus_named("avatar-remove"), "Focus Restore image");
            }
            Action::Reset => assert!(app.enter_named("avatar-reset"), "Reset the examples"),
            Action::ToggleOverflow => {
                assert!(app.enter_named("avatar-overflow"), "Toggle overflow");
            }
            Action::SelectSize(size) => {
                assert!(app.enter_named(size_name(size)), "Select size {size:?}");
            }
        }
        app.redraw();
    }

    fn portrait(&mut self) -> impl Future<Output = Portrait> {
        ready(Portrait {
            shows_picture: self.0.resolved_image_path("avatar-jason").is_some(),
            text: self.0.named_text("avatar-jason"),
            initials_example: self.0.named_text("avatar-initials"),
            anonymous_has_picture: self.0.resolved_image_path("avatar-anonymous").is_some(),
            image_labels: image_labels(&self.0),
            control_has_focus: self.0.focused_name().as_deref() == Some("avatar-remove"),
        })
    }

    fn preview(&mut self) -> impl Future<Output = Preview> {
        ready(Preview {
            text: self.0.named_text("gallery-avatar-jason"),
            card_has_focus: self.0.focused_name().as_deref() == Some("Avatar"),
        })
    }

    fn groups(&mut self) -> impl Future<Output = Groups> {
        ready(Groups {
            default_members: visible_members(&self.0, "default", 6),
            limited_members: visible_members(&self.0, "limited", 11),
            default_ellipsis: self.0.named_text("avatar-default-ellipsis"),
            initials_count: self.0.named_text("avatar-overflow-count"),
            limited_ellipsis: self.0.named_text("avatar-ellipsis"),
        })
    }

    fn size_selected(&mut self, size: Size) -> impl Future<Output = Option<bool>> {
        ready(self.0.selected_flag(size_name(size)))
    }
}
