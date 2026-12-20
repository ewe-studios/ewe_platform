use super::super::super::protocol::{
    Action, AvatarPanel, Groups, Menu, Portrait, Preview, Sample, Sections, Size,
};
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

// Compare the loaded bytes so copies under other names cannot pass.
fn fingerprint(app: &HeadlessDesktop, name: &str) -> Option<u64> {
    let path = app.resolved_image_path(name)?;
    let bytes = std::fs::read(path.as_ref()).expect("Read the local portrait");
    Some(bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100_0000_01b3)
    }))
}

fn visible_members(app: &HeadlessDesktop, group: &str, total: usize) -> Vec<(f32, u64)> {
    let mut members = (1..=total)
        .filter_map(|index| {
            let name = format!("avatar-{group}-{index}");
            let bounds = app.named_bounds(&name)?;
            Some((
                f32::from(bounds.center().x),
                fingerprint(app, &name).expect("Resolve each group portrait"),
            ))
        })
        .collect::<Vec<_>>();
    members.sort_by(|a, b| a.0.total_cmp(&b.0));
    members
}

impl AvatarPanel for DesktopAvatar {
    fn first_portraits(&mut self) -> impl Future<Output = [Option<u64>; 12]> {
        let app = &self.0;
        ready(
            [
                "avatar-jason",
                "avatar-anonymous",
                "avatar-default-1",
                "avatar-default-2",
                "avatar-default-3",
                "avatar-limited-1",
                "avatar-limited-2",
                "avatar-limited-3",
                "avatar-limited-4",
                "avatar-limited-5",
                "avatar-shape",
                "avatar-style",
            ]
            .map(|name| {
                app.named_bounds(name)?;
                if app.image_fallback(name).is_some() {
                    return None;
                }
                fingerprint(app, name)
            }),
        )
    }

