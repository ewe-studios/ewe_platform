//! Measure the native layout of status and navigation controls.

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{
    Button, Tab,
    language::LayoutDirection,
    navigation::{NavigationTab, Sidebar, SidebarMode, StatusBar},
    visuals::{Badge, BadgeContent},
};
use foundation_ui_native::desktop::{HeadlessDesktop, px, size};
use foundation_ui_runtime::html;
use gpui::Pixels;

use super::mount;

fn close(actual: Pixels, expected: Pixels) {
    assert!(
        actual >= expected - px(1.) && actual <= expected + px(1.),
        "expected {expected:?}, got {actual:?}"
    );
}

// WHY: An unread badge must occupy the logical top end of its action.
// WHAT: Measure both directions and activate the attached button at the indicator.
#[valtron_test]
async fn desktop_badge_overlays_the_logical_end_without_intercepting_the_action() {
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        let button = Button::new("badge-inbox", "Inbox", "host:visual_fixture_open_inbox")
            .with_utility_classes("w-32")
            .render(true);
        let badge = Badge::new("inbox-unread", "103 unread messages").render(
            button,
            BadgeContent::Count {
                value: 103,
                maximum: 99,
            },
        );
        let fixture = direction.apply(html! { <Stack>{badge}</Stack> }, "en");
        let (core, view) = mount(fixture).await;
        let tree = HeadlessDesktop::accessibility_tree(view.clone()).unwrap();
        assert!(tree.contains("103 unread messages"));
        assert!(tree.contains("Inbox"));
        let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(400.), px(220.)));
        let button = host.named_bounds("badge-inbox").unwrap();
        let badge = host.named_bounds("inbox-unread").unwrap();
        close(badge.origin.y, button.origin.y);
        if direction == LayoutDirection::LeftToRight {
            close(badge.right(), button.right());
        } else {
            close(badge.origin.x, button.origin.x);
        }
        assert!(button.contains(&badge.center()));
        host.pointer_press(badge.center());
        host.pointer_release(badge.center());
        assert_eq!(
            host.named_text("inbox-result").as_deref(),
            Some("Inbox open")
        );
    }
}

// WHY: The main status reads in the correct place as optional regions change.
// WHAT: Measure asymmetric content and all four combinations in both directions.
#[valtron_test]
async fn desktop_status_bar_aligns_the_center_for_each_logical_slot_combination() {
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        for (start, end) in [(true, true), (true, false), (false, true), (false, false)] {
            let bar = StatusBar::new("measured-status").render(
                start.then(|| html! { <Text id="status-start" width="128">Start</Text> }),
                Some(html! { <Text id="status-center" width="56">Saved</Text> }),
                end.then(|| html! { <Text id="status-end" width="72">End</Text> }),
            );
            let fixture = direction.apply(html! { <Stack>{bar}</Stack> }, "en");
            let (_, view) = mount(fixture).await;
            let host = HeadlessDesktop::open(view, size(px(420.), px(120.)));
            let bar = host.named_bounds("measured-status").unwrap();
            let center = host.named_bounds("status-center").unwrap();
            let start = host.named_bounds("status-start");
            let end = host.named_bounds("status-end");
            let is_ltr = direction == LayoutDirection::LeftToRight;
            match (start, end, is_ltr) {
                (Some(start), Some(end), true) => {
                    close(start.origin.x, bar.origin.x);
                    close(end.right(), bar.right());
                    close(center.center().x, (start.right() + end.origin.x) / 2.);
                }
                (Some(start), Some(end), false) => {
                    close(start.right(), bar.right());
                    close(end.origin.x, bar.origin.x);
                    close(center.center().x, (end.right() + start.origin.x) / 2.);
                }
                (Some(_), None, true) | (None, _, false) => close(center.right(), bar.right()),
                (Some(_), None, false) | (None, _, true) => close(center.origin.x, bar.origin.x),
            }
        }
    }
}

