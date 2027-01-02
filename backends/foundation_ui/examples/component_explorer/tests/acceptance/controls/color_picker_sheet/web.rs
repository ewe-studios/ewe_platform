//! Run the shared `ColorPickerSheet` executable specification against the live Web host.

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    dsl::Steps,
    protocol::{SheetHost, WheelPoint},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

const VIEWPORT_WIDTH: u32 = 1280;
const VIEWPORT_HEIGHT: u32 = 1400;
const SETTLE_MS: u64 = 60;
const REACTIVE_TIMEOUT_MS: u64 = 4_000;

struct WebSheet<'a> {
    page: &'a Page<'a>,
    dragging_slider: Option<(String, f64)>,
}

impl WebSheet<'_> {
    fn new<'a>(page: &'a Page<'a>) -> WebSheet<'a> {
        WebSheet {
            page,
            dragging_slider: None,
        }
    }

    fn settle(&self) {
        self.page
            .wait_for_reactive(SETTLE_MS, REACTIVE_TIMEOUT_MS)
            .expect("Wait for reactive frame to settle");
    }

    fn arm_mutation_watch(&self) {
        let _ = self.page.eval(
            "(() => { \
                window.__eweSheetMutated = false; \
                if (window.__eweSheetObserver) { \
                    window.__eweSheetObserver.disconnect(); \
                } \
                const obs = new MutationObserver(() => { window.__eweSheetMutated = true; }); \
                obs.observe(document.body, { childList: true, subtree: true, characterData: true }); \
                window.__eweSheetObserver = obs; \
            })()",
        );
    }

    fn wait_for_mutation(&self, context: &str) {
        let _ =
            block_on_future_scoped(self.page.wait_for_observation(context, TIMEOUT, POLL, || {
                self.page
                    .eval("window.__eweSheetMutated === true")
                    .map(|v| (v.as_bool() == Some(true)).then_some(()))
            }));
        let _ = self.page.eval(
            "(() => { \
                if (window.__eweSheetObserver) { \
                    window.__eweSheetObserver.disconnect(); \
                    window.__eweSheetObserver = null; \
                } \
            })()",
        );
        self.settle();
    }

    fn wait_for_element(&self, id: &str) {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("element #{id}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!("document.getElementById('{id}') !== null"))
                    .map(|v| (v.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|e| panic!("Wait for element #{id}: {e}"));
    }

    fn wheel_id(scope: &str) -> String {
        format!("color-sheet-{scope}-wheel")
    }

    fn slider_id(&self, scope: &str) -> String {
        let scoped = format!("color-sheet-{scope}-alpha");
        if self.exists(&scoped) {
            scoped
        } else {
            String::from("color-picker-alpha")
        }
    }

    fn release_active_slider(&mut self) {
        if let Some((id, y)) = self.dragging_slider.take() {
            let (left, _, width, _) = element_rect_no_scroll(self.page, &id);
            let _ = self.page.mouse_up_at(left + width * 0.5, y);
            self.settle();
        }
    }

    fn drag_slider_to_value(&mut self, scope: &str, value: u32, release: bool) {
        let id = self.slider_id(scope);
        self.wait_for_element(&id);
        let already_dragging = self
            .dragging_slider
            .as_ref()
            .is_some_and(|(active_id, _)| active_id == &id);
        if !already_dragging {
            self.release_active_slider();
        }
        let (left, top, width, height) = if already_dragging {
            element_rect_no_scroll(self.page, &id)
        } else {
            element_rect(self.page, &id)
        };
        let mid_y = top + height * 0.5;
        let thumb_half = 8.0_f64.min(width * 0.25);
        let usable = (width - 2.0 * thumb_half).max(1.0);
        let mut target_x = left + thumb_half + usable * (f64::from(value.min(100)) / 100.0);

        let before = slider_value(self.page, &id);
        if before != value {
            self.arm_mutation_watch();
            if already_dragging {
                self.page
                    .mouse_move_at(target_x, mid_y, 1)
                    .expect("Move pointer along opacity slider");
            } else {
                self.page
                    .mouse_down_at(target_x, mid_y)
                    .expect("Press pointer on opacity slider");
            }
            self.wait_for_mutation("DOM mutation after pointer input on opacity slider");
        } else if !already_dragging {
            self.page
                .mouse_down_at(target_x, mid_y)
                .expect("Press pointer on opacity slider");
            self.settle();
        }

        // Nudge with real pointer moves when subpixel rounding lands off by a step.
        for _ in 0..8 {
            let current = slider_value(self.page, &id);
            if current == value {
                break;
            }
            let diff = f64::from(value) - f64::from(current);
            let step_px = (usable / 100.0).max(1.0);
            target_x = (target_x + diff * step_px * 0.75).clamp(left - 4.0, left + width + 4.0);
            self.arm_mutation_watch();
            self.page
                .mouse_move_at(target_x, mid_y, 1)
                .expect("Adjust pointer position on opacity slider");
            self.wait_for_mutation("DOM mutation after fine opacity slider drag");
        }

        if release {
            self.page
                .mouse_up_at(target_x, mid_y)
                .expect("Release pointer on opacity slider");
            self.dragging_slider = None;
            self.settle();
        } else {
            self.dragging_slider = Some((id, mid_y));
        }
    }
}

impl SheetHost for WebSheet<'_> {
    fn click_wheel(&mut self, scope: &str, x: f32, y: f32) {
        self.release_active_slider();
        let id = Self::wheel_id(scope);
        self.wait_for_element(&id);
        let (left, top, width, height) = element_rect(self.page, &id);
        let cx = left + width * f64::from(x);
        let cy = top + height * f64::from(y);
        self.arm_mutation_watch();
        self.page
            .mouse_down_at(cx, cy)
            .expect("Press pointer on color wheel");
        self.page
            .mouse_up_at(cx, cy)
            .expect("Release pointer on color wheel");
        self.wait_for_mutation("DOM mutation after clicking color wheel");
    }

    fn drag_wheel(&mut self, scope: &str, from: WheelPoint, to: WheelPoint) {
        self.release_active_slider();
        let id = Self::wheel_id(scope);
        self.wait_for_element(&id);
        let (left, top, width, height) = element_rect(self.page, &id);
        let fx = left + width * f64::from(from.x);
        let fy = top + height * f64::from(from.y);
        let tx = left + width * f64::from(to.x);
        let ty = top + height * f64::from(to.y);
        let before_hex = self.text(&format!("color-sheet-{scope}-hex"));
        self.page
            .mouse_down_at(fx, fy)
            .expect("Press pointer on color wheel");
        for step in 1..=4 {
            let t = f64::from(step) / 4.0;
            self.page
                .mouse_move_at(fx + (tx - fx) * t, fy + (ty - fy) * t, 1)
                .expect("Drag pointer across color wheel");
        }
        self.page
            .mouse_up_at(tx, ty)
            .expect("Release pointer on color wheel");
        block_on_future_scoped(self.page.wait_for_observation(
            "hex and wheel dot to reach drag destination",
            TIMEOUT,
            POLL,
            || {
                let Some(dot) = self.wheel_dot(scope) else {
                    return Ok(None);
                };
                let hex = self.text(&format!("color-sheet-{scope}-hex"));
                let moved = (dot.x - to.x).abs() < 0.15 && (dot.y - to.y).abs() < 0.15;
                let updated = hex.is_some() && hex != before_hex;
                Ok((moved && updated).then_some(()))
            },
        ))
        .expect("Hex and wheel dot reach drag destination");
        self.settle();
    }

    fn press_wheel(&mut self, scope: &str, point: WheelPoint) {
        self.release_active_slider();
        let id = Self::wheel_id(scope);
        self.wait_for_element(&id);
        let (left, top, width, height) = element_rect(self.page, &id);
        let cx = left + width * f64::from(point.x);
        let cy = top + height * f64::from(point.y);
        self.page
            .mouse_down_at(cx, cy)
            .expect("Press pointer on color wheel");
        self.settle();
    }

    fn move_wheel(&mut self, scope: &str, point: WheelPoint) {
        let id = Self::wheel_id(scope);
        self.wait_for_element(&id);
        let (left, top, width, height) = element_rect_no_scroll(self.page, &id);
        let cx = left + width * f64::from(point.x);
        let cy = top + height * f64::from(point.y);
        self.arm_mutation_watch();
        self.page
            .mouse_move_at(cx, cy, 1)
            .expect("Move pointer on color wheel");
        self.wait_for_mutation("DOM mutation after moving color wheel dot");
    }

    fn release_wheel(&mut self, scope: &str, point: WheelPoint) {
        let id = Self::wheel_id(scope);
        self.wait_for_element(&id);
        let (left, top, width, height) = element_rect_no_scroll(self.page, &id);
        let cx = left + width * f64::from(point.x);
        let cy = top + height * f64::from(point.y);
        self.page
            .mouse_up_at(cx, cy)
            .expect("Release pointer on color wheel");
        self.settle();
    }

    fn wheel_dot(&self, scope: &str) -> Option<WheelPoint> {
        let id = Self::wheel_id(scope);
        let val = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return null; \
                    const dx = el.getAttribute('data-wheel-x'); \
                    const dy = el.getAttribute('data-wheel-y'); \
                    if (dx !== null && dy !== null) {{ \
                        return {{ x: parseFloat(dx), y: parseFloat(dy) }}; \
                    }} \
                    return null; \
                }})()"
            ))
            .ok()?;
        let obj = val.as_object()?;
        #[allow(clippy::cast_possible_truncation)]
        Some(WheelPoint {
            x: obj.get("x")?.as_f64()? as f32,
            y: obj.get("y")?.as_f64()? as f32,
        })
    }

    fn set_opacity(&mut self, scope: &str, value: u32) {
        self.drag_slider_to_value(scope, value, true);
    }

    fn slide_opacity_input(&mut self, scope: &str, value: u32) {
        self.drag_slider_to_value(scope, value, false);
    }

    fn click_id(&mut self, id: &str) {
        self.release_active_slider();
        self.wait_for_element(id);
        self.arm_mutation_watch();
        click(self.page, id);
        self.wait_for_mutation(&format!("DOM mutation after clicking #{id}"));
    }

    fn text(&self, id: &str) -> Option<String> {
        self.page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    return el ? (el.textContent || '').trim() : null; \
                }})()"
            ))
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
    }

    fn exists(&self, id: &str) -> bool {
        self.page
            .eval(&format!("document.getElementById('{id}') !== null"))
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    fn assert_no_errors(&self, context: &str) {
        let errors = self
            .page
            .eval("JSON.stringify(window.__eweErrors || [])")
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_else(|| String::from("[]"));
        assert_eq!(
            errors, "[]",
            "Unexpected host errors during {context}: {errors}"
        );
    }
}

