mod headless;
#[cfg(feature = "web-acceptance")]
mod web;

pub(in crate::chart) use headless::HeadlessReport;
#[cfg(feature = "web-acceptance")]
pub(in crate::chart) use web::WebReport;