// WHY: Compact navigation leaves more room while keeping the same selected route.
// WHAT: Compare three sidebar modes and activate the compact route by its existing name.
#[valtron_test]
async fn desktop_sidebar_compaction_releases_width_and_keeps_the_named_route() {
    let mut expanded = None;
    for (mode, collapsed) in [
        (SidebarMode::Compact, false),
        (SidebarMode::Compact, true),
        (SidebarMode::Offcanvas, true),
        (SidebarMode::Fixed, true),
    ] {
        let sidebar = Sidebar::new(
            "measured-sidebar",
            mode,
            Button::new(
                "sidebar-switch",
                "Expand sidebar",
                "host:visual_fixture_open_inbox",
            ),
        );
        let route = NavigationTab::new(
            "notes",
            Tab::new(
                "measured-notes",
                "Workspace research notes",
                "host:visual_fixture_open_inbox",
            ),
        );
        let sidebar = sidebar.render(collapsed, "notes", &[route]);
        let fixture = html! { <Stack axis="horizontal">{sidebar}<Text>Editor</Text></Stack> };
        let (core, view) = mount(fixture).await;
        let tree = HeadlessDesktop::accessibility_tree(view.clone()).unwrap();
        let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(420.), px(180.)));
        let width = host.named_bounds("measured-sidebar").unwrap().size.width;
        match (mode, collapsed) {
            (SidebarMode::Compact, false) => expanded = Some(width),
            (SidebarMode::Compact, true) => {
                assert!(width < expanded.unwrap());
                assert!(tree.contains("Workspace research notes"));
                assert!(host.focus_named("measured-notes"));
                host.press_key("enter");
                assert_eq!(
                    host.named_text("inbox-result").as_deref(),
                    Some("Inbox open")
                );
            }
            (SidebarMode::Offcanvas, true) => {
                assert!(width < expanded.unwrap());
                assert!(host.named_bounds("measured-notes").is_none());
                assert!(host.focus_named("sidebar-switch"));
            }
            (SidebarMode::Fixed, true) => {
                close(width, expanded.unwrap());
                assert!(host.named_bounds("measured-notes").is_some());
                assert!(host.named_bounds("sidebar-switch").is_none());
            }
            _ => unreachable!(),
        }
    }
}