fn run_web_case(run: impl FnOnce(&mut Steps<WebSheet<'_>>)) {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.set_viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT).unwrap();
        page.goto(address).unwrap();
        wait_until_ready(page);
        let _ = page.eval(
            "(() => { \
                window.__eweErrors = []; \
                document.addEventListener('ewe:error', (e) => window.__eweErrors.push(e.detail)); \
            })()",
        );
        click(page, "ColorPicker");
        read(page, "panel-title", "ColorPicker");
        let driver = WebSheet::new(page);
        driver.settle();
        let mut steps = Steps(driver);
        run(&mut steps);
        steps.0.release_active_slider();
    });
}

#[test]
fn capture_sheet_screenshots_when_requested() {
    let Ok(dir) = std::env::var("EWE_SAVE_COLOR_SHEET_SCREENSHOT_DIR") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let _ = std::fs::create_dir_all(&dir);
    run_web_case(|steps| {
        let _ = steps
            .0
            .page
            .locator("#color-sheet-inline-card")
            .scroll_into_view();
        steps.0.settle();
        steps
            .0
            .page
            .screenshot(dir.join("color-sheet-before.png"))
            .expect("Capture initial ColorPickerSheet screenshot");

        steps.click_wheel("inline", 0.24, 0.72);
        steps.set_opacity("inline", 65);
        let _ = steps
            .0
            .page
            .locator("#color-sheet-inline-card")
            .scroll_into_view();
        steps.0.settle();
        steps
            .0
            .page
            .screenshot(dir.join("color-sheet-after.png"))
            .expect("Capture updated ColorPickerSheet screenshot");
    });
}

