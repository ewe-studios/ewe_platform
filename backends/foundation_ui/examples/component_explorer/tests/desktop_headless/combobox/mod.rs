//! Exercise the Combobox examples in both desktop delivery modes.
mod desktop;
mod driver;
mod protocol;
mod sections;
mod spec;
mod steps;

pub(crate) async fn check_food_preview(server: bool) {
    spec::food_preview(&mut steps::Steps::new(
        driver::Gallery::preview(server).await,
    ));
}

pub(crate) async fn check_unavailable_food(server: bool) {
    spec::unavailable_food(&mut steps::Steps::new(
        driver::Gallery::preview(server).await,
    ));
}
