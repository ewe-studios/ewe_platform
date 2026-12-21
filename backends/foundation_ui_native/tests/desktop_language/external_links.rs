//! Verify the default link palette and a theme that specifies its own ink.
use super::content::{mount, FEEDBACK};
use foundation_core::valtron::valtron_test;
use foundation_ui::components::Button;
use foundation_ui_native::desktop::{px, size, GeneratedTheme, HeadlessDesktop};
use foundation_ui_runtime::html;

#[valtron_test]
async fn links_keep_the_default_or_explicit_underline() {
    let mut links = LinkSteps::given_a_default_and_custom_link().await;
    links.when_i_read_both_links();
    links.then_each_has_its_own_underline();
}

struct LinkSteps {
    driver: LinkDriver,
    ink: Option<[Vec<[f32; 4]>; 2]>,
}
impl LinkSteps {
    async fn given_a_default_and_custom_link() -> Self {
        Self {
            driver: LinkDriver::open().await.expect("Open links"),
            ink: None,
        }
    }
    fn when_i_read_both_links(&mut self) {
        self.ink = Some(self.driver.underlines());
    }
    fn then_each_has_its_own_underline(&self) {
        let colors = self.ink.as_ref().expect("Read links first");
        for (ink, expected) in colors
            .iter()
            .zip([[36., 87., 197., 255.], [23., 23., 23., 255.]])
        {
            assert!(!ink.is_empty(), "Each link needs an underline");
            for line in ink {
                let actual = line.map(|channel| channel * 255.);
                for (channel, want) in actual.into_iter().zip(expected) {
                    assert!(
                        (channel - want).abs() <= 1.,
                        "Expected {expected:?}, got {actual:?}"
                    );
                }
            }
        }
    }
}
struct LinkDriver(HeadlessDesktop);
impl LinkDriver {
    async fn open() -> Result<Self, String> {
        let first = Button::new("default", "Guide", FEEDBACK)
            .as_link("guide")
            .render(true);
        let second = Button::new("custom", "Repository", FEEDBACK)
            .with_utility_classes("custom")
            .as_link("repository")
            .render(true);
        let (core, view, _) = mount(html! {<Stack>{first}{second}</Stack>}).await;
        let manifest = r##"{
            "custom": {
                "keep-button-palette": ["true", "true"],
                "color": ["#171717", "#FAFAFA"]
            }
        }"##;
        let theme = GeneratedTheme::from_static("", &[])
            .with_native_manifest(manifest)
            .map_err(|error| format!("{error:?}"))?;
        Ok(Self(HeadlessDesktop::open_with_theme(
            view,
            Some(core),
            size(px(400.), px(200.)),
            theme,
        )))
    }
    fn underlines(&mut self) -> [Vec<[f32; 4]>; 2] {
        ["default", "custom"].map(|name| self.0.named_underline_colors(name))
    }
}