macro_rules! web_cases {
    ($($name:ident),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                run_web_case(|steps| steps.$name());
            }
        )+
    };
}

web_cases!(
    wheel_click_updates_color_and_dot,
    wheel_drag_updates_color_and_dot,
    opacity_slider_updates_alpha,
    opacity_slider_continuous_input_updates_hex_without_change,
    wheel_dot_drag_updates_hex_and_dot_continuously_before_release,
    format_stepper_cycles_readout_modes,
    recent_swatch_updates_color_and_dot,
    popover_sheet_opens_and_interacts,
);

fn element_rect(page: &Page<'_>, id: &str) -> (f64, f64, f64, f64) {
    let value = page
        .eval(&format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                if (!el) return null; \
                el.scrollIntoView({{ block: 'center', inline: 'center' }}); \
                const r = el.getBoundingClientRect(); \
                return {{ left: r.left, top: r.top, width: r.width, height: r.height }}; \
            }})()"
        ))
        .expect("Read element bounding box");
    let obj = value
        .as_object()
        .unwrap_or_else(|| panic!("Missing bounding box for #{id}"));
    (
        obj["left"].as_f64().expect("rect.left"),
        obj["top"].as_f64().expect("rect.top"),
        obj["width"].as_f64().expect("rect.width"),
        obj["height"].as_f64().expect("rect.height"),
    )
}

