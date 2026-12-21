//! Check Avatar image data, accessibility roles and renderer bounds.

use crate::simulated_avatar::open;
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size};

#[valtron_test]
async fn portrait_image_source_and_accessibility_roles_survive_the_gallery_round_trip() {
    for server in [false, true] {
        let mut app = open(server).await;
        let tree: serde_json::Value =
            serde_json::from_str(&app.current_accessibility_tree().unwrap()).unwrap();
        for label in ["Jason Lee", "User", "Building"] {
            assert!(
                tree["nodes"].as_object().unwrap().values().any(|node| {
                    node["aria"]["role"] == "Image" && node["aria"]["label"] == label
                }),
                "{label}"
            );
        }
        let source = app.image_source("avatar-jason").unwrap();
        assert!(source.ends_with("avatar-jason.png"));
        assert!(app.enter_named("panel-back"));
        app.redraw();
        let target = app.named_bounds("gallery-avatar-remove").unwrap().center();
        app.pointer_press(target);
        app.pointer_release(target);
        app.redraw();
        assert_eq!(app.image_source("gallery-avatar-jason"), None);
        assert!(app
            .resolved_image_path("gallery-avatar-anonymous")
            .is_some());
        assert!(app.enter_named("Avatar"));
        app.redraw();
        assert_eq!(app.image_source("avatar-jason"), Some(source.clone()));
        assert!(app.enter_named("panel-back"));
        app.redraw();
        assert!(app.focus_named("gallery-avatar-remove"));
        app.press_key("enter");
        app.redraw();
        assert_eq!(
            app.image_source("gallery-avatar-jason"),
            Some(source.clone())
        );
        assert!(app.enter_named("gallery-avatar-remove"));
        assert!(app.enter_named("gallery-avatar-reset"));
        assert_eq!(app.image_source("gallery-avatar-jason"), Some(source));
    }
}

#[valtron_test]
async fn group_portraits_resolve_and_hidden_parts_have_no_bounds() {
    for server in [false, true] {
        let app = open(server).await;
        for (group, limit) in [("default", 3), ("limited", 5)] {
            for index in 1..=limit {
                let name = format!("avatar-{group}-{index}");
                assert!(app.resolved_image_path(&name).is_some(), "{name}");
            }
            let hidden = format!("avatar-{group}-{}", limit + 1);
            assert!(app.named_bounds(&hidden).is_none());
        }
        assert!(app.named_bounds("avatar-overflow-count").is_none());
        assert!(app.named_bounds("avatar-default-ellipsis").is_none());
        assert!(app.named_bounds("avatar-overflow").is_none());
        assert!(app.named_bounds("avatar-ana").is_none());
    }
}

#[valtron_test]
async fn standard_portraits_change_bounds_and_custom_portraits_stay_fixed() {
    for server in [false, true] {
        let mut app = open(server).await;
        let choices = [
            ("avatar-size-xsmall", "Size: XSmall", 16.),
            ("avatar-size-small", "Size: Small", 24.),
            ("avatar-size-medium", "Size: Medium", 48.),
            ("avatar-size-large", "Size: Large", 80.),
        ];
        let mut selected = "avatar-size-medium";
        assert_eq!(
            app.named_text("avatar-current-size").as_deref(),
            Some("Size: Medium")
        );
        for (choice, label, side) in choices {
            assert!(app.named_bounds(choice).is_none());
            assert!(app.enter_named("avatar-current-size"));
            app.redraw();
            let positions = choices.map(|(name, _, _)| {
                assert_eq!(app.selected_flag(name), Some(name == selected), "{name}");
                app.named_bounds(name).unwrap().top()
            });
            assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
            assert!(app.enter_named(choice));
            app.redraw();
            assert!(app.named_bounds(choice).is_none());
            assert_eq!(
                app.named_text("avatar-current-size").as_deref(),
                Some(label)
            );
            selected = choice;
            let bounds = |name| app.named_bounds(name).unwrap();
            let first = bounds("avatar-default-1");
            let lower = bounds("avatar-limited-1");
            let dots = bounds("avatar-ellipsis");
            let top_width = f32::from(bounds("avatar-default-3").right() - first.left());
            let bottom_width = f32::from(dots.right() - lower.left());
            let gap = f32::from(dots.left() - bounds("avatar-limited-5").right());
            let rows = f32::from(lower.top() - first.bottom());
            let pair =
                f32::from(bounds("avatar-anonymous").left() - bounds("avatar-jason").right());
            let top_center = f32::from(first.left()) + top_width / 2.;
            let bottom_center = f32::from(lower.left()) + bottom_width / 2.;
            let column = f32::from(bounds("avatar-shape").center().x);
            eprintln!("Avatar server={server} diameter={side} upper={top_width} lower={bottom_width} gap={gap} rows={rows} pair={pair} centers={top_center},{bottom_center},{column}");
            assert!((top_center - column).abs() <= 1.);
            assert!((bottom_center - column).abs() <= 1.);
            assert!((top_center - bottom_center).abs() <= 1.);
            assert!((top_width - 2.4 * side).abs() <= 1.);
            assert!((bottom_width - (4.8 * side + 4.)).abs() <= 1.);
            assert!((gap - 4.).abs() <= 1.);
            assert!((rows - 20.).abs() <= 1.);
            assert!((pair - 16.).abs() <= 1.);
            for name in [
                "avatar-jason",
                "avatar-anonymous",
                "avatar-initials",
                "avatar-user",
                "avatar-building",
                "avatar-default-1",
                "avatar-default-2",
                "avatar-default-3",
                "avatar-limited-1",
                "avatar-limited-2",
                "avatar-limited-3",
                "avatar-limited-4",
                "avatar-limited-5",
                "avatar-ellipsis",
            ] {
                assert_eq!(
                    app.named_bounds(name).unwrap().size,
                    size(px(side), px(side)),
                    "{name}"
                );
            }
            for name in ["avatar-shape", "avatar-style"] {
                assert!(app.resolved_image_path(name).is_some());
                assert_eq!(
                    app.named_bounds(name).unwrap().size,
                    size(px(100.), px(100.)),
                    "{name}"
                );
            }
        }
    }
}

