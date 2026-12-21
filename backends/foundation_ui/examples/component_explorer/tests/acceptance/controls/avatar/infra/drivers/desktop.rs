//! Mount the gallery and observe the visible Avatar controls.
use super::super::super::protocol::*;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};
pub(crate) struct SimulatedAvatar<const SERVER: bool>(DesktopAvatar);

pub(crate) struct DesktopAvatar(HeadlessDesktop, f32);

impl<const SERVER: bool> SimulatedAvatar<SERVER> {
    pub(crate) async fn setup() -> Self {
        Self::for_screen(Screen::Reference).await
    }
    async fn for_screen(screen: Screen) -> Self {
        let width = match screen {
            Screen::Reference => 1141.,
            Screen::Tablet => 800.,
            Screen::Compact => 620.,
            Screen::Phone => 390.,
        };
        Self(DesktopAvatar(catalog(SERVER, width).await, width))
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

struct Drawing {
    key: &'static str,
    center: [f32; 2],
    depth: (u32, usize),
    sample: Sample,
}

async fn catalog(server: bool, width: f32) -> HeadlessDesktop {
    let (view, core) = crate::catalog(server).await;
    let mut host = HeadlessDesktop::open_with_launch(
        view,
        Some(core),
        size(px(width), px(1399.)),
        crate::native_theme().expect("Load the Explorer theme"),
        &crate::launch_assets(),
        !server,
    );
    host.redraw();
    host
}

pub(crate) async fn with_each_desktop(screens: &[Screen], case: impl Fn(&mut DesktopAvatar)) {
    for &screen in screens {
        case(SimulatedAvatar::<false>::for_screen(screen).await.driver());
        case(SimulatedAvatar::<true>::for_screen(screen).await.driver());
    }
}
mod renderer;
#[derive(Clone, Copy)]
pub(crate) enum Screen {
    Reference,
    Tablet,
    Compact,
    Phone,
}

impl DesktopAvatar {
    fn bring_into_view(&mut self, name: &str, scroll: &str) -> Option<()> {
        let viewport = self.0.named_bounds(scroll)?;
        let target = self.0.named_bounds(name)?;
        if !viewport.contains(&target.center()) {
            self.0.scroll_event(ScrollEvent {
                position: point(viewport.left() + px(8.), viewport.center().y),
                delta: ScrollDelta::Pixels(point(px(0.), viewport.center().y - target.center().y)),
                touch_phase: TouchPhase::Moved,
                source: ScrollSource::Pointer,
                ..Default::default()
            });
            self.0.redraw();
        }
        viewport
            .contains(&self.0.named_bounds(name)?.center())
            .then_some(())
    }
    fn click(&mut self, name: &str) -> Option<()> {
        let center = self.0.named_bounds(name)?.center();
        self.0.pointer_press(center);
        self.0.pointer_release(center);
        self.0.redraw();
        self.0.surface_error().is_none().then_some(())
    }
    fn activate(&mut self, name: &str) {
        self.click(name)
            .unwrap_or_else(|| panic!("Cannot reach {name}"));
    }
    fn preview_action(&mut self, name: &str) {
        self.bring_into_view(name, "component-results-scroll")
            .expect("Reach the portrait preview");
        self.activate(name);
    }
    fn back(&mut self) {
        self.activate("panel-back");
    }
    fn return_to_preview(&mut self) {
        self.open_avatar().expect("Revisit the Avatar panel");
        self.back();
    }
    fn size_caption(&mut self) -> String {
        self.0
            .named_text("avatar-current-size")
            .expect("Read the selected size")
    }
    fn drawings(&mut self) -> Vec<Drawing> {
        let app = &mut self.0;
        let scale = app.scale_factor();
        let quads = app.painted_quads();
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
            let kind = match key {
                "jason" => Content::Jason,
                "anonymous" => Content::Anonymous,
                "initials" => Content::Initials,
                "user" => Content::User,
                "building" => Content::Building,
                "ellipsis" => Content::Ellipsis,
                "shape" => Content::Shape,
                "style" => Content::Style,
                _ => Content::Member,
            };
            Drawing {
                key,
                depth,
                center: [f32::from(bounds.center().x), f32::from(bounds.center().y)],
                sample: Sample {
                    kind,
                    size: [f32::from(bounds.size.width), f32::from(bounds.size.height)],
                    corners: [r.top_left, r.top_right, r.bottom_left, r.bottom_right]
                        .map(|v| v.0 / scale),
                    borders: [b.top, b.right, b.bottom, b.left].map(|v| v.0 / scale),
                    outline,
                    has_source: app.image_source(&id).is_some(),
                },
            }
        })
        .collect()
    }
}

