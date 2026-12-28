//! Shared component explorer shell and story catalog entry point.

use foundation_context::Ctx;
use foundation_ui_runtime::{
    action::{ActionRegistry, RegistrationError},
    view::ViewIds,
};

use super::{EXPLORER_MEDIA, EmbeddedDirectory};

pub mod catalog;
pub mod collection;
pub mod document;
pub mod interrupt;
pub mod language;
pub mod message;
pub mod order;
pub mod panels;
pub mod settings;
pub mod table_export;
pub mod visuals;
pub mod workspace;

pub use panels::{ListSeed, REFERENCE_PANELS};

/// Bundled native style manifest for the component explorer.
pub const NATIVE_THEME_JSON: &str = include_str!("native-theme.json");

include!(concat!(env!("OUT_DIR"), "/explorer_native_theme.rs"));

/// Supply the host date for a reproducible Calendar session.
#[derive(Clone, Copy, Debug)]
pub struct CalendarToday(pub crate::components::fields::CalendarDate);

/// Return the embedded media directory used by the component explorer.
#[must_use]
pub const fn media() -> EmbeddedDirectory {
    EXPLORER_MEDIA
}

/// Install a fresh case state for one explorer application.
pub fn install(ctx: &Ctx) {
    ctx.store(ViewIds::default());
    document::install(ctx);
}

/// Register the shared component and workflow story actions for the selected host.
///
/// # Errors
/// Return a registration error when action names conflict.
pub fn registry<const SERVER: bool>() -> Result<ActionRegistry, RegistrationError> {
    let mut actions = ActionRegistry::new();
    catalog::register::<SERVER>(&mut actions)?;
    panels::register::<SERVER>(&mut actions)?;
    language::register::<SERVER>(&mut actions)?;
    settings::register::<SERVER>(&mut actions)?;
    order::register::<SERVER>(&mut actions)?;
    workspace::register::<SERVER>(&mut actions)?;
    collection::register::<SERVER>(&mut actions)?;
    visuals::register::<SERVER>(&mut actions)?;
    interrupt::register::<SERVER>(&mut actions)?;
    message::register::<SERVER>(&mut actions)?;
    Ok(actions)
}
