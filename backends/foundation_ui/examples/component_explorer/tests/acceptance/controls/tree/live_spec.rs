//! Shared `Tree` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveTreeSpec, Step},
    live_protocol::{Check, Input, LiveTreePanel},
};

/// Enumerate shared live acceptance scenarios for the `Tree` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialHierarchy,
    ExpandSelectAndCollapseSrc,
    NestedPathsAndStoryBranch,
    CollapseAndReexpandCrates,
    SelectRootAndThemeToggle,
}

/// Execute one shared `Tree` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveTreePanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveTreeSpec::new(driver);
    match scenario {
        Scenario::InitialHierarchy => {
            spec.verify_all(&[
                Check::Visible("tree-select-item"),
                Check::Text("tree-title", "File tree"),
                Check::Visible("tree-select-gpui-component"),
                Check::Visible("tree-select-crates"),
                Check::Visible("tree-select-ui"),
                Check::Visible("tree-select-src"),
                Check::Visible("tree-select-cargo-toml"),
                Check::Visible("tree-select-story"),
                Check::Visible("tree-select-readme-md"),
                Check::Absent("tree-select-tree-rs"),
                Check::Absent("tree-select-mod-rs"),
                Check::Absent("tree-select-tree_story-rs"),
                Check::Absent("tree-select-gallery-rs"),
                Check::Absent("tree-index"),
                Check::Absent("tree-path"),
            ])
            .await;
        }
        Scenario::ExpandSelectAndCollapseSrc => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("tree-select-src"),
                    checks: &[
                        Check::Visible("tree-select-tree-rs"),
                        Check::Visible("tree-select-mod-rs"),
                        Check::Text("tree-index", "Selected Index: 3"),
                        Check::Text("tree-path", "Selected: gpui-component/crates/component/src"),
                    ],
                },
                Step {
                    input: Input::Click("tree-select-tree-rs"),
                    checks: &[
                        Check::Visible("tree-select-tree-rs"),
                        Check::Text("tree-index", "Selected Index: 4"),
                        Check::Text(
                            "tree-path",
                            "Selected: gpui-component/crates/component/src/tree.rs",
                        ),
                    ],
                },
                Step {
                    input: Input::Click("tree-select-src"),
                    checks: &[
                        Check::Absent("tree-select-tree-rs"),
                        Check::Absent("tree-select-mod-rs"),
                        Check::Text("tree-index", "Selected Index: 3"),
                        Check::Text("tree-path", "Selected: gpui-component/crates/component/src"),
                    ],
                },
            ])
            .await;
        }
        Scenario::NestedPathsAndStoryBranch => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("tree-select-src"),
                    checks: &[Check::Visible("tree-select-mod-rs")],
                },
                Step {
                    input: Input::Click("tree-select-mod-rs"),
                    checks: &[
                        Check::Text("tree-index", "Selected Index: 5"),
                        Check::Text(
                            "tree-path",
                            "Selected: gpui-component/crates/component/src/list/mod.rs",
                        ),
                    ],
                },
                Step {
                    input: Input::Click("tree-select-story"),
                    checks: &[
                        Check::Visible("tree-select-tree_story-rs"),
                        Check::Visible("tree-select-gallery-rs"),
                        Check::Text("tree-index", "Selected Index: 7"),
                        Check::Text("tree-path", "Selected: gpui-component/crates/story"),
                    ],
                },
            ])
            .await;
        }
        Scenario::CollapseAndReexpandCrates => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("tree-select-crates"),
                    checks: &[
                        Check::Absent("tree-select-ui"),
                        Check::Absent("tree-select-src"),
                        Check::Absent("tree-select-cargo-toml"),
                        Check::Absent("tree-select-story"),
                        Check::Visible("tree-select-readme-md"),
                        Check::Text("tree-index", "Selected Index: 1"),
                        Check::Text("tree-path", "Selected: gpui-component/crates"),
                    ],
                },
                Step {
                    input: Input::Click("tree-select-crates"),
                    checks: &[
                        Check::Visible("tree-select-ui"),
                        Check::Visible("tree-select-src"),
                        Check::Visible("tree-select-cargo-toml"),
                        Check::Visible("tree-select-story"),
                        Check::Visible("tree-select-readme-md"),
                        Check::Text("tree-index", "Selected Index: 1"),
                        Check::Text("tree-path", "Selected: gpui-component/crates"),
                    ],
                },
            ])
            .await;
        }
        Scenario::SelectRootAndThemeToggle => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("tree-select-item"),
                    checks: &[
                        Check::Visible("tree-select-crates"),
                        Check::Text("tree-index", "Selected Index: 0"),
                        Check::Text("tree-path", "Selected: gpui-component"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Visible("tree-select-gpui-component"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Visible("tree-select-gpui-component"),
                    ],
                },
            ])
            .await;
        }
    }
}
