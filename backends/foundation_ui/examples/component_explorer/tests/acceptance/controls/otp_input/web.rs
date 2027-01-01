//! Run the shared `OtpInput` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveOtpInputPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_no_browser_errors, assert_rendered_control, click, open_component_route, read,
    run_browser, wait_until_ready, POLL, TIMEOUT,
};

struct WebOtpInput<'a> {
    page: &'a Page<'a>,
}

impl WebOtpInput<'_> {
    fn frame_seq(&self) -> u64 {
        self.page
            .eval("window.__primalFrames?.seq ?? 0")
            .ok()
            .and_then(|value| value.as_u64())
            .unwrap_or(0)
    }

    fn wait_for_frame_after(&self, before: u64, timeout: Duration) {
        let _ = block_on_future_scoped(self.page.wait_for_observation(
            &format!("frame seq > {before}"),
            timeout,
            POLL,
            || Ok((self.frame_seq() > before).then_some(())),
        ));
    }

    fn settle(&self) {
        let _ = self.page.wait_for_reactive(25, 2_000);
    }

    fn wait_for_element(&self, id: &str) {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("element #{id}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!("document.getElementById('{id}') !== null"))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected element #{id}: {error}"));
    }

    fn scroll_into_view(&self, id: &str) {
        self.wait_for_element(id);
        self.page
            .locator(&format!("#{id}"))
            .scroll_into_view()
            .unwrap_or_else(|error| panic!("Scroll #{id} into view: {error}"));
    }

    fn click_id(&self, id: &str) {
        self.scroll_into_view(id);
        let before = self.frame_seq();
        self.page
            .locator(&format!("#{id}"))
            .click()
            .unwrap_or_else(|error| panic!("Click #{id}: {error}"));
        self.wait_for_frame_after(before, TIMEOUT);
        self.settle();
    }

    fn try_click_disabled(&self, id: &str) {
        self.scroll_into_view(id);
        let _ = self.page.locator(&format!("#{id}")).click();
        self.settle();
    }

    fn type_digits(&self, input_id: &str, digits: &str) {
        self.wait_for_element(input_id);
        for ch in digits.chars() {
            let key = ch.to_string();
            let before = self.frame_seq();
            self.page
                .locator(&format!("#{input_id}"))
                .fill(&key)
                .unwrap_or_else(|error| panic!("Type {key:?} into #{input_id}: {error}"));
            self.wait_for_frame_after(before, TIMEOUT);
            self.settle();
        }
    }

    fn press_backspace(&self, input_id: &str) {
        self.wait_for_element(input_id);
        let before = self.frame_seq();
        self.page
            .locator(&format!("#{input_id}"))
            .press("Backspace")
            .unwrap_or_else(|error| panic!("Press Backspace on #{input_id}: {error}"));
        self.wait_for_frame_after(before, TIMEOUT);
        self.settle();
    }

    fn verify_visible(&self, id: &str) {
        self.scroll_into_view(id);
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("visible #{id}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{id}'); \
                            if (!el) return false; \
                            const style = getComputedStyle(el); \
                            const opacity = parseFloat(style.opacity || '1'); \
                            const r = el.getBoundingClientRect(); \
                            return !el.hidden \
                                && style.display !== 'none' \
                                && style.visibility === 'visible' \
                                && opacity > 0 \
                                && r.width > 0 \
                                && r.height > 0; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected visible #{id}: {error}"));
        if !id.ends_with("-mask") {
            assert_rendered_control(self.page, &format!("#{id}"));
        }
    }

    fn verify_absent(&self, id: &str) {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("absent #{id}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{id}'); \
                            if (!el) return true; \
                            const r = el.getBoundingClientRect(); \
                            return el.hidden || (r.width === 0 && r.height === 0); \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected absent #{id}: {error}"));
    }

    fn verify_text(&self, id: &str, expected: &str) {
        self.wait_for_element(id);
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} text == {expected:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(document.getElementById('{id}')?.textContent ?? '').trim()"
                    ))
                    .map(|value| (value.as_str() == Some(expected)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} text {expected:?}: {error}"));
    }

    fn verify_disabled(&self, id: &str) {
        self.wait_for_element(id);
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} disabled"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{id}'); \
                            if (!el) return false; \
                            return Boolean( \
                                el.disabled \
                                || el.getAttribute('aria-disabled') === 'true' \
                                || el.getAttribute('enabled') === 'false' \
                                || el.classList.contains('otp-input-cell-disabled') \
                            ); \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} disabled: {error}"));
    }
}