// WHY: A status remains readable with or without decorative motion.
// WHAT: Measure logical alignment and compare active and static painted frames.
#[valtron_test]
async fn desktop_marker_aligns_and_honors_reduced_motion() {
    use foundation_resources::BundledLaunchAssets;
    use foundation_ui::components::{
        overlays::{Shimmer, ShimmerVariant, Spinner},
        visuals::{Marker, MarkerAlignment, MarkerVariant},
    };
    use foundation_ui_native::desktop::{GeneratedTheme, LaunchAssets};
    use std::time::Duration;

    let mut shimmer = Shimmer::new("download-status", "Downloading project files");
    assert!(shimmer.replay());
    let mut gradient_shimmer = Shimmer::new("gradient-status", "Classic sweep")
        .with_variant(ShimmerVariant::ClassicGradient);
    assert!(gradient_shimmer.replay());
    let loading = Marker::new("loading-download", "download-status")
        .with_appearance(MarkerAlignment::Center, MarkerVariant::Separator)
        .render_with_content(
            shimmer.render(),
            None,
            Some(
                Spinner::new("download-spinner", "Working")
                    .compact()
                    .render(),
            ),
        );
    let plain = Marker::new("plain-marker", "plain-status")
        .with_appearance(MarkerAlignment::Start, MarkerVariant::Plain)
        .render("Ready", None, None);
    let border = Marker::new("border-marker", "border-status")
        .with_appearance(MarkerAlignment::End, MarkerVariant::Border)
        .render("Ready", None, None);
    let group = html! { <Stack>{plain}{loading}{border}{gradient_shimmer.render()}</Stack> };
    let (_, view) = mount(group).await;
    let tree = HeadlessDesktop::accessibility_tree(view.clone()).unwrap();
    assert!(tree.contains("Downloading project files"));
    let launch = LaunchAssets::new(
        BundledLaunchAssets {
            png: include_bytes!("../../acceptance/hello/app/public/splash.png"),
            light: 0,
            dark: 0,
        },
        "Decorations test",
    );
    let mut host = HeadlessDesktop::open_with_launch_and_platform_text(
        view,
        None,
        size(px(360.), px(150.)),
        GeneratedTheme::from_static("", &[]),
        &launch,
        true,
    );
    let plain = host.named_bounds("plain-marker").unwrap();
    let start = host.named_bounds("plain-status").unwrap();
    let separator = host.named_bounds("loading-download").unwrap();
    let status = host.named_bounds("download-status").unwrap();
    let gradient_status = host.named_bounds("gradient-status").unwrap();
    let spinner = host.named_bounds("download-spinner").unwrap();
    let border = host.named_bounds("border-marker").unwrap();
    let end = host.named_bounds("border-status").unwrap();
    close(
        separator.center().x,
        (spinner.origin.x + status.right()) / 2.,
    );
    close(start.origin.x, plain.origin.x);
    close(end.right(), border.right());
    let scale = host.scale_factor();
    let quads = host.painted_quads();
    assert!(
        quads
            .iter()
            .filter(|quad| quad.bounds.size.height == px(1.).scale(scale))
            .count()
            >= 2
    );
    assert!(
        quads.iter().any(|quad| {
            quad.bounds.bottom() == border.scale(scale).bottom()
                && quad.bounds.size.height == px(1.).scale(scale)
                && quad.bounds.size.width == border.scale(scale).size.width
        }),
        "expected a bottom line within {border:?}",
    );

    let painted = |host: &mut HeadlessDesktop, area: gpui::Bounds<Pixels>| {
        let area = area.scale(scale);
        host.painted_quads()
            .into_iter()
            .filter(|quad| area.contains(&quad.bounds.center()))
            .map(|quad| (quad.bounds, quad.background))
            .collect::<Vec<_>>()
    };
    let painted_glyphs = |host: &mut HeadlessDesktop, area: gpui::Bounds<Pixels>| {
        let area = area.scale(scale);
        host.painted_monochrome_sprites()
            .into_iter()
            .filter(|sprite| area.contains(&sprite.bounds.center()))
            .map(|sprite| (sprite.bounds, sprite.content_mask.bounds, sprite.color))
            .collect::<Vec<_>>()
    };
    let initial_sweep = painted_glyphs(&mut host, status);
    let initial_gradient = painted(&mut host, gradient_status);
    let initial_spinner = painted(&mut host, spinner);
    host.advance_animation(Duration::from_millis(500));
    let active_sweep = painted_glyphs(&mut host, status);
    assert!(active_sweep.len() > initial_sweep.len());
    assert_ne!(active_sweep, initial_sweep);
    assert_ne!(painted(&mut host, gradient_status), initial_gradient);
    assert_ne!(painted(&mut host, spinner), initial_spinner);
    host.set_reduce_motion(true);
    let still_sweep = painted_glyphs(&mut host, status);
    let still_gradient = painted(&mut host, gradient_status);
    let still_spinner = painted(&mut host, spinner);
    host.advance_animation(Duration::from_millis(500));
    assert_eq!(painted_glyphs(&mut host, status), still_sweep);
    assert_eq!(painted(&mut host, gradient_status), still_gradient);
    assert_eq!(painted(&mut host, spinner), still_spinner);
    assert_eq!(
        host.named_text("download-status").as_deref(),
        Some("Downloading project files")
    );
}

