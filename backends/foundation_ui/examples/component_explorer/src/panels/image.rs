//! Render a local image with the public Picture component and its description.

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_ui::components::Picture;
use foundation_ui_runtime::view::template_types::Html;

pub(super) fn title(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Image")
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