    fn title(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.named_text("panel-title"))
    }

    fn perform(&mut self, action: Action) -> impl Future<Output = ()> {
        let app = &mut self.0;
        match action {
            Action::Fail => assert!(app.enter_named("gallery-avatar-fail")),
            Action::ClickRemove => {
                let target = app
                    .named_bounds("gallery-avatar-remove")
                    .expect("Draw Remove image")
                    .center();
                app.pointer_press(target);
                app.pointer_release(target);
            }
            Action::RestoreWithEnter => app.press_key("enter"),
            Action::Back => assert!(app.enter_named("panel-back"), "Go back to the gallery"),
            Action::OpenAvatar => assert!(app.enter_named("Avatar"), "Reopen Avatar"),
            Action::FocusRestore => {
                assert!(
                    app.focus_named("gallery-avatar-remove"),
                    "Focus Restore image"
                );
            }
            Action::Reset => assert!(
                app.enter_named("gallery-avatar-reset"),
                "Reset the examples"
            ),
            Action::SelectSize(size) => {
                assert!(app.enter_named("avatar-current-size"), "Open Size");
                app.redraw();
                assert!(app.enter_named(size_name(size)), "Select size {size:?}");
            }
        }
        app.redraw();
        ready(())
    }

    fn portrait(&mut self) -> impl Future<Output = Portrait> {
        let prefix = if self.0.named_bounds("gallery-avatar-remove").is_some() {
            "gallery-"
        } else {
            ""
        };
        let name = |id: &str| format!("{prefix}{id}");
        ready(Portrait {
            source: self.0.image_source(&name("avatar-jason")),
            fallback: self.0.image_fallback(&name("avatar-jason")),
            pictures: [
                "avatar-jason",
                "avatar-anonymous",
                "avatar-shape",
                "avatar-style",
            ]
            .map(|name| fingerprint(&self.0, &format!("{prefix}{name}"))),
            shows_picture: self.0.resolved_image_path(&name("avatar-jason")).is_some(),
            text: self.0.named_text(&name("avatar-jason")),
            initials_example: self.0.named_text(&name("avatar-initials")),
            anonymous_has_picture: self
                .0
                .resolved_image_path(&name("avatar-anonymous"))
                .is_some(),
            image_labels: image_labels(&self.0),
            control_has_focus: self.0.focused_name().as_deref() == Some("gallery-avatar-remove"),
        })
    }

    fn preview(&mut self) -> impl Future<Output = Preview> {
        ready(Preview {
            text: self.0.named_text("gallery-avatar-jason"),
            card_has_focus: self.0.focused_name().as_deref() == Some("Avatar"),
        })
    }

    fn groups(&mut self) -> impl Future<Output = Groups> {
        let first = visible_members(&self.0, "default", 6);
        let second = visible_members(&self.0, "limited", 11);
        let bounds = |name| {
            self.0
                .named_bounds(name)
                .unwrap_or_else(|| panic!("Measure {name}"))
        };
        let upper = bounds("avatar-default-1");
        let lower = bounds("avatar-limited-1");
        let last = bounds("avatar-limited-5");
        let dots = bounds("avatar-ellipsis");
        ready(Groups {
            unexpected_examples: [
                "avatar-group",
                "avatar-ana",
                "avatar-overflow",
                "avatar-default-ellipsis",
                "avatar-overflow-count",
            ]
            .into_iter()
            .filter(|name| self.0.named_bounds(name).is_some())
            .map(str::to_owned)
            .collect(),
            horizontal_steps: first
                .windows(2)
                .chain(second.windows(2))
                .map(|pair| pair[1].0 - pair[0].0)
                .collect(),
            row_centers: [
                f32::from(upper.center().x + bounds("avatar-default-3").center().x) / 2.,
                f32::from(lower.center().x + dots.center().x) / 2.,
            ],
            row_step: f32::from(lower.center().y - upper.center().y),
            ellipsis_gap: f32::from(dots.left() - last.right()),
            default_members: first.into_iter().map(|member| member.1).collect(),
            limited_members: second.into_iter().map(|member| member.1).collect(),
            default_ellipsis: self.0.named_text("avatar-default-ellipsis"),
            initials_count: self.0.named_text("avatar-overflow-count"),
            limited_ellipsis: self.0.named_text("avatar-ellipsis"),
        })
    }

    fn menu(&mut self) -> impl Future<Output = Menu> {
        let app = &mut self.0;
        let sizes = [Size::ExtraSmall, Size::Small, Size::Medium, Size::Large];
        let visible = |app: &HeadlessDesktop| {
            sizes
                .iter()
                .any(|size| app.named_bounds(size_name(*size)).is_some())
        };
        let trigger = app.named_text("avatar-current-size").expect("Size button");
        let initially_visible = visible(app);
        assert!(app.enter_named("avatar-current-size"));
        app.redraw();
        let choices = sizes.map(|size| {
            let id = size_name(size);
            (
                app.named_text(id).expect("Size label"),
                app.selected_flag(id).expect("Check state"),
                f32::from(app.named_bounds(id).expect("Size position").top()),
            )
        });
        assert!(app.enter_named("avatar-current-size"));
        app.redraw();
        ready(Menu {
            trigger,
            choices,
            initially_visible,
            still_visible: visible(app),
        })
    }

    fn sections(&mut self) -> impl Future<Output = Sections> {
        let app = &mut self.0;
        let mut copy = Vec::new();
        let mut vertical_ranges = Vec::new();
        let mut read = |name: &str, text: bool| {
            if text {
                copy.push(
                    app.named_text(name)
                        .unwrap_or_else(|| panic!("Read {name}")),
                );
            }
            let bounds = app
                .named_bounds(name)
                .unwrap_or_else(|| panic!("Measure {name}"));
            vertical_ranges.push((f32::from(bounds.top()), f32::from(bounds.bottom())));
        };
        read("panel-title", true);
        read("panel-description", true);
        read("avatar-current-size", false);
        for (key, sample) in [
            ("image", "jason"),
            ("fallback", "initials"),
            ("group", "default-1"),
            ("shape", "shape"),
            ("style", "style"),
        ] {
            read(&format!("avatar-{key}-heading"), true);
            read(&format!("avatar-{key}-description"), true);
            read(&format!("avatar-{sample}"), false);
            if key == "group" {
                read("avatar-limited-1", false);
            }
        }
        ready(Sections {
            copy,
            vertical_ranges,
            trigger_right_of_heading: app.named_bounds("avatar-current-size").unwrap().left()
                > app.named_bounds("avatar-image-heading").unwrap().center().x,
            extra_controls: [
                "avatar-remove",
                "avatar-fail",
                "avatar-reset",
                "avatar-overflow",
                "gallery-avatar-remove",
                "gallery-avatar-reset",
                "gallery-avatar-fail",
            ]
            .into_iter()
            .filter(|id| app.named_bounds(id).is_some())
            .map(str::to_owned)
            .collect(),
        })
    }

    fn samples(&mut self) -> impl Future<Output = Vec<Sample>> {
        let app = &mut self.0;
        let scale = app.scale_factor();
        let quads = app.painted_quads();
        ready(
            [
                "jason",
                "anonymous",
                "initials",
                "user",
                "building",
                "default-1",
                "default-2",
                "default-3",
                "limited-1",
                "limited-2",
                "limited-3",
                "limited-4",
                "limited-5",
                "ellipsis",
                "shape",
                "style",
            ]
            .into_iter()
            .map(|key| {
                let id = format!("avatar-{key}");
                let bounds = app
                    .named_bounds(&id)
                    .unwrap_or_else(|| panic!("Measure {id}"));
                // The square center and the rounded edge strips share the portrait bounds.
                // Use the same paint order and batch tie-break as the desktop integration check.
                let (index, face) = quads
                    .iter()
                    .enumerate()
                    .filter(|(_, quad)| {
                        quad.bounds == bounds.scale(scale)
                            && (!quad.background.is_transparent()
                                || !quad.border_color.is_transparent())
                    })
                    .max_by_key(|(index, quad)| (quad.order, *index))
                    .unwrap_or_else(|| panic!("Paint {id}"));
                let depth = (face.order, index);
                let r = &face.corner_radii;
                let b = &face.border_widths;
                let outline = app
                    .plot_mark_points(&id, &id)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|point| {
                        [
                            f32::from(point.x - bounds.center().x),
                            f32::from(point.y - bounds.center().y),
                        ]
                    })
                    .collect();
                Sample {
                    name: key.to_owned(),
                    center: [f32::from(bounds.center().x), f32::from(bounds.center().y)],
                    size: [f32::from(bounds.size.width), f32::from(bounds.size.height)],
                    corners: [r.top_left, r.top_right, r.bottom_left, r.bottom_right]
                        .map(|v| v.0 / scale),
                    borders: [b.top, b.right, b.bottom, b.left].map(|v| v.0 / scale),
                    depth,
                    outline,
                    has_source: app.image_source(&id).is_some(),
                }
            })
            .collect(),
        )
    }
}