impl AvatarPanel for DesktopAvatar {
    fn shown(&self, part: Part) -> bool {
        let name = match part {
            Part::GroupFrame => "avatar-group-frame",
            Part::InitialsRow => "avatar-group",
            Part::Ana => "avatar-ana",
            Part::OverflowToggle => "avatar-overflow",
            Part::UpperEllipsis => "avatar-default-ellipsis",
            Part::OverflowCount => "avatar-overflow-count",
            Part::LowerEllipsis => "avatar-ellipsis",
            Part::SizeMenu => "avatar-current-size",
            Part::Remove => "avatar-remove",
            Part::Fail => "avatar-fail",
            Part::Reset => "avatar-reset",
            Part::PreviewRemove => "gallery-avatar-remove",
            Part::PreviewFail => "gallery-avatar-fail",
            Part::PreviewReset => "gallery-avatar-reset",
        };
        self.0.named_bounds(name).is_some()
    }

    fn in_gallery(&self) -> bool {
        self.0.named_bounds("component-results-scroll").is_some()
            && self.0.named_bounds("panel-detail-scroll").is_none()
    }

    fn open_avatar(&mut self) -> Option<String> {
        self.click("gallery-category")?;
        self.click("category-visuals")?;
        self.bring_into_view("Avatar", "component-results-scroll")?;
        self.click("Avatar")?;
        self.0.named_text("panel-title")
    }
    fn visit_preview(&mut self) -> Portrait {
        self.back();
        self.inspect_portraits()
    }
    fn prepare_restore(&mut self) -> Portrait {
        self.return_to_preview();
        self.focus_restore()
    }
    fn update_portrait(&mut self, change: PortraitChange) -> Portrait {
        match change {
            PortraitChange::Remove => self.preview_action("gallery-avatar-remove"),
            PortraitChange::Reset => self.preview_action("gallery-avatar-reset"),
            PortraitChange::Fail => self.preview_action("gallery-avatar-fail"),
            PortraitChange::RestoreWithEnter => {
                self.0.press_key("enter");
                self.0.redraw();
            }
        }
        self.inspect_portraits()
    }
    fn select_size(&mut self, size: Size) -> String {
        self.activate("avatar-current-size");
        self.activate(size_name(size));
        self.size_caption()
    }
    fn reset_size(&mut self) -> String {
        self.back();
        self.preview_action("gallery-avatar-reset");
        self.open_avatar().expect("Open Avatar after reset");
        self.size_caption()
    }
    fn read_right_to_left(&mut self) -> Groups {
        self.back();
        self.activate("catalog-stories");
        self.bring_into_view("focused-command", "story-results-scroll")
            .expect("Reach the language story");
        self.activate("focused-command");
        self.bring_into_view("language-ar", "language-scroll")
            .expect("Reach Arabic");
        self.activate("language-ar");
        self.bring_into_view("show-catalog", "language-scroll")
            .expect("Reach Back to stories");
        self.activate("show-catalog");
        self.activate("catalog-components");
        self.open_avatar()
            .expect("Open Avatar after changing language");
        self.read_groups()
    }
    fn appearance(&mut self) -> Appearance {
        let drawings = self.drawings();
        let at = |key: &str| {
            drawings
                .iter()
                .find(|d| d.key == key)
                .expect("Measure a portrait")
        };
        let mut ordered_overlap = Vec::new();
        for (group, limit) in [("default", 3), ("limited", 5)] {
            for i in 1..limit {
                let a = at(&format!("{group}-{i}"));
                let b = at(&format!("{group}-{}", i + 1));
                ordered_overlap.push((
                    b.center[0] - a.center[0],
                    b.center[1] - a.center[1],
                    a.depth > b.depth,
                ));
            }
        }
        let reference = at("shape").center[0];
        let groups = self.read_groups();
        let row_offsets = vec![
            at("jason").center[0].midpoint(at("anonymous").center[0]) - reference,
            at("initials").center[0].midpoint(at("building").center[0]) - reference,
            at("style").center[0] - reference,
            groups.row_centers[0] - reference,
            groups.row_centers[1] - reference,
        ];
        let row_gaps = [
            ("jason", "anonymous"),
            ("initials", "user"),
            ("user", "building"),
        ]
        .into_iter()
        .map(|(left, right)| {
            let a = at(left);
            let b = at(right);
            (
                b.center[0] - a.center[0] - a.sample.size[0].midpoint(b.sample.size[0]),
                b.center[1] - a.center[1],
            )
        })
        .collect();
        let last_label_offset = at("limited-5").center[1] - at("ellipsis").center[1];
        Appearance {
            samples: drawings.into_iter().map(|d| d.sample).collect(),
            ordered_overlap,
            row_offsets,
            row_gaps,
            last_label_offset,
            groups,
            portrait: self.inspect_portraits(),
        }
    }
    fn read_initial_portraits(&mut self) -> [Option<u64>; 12] {
        let app = &self.0;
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
        })
    }

    fn inspect_portraits(&mut self) -> Portrait {
        let prefix = if self.0.named_bounds("gallery-avatar-remove").is_some() {
            "gallery-"
        } else {
            ""
        };
        let name = |id: &str| format!("{prefix}{id}");
        Portrait {
            source: match self.0.image_source(&name("avatar-jason")).as_deref() {
                None => Source::Absent,
                Some("/explorer-media/invalid-portrait.png") => Source::UnavailablePortrait,
                Some(_) => Source::Other,
            },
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
        }
    }

    fn revisit_preview(&mut self) -> Preview {
        self.return_to_preview();
        Preview {
            text: self.0.named_text("gallery-avatar-jason"),
            card_has_focus: self.0.focused_name().as_deref() == Some("Avatar"),
        }
    }

    fn read_groups(&mut self) -> Groups {
        let drawings = self.drawings();
        let mut earlier_on_top = Vec::new();
        for (group, count) in [("default", 3), ("limited", 5)] {
            let depth = |index| {
                drawings
                    .iter()
                    .find(|sample| sample.key == format!("{group}-{index}"))
                    .expect("Read layer order")
                    .depth
            };
            for i in 1..count {
                earlier_on_top.push(depth(i) > depth(i + 1));
            }
        }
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
        Groups {
            earlier_on_top,
            first_to_second: [
                f32::from(bounds("avatar-default-2").center().x - upper.center().x),
                f32::from(bounds("avatar-limited-2").center().x - lower.center().x),
            ],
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
            ellipsis_gap: f32::from(if dots.left() > last.left() {
                dots.left() - last.right()
            } else {
                last.left() - dots.right()
            }),
            default_members: first.into_iter().map(|member| member.1).collect(),
            limited_members: second.into_iter().map(|member| member.1).collect(),
            default_ellipsis: self.0.named_text("avatar-default-ellipsis"),
            initials_count: self.0.named_text("avatar-overflow-count"),
            limited_ellipsis: self.0.named_text("avatar-ellipsis"),
        }
    }

    fn compare_sizes(&mut self) -> Menu {
        let app = &mut self.0;
        let sizes = [Size::ExtraSmall, Size::Small, Size::Medium, Size::Large];
        let visible = |app: &HeadlessDesktop| {
            sizes
                .iter()
                .any(|size| app.named_bounds(size_name(*size)).is_some())
        };
        let trigger = app.named_text("avatar-current-size").expect("Size button");
        let initially_visible = visible(app);
        app.enter_named("avatar-current-size")
            .then_some(())
            .expect("Activate Size");
        app.redraw();
        let choices = sizes.map(|size| {
            let id = size_name(size);
            (
                app.named_text(id).expect("Size label"),
                app.selected_flag(id).expect("Check state"),
                f32::from(app.named_bounds(id).expect("Size position").top()),
            )
        });
        app.enter_named("avatar-current-size")
            .then_some(())
            .expect("Activate Size");
        app.redraw();
        Menu {
            trigger,
            choices,
            initially_visible,
            still_visible: visible(app),
        }
    }

    fn inspect_sections(&mut self) -> Sections {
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
        Sections {
            copy,
            vertical_ranges,
            trigger_right_of_heading: app.named_bounds("avatar-current-size").unwrap().left()
                > app.named_bounds("avatar-image-heading").unwrap().center().x,
        }
    }
}
