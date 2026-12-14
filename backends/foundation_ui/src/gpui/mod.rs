//! Desktop capabilities for applications that use GPUI.

#[cfg(feature = "gpui-inspection")]
pub mod inspection;
#[cfg(feature = "gpui")]
mod switch;

#[cfg(feature = "gpui")]
pub use switch::SwitchView;

#[cfg(feature = "gpui")]
mod tab;
#[cfg(feature = "gpui")]
pub use tab::tab_button;
