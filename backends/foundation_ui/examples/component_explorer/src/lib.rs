//! Present Foundation component demonstrations and workflow cases.

use foundation_context::Ctx;
use foundation_ui_runtime::{
    action::{ActionRegistry, RegistrationError},
    view::ViewIds,
};

mod catalog;
mod collection;
#[cfg(feature = "desktop")]
pub mod desktop_assets;
mod document;
mod interrupt;
pub mod language;
#[cfg(feature = "desktop")]
mod media_files;
mod message;
mod order;
mod panels;
mod settings;
pub mod table_export;
mod visuals;
mod workspace;

pub use panels::REFERENCE_PANELS;

/// Supply the host date for a reproducible Calendar session.
#[derive(Clone, Copy, Debug)]
pub struct CalendarToday(pub foundation_ui::components::fields::CalendarDate);

#[cfg(all(feature = "server", not(target_family = "wasm")))]
pub mod server;

/// Install a fresh case state for one explorer application.
pub fn install(ctx: &Ctx) {
    ctx.store(ViewIds::default());
    document::install(ctx);
}

/// Register the same case actions for the selected application host.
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