// The renderer splits a round background into a center and masked edge strips.
// Their intersections with the face must cover it exactly once.
fn assert_complete_portrait(
    quads: &[gpui::Quad],
    bounds: gpui::Bounds<gpui::ScaledPixels>,
    name: &str,
) {
    let mut masks = Vec::new();
    let mut covered = 0.;
    for quad in quads {
        if quad.bounds != bounds || quad.background.is_transparent() {
            continue;
        }
        let mask = quad.content_mask.bounds.intersect(&bounds);
        assert!(
            masks.iter().all(|other| mask.intersect(other).is_empty()),
            "Overlapping background masks for {name}"
        );
        covered += mask.size.width.0 * mask.size.height.0;
        masks.push(mask);
    }
    assert_eq!(
        covered,
        bounds.size.width.0 * bounds.size.height.0,
        "Clipped portrait {name}"
    );
}

#[valtron_test]
async fn earlier_circles_paint_over_the_following_portraits() {
    for server in [false, true] {
        let mut app = open(server).await;
        let scale = app.scale_factor();
        let quads = app.painted_quads();
        for (group, count) in [("default", 3), ("limited", 5)] {
            let mut previous = None;
            for index in 1..=count {
                let name = format!("avatar-{group}-{index}");
                let bounds = app.named_bounds(&name).unwrap().scale(scale);
                // Compare paint order first. The later index breaks ties inside a batch.
                let (index, face) = quads
                    .iter()
                    .enumerate()
                    .filter(|(_, quad)| {
                        quad.bounds == bounds
                            && (!quad.background.is_transparent()
                                || !quad.border_color.is_transparent())
                    })
                    .max_by_key(|(index, quad)| (quad.order, *index))
                    .unwrap_or_else(|| panic!("Missing painted circle for {name}"));
                let depth = (face.order, index);
                assert_complete_portrait(&quads, bounds, &name);
                let corners = face.corner_radii;
                assert_eq!(
                    [
                        corners.top_left,
                        corners.top_right,
                        corners.bottom_left,
                        corners.bottom_right
                    ],
                    [gpui::ScaledPixels(24. * scale); 4],
                    "{name}"
                );
                if let Some(order) = previous {
                    assert!(
                        order > depth,
                        "The preceding portrait must paint above {name}"
                    );
                }
                previous = Some(depth);
            }
        }
    }
}

#[valtron_test]
async fn fallback_icons_paint_the_kit_user_and_building_outlines() {
    for server in [false, true] {
        let app = open(server).await;
        let initials = app.named_bounds("avatar-initials").unwrap();
        let user = app.named_bounds("avatar-user").unwrap();
        let building = app.named_bounds("avatar-building").unwrap();
        assert!(initials.right() < user.left() && user.right() < building.left());
        assert_eq!(initials.center().y, user.center().y);
        assert_eq!(building.center().y, user.center().y);
        // Compare landmarks in the original 24-unit icon drawings at 60% of the diameter.
        for (name, landmarks) in [
            (
                "avatar-user",
                &[
                    (12., 3.),
                    (12., 11.),
                    (5., 21.),
                    (19., 21.),
                    (9., 15.),
                    (15., 15.),
                ][..],
            ),
            (
                "avatar-building",
                &[
                    (2., 12.),
                    (22., 9.),
                    (8., 3.),
                    (16., 3.),
                    (10., 8.),
                    (14., 8.),
                    (10., 21.),
                    (14., 21.),
                ][..],
            ),
        ] {
            let bounds = app.named_bounds(name).unwrap();
            let points = app.plot_mark_points(name, name).expect("Paint the icon");
            assert!(points.iter().all(|point| bounds.contains(point)));
            for &(x, y) in landmarks {
                let expected =
                    bounds.center() + gpui::point(px((x - 12.) * 1.2), px((y - 12.) * 1.2));
                assert!(
                    points
                        .iter()
                        .any(|p| (p.x - expected.x).abs() < px(1.)
                            && (p.y - expected.y).abs() < px(1.)),
                    "Missing {name} landmark at {x}, {y}: {points:?}"
                );
            }
        }
    }
}

