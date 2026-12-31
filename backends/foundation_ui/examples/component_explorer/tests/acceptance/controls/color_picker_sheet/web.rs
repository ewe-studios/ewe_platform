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
}

impl WebSheet<'_> {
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
}

impl SheetHost for WebSheet<'_> {
    fn click_wheel(&mut self, scope: &str, x: f32, y: f32) {
        let id = Self::wheel_id(scope);
        self.wait_for_element(&id);
        let script = format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                el.scrollIntoView({{ block: 'center', inline: 'center' }}); \
                const r = el.getBoundingClientRect(); \
                const cx = r.left + r.width * {x}; \
                const cy = r.top + r.height * {y}; \
                const init = {{ bubbles: true, cancelable: true, clientX: cx, clientY: cy, pointerId: 1, button: 0, buttons: 1 }}; \
                el.dispatchEvent(new PointerEvent('pointerdown', init)); \
                el.dispatchEvent(new PointerEvent('pointerup', {{ ...init, buttons: 0 }})); \
                el.dispatchEvent(new MouseEvent('click', {{ bubbles: true, cancelable: true, clientX: cx, clientY: cy, button: 0 }})); \
            }})()"
        );
        self.arm_mutation_watch();
        self.page.eval(&script).expect("Dispatch wheel click");
        self.wait_for_mutation("DOM mutation after clicking color wheel");
    }

    fn drag_wheel(&mut self, scope: &str, from: WheelPoint, to: WheelPoint) {
        let id = Self::wheel_id(scope);
        self.wait_for_element(&id);
        let fx = from.x;
        let fy = from.y;
        let tx = to.x;
        let ty = to.y;
        let script = format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                el.scrollIntoView({{ block: 'center', inline: 'center' }}); \
                const r = el.getBoundingClientRect(); \
                const pt = (nx, ny) => ({{ clientX: r.left + r.width * nx, clientY: r.top + r.height * ny }}); \
                const p0 = pt({fx}, {fy}); \
                el.dispatchEvent(new PointerEvent('pointerdown', {{ bubbles: true, cancelable: true, ...p0, pointerId: 1, button: 0, buttons: 1 }})); \
                for (let step = 1; step <= 4; step++) {{ \
                    const t = step / 4; \
                    const p = pt({fx} + ({tx} - {fx}) * t, {fy} + ({ty} - {fy}) * t); \
                    el.dispatchEvent(new PointerEvent('pointermove', {{ bubbles: true, cancelable: true, ...p, pointerId: 1, button: 0, buttons: 1 }})); \
                }} \
                const pEnd = pt({tx}, {ty}); \
                el.dispatchEvent(new PointerEvent('pointerup', {{ bubbles: true, cancelable: true, ...pEnd, pointerId: 1, button: 0, buttons: 0 }})); \
            }})()"
        );
        self.arm_mutation_watch();
        self.page.eval(&script).expect("Dispatch wheel drag");
        self.wait_for_mutation("DOM mutation after dragging color wheel");
    }

    fn press_wheel(&mut self, scope: &str, point: WheelPoint) {
        let id = Self::wheel_id(scope);
        self.wait_for_element(&id);
        let px = point.x;
        let py = point.y;
        let script = format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                el.scrollIntoView({{ block: 'center', inline: 'center' }}); \
                const r = el.getBoundingClientRect(); \
                const cx = r.left + r.width * {px}; \
                const cy = r.top + r.height * {py}; \
                el.dispatchEvent(new PointerEvent('pointerdown', {{ bubbles: true, cancelable: true, clientX: cx, clientY: cy, pointerId: 1, button: 0, buttons: 1 }})); \
            }})()"
        );
        self.page.eval(&script).expect("Dispatch wheel pointerdown");
        self.settle();
    }

    fn move_wheel(&mut self, scope: &str, point: WheelPoint) {
        let id = Self::wheel_id(scope);
        self.wait_for_element(&id);
        let px = point.x;
        let py = point.y;
        let script = format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                const r = el.getBoundingClientRect(); \
                const cx = r.left + r.width * {px}; \
                const cy = r.top + r.height * {py}; \
                el.dispatchEvent(new PointerEvent('pointermove', {{ bubbles: true, cancelable: true, clientX: cx, clientY: cy, pointerId: 1, button: 0, buttons: 1 }})); \
            }})()"
        );
        self.arm_mutation_watch();
        self.page.eval(&script).expect("Dispatch wheel pointermove");
        self.wait_for_mutation("DOM mutation after moving color wheel dot");
    }

    fn release_wheel(&mut self, scope: &str, point: WheelPoint) {
        let id = Self::wheel_id(scope);
        self.wait_for_element(&id);
        let px = point.x;
        let py = point.y;
        let script = format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                const r = el.getBoundingClientRect(); \
                const cx = r.left + r.width * {px}; \
                const cy = r.top + r.height * {py}; \
                el.dispatchEvent(new PointerEvent('pointerup', {{ bubbles: true, cancelable: true, clientX: cx, clientY: cy, pointerId: 1, button: 0, buttons: 0 }})); \
            }})()"
        );
        self.page.eval(&script).expect("Dispatch wheel pointerup");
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
        let id = self.slider_id(scope);
        self.wait_for_element(&id);
        let script = format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set; \
                setter.call(el, '{value}'); \
                el.dispatchEvent(new Event('input', {{ bubbles: true }})); \
                el.dispatchEvent(new Event('change', {{ bubbles: true }})); \
            }})()"
        );
        self.arm_mutation_watch();
        self.page.eval(&script).expect("Set opacity slider value");
        self.wait_for_mutation("DOM mutation after setting opacity slider");
    }

    fn slide_opacity_input(&mut self, scope: &str, value: u32) {
        let id = self.slider_id(scope);
        self.wait_for_element(&id);
        let script = format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set; \
                setter.call(el, '{value}'); \
                el.dispatchEvent(new Event('input', {{ bubbles: true }})); \
            }})()"
        );
        self.arm_mutation_watch();
        self.page.eval(&script).expect("Slide opacity slider input");
        self.wait_for_mutation("DOM mutation after opacity slider input");
    }

    fn click_id(&mut self, id: &str) {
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
        let driver = WebSheet { page };
        driver.settle();
        let mut steps = Steps(driver);
        run(&mut steps);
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
