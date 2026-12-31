//! Shared executable acceptance scenarios for `ColorPickerSheet`.

use super::{
    dsl::Steps,
    protocol::{SheetHost, WheelPoint},
};

impl<H: SheetHost> Steps<H> {
    /// Clicking a point on the color wheel moves the dot and updates hex and HSL values.
    pub fn wheel_click_updates_color_and_dot(&mut self) {
        let scope = "inline";
        let initial_hex = self.hex(scope);
        let initial_h = self.channel(scope, "h");
        let initial_dot = self.dot(scope);

        // Click in the lower-left quadrant (around cyan/blue hue ~225 deg).
        self.click_wheel(scope, 0.25, 0.75);

        let updated_hex = self.hex(scope);
        let updated_h = self.channel(scope, "h");
        let updated_dot = self.dot(scope);

        assert_ne!(
            updated_hex, initial_hex,
            "Clicking the color wheel must update the #HEX readout"
        );
        assert_ne!(
            updated_h, initial_h,
            "Clicking the color wheel must update the Hue readout"
        );
        let dx = (updated_dot.x - initial_dot.x).abs();
        let dy = (updated_dot.y - initial_dot.y).abs();
        assert!(
            dx > 0.05 || dy > 0.05,
            "Clicking the color wheel must move the indicator dot (before={initial_dot:?}, after={updated_dot:?})"
        );
        assert!(
            (updated_dot.x - 0.25).abs() < 0.15 && (updated_dot.y - 0.75).abs() < 0.15,
            "Indicator dot must move near the clicked wheel point (0.25, 0.75), got {updated_dot:?}"
        );
        self.assert_no_errors("wheel-click");
    }

    /// Dragging across the color wheel moves the dot to the target quadrant and updates values.
    pub fn wheel_drag_updates_color_and_dot(&mut self) {
        let scope = "inline";
        let start = WheelPoint { x: 0.75, y: 0.30 };
        let end = WheelPoint { x: 0.22, y: 0.40 };

        self.click_wheel(scope, start.x, start.y);
        let after_click_hex = self.hex(scope);
        let after_click_dot = self.dot(scope);

        self.drag_wheel(scope, start, end);
        let after_drag_hex = self.hex(scope);
        let after_drag_dot = self.dot(scope);

        assert_ne!(
            after_drag_hex, after_click_hex,
            "Dragging across the color wheel must update the #HEX readout"
        );
        let dist = ((after_drag_dot.x - after_click_dot.x).powi(2)
            + (after_drag_dot.y - after_click_dot.y).powi(2))
        .sqrt();
        assert!(
            dist > 0.15,
            "Dragging across the color wheel must move the indicator dot significantly (before={after_click_dot:?}, after={after_drag_dot:?})"
        );
        assert!(
            (after_drag_dot.x - end.x).abs() < 0.15 && (after_drag_dot.y - end.y).abs() < 0.15,
            "Indicator dot must land near the drag destination {end:?}, got {after_drag_dot:?}"
        );
        self.assert_no_errors("wheel-drag");
    }

    /// Adjusting the opacity slider updates both the percent label and the A readout.
    pub fn opacity_slider_updates_alpha(&mut self) {
        let scope = "inline";
        self.set_opacity(scope, 42);
        assert_eq!(self.percent(scope), "42%");
        assert_eq!(self.channel(scope, "a"), "42");
        self.assert_no_errors("opacity-slider");
    }

    /// Sliding opacity via `input` only (no `change`) updates hex, percent, and A continuously.
    pub fn opacity_slider_continuous_input_updates_hex_without_change(&mut self) {
        let scope = "inline";
        assert_eq!(self.hex(scope), "FF5D30C7");

        self.slide_opacity_input(scope, 50);
        assert_eq!(self.percent(scope), "50%");
        assert_eq!(self.channel(scope, "a"), "50");
        assert_eq!(self.hex(scope), "FF5D3080");

        self.slide_opacity_input(scope, 100);
        assert_eq!(self.percent(scope), "100%");
        assert_eq!(self.channel(scope, "a"), "100");
        assert_eq!(self.hex(scope), "FF5D30");
        self.assert_no_errors("opacity-continuous-input");
    }

