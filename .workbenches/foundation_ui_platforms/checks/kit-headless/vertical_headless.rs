use gpui_component_story::CarouselStory;
use gpui_kit::{
    App, AppContext, Focusable, HeadlessAppContext, MouseButton, Pixels, Window,
    assets::Assets,
    component::{Root, Theme, ThemeMode},
    point, px, size,
    test::{TestEventExt, TestWindowExt},
};
use std::{sync::Arc, time::Duration};

fn main() {
    let mut cx = HeadlessAppContext::with_platform(
        gpui_kit::platform::current_platform(true).text_system(),
        Arc::new(Assets),
        gpui_kit::platform::current_headless_renderer,
    );
    cx.update(|cx| {
        gpui_kit::init(cx);
        Theme::change(ThemeMode::Light, None, cx);
    });
    let mut vertical = None;
    let handle = cx
        .open_window(size(px(1000.), px(3500.)), |window, cx| {
            let story = CarouselStory::view(window, cx);
            vertical = Some(story.read(cx).vertical_state());
            cx.new(|cx| Root::new(story, window, cx))
        })
        .unwrap();
    let vertical = vertical.unwrap();
    let handle = handle.into();
    let update = |cx: &mut HeadlessAppContext, operation: &mut dyn FnMut(&mut Window, &mut App)| {
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            operation(window, cx);
            window.render_frame(cx);
        })
        .unwrap();
    };
    let selected =
        |cx: &HeadlessAppContext| vertical.read_with(cx, |state, _| state.selected_index());
    update(&mut cx, &mut |_, _| {});
    cx.run_until_parked();
    update(&mut cx, &mut |_, _| {});
    let frame = vertical
        .read_with(&cx, |state, _| state.proof_frame())
        .unwrap();
    assert_eq!(frame.size, size(px(256.), px(192.)));
    let projected = point(frame.center().x, frame.bottom() + px(32.));
    eprintln!("Viewport {frame:?}, projected Next {projected:?}");

    let save = |cx: &mut HeadlessAppContext, label: &str| {
        let image = cx.capture_screenshot(handle).unwrap();
        let output = std::env::var_os("KIT_HEADLESS_OUTPUT").unwrap();
        image
            .save(std::path::Path::new(&output).join(format!("{label}.png")))
            .unwrap();
        image
    };
    let idle = save(&mut cx, "00-idle");
    let scale = idle.width() as f32 / 1000.;
    let device = |point: Pixels| (f32::from(point) * scale).round() as u32;
    let border_pixels = || {
        let mut samples = Vec::new();
        for y in device(frame.top() - px(5.))..device(frame.bottom() + px(5.)) {
            for x in device(frame.left() - px(5.))..device(frame.right() + px(5.)) {
                let at_side =
                    x < device(frame.left() + px(4.)) || x >= device(frame.right() - px(4.));
                let at_end =
                    y < device(frame.top() + px(4.)) || y >= device(frame.bottom() - px(4.));
                if at_side || at_end {
                    samples.push((x, y));
                }
            }
        }
        samples
    };
    let border = border_pixels();
    update(&mut cx, &mut |window, cx| {
        window.pointer_move(projected, None, cx);
        window.pointer_down(projected, MouseButton::Left, cx);
        window.pointer_up(projected, MouseButton::Left, cx);
    });
    assert_eq!(selected(&cx), Some(0), "Projected Next click");
    let clicked = save(&mut cx, "01-projected-next");
    let projected_x = device(projected.x);
    let projected_y = device(projected.y);
    for y in projected_y - 12..=projected_y + 12 {
        for x in projected_x - 12..=projected_x + 12 {
            assert_eq!(
                idle.get_pixel(x, y),
                clicked.get_pixel(x, y),
                "Projected Next paint"
            );
        }
    }

    let mut reached = false;
    update(&mut cx, &mut |window, cx| {
        for _ in 0..100 {
            window.press("tab", cx);
            if vertical.read(cx).focus_handle(cx).is_focused(window) {
                reached = true;
                break;
            }
        }
    });
    assert!(reached, "Tab reaches Vertical Carousel");
    let focused = save(&mut cx, "02-tab-focus");
    assert_eq!(idle.dimensions(), focused.dimensions());
    let changed_border = border
        .iter()
        .filter(|&&(x, y)| clicked.get_pixel(x, y) != focused.get_pixel(x, y))
        .count();
    assert!(
        changed_border > 100,
        "Tab paints the Vertical viewport focus ring"
    );
    println!("Tab changed {changed_border} pixels at the Vertical viewport border");

    for (key, index, label) in [
        ("down", 1, "03-down"),
        ("right", 1, "04-right"),
        ("up", 0, "05-up"),
    ] {
        update(&mut cx, &mut |window, cx| window.press(key, cx));
        assert_eq!(selected(&cx), Some(index), "Vertical {key}");
        for _ in 0..24 {
            cx.advance_clock(Duration::from_millis(17));
            cx.run_until_parked();
            update(&mut cx, &mut |_, _| {});
        }
        save(&mut cx, label);
    }
    println!("Vertical Carousel selection and tab focus passed");
}
