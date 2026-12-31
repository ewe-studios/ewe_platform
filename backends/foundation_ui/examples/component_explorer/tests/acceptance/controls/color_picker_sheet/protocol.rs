//! Define the host-independent interface for `ColorPickerSheet` acceptance tests.

/// Normalized coordinates inside the color wheel surface (0.0 to 1.0).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WheelPoint {
    pub x: f32,
    pub y: f32,
}

/// Host driver contract for interacting with `ColorPickerSheet`.
pub trait SheetHost {
    /// Click a normalized `(x, y)` point on the color wheel.
    fn click_wheel(&mut self, scope: &str, x: f32, y: f32);

    /// Drag from one normalized point to another across the color wheel.
    fn drag_wheel(&mut self, scope: &str, from: WheelPoint, to: WheelPoint);

    /// Press down on the color wheel without releasing yet.
    fn press_wheel(&mut self, scope: &str, point: WheelPoint);

    /// Move an active pointer across the color wheel without releasing yet.
    fn move_wheel(&mut self, scope: &str, point: WheelPoint);

    /// Release an active pointer drag on the color wheel.
    fn release_wheel(&mut self, scope: &str, point: WheelPoint);

    /// Read the wheel indicator dot center in normalized `(0.0..=1.0)` coordinates.
    fn wheel_dot(&self, scope: &str) -> Option<WheelPoint>;

    /// Set the opacity slider to an integer percentage (`0..=100`).
    fn set_opacity(&mut self, scope: &str, value: u32);

    /// Slide the opacity slider via `input` only (without releasing / `change`).
    fn slide_opacity_input(&mut self, scope: &str, value: u32);

    /// Click an element by its DOM or view ID.
    fn click_id(&mut self, id: &str);

    /// Read trimmed visible text for an element ID.
    fn text(&self, id: &str) -> Option<String>;

    /// Return true when an element ID exists in the active view.
    fn exists(&self, id: &str) -> bool;

    /// Assert that the host recorded zero protocol or runtime errors.
    fn assert_no_errors(&self, context: &str);
}
