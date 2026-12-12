//! A consumer that builds and loads its package catalog.

use std::{borrow::Cow, sync::Arc};

use foundation_context::Ctx;
use foundation_i18n::RenderLanguage;

mod generated {
    include!(concat!(env!("OUT_DIR"), "/i18n.catalog.rs"));
}

pub fn set_language(ctx: &Ctx, tag: &str) {
    ctx.store(RenderLanguage::new(tag, 1, Arc::new(generated::Catalog)));
}

#[must_use]
pub fn file_command(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "File")
}

#[must_use]
pub fn hidden_command(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Hidden")
}

#[must_use]
pub fn photo_counter(ctx: &Ctx, current: &str, total: &str) -> Cow<'static, str> {
    foundation_i18n::text!(
        ctx,
        key = "photo-counter",
        "Photo {current} of {total}",
        current = current,
        total = total,
    )
}

#[must_use]
pub fn template(
    ctx: &Ctx,
    private_name: &str,
    active: bool,
) -> foundation_ui_runtime::view::template_types::Html {
    let direction = if ctx
        .get::<RenderLanguage>()
        .is_some_and(|language| language.language() == "ar")
    {
        "rtl"
    } else {
        "ltr"
    };
    foundation_ui_runtime::html! {
        <div dir={direction} id="command-list">
            <h1>Template heading</h1>
            <Button id="File" class="Template command" a11y_label="Template action" on:tap="host:Open">
                Template command
            </Button>
            <input id="file-name" value="Template command" />
            <img alt="Image description" src="asset" />
            <p><em>Standalone emphasis</em></p>
            <p>Mixed start <em>Mixed emphasis</em> mixed end</p>
            <p translate="no" title="Raw title">Raw phrase</p>
            <p>{private_name}</p>
            <p>Template command</p>
            <Either condition={active}>
                <Left><p>Inactive branch</p></Left>
                <Right><p>Active branch</p></Right>
            </Either>
            {foundation_macros::html! { <p>Nested template</p> }}
            <p>{foundation_i18n::text!(ctx, "Nested explicit")}</p>
        </div>
    }
}

/// Replaces the command at its named target.
///
/// # Errors
///
/// Returns an error if the view cannot emit the update.
pub fn update(
    ctx: &foundation_ui_runtime::action::Context,
) -> foundation_ui_runtime::action::ActionResult {
    foundation_ui_runtime::html_swap! {
        "#command-list", ctx, ctx.receiver(),
        <Button a11y_label="Named update label">Named update</Button>
    }
}