#[valtron_test]
async fn modal_respects_window_edges_and_keeps_notifications_above_the_page() {
    use foundation_ui_native::desktop::GeneratedTheme;

    let theme = GeneratedTheme::from_static("", &[])
        .with_native_manifest(
            r##"{
            "prompt": {"modal-overlay":["#0000000D","#0000000D"],
                       "modal-top-share":["0.1","0.1"],"modal-margin":["16","16"]},
            "message": {"position":["toast","toast"]},
            "body": {"scroll-sizing":["content","content"]}
        }"##,
        )
        .unwrap();
    let (core, view) = mount(html! {
        <Stack>
            <Button id="behind" on:tap={super::OpenInbox}>Inbox</Button>
            <Modal id="prompt" class="prompt" width="448" a11y_label="Confirmation">
                <Scroll class="body"><Text id="question">Continue?</Text></Scroll>
                <CancelButton id="stay" on:tap={super::OpenInbox}>Stay</CancelButton>
                <Button id="leave" on:tap={super::OpenInbox}>Leave</Button>
            </Modal>
            <Text id="result" class="message">Waiting</Text>
        </Stack>
    })
    .await;
    let mut host =
        HeadlessDesktop::open_with_theme(view, Some(core), size(px(800.), px(600.)), theme);
    let prompt = host.named_bounds("prompt").unwrap();
    close(prompt.top(), px(60.));
    close(prompt.left(), px(176.));
    close(prompt.size.width, px(448.));
    assert!(prompt.contains(&host.named_bounds("question").unwrap().center()));
    assert!(host.named_bounds("result").unwrap().left() > prompt.right());
    assert!(host.focus_named("stay"));
    host.press_key("shift-tab");
    assert_eq!(host.focused_name().as_deref(), Some("leave"));
    host.press_key("tab");
    assert_eq!(host.focused_name().as_deref(), Some("stay"));
    let outside = host.named_bounds("behind").unwrap().center();
    host.pointer_press(outside);
    host.pointer_release(outside);
    assert!(host.named_bounds("prompt").is_some());
    host.resize(size(px(360.), px(500.)));
    let narrow = host.named_bounds("prompt").unwrap();
    close(narrow.left(), px(16.));
    close(narrow.right(), px(344.));
}

#[valtron_test]
async fn hover_group_reveals_its_control_and_tip_only_inside_its_bounds() {
    let (core, view) = mount(html! {
        <Stack>
            <Stack id="item" class="hover-group" width="160" height="80">
                <Text>One item</Text>
                <Button id="remove" class="hover-only" on:tap={super::OpenInbox}>Remove</Button>
                <Text id="hint" class="hover-tooltip">Edit this item</Text>
            </Stack>
            <Text id="outside">More items</Text>
        </Stack>
    })
    .await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(450.), px(240.)));
    let outside = host.named_bounds("outside").unwrap().center();
    host.pointer_hover(outside);
    assert!(host.named_bounds("remove").is_none());
    assert!(host.named_text("hint").is_none());
    host.pointer_hover(host.named_bounds("item").unwrap().center());
    assert!(host.named_bounds("remove").is_some());
    assert!(host.named_bounds("hint").is_some());
    assert_eq!(host.named_text("hint").as_deref(), Some("Edit this item"));
    host.pointer_hover(outside);
    assert!(host.named_bounds("remove").is_none());
    assert!(host.named_text("hint").is_none());
}

#[valtron_test]
async fn stack_value_drives_progress_and_pressable_content() {
    let mut card = html! {
        <Stack id="card" class="pressable" width="120" height="80">
            <Stack id="fraction" class="progress-ring" value="37" width="20" height="20"/>
        </Stack>
    };
    card.attributes.extend([
        ("value".into(), "inbox".into()),
        ("ewe:on:tap".into(), "host:visual_fixture_open_inbox".into()),
    ]);
    let (core, view) = mount(card).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(450.), px(240.)));
    assert_eq!(host.named_value("card").as_deref(), Some("inbox"));
    assert_eq!(host.named_value("fraction").as_deref(), Some("37"));
    close(host.named_bounds("fraction").unwrap().size.width, px(20.));
    let center = host.named_bounds("card").unwrap().center();
    host.pointer_press(center);
    host.pointer_release(center);
    host.redraw();
    assert_eq!(
        host.named_text("inbox-result").as_deref(),
        Some("Inbox open")
    );
}