fn element_rect_no_scroll(page: &Page<'_>, id: &str) -> (f64, f64, f64, f64) {
    let value = page
        .eval(&format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                if (!el) return null; \
                const r = el.getBoundingClientRect(); \
                return {{ left: r.left, top: r.top, width: r.width, height: r.height }}; \
            }})()"
        ))
        .expect("Read element bounding box without scroll");
    let obj = value
        .as_object()
        .unwrap_or_else(|| panic!("Missing bounding box for #{id}"));
    (
        obj["left"].as_f64().expect("rect.left"),
        obj["top"].as_f64().expect("rect.top"),
        obj["width"].as_f64().expect("rect.width"),
        obj["height"].as_f64().expect("rect.height"),
    )
}

fn slider_value(page: &Page<'_>, id: &str) -> u32 {
    page.eval(&format!(
        "(() => {{ const el = document.getElementById('{id}'); return el ? Number(el.value) : null; }})()"
    ))
    .ok()
    .and_then(|v| v.as_f64())
    .map_or_else(
        || panic!("Missing slider value for #{id}"),
        |v| {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            {
                v.round() as u32
            }
        },
    )
}

#[test]
fn trusted_pointer_drag_on_opacity_slider_updates_continuously_before_release() {
    run_web_case(|steps| {
        let scope = "inline";
        let slider_id = steps.0.slider_id(scope);
        steps.0.wait_for_element(&slider_id);
        let (left, top, width, height) = element_rect(steps.0.page, &slider_id);
        let mid_y = top + height * 0.5;

        let x_start = left + width * 0.20;
        let x_mid = left + width * 0.55;
        let x_end = left + width * 0.85;

        let hex_before = steps.hex(scope);
        steps.0.arm_mutation_watch();
        steps
            .0
            .page
            .mouse_down_at(x_start, mid_y)
            .expect("mouse down on opacity slider");
        steps
            .0
            .wait_for_mutation("DOM mutation after opacity slider mouse down");
        let val_down = slider_value(steps.0.page, &slider_id);
        let hex_down = steps.hex(scope);
        let alpha_down = steps.channel(scope, "a");
        assert!(
            val_down <= 35,
            "Initial mouse down at 20% must move slider near 20, got {val_down}"
        );
        assert_ne!(
            hex_down, hex_before,
            "Initial mouse down at 20% must update hex (before={hex_before}, down={hex_down})"
        );
        assert_eq!(
            alpha_down,
            val_down.to_string(),
            "Initial mouse down must sync A readout with slider value"
        );

        // Drag to 55% while holding the primary mouse button down.
        steps.0.arm_mutation_watch();
        for step in 1..=4 {
            let t = f64::from(step) / 4.0;
            steps
                .0
                .page
                .mouse_move_at(x_start + (x_mid - x_start) * t, mid_y, 1)
                .expect("mouse move to 55%");
        }
        steps
            .0
            .wait_for_mutation("DOM mutation after dragging opacity slider to 55%");
        let val_mid = slider_value(steps.0.page, &slider_id);
        let hex_mid = steps.hex(scope);
        let alpha_mid = steps.channel(scope, "a");
        assert!(
            (40..=70).contains(&val_mid),
            "Dragging slider to 55% before release must move thumb near 55, got {val_mid} (after down={val_down})"
        );
        assert_ne!(
            hex_mid, hex_down,
            "Dragging slider to 55% before release must update hex (down={hex_down}, mid={hex_mid})"
        );
        assert_ne!(
            alpha_mid, alpha_down,
            "Dragging slider to 55% before release must update A readout (down={alpha_down}, mid={alpha_mid})"
        );

        // Continue dragging to 85% without releasing.
        steps.0.arm_mutation_watch();
        for step in 1..=4 {
            let t = f64::from(step) / 4.0;
            steps
                .0
                .page
                .mouse_move_at(x_mid + (x_end - x_mid) * t, mid_y, 1)
                .expect("mouse move to 85%");
        }
        steps
            .0
            .wait_for_mutation("DOM mutation after dragging opacity slider to 85%");
        let val_end = slider_value(steps.0.page, &slider_id);
        let hex_end = steps.hex(scope);
        let alpha_end = steps.channel(scope, "a");
        assert!(
            val_end >= 72,
            "Continuing drag to 85% before release must move thumb near 85, got {val_end} (mid={val_mid})"
        );
        assert_ne!(
            hex_end, hex_mid,
            "Continuing drag to 85% before release must update hex again (mid={hex_mid}, end={hex_end})"
        );
        assert_ne!(
            alpha_end, alpha_mid,
            "Continuing drag to 85% before release must update A readout again (mid={alpha_mid}, end={alpha_end})"
        );

        steps
            .0
            .page
            .mouse_up_at(x_end, mid_y)
            .expect("mouse up on opacity slider");
        steps.0.settle();
        steps.assert_no_errors("trusted-opacity-slider-drag");
    });
}

