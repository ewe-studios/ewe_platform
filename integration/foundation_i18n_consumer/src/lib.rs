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