#[valtron_test]
async fn horizontal_scroll_shows_fades_only_at_clipped_edges() {
    use foundation_ui_native::desktop::GeneratedTheme;
    use gpui::{Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase, point};
    let theme = GeneratedTheme::from_static("", &[])
        .with_native_manifest(
            r#"{
        "rail":{"scroll-direction":["horizontal","horizontal"],"scroll-fade":["24","24"],
        "scroll-sizing":["content","content"],"fill-width":["true","true"]},
        "strip":{"flex-shrink":["0","0"]}
    }"#,
        )
        .unwrap();
    let (core, view) = mount(html! {
        <Stack align="center">
            <Scroll id="rail" class="rail" height="60">
                <Stack class="strip" width="520" height="50" axis="horizontal">
                    <Text id="start">First</Text>
                </Stack>
            </Scroll>
        </Stack>
    })
    .await;
    let mut host =
        HeadlessDesktop::open_with_theme(view, Some(core), size(px(300.), px(200.)), theme);
    let rail = host.named_bounds("rail").unwrap();
    let scale = host.scale_factor();
    let fades = |app: &mut HeadlessDesktop| {
        app.painted_quads()
            .into_iter()
            .filter(|q| q.bounds.size.width == px(24.).scale(scale))
            .map(|q| q.bounds.left())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        fades(&mut host),
        vec![(rail.right() - px(24.)).scale(scale)]
    );
    host.scroll_event(ScrollEvent {
        position: rail.center(),
        delta: ScrollDelta::Pixels(point(px(-520.), px(0.))),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    });
    host.redraw();
    assert!(host.named_bounds("start").unwrap().left() < rail.left());
    assert_eq!(fades(&mut host), vec![rail.left().scale(scale)]);
}

// Earlier portraits cover later portraits at the leading edge in both reading directions.
#[valtron_test]
async fn avatar_row_reverses_paint_order_and_keeps_the_overflow_gap() {
    use foundation_ui_native::desktop::GeneratedTheme;

    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        let sample = direction.apply(
            html! {
                <Stack axis="horizontal" class="portraits">
                    <Stack id="more" class="face gap" />
                    <Stack id="second" class="face overlap" />
                    <Stack id="first" class="face" />
                </Stack>
            },
            "en",
        );
        let (core, view) = mount(sample).await;
        let theme = GeneratedTheme::from_static("", &[]).with_native_manifest(
            r##"{
                "portraits": {"flex-direction":["row-reverse","row-reverse"],"gap":["0","0"]},
                "face": {"width":["40","40"],"height":["40","40"],"background":["#abcdef","#abcdef"],"border-radius":["20","20"]},
                "overlap": {"margin-inline-start":["-12","-12"]},
                "gap": {"margin-inline-start":["4","4"],"box-shadow":["small","small"]}
            }"##
        ).unwrap();
        let mut host =
            HeadlessDesktop::open_with_theme(view, Some(core), size(px(400.), px(220.)), theme);
        let first = host.named_bounds("first").unwrap();
        let second = host.named_bounds("second").unwrap();
        let more = host.named_bounds("more").unwrap();
        if direction == LayoutDirection::LeftToRight {
            close(first.right() - second.left(), px(12.));
            close(more.left() - second.right(), px(4.));
        } else {
            close(second.right() - first.left(), px(12.));
            close(second.left() - more.right(), px(4.));
        }
        let scale = host.scale_factor();
        let quads = host.painted_quads();
        // The renderer assigns depth by the final quad index. One batch can contain both faces.
        let order = |bounds| quads.iter().position(|quad| quad.bounds == bounds).unwrap();
        assert!(order(first.scale(scale)) > order(second.scale(scale)));
    }
}