    /// Pressing down on the wheel dot and dragging updates dot coordinates and hex before release.
    pub fn wheel_dot_drag_updates_hex_and_dot_continuously_before_release(&mut self) {
        let scope = "inline";
        let initial_dot = self.dot(scope);
        let initial_hex = self.hex(scope);

        self.press_wheel(scope, initial_dot);

        let mid = WheelPoint { x: 0.75, y: 0.30 };
        self.move_wheel(scope, mid);
        let mid_dot = self.dot(scope);
        let mid_hex = self.hex(scope);
        assert_ne!(
            mid_hex, initial_hex,
            "Dragging wheel dot to first point must update hex BEFORE pointerup"
        );
        assert!(
            (mid_dot.x - mid.x).abs() < 0.15 && (mid_dot.y - mid.y).abs() < 0.15,
            "Wheel dot must move near {mid:?} BEFORE pointerup, got {mid_dot:?}"
        );

        let next = WheelPoint { x: 0.22, y: 0.40 };
        self.move_wheel(scope, next);
        let next_dot = self.dot(scope);
        let next_hex = self.hex(scope);
        assert_ne!(
            next_hex, mid_hex,
            "Dragging wheel dot to second point must update hex AGAIN BEFORE pointerup"
        );
        assert!(
            (next_dot.x - next.x).abs() < 0.15 && (next_dot.y - next.y).abs() < 0.15,
            "Wheel dot must move near {next:?} BEFORE pointerup, got {next_dot:?}"
        );

        self.release_wheel(scope, next);
        self.assert_no_errors("wheel-dot-continuous-drag");
    }

    /// Clicking the `<` and `>` steppers cycles through HSLA, RGBA, and HEX readouts.
    pub fn format_stepper_cycles_readout_modes(&mut self) {
        let scope = "inline";
        assert!(self.0.exists(&format!("color-sheet-{scope}-val-h")));

        self.step_next_mode(scope);
        assert!(
            self.0.exists(&format!("color-sheet-{scope}-val-r")),
            "Next format stepper must switch from HSLA to RGBA"
        );

        self.step_next_mode(scope);
        assert!(
            self.0.exists(&format!("color-sheet-{scope}-val-hex")),
            "Next format stepper must switch from RGBA to HEX"
        );

        self.step_prev_mode(scope);
        assert!(
            self.0.exists(&format!("color-sheet-{scope}-val-r")),
            "Previous format stepper must switch back to RGBA"
        );

        self.step_prev_mode(scope);
        assert!(
            self.0.exists(&format!("color-sheet-{scope}-val-h")),
            "Previous format stepper must return to HSLA"
        );
        self.assert_no_errors("format-stepper");
    }

    /// Clicking a Recent Colors swatch updates hex, HSLA channels, and moves the wheel dot.
    pub fn recent_swatch_updates_color_and_dot(&mut self) {
        let scope = "inline";
        let initial_dot = self.dot(scope);

        // Index 1 is Royal Blue (#346AE0) with initial 78% opacity (#346AE0C7).
        self.click_recent_swatch(scope, 1);

        assert_eq!(self.hex(scope), "346AE0C7");
        let h: u32 = self.channel(scope, "h").parse().expect("Hue is numeric");
        assert!(
            (215..=230).contains(&h),
            "Royal Blue hue must be near 221 deg, got {h}"
        );
        let updated_dot = self.dot(scope);
        let dx = (updated_dot.x - initial_dot.x).abs();
        let dy = (updated_dot.y - initial_dot.y).abs();
        assert!(
            dx > 0.05 || dy > 0.05,
            "Selecting Royal Blue swatch must move the wheel dot (before={initial_dot:?}, after={updated_dot:?})"
        );
        self.assert_no_errors("recent-swatch");
    }

    /// Opening the `ColorPickerSheet` popover renders without duplicate-ID errors and stays interactive.
    pub fn popover_sheet_opens_and_interacts(&mut self) {
        self.open_sheet_popover();
        assert!(
            self.0.exists("color-sheet-popup-card"),
            "Opening ColorPickerSheet must render the popup card"
        );
        self.assert_no_errors("popover-open");

        let before_hex = self.hex("popup");
        self.click_wheel("popup", 0.72, 0.72);
        let after_hex = self.hex("popup");
        assert_ne!(
            after_hex, before_hex,
            "Clicking the popup color wheel must update the popup #HEX readout"
        );

        self.set_opacity("popup", 55);
        assert_eq!(self.percent("popup"), "55%");
        assert_eq!(self.channel("popup", "a"), "55");
        self.assert_no_errors("popover-interact");
    }
}