#[test]
fn trusted_pointer_drag_on_color_wheel_updates_continuously_before_release() {
    run_web_case(|steps| {
        let scope = "inline";
        let wheel_id = WebSheet::wheel_id(scope);
        steps.0.wait_for_element(&wheel_id);
        let (left, top, width, height) = element_rect(steps.0.page, &wheel_id);
        let pt = |nx: f64, ny: f64| (left + width * nx, top + height * ny);

        let (sx, sy) = pt(0.75, 0.30);
        let (mx, my) = pt(0.25, 0.30);
        let (ex, ey) = pt(0.25, 0.75);

        steps
            .0
            .page
            .mouse_down_at(sx, sy)
            .expect("mouse down on wheel");
        steps.0.settle();
        let hex_initial = steps.hex(scope);
        let h_initial = steps.channel(scope, "h");

        // Drag to upper-left quadrant before release.
        steps.0.arm_mutation_watch();
        for step in 1..=4 {
            let t = f64::from(step) / 4.0;
            steps
                .0
                .page
                .mouse_move_at(sx + (mx - sx) * t, sy + (my - sy) * t, 1)
                .expect("mouse move wheel mid");
        }
        steps
            .0
            .wait_for_mutation("DOM mutation after dragging wheel to upper-left");
        let hex_mid = steps.hex(scope);
        let h_mid = steps.channel(scope, "h");
        let dot_mid = steps.dot(scope);
        assert_ne!(
            hex_mid, hex_initial,
            "Dragging wheel to (0.25, 0.30) before release must update hex (dot_mid={dot_mid:?})"
        );
        assert_ne!(
            h_mid, h_initial,
            "Dragging wheel to (0.25, 0.30) before release must update hue"
        );
        assert!(
            (dot_mid.x - 0.25).abs() < 0.15 && (dot_mid.y - 0.30).abs() < 0.15,
            "Wheel dot must track near (0.25, 0.30) before release, got {dot_mid:?}"
        );

        // Continue dragging to lower-left quadrant (even crossing outside slightly) before release.
        steps.0.arm_mutation_watch();
        for step in 1..=4 {
            let t = f64::from(step) / 4.0;
            steps
                .0
                .page
                .mouse_move_at(mx + (ex - mx) * t, my + (ey - my) * t, 1)
                .expect("mouse move wheel end");
        }
        steps
            .0
            .wait_for_mutation("DOM mutation after dragging wheel to lower-left");
        let hex_end = steps.hex(scope);
        let h_end = steps.channel(scope, "h");
        let dot_end = steps.dot(scope);
        assert_ne!(
            hex_end, hex_mid,
            "Continuing wheel drag to (0.25, 0.75) before release must update hex again"
        );
        assert_ne!(
            h_end, h_mid,
            "Continuing wheel drag to (0.25, 0.75) before release must update hue again"
        );
        assert!(
            (dot_end.x - 0.25).abs() < 0.15 && (dot_end.y - 0.75).abs() < 0.15,
            "Wheel dot must track near (0.25, 0.75) before release, got {dot_end:?}"
        );

        // Drag outside the wheel bounds to verify pointer capture was not lost mid-drag.
        let (ox, oy) = (left + width + 24.0, top + height * 0.5);
        steps
            .0
            .page
            .mouse_move_at(ox, oy, 1)
            .expect("mouse move outside wheel");
        steps.0.settle();
        let dot_outside = steps.dot(scope);
        assert!(
            dot_outside.x > 0.80,
            "Pointer capture must stay active when dragging outside wheel bounds, got {dot_outside:?}"
        );

        steps.0.page.mouse_up_at(ox, oy).expect("mouse up wheel");
        steps.0.settle();
        steps.assert_no_errors("trusted-color-wheel-drag");
    });
}