#[valtron_test]
async fn custom_portrait_paints_a_soft_circular_shadow_only_on_the_styled_image() {
    use foundation_ui_native::desktop::GeneratedTheme;

    let theme = GeneratedTheme::from_static("", &[]).with_native_manifest(
        r##"{
            "portrait":{"width":["100","100"],"height":["100","100"]},
            "neutral":{"border-radius":["20","20"]},
            "styled":{"border-radius":["50","50"],"border-width":["3","3"],"border-color":["#0a0a0a","#fafafa"],"box-shadow":["small","small"]}
        }"##
    ).unwrap();
    let (core, view) = mount(html! {
        <Stack axis="horizontal" spacing="20">
            <Image id="plain" class="avatar portrait neutral" source="one"/>
            <Image id="styled" class="avatar portrait styled" source="two"/>
        </Stack>
    })
    .await;
    let mut host =
        HeadlessDesktop::open_with_theme(view, Some(core), size(px(340.), px(180.)), theme);
    let scale = host.scale_factor();
    let styled = host.named_bounds("styled").unwrap();
    let plain = host.named_bounds("plain").unwrap().scale(scale);
    let shadows = host.painted_shadows();
    assert_eq!(shadows.len(), 2);
    for blur in [2., 3.] {
        let layer = shadows
            .iter()
            .find(|s| s.blur_radius == px(blur).scale(scale))
            .unwrap();
        assert!(!layer.bounds.contains(&plain.center()));
        assert_eq!(
            layer.shape_bounds.center(),
            (styled.center() + gpui::point(px(0.), px(1.))).scale(scale)
        );
        assert_eq!(layer.shape_corner_radii.top_left, px(50.).scale(scale));
        assert!(layer.color.a > 0. && layer.color.a < 0.2);
        assert!(layer.content_mask.bounds.bottom() > styled.scale(scale).bottom());
    }
}

