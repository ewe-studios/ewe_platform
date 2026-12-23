mod desktop;
mod dsl;
mod expected;
mod infra;
mod protocol;
mod spec;

pub(crate) async fn hovering_red_keeps_the_original_accent_color(server: bool) {
    let mut fixture = infra::drivers::desktop::Fixture::new(server).await;
    spec::hovering_red_keeps_the_original_accent_color(&mut dsl::Steps::new(fixture.driver()));
}

pub(crate) async fn clicking_red_after_hover_commits_the_red_accent_color(server: bool) {
    let mut fixture = infra::drivers::desktop::Fixture::new(server).await;
    spec::clicking_red_after_hover_commits_the_red_accent_color(&mut dsl::Steps::new(
        fixture.driver(),
    ));
}
