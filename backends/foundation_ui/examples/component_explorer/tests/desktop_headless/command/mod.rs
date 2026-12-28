//! Exercise the gallery through its visible controls in both desktop modes.
mod desktop;
mod driver;
mod protocol;
mod spec;
mod steps;
pub(crate) async fn stock_down(server: bool) {
    spec::stock_down(steps::Steps::new(driver::Desktop::gallery(server).await));
}
pub(crate) async fn stock_empty(server: bool) {
    spec::stock_empty(steps::Steps::new(driver::Desktop::gallery(server).await));
}
pub(crate) async fn stock_escape(server: bool) {
    spec::stock_escape(steps::Steps::new(driver::Desktop::gallery(server).await));
}
pub(crate) async fn stock_height(server: bool) {
    spec::stock_height(steps::Steps::new(driver::Desktop::gallery(server).await));
}
