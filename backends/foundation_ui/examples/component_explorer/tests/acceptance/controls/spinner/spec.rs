//! Define the Spinner acceptance scenarios shared across desktop modes.

use super::{
    dsl::SpinnerSteps,
    protocol::{Input, SizeChoice, SpinnerPanel},
};

const ADJUSTABLE: [&str; 8] = [
    "spinner-default-0",
    "spinner-color-0",
    "spinner-color-1",
    "spinner-icon-0",
    "spinner-icon-1",
    "spinner-easing-0",
    "spinner-easing-1",
    "spinner-easing-2",
];

pub(super) struct SpinnerSpec<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: SpinnerPanel> SpinnerSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open_spinner(&mut self) {
        let mut s = SpinnerSteps::new(self.panel);
        s.open().await;
        s.expect_text("spinner-size", "Size: Medium").await;
        assert!(!s.has_node("spinner-start").await);
        assert!(!s.has_node("spinner-finish").await);
        for id in ADJUSTABLE {
            let b = s.bounds(id).await;
            assert!((b.width - 16.0).abs() <= 1.0 && (b.height - 16.0).abs() <= 1.0);
        }
        let custom = s.bounds("spinner-custom-0").await;
        assert!((custom.width - 64.0).abs() <= 1.0 && (custom.height - 64.0).abs() <= 1.0);
    }

    pub(super) async fn compare_one_rotation(&mut self) {
        let mut s = SpinnerSteps::new(self.panel);
        s.open().await;
        s.act(Input::SetReducedMotion(false)).await;

        let blue_0 = s.symbol("spinner-color-0").await;
        let green_0 = s.symbol("spinner-color-1").await;
        let custom_0 = s.symbol("spinner-custom-0").await;
        let linear_0 = s.symbol("spinner-easing-0").await;
        let bounce_0 = s.symbol("spinner-easing-1").await;
        let quint_0 = s.symbol("spinner-easing-2").await;

        assert!(blue_0.color[2] > blue_0.color[0] && blue_0.color[2] > blue_0.color[1]);
        assert!(green_0.color[1] > green_0.color[0] && green_0.color[1] > green_0.color[2]);

        s.act(Input::AdvanceMs(200)).await;
        let linear_200 = s.symbol("spinner-easing-0").await;
        let bounce_200 = s.symbol("spinner-easing-1").await;
        let quint_200 = s.symbol("spinner-easing-2").await;
        let custom_200 = s.symbol("spinner-custom-0").await;

        assert!((custom_200.center[0] - custom_0.center[0]).abs() <= 0.5);
        assert!((custom_200.center[1] - custom_0.center[1]).abs() <= 0.5);
        assert!((linear_200.rotation - linear_0.rotation).abs() > 0.1);
        assert!((bounce_200.rotation - bounce_0.rotation).abs() > 0.1);
        assert!((quint_200.rotation - quint_0.rotation).abs() > 0.1);

        s.act(Input::AdvanceMs(700)).await;
        let custom_900 = s.symbol("spinner-custom-0").await;
        assert!((custom_900.center[0] - custom_0.center[0]).abs() <= 0.5);
    }

    pub(super) async fn change_page_size(&mut self) {
        let mut s = SpinnerSteps::new(self.panel);
        s.open().await;
        for (choice, label, side) in [
            (SizeChoice::XSmall, "Size: XSmall", 12.0),
            (SizeChoice::Small, "Size: Small", 14.0),
            (SizeChoice::Large, "Size: Large", 24.0),
            (SizeChoice::Medium, "Size: Medium", 16.0),
        ] {
            s.act(Input::OpenSizeMenu).await;
            s.act(Input::SelectSize(choice)).await;
            assert!(!s.has_node("spinner-size-choices").await);
            s.expect_text("spinner-size", label).await;
            for id in ADJUSTABLE {
                let b = s.bounds(id).await;
                assert!((b.width - side).abs() <= 1.0 && (b.height - side).abs() <= 1.0);
            }
            let custom = s.bounds("spinner-custom-0").await;
            assert!((custom.width - 64.0).abs() <= 1.0);
            s.act(Input::OpenSizeMenu).await;
            assert!(s.menu_checked(choice).await);
            s.act(Input::SelectSize(choice)).await;
        }
    }

    pub(super) async fn read_descriptions(&mut self) {
        let mut s = SpinnerSteps::new(self.panel);
        s.open().await;
        s.expect_text(
            "panel-description",
            "Displays an spinner showing the completion progress of a task.",
        )
        .await;
        for (id, heading, description) in [
            (
                "spinner-default",
                "Default",
                "An indeterminate loading indicator.",
            ),
            (
                "spinner-color",
                "Color",
                "Use a color that suits the surrounding status.",
            ),
            (
                "spinner-custom-size",
                "Custom size",
                "A fixed pixel size is also supported.",
            ),
            ("spinner-icon", "Icon", "Replace the default spinner glyph."),
            (
                "spinner-easing",
                "Easing",
                "Customize the rotation timing curve.",
            ),
        ] {
            s.expect_text(&format!("{id}-heading"), heading).await;
            s.expect_text(&format!("{id}-description"), description)
                .await;
        }
    }

    pub(super) async fn compare_rotating_shapes(&mut self) {
        let mut s = SpinnerSteps::new(self.panel);
        s.open().await;
        assert!(s.source("spinner-default-0").await.ends_with("loader.svg"));
        assert!(s
            .source("spinner-icon-0")
            .await
            .ends_with("loader-circle.svg"));
        assert!(s
            .source("spinner-icon-1")
            .await
            .ends_with("loader-circle.svg"));
        let icon_0 = s.symbol("spinner-icon-0").await;
        let icon_1 = s.symbol("spinner-icon-1").await;
        assert!(icon_1.color[2] > icon_1.color[0]);
        assert!(icon_0.color[0] < 0.25 && icon_0.color[1] < 0.25 && icon_0.color[2] < 0.25);
    }

    pub(super) async fn compare_shapes_with_reduced_motion(&mut self) {
        let mut s = SpinnerSteps::new(self.panel);
        s.open().await;
        s.act(Input::SetReducedMotion(true)).await;
        let initial = s.symbol("spinner-default-0").await;
        for step in [100, 300, 500] {
            s.act(Input::AdvanceMs(step)).await;
            let current = s.symbol("spinner-default-0").await;
            assert!((current.rotation - initial.rotation).abs() <= 0.001);
        }
    }
}
