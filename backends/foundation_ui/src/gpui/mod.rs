//! Desktop capabilities for applications that use GPUI.

#[cfg(feature = "gpui-inspection")]
pub mod inspection;
#[cfg(feature = "gpui")]
mod switch;

#[cfg(feature = "gpui")]
pub use switch::SwitchView;

#[cfg(feature = "gpui")]
mod menu;
#[cfg(feature = "gpui")]
pub use menu::NativeMenuCommand;

#[cfg(feature = "gpui")]
mod tab;
#[cfg(feature = "gpui")]
pub use tab::tab_button;

#[cfg(all(feature = "gpui", feature = "components"))]
mod kbd;
#[cfg(all(feature = "gpui", feature = "components"))]
pub use kbd::Kbd;
