use super::{
    size_name, AvatarPanel, Column, Controls, Coverage, DesktopAvatar, GroupEnd, Layer, Menu,
    MenuDetails, MenuItem, Paint, Portrait, Renderer, Row, Size, Strip,
};
use gpui::{point, px, size, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

impl Renderer for DesktopAvatar {
    fn focus_restore(&mut self) -> Portrait {
        self.bring_into_view("gallery-avatar-remove", "component-results-scroll")
            .expect("Reach Restore");
        self.0
            .focus_named("gallery-avatar-remove")
            .then_some(())
            .expect("Direct input to Restore");
        self.inspect_portraits()
    }
    fn preview_controls(&mut self) -> Controls {
        let inside = [
            "gallery-avatar-remove",
            "gallery-avatar-fail",
            "gallery-avatar-reset",
        ]
        .map(|name| {
            let preview = self
                .0
                .named_bounds("gallery-preview-Avatar")
                .expect("Read the preview");
            let action = self.0.named_bounds(name).expect("Read the control");
            let fits = action.left() >= preview.left() && action.right() <= preview.right();
            self.preview_action(name);
            fits
        });
        Controls {
            inside,
            restored: self.0.resolved_image_path("gallery-avatar-jason").is_some(),
        }
    }

    fn portrait_source(&self) -> Option<String> {
        let name = if self.0.named_bounds("gallery-avatar-remove").is_some() {
            "gallery-avatar-jason"
        } else {
            "avatar-jason"
        };
        self.0.image_source(name)
    }
    fn preview_remove_visible(&self) -> bool {
        self.0
            .named_bounds("gallery-avatar-remove")
            .is_some_and(|b| {
                let c = b.center();
                c.x >= px(0.) && c.x < px(1141.) && c.y >= px(0.) && c.y < px(1399.)
            })
    }
    fn show_narrow_preview(&mut self) {
        self.0.resize(size(px(390.), px(844.)));
        self.back();
    }

    fn measure_column(&self) -> Column {
        let b = |id: &str| {
            self.0
                .named_bounds(id)
                .unwrap_or_else(|| panic!("Read {id}"))
        };
        let trigger = b("avatar-current-size");
        let column = b("avatar-image-frame");
        let mut previous = trigger.bottom();
        let rows = [
            ("image", "jason", "anonymous"),
            ("fallback", "initials", "building"),
            ("group", "limited-1", "ellipsis"),
            ("shape", "shape", "shape"),
            ("style", "style", "style"),
        ]
        .map(|(key, first, last)| {
            let frame = b(&format!("avatar-{key}-frame"));
            let heading = b(&format!("avatar-{key}-heading"));
            let help = b(&format!("avatar-{key}-description"));
            let a = b(&format!("avatar-{first}"));
            let z = b(&format!("avatar-{last}"));
            let vertical_gaps = [
                heading.top() - previous,
                help.top() - heading.bottom(),
                frame.top() - help.bottom(),
            ]
            .map(f32::from);
            previous = frame.bottom();
            Row {
                left: frame.left().into(),
                top: frame.top().into(),
                width: frame.size.width.into(),
                height: frame.size.height.into(),
                heading: heading.top().into(),
                help: help.top().into(),
                width_difference: (frame.size.width - column.size.width).into(),
                left_offsets: [frame, heading, help].map(|b| (b.left() - column.left()).into()),
                right_overflow: [frame, heading, help].map(|b| (b.right() - column.right()).into()),
                vertical_gaps,
                side_gaps: [a.left() - frame.left(), frame.right() - z.right()].map(f32::from),
            }
        });
        Column {
            inside_window: column.left() >= px(0.) && column.right() <= px(self.1),
            menu_inset: (column.right() - trigger.right()).into(),
            rows,
        }
    }

    fn read_paint(&mut self) -> Paint {
        let app = &mut self.0;
        let scale = app.scale_factor();
        let quads = app.painted_quads();
        let shadows = app.painted_shadows();
        let b = |id: &str| app.named_bounds(id).unwrap_or_else(|| panic!("Read {id}"));
        let portrait = b("avatar-style").scale(scale);
        let square = b("avatar-shape").scale(scale);
        let mut members = Vec::new();
        for (group, limit) in [("default", 3), ("limited", 5)] {
            for i in 1..=limit {
                let bounds = b(&format!("avatar-{group}-{i}")).scale(scale);
                let mut masks = Vec::new();
                let mut area = 0.;
                let mut overlaps = false;
                for quad in quads
                    .iter()
                    .filter(|q| q.bounds == bounds && !q.background.is_transparent())
                {
                    let mask = quad.content_mask.bounds.intersect(&bounds);
                    overlaps |= masks.iter().any(|other| !mask.intersect(other).is_empty());
                    area += mask.size.width.0 * mask.size.height.0;
                    masks.push(mask);
                }
                members.push(Coverage {
                    overlaps,
                    area,
                    full_area: bounds.size.width.0 * bounds.size.height.0,
                });
            }
        }
        Paint {
            members,
            spans: [
                b("avatar-default-3").right() - b("avatar-default-1").left(),
                b("avatar-ellipsis").right() - b("avatar-limited-1").left(),
            ]
            .map(f32::from),
            row_gap: (b("avatar-limited-1").top() - b("avatar-default-1").bottom()).into(),
            custom_borders: [square, portrait].map(|bounds| {
                quads
                    .iter()
                    .any(|q| q.bounds == bounds && !q.border_color.is_transparent())
            }),
            square_shadows: shadows
                .iter()
                .filter(|s| square.contains(&s.shape_bounds.center()))
                .count(),
            shadows: shadows
                .iter()
                .filter(|s| portrait.contains(&s.shape_bounds.center()))
                .map(|s| {
                    let shape = s.shape_bounds;
                    Layer {
                        blur: s.blur_radius.0 / scale,
                        below: (s.content_mask.bounds.bottom().0 - portrait.bottom().0) / scale,
                        corner: s.shape_corner_radii.top_left.0 / scale,
                        offset: [
                            (shape.center().x.0 - portrait.center().x.0) / scale,
                            (shape.center().y.0 - portrait.center().y.0) / scale,
                        ],
                        width: shape.size.width.0 / scale,
                        opacity: s.color.a,
                        pixel: 1. / scale,
                    }
                })
                .collect(),
            icon_containment: ["avatar-user", "avatar-building"].map(|name| {
                app.plot_mark_points(name, name)
                    .expect("Read the icon")
                    .iter()
                    .all(|p| b(name).contains(p))
            }),
            custom_loaded: ["avatar-shape", "avatar-style"]
                .map(|id| app.resolved_image_path(id).is_some()),
        }
    }

    fn read_menu(&mut self) -> MenuDetails {
        let sizes = [Size::ExtraSmall, Size::Small, Size::Medium, Size::Large];
        let visible = |app: &foundation_ui_native::desktop::HeadlessDesktop| {
            sizes
                .iter()
                .any(|s| app.named_bounds(size_name(*s)).is_some())
        };
        let initially_visible = visible(&self.0);
        let trigger = self.size_caption();
        self.activate("avatar-current-size");
        let tree: serde_json::Value =
            serde_json::from_str(&self.0.current_accessibility_tree().expect("Read the menu"))
                .expect("Decode the menu");
        let entries = tree["nodes"]
            .as_object()
            .expect("Read menu entries")
            .values()
            .map(|n| &n["aria"])
            .filter(|a| a["role"] == "MenuItemRadio")
            .collect::<Vec<_>>();
        let button = self
            .0
            .named_bounds("avatar-current-size")
            .expect("Locate Size");
        let choices = sizes.map(|size| {
            let id = size_name(size);
            (
                self.0.named_text(id).expect("Read choice"),
                self.0.selected_flag(id).expect("Read choice state"),
                f32::from(self.0.named_bounds(id).expect("Locate choice").top()),
            )
        });
        let items = std::array::from_fn(|i| {
            let id = size_name(sizes[i]);
            let choice = self.0.named_bounds(id).expect("Read the choice");
            let aria = entries.iter().find(|a| a["label"] == choices[i].0);
            MenuItem {
                inset: (button.right() - choice.right()).into(),
                mark: self.0.named_menu_mark(id),
                selection: aria.and_then(|a| a["selected"].as_bool()),
                toggle: aria.and_then(|a| a["toggled"].as_str()).map(str::to_owned),
            }
        });
        self.activate("avatar-current-size");
        let still_visible = visible(&self.0);
        MenuDetails {
            item_count: entries.len(),
            items,
            menu: Menu {
                trigger,
                choices,
                initially_visible,
                still_visible,
            },
        }
    }

    fn inspect_strip(&self) -> Strip {
        let row = self
            .0
            .named_bounds("avatar-limited-scroll")
            .expect("Read the scrollable group");
        let first = self
            .0
            .named_bounds("avatar-limited-1")
            .expect("Read the first portrait");
        let dots = self
            .0
            .named_bounds("avatar-ellipsis")
            .expect("Read the ellipsis");
        Strip {
            within_window: row.left() >= px(0.) && row.right() <= px(self.1),
            diameter: [first.size.width, first.size.height].map(f32::from),
            first_inside: first.left() >= row.left() && first.right() <= row.right(),
            last_inside: dots.left() >= row.left() && dots.right() <= row.right(),
            trailing_overflow: (dots.right() - row.right()).into(),
            first_top: first.top().into(),
            last_top: dots.top().into(),
        }
    }

    fn scroll_group(&mut self, end: GroupEnd) -> Strip {
        let row = self
            .0
            .named_bounds("avatar-limited-scroll")
            .expect("Locate the group");
        let direction = match end {
            GroupEnd::Start => 1.,
            GroupEnd::End => -1.,
        };
        self.0.scroll_event(ScrollEvent {
            position: row.center(),
            delta: ScrollDelta::Pixels(point(row.size.width * direction, px(0.))),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
            ..Default::default()
        });
        self.0.redraw();
        self.inspect_strip()
    }
}
