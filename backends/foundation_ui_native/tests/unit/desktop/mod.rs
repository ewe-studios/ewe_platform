//! Pure desktop unit tests.

mod drawing_surface;
mod live;
mod menu_bar;
#[cfg(any(feature = "visual-inspect", feature = "inspection-driver"))]
mod telemetry;
mod text_system;