#[valtron_test]
async fn checked_menu_items_keep_their_labels_and_paint_only_the_selected_mark() {
    use foundation_ui_native::desktop::GeneratedTheme;
    let theme = GeneratedTheme::from_static("", &[])
        .with_native_manifest(r#"{"choice":{"menu-checked-symbol":["✓","✓"]}}"#)
        .unwrap();
    let choice = |name, label, selected| {
        Button::new(name, label, "host:visual_fixture_open_inbox")
            .with_selected(selected)
            .with_utility_classes("menu-item choice")
            .render(true)
    };
    let current = choice("current", "Blue", true);
    let other = choice("other", "Red", false);
    let (core, view) = mount(html! { <Stack>{current}{other}</Stack> }).await;
    let mut host =
        HeadlessDesktop::open_with_theme(view, Some(core), size(px(320.), px(160.)), theme);
    assert_eq!(host.named_menu_mark("current").as_deref(), Some("✓"));
    assert_eq!(host.named_menu_mark("other"), None);
    assert_eq!(host.named_text("current").as_deref(), Some("Blue"));
    assert_eq!(host.named_text("other").as_deref(), Some("Red"));
    let tree = host.current_accessibility_tree().unwrap();
    assert_eq!(tree.matches("MenuItemRadio").count(), 2, "{tree}");
    assert!(host.enter_named("other"));
    assert_eq!(host.named_menu_mark("current"), None);
}

// A longer count moves farther past the logical end. A dot and an icon stay flush.
#[valtron_test]
async fn sized_badges_keep_their_offsets_and_paint_in_both_directions() {
    use foundation_ui::components::visuals::{BadgeColor, BadgeSize};
    for (variant, top, overhang, diameter) in [
        (BadgeSize::XSmall, -4., 4., 10.),
        (BadgeSize::Small, -4., 4., 10.),
        (BadgeSize::Medium, -3., 3., 16.),
        (BadgeSize::Large, 2., 1., 24.),
    ] {
        for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
            let marker = |id, color| Badge::new(id, id).with_size(variant).with_color(color);
            let symbol = marker("symbol", BadgeColor::Yellow)
                .with_icon_overlay()
                .render(
                    html! { <Stack id="portrait" width="48" height="48"/> },
                    BadgeContent::Icon(html! { <Stack id="glyph" width="6" height="6"/> }),
                );
            let count = marker("count", BadgeColor::Red).render(
                symbol,
                BadgeContent::Count {
                    value: 103,
                    maximum: 99,
                },
            );
            let dot = marker("dot", BadgeColor::Green).render(
                html! { <Stack id="small" width="24" height="24"/> },
                BadgeContent::Dot,
            );
            let row = direction.apply(
                html! {
                    <Stack height="120" align="center" axis="horizontal" spacing="24">
                        <Stack width="20"/>
                        {count}{dot}
                    </Stack>
                },
                "en",
            );
            let (core, view) = mount(row).await;
            let mut host =
                HeadlessDesktop::open_with_core(view, Some(core), size(px(320.), px(160.)));
            let portrait = host.named_bounds("portrait").unwrap();
            let small = host.named_bounds("small").unwrap();
            let count = host.named_bounds("count").unwrap();
            let symbol = host.named_bounds("symbol").unwrap();
            let dot = host.named_bounds("dot").unwrap();
            let end = |b: gpui::Bounds<Pixels>| {
                if direction == LayoutDirection::LeftToRight {
                    b.right()
                } else {
                    -b.left()
                }
            };
            close(portrait.center().y, small.center().y);
            close(count.top() - portrait.top(), px(top));
            close(count.size.height, px(14.));
            close(end(count) - end(portrait), px(overhang * 3.));
            close(end(dot), end(small));
            close(dot.top(), small.top());
            close(dot.size.width, px(4.));
            close(end(symbol), end(portrait));
            close(symbol.bottom(), portrait.bottom());
            close(symbol.size.width, px(diameter));
            assert_eq!(
                symbol.center(),
                host.named_bounds("glyph").unwrap().center()
            );
            let scale = host.scale_factor();
            let paint = host.painted_quads();
            for (bounds, color) in [
                (count, 0x00dc_2626),
                (symbol, 0x00ca_8a04),
                (dot, 0x0016_a34a),
            ] {
                let quad = paint
                    .iter()
                    .find(|q| q.bounds == bounds.scale(scale) && !q.background.is_transparent())
                    .unwrap();
                assert_eq!(quad.background.as_solid(), Some(gpui::rgb(color).into()));
                if bounds == symbol {
                    // GPUI paints the outline in a separate layer above the children.
                    let outline = paint
                        .iter()
                        .find(|q| {
                            q.bounds == quad.bounds && q.border_widths.left > px(0.).scale(scale)
                        })
                        .expect("Find the symbol border");
                    let border = outline.border_widths;
                    assert_eq!(
                        [border.left, border.right, border.top, border.bottom],
                        [px(1.).scale(scale); 4]
                    );
                    assert_eq!(outline.border_color, gpui::white());
                }
            }
        }
    }
}

#[valtron_test]
async fn nested_badges_move_only_a_colliding_upper_indicator() {
    use foundation_ui::components::visuals::BadgeSize;
    for (height, variant, top) in [
        ("16", BadgeSize::XSmall, -8.),
        ("24", BadgeSize::Small, 0.),
        ("48", BadgeSize::Medium, 2.),
        ("80", BadgeSize::Large, 2.),
    ] {
        let inner = Badge::new("symbol", "Verified")
            .with_size(variant)
            .with_icon_overlay()
            .render(
                html! { <Stack id="portrait" width={height} height={height}/> },
                BadgeContent::Icon(html! { <Stack width="6" height="6"/> }),
            );
        let outer = Badge::new("unread", "New")
            .with_size(BadgeSize::Large)
            .render(
                inner,
                BadgeContent::Count {
                    value: 212,
                    maximum: 99,
                },
            );
        let (core, view) = mount(html! { <Stack padding="20">{outer}</Stack> }).await;
        let host = HeadlessDesktop::open_with_core(view, Some(core), size(px(300.), px(200.)));
        let count = host.named_bounds("unread").unwrap();
        let symbol = host.named_bounds("symbol").unwrap();
        let portrait = host.named_bounds("portrait").unwrap();
        close(count.top() - portrait.top(), px(top));
        assert!(count.bottom() <= symbol.top());
        close(symbol.bottom(), portrait.bottom());
    }
}
