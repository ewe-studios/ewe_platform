//! Render the Kit `Reveal Tab Focus` gallery with nested outer and inner scroll areas.

use foundation_ui_runtime::view::template_types::Html;

use crate::components::navigation::{RevealTabFocus, RevealTabFocusField};

pub(super) fn render_detail(fields: &[String; 14], change_action: &str, server: bool) -> Html {
    let field_defs = fields
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let number = index + 1;
            RevealTabFocusField::numbered(
                number,
                format!("reveal-tab-focus-field-{number}"),
                value.clone(),
            )
        })
        .collect::<Vec<_>>();

    let outer = RevealTabFocus::new("reveal-tab-focus-outer")
        .with_utility_classes("kit-reveal-outer");
    let inner = RevealTabFocus::new("reveal-tab-focus-inner")
        .with_utility_classes("kit-reveal-inner");

    let form = outer.render_nested_form(
        &inner,
        &field_defs,
        change_action,
        server,
        ["kit-reveal-input", "kit-reveal-row", "kit-reveal-label"],
    );

    foundation_ui_runtime::html! {
        <Stack id="reveal-tab-focus-gallery" class="kit-reveal-page" spacing="0">
            <Stack class="kit-combo-section" spacing="0">
                <Text id="reveal-tab-focus-heading" class="kit-combo-heading">{"Nested scroll areas"}</Text>
                <Text id="reveal-tab-focus-description" class="kit-combo-description">{"Click Field 1, then press Tab or Shift+Tab. Fields 5–10 scroll inside the form."}</Text>
                <Stack id="reveal-tab-focus-frame" class="kit-reveal-frame" align="center">
                    {form}
                </Stack>
            </Stack>
        </Stack>
    }
}
