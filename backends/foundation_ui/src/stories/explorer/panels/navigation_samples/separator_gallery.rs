//! Render the Kit `Separator` gallery with Horizontal, Vertical, and In Context sections.

use foundation_ui_runtime::view::template_types::Html;

use crate::components::navigation::{Separator, SeparatorAxis};

pub(super) fn render_detail() -> Html {
    let h_solid = Separator::new("separator-h-solid", SeparatorAxis::Horizontal, false)
        .with_utility_classes("kit-separator-rule")
        .render(None);
    let h_label = Separator::new("separator-h-label", SeparatorAxis::Horizontal, false)
        .with_utility_classes("kit-separator-rule")
        .with_label_classes("kit-separator-label")
        .render(Some("With Label".into()));
    let h_dashed = Separator::new("separator-h-dashed", SeparatorAxis::Horizontal, true)
        .with_utility_classes("kit-separator-rule")
        .render(None);
    let h_dashed_label =
        Separator::new("separator-h-dashed-label", SeparatorAxis::Horizontal, true)
            .with_utility_classes("kit-separator-rule")
            .with_label_classes("kit-separator-label")
            .render(Some("Dashed With Label".into()));

    let v_solid = Separator::new("separator-v-solid", SeparatorAxis::Vertical, false)
        .with_utility_classes("kit-separator-vertical")
        .render(None);
    let v_label = Separator::new("separator-v-label", SeparatorAxis::Vertical, false)
        .with_utility_classes("kit-separator-vertical")
        .with_label_classes("kit-separator-label")
        .render(Some("Solid".into()));
    let v_dashed = Separator::new("separator-v-dashed", SeparatorAxis::Vertical, true)
        .with_utility_classes("kit-separator-vertical")
        .render(None);
    let v_dashed_label = Separator::new("separator-v-dashed-label", SeparatorAxis::Vertical, true)
        .with_utility_classes("kit-separator-vertical")
        .with_label_classes("kit-separator-label")
        .render(Some("Dashed".into()));

    let context_h = Separator::new("separator-context-h", SeparatorAxis::Horizontal, false)
        .with_utility_classes("kit-separator-context-h")
        .render(None);
    let context_v1 = Separator::new("separator-context-v1", SeparatorAxis::Vertical, true)
        .with_utility_classes("kit-separator-context-v")
        .render(None);
    let context_v2 = Separator::new("separator-context-v2", SeparatorAxis::Vertical, true)
        .with_utility_classes("kit-separator-context-v")
        .render(None);

    foundation_ui_runtime::html! {
        <Stack id="separator-gallery" class="kit-separator-page" spacing="48">
            <Stack id="separator-horizontal-section" class="kit-separator-section" spacing="2">
                <Text id="separator-horizontal-heading" class="kit-alert-section-title">{"Horizontal"}</Text>
                <Text id="separator-horizontal-description" class="kit-separator-caption">{"Separates stacked content, with optional labels and dashed rules."}</Text>
                <Stack id="separator-horizontal-frame" class="kit-alert-frame" align="center">
                    <Stack id="separator-horizontal-group" class="kit-separator-h-group" spacing="17">
                        {h_solid}
                        {h_label}
                        {h_dashed}
                        {h_dashed_label}
                    </Stack>
                </Stack>
            </Stack>

            <Stack id="separator-vertical-section" class="kit-separator-section" spacing="2">
                <Text id="separator-vertical-heading" class="kit-alert-section-title">{"Vertical"}</Text>
                <Text id="separator-vertical-description" class="kit-separator-caption">{"Separates actions or values arranged in a row."}</Text>
                <Stack id="separator-vertical-frame" class="kit-alert-frame" align="center">
                    <Stack id="separator-vertical-group" axis="horizontal" align="center" class="kit-separator-v-group" spacing="16">
                        {v_solid}
                        {v_label}
                        {v_dashed}
                        {v_dashed_label}
                    </Stack>
                </Stack>
            </Stack>

            <Stack id="separator-context-section" class="kit-separator-section" spacing="2">
                <Text id="separator-context-heading" class="kit-alert-section-title">{"In Context"}</Text>
                <Text id="separator-context-description" class="kit-separator-caption">{"Horizontal and vertical rules can structure compact content."}</Text>
                <Stack id="separator-context-frame" class="kit-alert-frame" align="center">
                    <Stack id="separator-context-group" class="kit-separator-context-group" spacing="0">
                        <Stack id="separator-context-copy" class="kit-separator-context-copy" spacing="8">
                            <Text id="separator-context-title" class="kit-separator-context-title">{"Hello GPUI Component"}</Text>
                            <Text id="separator-context-body" class="kit-separator-context-body">{"GPUI Component is a Rust GUI components for building fantastic cross-platform desktop application by using GPUI."}</Text>
                        </Stack>
                        {context_h}
                        <Stack id="separator-context-links" axis="horizontal" align="center" class="kit-separator-context-links" spacing="16">
                            <Text id="separator-context-docs" class="kit-separator-context-link">{"Docs"}</Text>
                            {context_v1}
                            <Text id="separator-context-github" class="kit-separator-context-link">{"GitHub"}</Text>
                            {context_v2}
                            <Text id="separator-context-source" class="kit-separator-context-link">{"Source"}</Text>
                        </Stack>
                    </Stack>
                </Stack>
            </Stack>
        </Stack>
    }
}
