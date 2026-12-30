//! Provide fluent test steps over any `SheetHost`.

use super::protocol::{SheetHost, WheelPoint};

pub struct Steps<H>(pub H);

impl<H: SheetHost> Steps<H> {
    pub fn hex(&self, scope: &str) -> String {
        self.0
            .text(&format!("color-sheet-{scope}-hex"))
            .unwrap_or_else(|| panic!("Missing hex readout for scope {scope}"))
    }

    pub fn channel(&self, scope: &str, key: &str) -> String {
        self.0
            .text(&format!("color-sheet-{scope}-val-{key}"))
            .unwrap_or_else(|| panic!("Missing channel {key} for scope {scope}"))
    }

    pub fn percent(&self, scope: &str) -> String {
        self.0
            .text(&format!("color-sheet-{scope}-percent"))
            .unwrap_or_else(|| panic!("Missing percent readout for scope {scope}"))
    }

    pub fn dot(&self, scope: &str) -> WheelPoint {
        self.0
            .wheel_dot(scope)
            .unwrap_or_else(|| panic!("Missing wheel dot coordinates for scope {scope}"))
    }

    pub fn click_wheel(&mut self, scope: &str, x: f32, y: f32) {
        self.0.click_wheel(scope, x, y);
    }

    pub fn drag_wheel(&mut self, scope: &str, from: WheelPoint, to: WheelPoint) {
        self.0.drag_wheel(scope, from, to);
    }

    pub fn press_wheel(&mut self, scope: &str, point: WheelPoint) {
        self.0.press_wheel(scope, point);
    }

    pub fn move_wheel(&mut self, scope: &str, point: WheelPoint) {
        self.0.move_wheel(scope, point);
    }

    pub fn release_wheel(&mut self, scope: &str, point: WheelPoint) {
        self.0.release_wheel(scope, point);
    }

    pub fn set_opacity(&mut self, scope: &str, value: u32) {
        self.0.set_opacity(scope, value);
    }

    pub fn slide_opacity_input(&mut self, scope: &str, value: u32) {
        self.0.slide_opacity_input(scope, value);
    }

    pub fn step_next_mode(&mut self, scope: &str) {
        let id = format!("color-picker-sheet-{scope}-mode-next");
        if self.0.exists(&id) {
            self.0.click_id(&id);
        } else {
            self.0.click_id("color-picker-sheet-mode-next");
        }
    }

    pub fn step_prev_mode(&mut self, scope: &str) {
        let id = format!("color-picker-sheet-{scope}-mode-prev");
        if self.0.exists(&id) {
            self.0.click_id(&id);
        } else {
            self.0.click_id("color-picker-sheet-mode-prev");
        }
    }

    pub fn click_recent_swatch(&mut self, scope: &str, index: usize) {
        let scoped = format!("color-picker-sheet-{scope}-swatch-{index}");
        if self.0.exists(&scoped) {
            self.0.click_id(&scoped);
        } else {
            self.0
                .click_id(&format!("color-picker-sheet-swatch-{index}"));
        }
    }

    pub fn open_sheet_popover(&mut self) {
        self.0.click_id("color-picker-sheet");
    }

    pub fn assert_no_errors(&self, context: &str) {
        self.0.assert_no_errors(context);
    }
}
