//! Apply one size to the named desktop fields. Keep their local drafts mounted.
use super::{button, ActionResult, Context, Ctx, Html, Interaction, Site};
use crate::{
    catalog::{native_sample_style, sample_class},
    document::{render_context, Document},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Size {
    ExtraSmall,
    Small,
    #[default]
    Medium,
    Large,
}

const OPTIONS: [(&str, Size); 4] = [
    ("input-size-xsmall", Size::ExtraSmall),
    ("input-size-small", Size::Small),
    ("input-size-medium", Size::Medium),
    ("input-size-large", Size::Large),
];

impl Size {
    fn class(self) -> &'static str {
        match self {
            Self::ExtraSmall => "explorer-input-xs",
            Self::Small => "explorer-input-sm",
            Self::Medium => "explorer-input-md",
            Self::Large => "explorer-input-lg",
        }
    }
}

fn is_field(view: &Html) -> bool {
    matches!(
        view.tag.as_ref().and_then(|tag| tag.name()),
        Some("TextInput" | "SearchInput")
    )
}

fn size_fields(view: &mut Html, size: Size) {
    if is_field(view) {
        sample_class(view, size.class());
    } else if view.tag.as_ref().and_then(|tag| tag.name()) == Some("Stack") {
        // Let the containing column determine row width, even for empty fields.
        view.attributes
            .retain(|(key, value)| key.name() != Some("align") || value.as_ref() != "start");
        for (key, value) in &mut view.attributes {
            if key.name() == Some("class") && value.as_ref() == "explorer-form-field" {
                *value = "explorer-input-row".into();
            }
        }
    }
    for child in &mut view.children {
        size_fields(child, size);
    }
}

pub(super) fn wrap<const SERVER: bool>(
    mut body: Html,
    size: Size,
    ctx: &Ctx,
    action: &str,
) -> Html {
    let label = foundation_i18n::text!(ctx, "Size");
    let choices = OPTIONS
        .into_iter()
        .map(|(id, option)| {
            let caption = match option {
                Size::ExtraSmall => foundation_i18n::text!(ctx, "XSmall"),
                Size::Small => foundation_i18n::text!(ctx, "Small"),
                Size::Medium => foundation_i18n::text!(ctx, "Medium"),
                Size::Large => foundation_i18n::text!(ctx, "Large"),
            };
            button::<SERVER>(id, caption, action)
                .with_selected(option == size)
                .render(true)
        })
        .collect::<Vec<_>>();
    size_fields(&mut body, size);
    foundation_ui_runtime::html! {
        <Stack class="explorer-input-layout" align="center">
            <Stack class="explorer-input-column">
                <Stack class="explorer-input-toolbar" axis="horizontal" align="center">
                    <Text class="explorer-detail-label">{label}</Text>{choices}
                </Stack>
                {body}
            </Stack>
        </Stack>
    }
}

fn field_names<'a>(view: &'a Html, names: &mut Vec<&'a str>) {
    if is_field(view) {
        if let Some((_, id)) = view
            .attributes
            .iter()
            .find(|(key, _)| key.name() == Some("id"))
        {
            names.push(id.as_ref());
        }
    }
    for child in &view.children {
        field_names(child, names);
    }
}

pub(super) fn apply<const SERVER: bool, T>(
    site: Site,
    ctx: &Context,
    doc: &mut Document,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    if !matches!(site, Site::Detail) || event.event_name != "tap" {
        return None;
    }
    let (_, chosen_size) = OPTIONS
        .into_iter()
        .find(|(id, _)| site.owns(doc, id, event))?;
    doc.panel_state.input.size = chosen_size;
    let render = render_context(ctx, doc);
    let mut body = super::render::<SERVER>(
        &doc.panel_state.input,
        render.inner(),
        site,
        render.surface(),
    );
    native_sample_style(&mut body, true);
    let mut names = Vec::from(OPTIONS.map(|(id, _)| id));
    field_names(&body, &mut names);
    Some(
        doc.mounted_view()
            .and_then(|mount| mount.refresh(&render, ctx.receiver(), &body, &names)),
    )
}