#[valtron_test]
async fn custom_portraits_keep_their_corners_and_border() {
    for server in [false, true] {
        let mut app = open(server).await;
        let scale = app.scale_factor();
        let quads = app.painted_quads();
        for (name, radius, border) in [("avatar-shape", 20., 1.), ("avatar-style", 50., 3.)] {
            let bounds = app.named_bounds(name).unwrap().scale(scale);
            let face = quads
                .iter()
                .filter(|quad| quad.bounds == bounds && !quad.border_color.is_transparent())
                .max_by_key(|quad| quad.order)
                .unwrap_or_else(|| panic!("Missing painted outline for {name}"));
            let corners = face.corner_radii;
            let edges = face.border_widths;
            assert_eq!(
                [
                    corners.top_left,
                    corners.top_right,
                    corners.bottom_left,
                    corners.bottom_right
                ],
                [gpui::ScaledPixels(radius * scale); 4],
                "{name}"
            );
            assert_eq!(
                [edges.top, edges.right, edges.bottom, edges.left],
                [gpui::ScaledPixels(border * scale); 4],
                "{name}"
            );
        }
    }
}

#[valtron_test]
async fn avatar_detail_keeps_the_kit_sections_in_order() {
    for server in [false, true] {
        let mut app = open(server).await;
        assert_eq!(
            app.named_text("panel-description").as_deref(),
            Some("Represent a person or organization with an image or fallback.")
        );
        for control in [
            "avatar-remove",
            "avatar-fail",
            "avatar-reset",
            "avatar-overflow",
        ] {
            assert!(app.named_bounds(control).is_none(), "{control}");
        }
        let trigger = app.named_bounds("avatar-current-size").unwrap();
        let heading = app.named_bounds("avatar-image-heading").unwrap();
        assert!(
            trigger.left() > heading.center().x,
            "The Size menu belongs at the end of the toolbar"
        );
        let mut bottom = trigger.bottom();
        for (key, title, description, example) in [
            (
                "image",
                "Image",
                "Use an image when one is available.",
                "avatar-jason",
            ),
            (
                "fallback",
                "Fallback",
                "Show initials or an icon when no image is available.",
                "avatar-initials",
            ),
            (
                "group",
                "Group",
                "Groups can limit visible avatars and show overflow.",
                "avatar-default-1",
            ),
            (
                "shape",
                "Custom shape",
                "Set an explicit size and corner radius.",
                "avatar-shape",
            ),
            (
                "style",
                "Custom style",
                "Add borders and shadows to the image.",
                "avatar-style",
            ),
        ] {
            let heading = format!("avatar-{key}-heading");
            let help = format!("avatar-{key}-description");
            assert_eq!(app.named_text(&heading).as_deref(), Some(title));
            assert_eq!(app.named_text(&help).as_deref(), Some(description));
            for id in [heading.as_str(), help.as_str(), example] {
                let bounds = app.named_bounds(id).unwrap();
                assert!(
                    bounds.top() >= bottom,
                    "{id} starts at {:?} before {bottom:?}",
                    bounds.top()
                );
                bottom = bounds.bottom();
            }
        }
    }
}

#[valtron_test]
async fn narrow_avatar_preview_keeps_the_portrait_controls_available() {
    for server in [false, true] {
        let mut app = open(server).await;
        app.resize(size(px(390.), px(844.)));
        assert!(app.enter_named("panel-back"));
        app.redraw();
        let preview = app.named_bounds("gallery-preview-Avatar").unwrap();
        for name in [
            "gallery-avatar-remove",
            "gallery-avatar-fail",
            "gallery-avatar-reset",
        ] {
            let bounds = app.named_bounds(name).unwrap();
            assert!(
                bounds.left() >= preview.left() && bounds.right() <= preview.right(),
                "{name}: {bounds:?} outside {preview:?}"
            );
            assert!(app.enter_named(name));
            app.redraw();
        }
        assert!(app.resolved_image_path("gallery-avatar-jason").is_some());
    }
}
