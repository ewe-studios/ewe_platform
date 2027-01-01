//! Shared `Image` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveImageSpec, Step},
    live_protocol::{Check, Input, LiveImagePanel},
};

/// Enumerate shared live acceptance scenarios for the `Image` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialRemoteSvgSectionRenders,
    ThemeTogglePreservesImageSection,
}

/// Execute one shared `Image` scenario against any live host driver.
pub(super) async fn run_scenario<D: LiveImagePanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveImageSpec::new(driver);
    match scenario {
        Scenario::InitialRemoteSvgSectionRenders => {
            spec.verify_all(&[
                Check::Visible("image-gallery"),
                Check::Visible("image-svg-section"),
                Check::Text("image-svg-title", "Remote SVG"),
                Check::Text(
                    "image-svg-help",
                    "Loads and renders an SVG from a remote URL.",
                ),
                Check::Visible("image-svg-outer"),
                Check::Visible("image-svg-frame"),
                Check::Visible("image-svg"),
                Check::Absent("image-sample"),
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesImageSection => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Text("image-svg-title", "Remote SVG"),
                        Check::Text(
                            "image-svg-help",
                            "Loads and renders an SVG from a remote URL.",
                        ),
                        Check::Visible("image-svg-outer"),
                        Check::Visible("image-svg-frame"),
                        Check::Visible("image-svg"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Text("image-svg-title", "Remote SVG"),
                        Check::Visible("image-svg-outer"),
                        Check::Visible("image-svg-frame"),
                        Check::Visible("image-svg"),
                    ],
                },
            ])
            .await;
        }
    }
}