impl LiveOtpInputPanel for WebOtpInput<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Tap(id) => self.click_id(id),
            Input::TryTapDisabled(id) => self.try_click_disabled(id),
            Input::TypeDigits(input_id, digits) => self.type_digits(input_id, digits),
            Input::Backspace(input_id) => self.press_backspace(input_id),
            Input::ToggleTheme => self.click_id("catalog-theme"),
        }
        ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Visible(id) => self.verify_visible(id),
            Check::Absent(id) => self.verify_absent(id),
            Check::Text(id, expected) => self.verify_text(id, expected),
            Check::Disabled(id) => self.verify_disabled(id),
            Check::ThemeDark(expected) => {
                let script = format!(
                    "(() => {{ \
                        const htmlTheme = document.documentElement.dataset.theme; \
                        const baseDark = htmlTheme === 'dark' || document.documentElement.classList.contains('dark'); \
                        const opposite = document.getElementById('component-catalog')?.classList.contains('gallery-opposite') ?? false; \
                        return (baseDark !== opposite) === {expected}; \
                    }})()"
                );
                block_on_future_scoped(self.page.wait_for_observation(
                    &format!("theme dark == {expected}"),
                    TIMEOUT,
                    POLL,
                    || {
                        self.page
                            .eval(&script)
                            .map(|value| (value.as_bool() == Some(true)).then_some(()))
                    },
                ))
                .unwrap_or_else(|error| panic!("Expected theme dark={expected}: {error}"));
            }
        }
        ready(())
    }
}

fn run_web_case(scenario: Scenario) {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "OtpInput");
        read(page, "panel-title", "OtpInput");
        let mut driver = WebOtpInput { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
        assert_no_browser_errors(page, &format!("otp-input-web-{scenario:?}"));
    });
}

#[test]
fn initial_sections_and_masks_render() {
    run_web_case(Scenario::InitialSectionsAndMasksRender);
}

#[test]
fn options_menu_toggles_masking_across_rows() {
    run_web_case(Scenario::OptionsMenuTogglesMaskingAcrossRows);
}

#[test]
fn typing_digits_completes_default_code_and_backspace_edits() {
    run_web_case(Scenario::TypingDigitsCompletesDefaultCodeAndBackspaceEdits);
}

#[test]
fn disabled_otp_row_rejects_interaction() {
    run_web_case(Scenario::DisabledOtpRowRejectsInteraction);
}

#[test]
fn size_menu_switches_size_and_preserves_values() {
    run_web_case(Scenario::SizeMenuSwitchesSizeAndPreservesValues);
}

#[test]
fn theme_toggle_preserves_otp_sections() {
    run_web_case(Scenario::ThemeTogglePreservesOtpSections);
}

#[test]
fn direct_otp_input_route_renders_controls_and_scales_cells_on_web() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "otp-input", "OtpInput");
        assert_rendered_control(page, "#otp-input-size");
        assert_rendered_control(page, "#otp-input-options");
        assert_rendered_control(page, "#otp-input-default-frame");
        assert_rendered_control(page, "#otp-input-grouping-frame");
        assert_rendered_control(page, "#otp-input-custom-frame");
        assert_rendered_control(page, "#otp-input-disabled-frame");
        assert_rendered_control(page, "#otp-input-code-cell-1");
        assert_rendered_control(page, "#otp-input-single-cell-1");
        assert_rendered_control(page, "#otp-input-custom-cell-1");

        let read_width = |id: &str| {
            page.eval(&format!(
                "document.getElementById('{id}')?.getBoundingClientRect().width ?? 0"
            ))
            .expect("Read OTP cell width")
            .as_f64()
            .unwrap_or(0.0)
        };
        let medium_width = read_width("otp-input-code-cell-1");
        let custom_width = read_width("otp-input-custom-cell-1");
        assert!(
            (medium_width - 32.0).abs() <= 2.0,
            "Medium OTP cell width must be ~32px, got {medium_width}"
        );
        assert!(
            (custom_width - 55.0).abs() <= 2.0,
            "Custom OTP cell width must be ~55px, got {custom_width}"
        );

        let mut driver = WebOtpInput { page };
        block_on_future_scoped(run_scenario(
            &mut driver,
            Scenario::SizeMenuSwitchesSizeAndPreservesValues,
        ));
        let small_width = read_width("otp-input-code-cell-1");
        let custom_after = read_width("otp-input-custom-cell-1");
        assert!(
            small_width < medium_width,
            "Small OTP cell ({small_width}) must shrink below medium width ({medium_width})"
        );
        assert!(
            (custom_after - 55.0).abs() <= 2.0,
            "Custom OTP cell width must remain ~55px across size changes, got {custom_after}"
        );
        assert_no_browser_errors(page, "otp-input-web-direct-route");
    });
}
