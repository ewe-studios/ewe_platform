//! Apply one size to the named desktop fields. Keep their local drafts mounted.
use super::{button, ActionResult, Context, Ctx, Html, Interaction, Site};
use crate::{
    components::NativeDetailStyle,
    stories::explorer::document::{render_context, Document},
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

const SIZED_FIELDS: [&str; 34] = [
    "input-draft",
    "input-example",
    "input-email",
    "input-phone",
    "input-currency",
    "input-pattern",
    "input-validation",
    "input-disabled",
    "input-readonly",
    "input-password",
    "input-center",
    "input-right",
    "input-custom",
    "input-color",
    "input-content-name",
    "input-content-username",
    "input-content-password",
    "input-content-new-password",
    "input-content-one-time-code",
    "input-content-email",
    "input-content-telephone",
    "input-content-url",
    "input-content-card",
    "input-content-expiration",
    "input-content-security-code",
    "input-content-postal-code",
    "input-search",
    "input-search-filtered",
    "input-search-composed",
    "input-search-disabled",
    "input-token-editor",
    "input-context",
    "input-list",
    "input-completion",
];

impl Size {
    pub(super) const fn class(self) -> &'static str {
        match self {
            Self::ExtraSmall => "explorer-input-xs",
            Self::Small => "explorer-input-sm",
            Self::Medium => "explorer-input-md",
            Self::Large => "explorer-input-lg",
        }
    }
}

pub(super) fn wrap<const SERVER: bool>(body: Html, size: Size, ctx: &Ctx, action: &str) -> Html {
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

pub(super) fn apply<const SERVER: bool, T>(
    site: Site,
    ctx: &Context,
    doc: &mut Document,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    if !matches!(site, Site::Detail) || !matches!(event.event_name.as_str(), "tap" | "click") {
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
    NativeDetailStyle::new()
        .with_form_flow(true)
        .apply(&mut body);
    let mut names = Vec::from(OPTIONS.map(|(id, _)| id));
    names.extend(SIZED_FIELDS);
    Some(
        doc.mounted_view()
            .and_then(|mount| mount.refresh(&render, ctx.receiver(), &body, &names)),
    )
}
