//! Render a local image with the public Picture component and its description.

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_ui::components::Picture;
use foundation_ui_runtime::view::template_types::Html;

pub(super) fn title(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Image")
}

pub(super) fn vector_example(ctx: &Ctx) -> Html {
    let heading = foundation_i18n::text!(ctx, "Remote SVG");
    let help = foundation_i18n::text!(
        ctx,
        "The reference loads a remote image. This example uses a local search icon."
    );
    let picture = Picture::new(
        "image-svg",
        foundation_i18n::text!(ctx, "Blue magnifying glass"),
    )
    .with_utility_classes("explorer-image-svg")
    .render("/explorer-media/search.svg");
    foundation_ui_runtime::html! {
        <Stack align="start" spacing="8">
            <Text id="image-svg-title" class="explorer-calendar-heading">{heading}</Text>
            <Text id="image-svg-help" class="explorer-calendar-explanation">{help}</Text>
            <Stack id="image-svg-frame" class="explorer-image-svg-frame" align="center">
                {picture}
            </Stack>
        </Stack>
    }
}

pub(super) fn picture_with_source(
    description: Cow<'static, str>,
    source: &'static str,
    size: &'static str,
) -> Html {
    let picture = Picture::new("image-sample", description)
        .with_utility_classes(size)
        .render_with_description(Some(source.into()), "image-description");
    foundation_ui_runtime::html! {
        <Stack id="image-sample-panel" align="start" spacing="12">
            {picture}
        </Stack>
    }
}
